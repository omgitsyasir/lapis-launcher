//! What Lapis keeps on disk, and the buttons that make it less.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use lapis_engine::{EngineError, StorageCategory, StorageUsage};
use lapis_launcher_core::Backend;
use rune::{El, col};

use super::{ui_toggle, wrap};
use crate::icons;
use crate::logic::maintenance::{self, AppStorageStats, DirStats};
use crate::state::State;
use crate::views::controls::*;

const MIB: u64 = 1 << 20;
const DAYS: &str = "system.days";

#[derive(Default)]
pub struct Storage {
    usage: Option<StorageUsage>,
    app: Option<AppStorageStats>,
    /// The pictures this app downloads for itself.
    pictures: DirStats,
    /// What is being worked on.
    busy: Option<&'static str>,
    problem: Option<String>,
}

/// Bytes in the largest unit that keeps the number readable.
pub fn size(bytes: u64) -> String {
    let value = bytes as f64;
    match bytes {
        0..1_024 => format!("{bytes} B"),
        1_024..1_048_576 => format!("{:.0} KB", value / 1_024.0),
        1_048_576..1_073_741_824 => format!("{:.1} MB", value / 1_048_576.0),
        _ => format!("{:.1} GB", value / 1_073_741_824.0),
    }
}

fn data() -> Option<PathBuf> {
    crate::extensions::data_dir().filter(|_| !crate::mode::mocked())
}

/// The older launcher's picture cache and this app's own.
fn picture_folders() -> Vec<PathBuf> {
    let own = crate::mode::own_dir().filter(|_| !crate::mode::mocked());
    let old = data().map(|dir| maintenance::images_cache_dir(&dir));
    old.into_iter()
        .chain(own.map(|dir| dir.join("media")))
        .collect()
}

/// Measures again; `anew` walks the game folders instead of using the engine's last count.
pub fn measure(s: &mut State, anew: bool) {
    if s.areas.system.storage.busy.is_none() {
        s.areas.system.storage.busy = Some("Measuring…");
    }
    s.form.set(DAYS, s.ui.log_retention_days.to_string());
    s.ask(
        move |backend| async move { backend.storage_usage(anew).await },
        |s, usage| {
            let storage = &mut s.areas.system.storage;
            storage.busy = None;
            match usage {
                Ok(usage) => (storage.usage, storage.problem) = (Some(usage), None),
                Err(error) => storage.problem = Some(error),
            }
        },
    );
    let work = || {
        let app = data().map(|dir| maintenance::app_storage_stats(&dir));
        let mut pictures = DirStats::default();
        for folder in picture_folders() {
            pictures.add(maintenance::dir_stats(&folder));
        }
        (app, pictures)
    };
    s.aside(work, |s, (app, pictures)| {
        s.areas.system.storage.app = app;
        s.areas.system.storage.pictures = pictures;
    });
}

/// Runs one of the engine's clean-ups, tells what it did and measures again.
fn clean<T, F>(
    s: &mut State,
    doing: &'static str,
    work: impl FnOnce(Backend) -> F + Send + 'static,
    told: impl FnOnce(T) -> String + Send + 'static,
) where
    T: Send + 'static,
    F: Future<Output = Result<T, EngineError>> + Send,
{
    s.areas.system.storage.busy = Some(doing);
    s.ask(work, move |s, done| {
        s.areas.system.storage.busy = None;
        match done {
            Ok(done) => s.toast("Storage cleaned", told(done)),
            Err(error) => s.toast_bad("Nothing was cleaned", error),
        }
        measure(s, true);
    });
}

fn clear_media(s: &mut State) {
    let detail = "Covers and screenshots are downloaded again when they are needed.";
    s.confirm("Clear the artwork?", detail, "Clear", false, |s| {
        clean(
            s,
            "Clearing the artwork…",
            |backend| async move { backend.clear_media_cache().await },
            |freed| format!("{} freed", size(freed)),
        );
    });
}

fn prune_snapshots(s: &mut State) {
    let detail = "Deletes snapshot data that no save history uses any more. Every snapshot you \
                  can restore stays.";
    s.confirm(
        "Delete unused snapshot data?",
        detail,
        "Delete",
        false,
        |s| {
            clean(
                s,
                "Deleting unused snapshots…",
                |backend| async move { backend.prune_snapshots().await },
                |freed| format!("{} freed", size(freed)),
            );
        },
    );
}

fn remove_transfers(s: &mut State) {
    clean(
        s,
        "Clearing finished downloads…",
        |backend| async move { backend.remove_finished_transfers().await },
        |count| match count {
            0 => "There were no finished downloads".into(),
            1 => "1 finished download left the list".into(),
            n => format!("{n} finished downloads left the list"),
        },
    );
}

/// Runs work on this app's own files and measures again.
fn tidy(s: &mut State, work: impl FnOnce() -> u64 + Send + 'static, none: &'static str) {
    s.aside(work, move |s, freed| {
        let told = if freed == 0 {
            none.into()
        } else {
            format!("{} freed", size(freed))
        };
        s.toast("Storage cleaned", told);
        measure(s, false);
    });
}

/// Deletes the least used pictures until they fit the limit.
fn fit_pictures(cap_mib: u64) -> u64 {
    if cap_mib == 0 {
        return 0;
    }
    // This app's own pictures come first; the older launcher's get what is left.
    let mut room = cap_mib * MIB;
    let mut freed = 0;
    for folder in picture_folders().iter().rev() {
        // A limit of 0 would mean no limit.
        freed += maintenance::evict_lru(folder, room.max(1));
        room = room.saturating_sub(maintenance::dir_stats(folder).bytes);
    }
    freed
}

