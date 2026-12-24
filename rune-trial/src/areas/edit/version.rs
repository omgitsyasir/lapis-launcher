//! The Version & updates part: which build is here, which is newest, and updating to it.

use lapis_domain::{GameEntity, GameVersion};
use lapis_engine::{InstalledVersionInput, VersionSource};
use rune::{El, col, row, spacer, text};

use super::{change, keep, moment, relink, update};
use crate::icons;
use crate::state::State;
use crate::system;
use crate::theme::*;
use crate::views::badges::pill;
use crate::views::controls::*;

const BUILD: &str = "edit.build";
const BRANCH: &str = "edit.branch";
const LABEL_KEY: &str = "edit.version-label";

pub fn enter(s: &mut State, game: usize) {
    if s.form.field(BUILD).is_none() {
        fill(s, game);
    }
}

fn fill(s: &mut State, game: usize) {
    let version = s
        .entity(game)
        .and_then(|e| e.version.clone())
        .unwrap_or_default();
    s.form.set(BUILD, version.build_id.unwrap_or_default());
    s.form.set(BRANCH, version.branch.unwrap_or_default());
    s.form.set(LABEL_KEY, version.label.unwrap_or_default());
}

pub fn installed(entity: &GameEntity) -> String {
    let probed = || entity.probe.as_ref()?.build_id.clone();
    match &entity.version {
        Some(GameVersion {
            label: Some(label),
            build_id: Some(build),
            ..
        }) => {
            format!("{label} (build {build})")
        }
        Some(GameVersion {
            label: Some(label), ..
        }) => label.clone(),
        Some(GameVersion {
            build_id: Some(build),
            ..
        }) => format!("Build {build}"),
        _ => probed().map_or("Unknown".into(), |b| {
            format!("Build {b}, read from the files")
        }),
    }
}

fn latest(entity: &GameEntity) -> String {
    let branch = |branch: &Option<String>| match branch {
        Some(branch) => format!(" on {branch}"),
        None => String::new(),
    };
    if let Some(check) = &entity.version_check {
        return format!("Build {}{}", check.latest_build_id, branch(&check.branch));
    }
    match &entity.available_version {
        Some(GameVersion {
            build_id: Some(build),
            branch: on,
            ..
        }) => {
            format!("Build {build}{}", branch(on))
        }
        Some(GameVersion {
            label: Some(label), ..
        }) => label.clone(),
        _ => "Not checked yet".into(),
    }
}

/// The newest build known, when it is not the one installed.
pub fn newer(entity: &GameEntity) -> bool {
    entity
        .version_check
        .as_ref()
        .is_some_and(|c| c.update_available)
}

fn check(s: &mut State, game: usize) {
    change(
        s,
        game,
        "version-check",
        |b, id| async move {
            let check = b.check_latest_version(id).await?;
            Ok((check, b.get_game(id).await?))
        },
        |s, _, answer| match answer {
            Ok((check, game)) => {
                if let Some(game) = game {
                    keep(s, game);
                }
                let build = format!("Build {} is the newest", check.latest_build_id);
                let title = if check.update_available {
                    "There is an update"
                } else {
                    "Checked"
                };
                s.toast(title, build);
            }
            Err(why) => s.toast_bad("The newest build could not be checked", why),
        },
    );
}

fn save(s: &mut State, game: usize) {
    let depots = s
        .entity(game)
        .and_then(|e| e.version.clone())
        .unwrap_or_default();
    let build = s.form.filled(BUILD);
    // The depots describe the build they came with.
    let same = depots.build_id == build;
    let input = build.map(|build_id| InstalledVersionInput {
        build_id,
        branch: s.form.filled(BRANCH),
        label: s.form.filled(LABEL_KEY),
        depots: if same { depots.depots } else { Vec::new() },
    });
    if input.is_none() && (s.form.filled(BRANCH).is_some() || s.form.filled(LABEL_KEY).is_some()) {
        s.toast_bad(
            "The version was not saved",
            "A version needs its build number.",
        );
        return;
    }
    change(
        s,
        game,
        "version",
        |b, id| async move { b.set_installed_version(id, input).await },
        |s, open, answer| match answer {
            Ok(saved) => {
                keep(s, saved);
                if let Some(game) = open {
                    fill(s, game);
                }
                s.toast("Installed version saved", "");
            }
            Err(why) => s.toast_bad("The version was not saved", why),
        },
    );
}

fn news(entity: &GameEntity) -> Option<String> {
    let store = relink::page(&entity.canonical_id)?;
    let app = store.trim_end_matches('/').rsplit('/').next()?;
    Some(format!("https://store.steampowered.com/news/app/{app}"))
}

fn state(entity: &GameEntity) -> El {
    match &entity.version_check {
        Some(check) if check.update_available => {
            pill(&icons::DOWNLOAD, "Update available", amber())
        }
        Some(_) if entity.version.is_some() => pill(&icons::CHECK, "Up to date", green()),
        Some(_) => pill(&icons::INFO, "Installed build unknown", muted()),
        None => pill(&icons::INFO, "Not checked", muted()),
    }
}

fn now(s: &State, game: usize, entity: &GameEntity) -> El {
    let checking = s.areas.edit.is_busy("version-check", &s.areas.edit.game);
    let version = entity.version.clone().unwrap_or_default();
    let mut card = section("Builds")
        .gap(12.0)
        .child(row().child(state(entity)))
        .child(fact("Installed", installed(entity)))
        .child(fact("Newest", latest(entity)))
        .child(fact(
            "Branch",
            version.branch.unwrap_or_else(|| "The default one".into()),
        ));
    if let Some(source) = version.source {
        let by = match source {
            VersionSource::Manual => "You",
            VersionSource::Provider => "The store",
        };
        card = card.child(fact("Recorded by", by));
    }
    if let Some(at) = version.updated_at {
        card = card.child(fact("Recorded", moment(at)));
    }
    if let Some(check) = &entity.version_check {
        card = card.child(fact("Last checked", moment(check.checked_at)));
    }
    let mut buttons = row().w_full().gap(10.0).flex_wrap().child(
        button(
            "version-check",
            &icons::REFRESH,
            if checking {
                "Checking…"
            } else {
                "Check for a newer build"
            },
        )
        .disabled(checking)
        .on_press(move |s: &mut State| check(s, game)),
    );
    let page = news(entity)
        .or_else(|| entity.metadata.store_url.clone())
        .or_else(|| entity.metadata.website.clone());
    if let Some(url) = page {
        buttons = buttons.child(
            button("version-news", &icons::NEWS, "Patch notes")
                .on_press(move |_: &mut State| system::open_url(&url)),
        );
    }
    card.child(buttons)
}

fn form(s: &State, game: usize) -> El {
    let saving = s.areas.edit.is_busy("version", &s.areas.edit.game);
    let line = row()
        .w_full()
        .gap(14.0)
        .child(
            labelled("Build number", "", field(s, BUILD, "14503120"))
                .grow(1.0)
                .shrink(),
        )
        .child(
            labelled("Branch", "", field(s, BRANCH, "The default one"))
                .grow(1.0)
                .shrink(),
        )
        .child(
            labelled("Name", "", field(s, LABEL_KEY, "1.4.2 (optional)"))
                .grow(1.0)
                .shrink(),
        );
    section("Installed version")
        .gap(14.0)
        .child(note(
            "If Lapis does not know which build you have, write it here so that it can tell when \
             there is a newer one. Leave the fields empty to forget it.",
        ))
        .child(line)
        .child(
            row().w_full().child(spacer()).child(
                primary(
                    "version-save",
                    if saving { "Saving…" } else { "Save version" },
                )
                .disabled(saving)
                .on_press(move |s: &mut State| save(s, game)),
            ),
        )
}

pub fn view(s: &State, game: usize, entity: &GameEntity, _: f32) -> El {
    let mut page = col().w_full().gap(20.0).child(now(s, game, entity));
    if newer(entity) {
        page = page.child(
            text("A newer build is out than the one installed here.")
                .font(BODY)
                .color(amber()),
        );
    }
    page.child(update::view(s, game, entity))
        .child(form(s, game))
}