/// Once per start: keeps pictures and logs within the player's limits.
pub fn upkeep(s: &mut State) {
    let (cap, days) = (s.ui.image_cache_cap_mb, s.ui.log_retention_days);
    s.aside(
        move || fit_pictures(cap) + prune_logs(days),
        |s, freed| {
            if freed > 0 {
                s.log(format!("Old pictures and logs deleted, {}", size(freed)));
            }
        },
    );
}

fn prune_logs(days: u32) -> u64 {
    let age = Duration::from_secs(u64::from(days.clamp(1, 365)) * 86_400);
    data().map_or(0, |dir| {
        maintenance::prune_older_than(&maintenance::logs_dir(&dir), age, SystemTime::now()).0
    })
}

fn set_days(s: &mut State) {
    let typed = s.form.get(DAYS).trim().parse::<u32>().ok();
    let Some(days) = typed.filter(|d| (1..=365).contains(d)) else {
        s.toast_bad(
            "That is not a number of days",
            "Type a number from 1 to 365",
        );
        return;
    };
    s.ui.log_retention_days = days;
    s.save_ui();
    tidy(s, move || prune_logs(days), "No log is that old");
}

fn row_of(name: &str, what: StorageCategory, unit: &str) -> El {
    let items = match what.items {
        1 => format!("1 {unit}"),
        n => format!("{n} {unit}s"),
    };
    fact(name, format!("{items}  ·  {}", size(what.bytes)))
}

pub fn view(s: &State) -> El {
    let storage = &s.areas.system.storage;
    let mut games = section("Your library");
    if let Some(usage) = &storage.usage {
        let of = usage.categories;
        games = games
            .child(row_of("Games", of.games, "game"))
            .child(row_of("Save snapshots", of.snapshots, "snapshot"))
            .child(row_of("Downloads", of.transfers, "download"))
            .child(row_of("Extensions", of.extensions, "extension"))
            .child(row_of("Artwork", of.media, "file"))
            .child(row_of("Library database", of.library, "file"));
        let at = usage.measured_at.with_timezone(&chrono::Local);
        games = games.child(note(format!("Measured {}", at.format("%d %B, %H:%M"))));
    }
    if let Some(problem) = &storage.problem {
        games = games.child(note(problem.clone()).color(crate::theme::red()));
    }
    games = match storage.busy {
        Some(doing) => games.child(note(doing).color(crate::theme::blue())),
        None => games.child(
            wrap()
                .py(6.0)
                .child(
                    button("storage-measure", &icons::REFRESH, "Measure again")
                        .on_press(|s: &mut State| measure(s, true)),
                )
                .child(
                    button("storage-media", &icons::TRASH, "Clear artwork").on_press(clear_media),
                )
                .child(
                    button(
                        "storage-snapshots",
                        &icons::TRASH,
                        "Delete unused snapshots",
                    )
                    .on_press(prune_snapshots),
                )
                .child(
                    button(
                        "storage-transfers",
                        &icons::CHECK,
                        "Clear finished downloads",
                    )
                    .on_press(remove_transfers),
                ),
        ),
    };
    col().w_full().gap(16.0).child(games).child(app(s))
}

fn app(s: &State) -> El {
    let storage = &s.areas.system.storage;
    let mut card = section("Lapis itself");
    if let Some(app) = &storage.app {
        card = card
            .child(fact("Database", size(app.db.bytes)))
            .child(fact("Logs", size(app.logs.bytes)))
            .child(fact("Downloaded installers", size(app.updates.bytes)))
            .child(fact("Everything else", size(app.other.bytes)));
    }
    card = card.child(fact("Pictures", size(storage.pictures.bytes)));
    let cap = s.ui.image_cache_cap_mb.to_string();
    let caps = choice(
        "picture-cap",
        &[
            ("64", "64 MB"),
            ("128", "128 MB"),
            ("256", "256 MB"),
            ("512", "512 MB"),
            ("0", "No limit"),
        ],
        &cap,
        |s, picked| {
            let cap = picked.parse().unwrap_or(256);
            s.ui.image_cache_cap_mb = cap;
            s.save_ui();
            tidy(s, move || fit_pictures(cap), "The pictures fit the limit");
        },
    );
    let days = wrap()
        .center_y()
        .child(field_enter(s, DAYS, "Days", |s, _| set_days(s)).w(100.0))
        .child(button("log-days", &icons::CHECK, "Keep this many days").on_press(set_days));
    card.child(labelled(
        "Limit for pictures",
        "The ones not looked at for longest go first.",
        caps,
    ))
    .child(wrap().py(4.0).child(
        button("pictures-clear", &icons::TRASH, "Clear pictures").on_press(|s: &mut State| {
            let work = || {
                let folders = picture_folders();
                folders
                    .iter()
                    .map(|f| maintenance::clear_dir_files(f))
                    .sum()
            };
            tidy(s, work, "There were no pictures");
        }),
    ))
    .child(labelled(
        "Keep logs for",
        "Crash reports and logs older than this are deleted.",
        days,
    ))
    .child(ui_toggle(
        "verbose",
        "Detailed activity log",
        "Writes down every event. Useful when you report a problem.",
        s.ui.verbose_logs,
        |ui| ui.verbose_logs = !ui.verbose_logs,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_well() {
        assert_eq!(size(12), "12 B");
        assert_eq!(size(2_048), "2 KB");
        assert_eq!(size(5 * MIB + MIB / 2), "5.5 MB");
        assert_eq!(size(3 << 30), "3.0 GB");
    }
}
