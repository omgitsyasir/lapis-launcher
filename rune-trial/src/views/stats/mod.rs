//! Stats & Playtime: totals, the most played games and each day of play.

mod chart;

use rune::{Color, El, Icon, PopupMenu, ScrollSpec, Spring, Tx, col, el, icon, row, spacer, text};

use super::controls::{button, chip};
use super::widgets::*;
use crate::areas::library::days::{self, RANGES};
use crate::areas::library::log::Loading;
use crate::areas::library::{memo, menu};
use crate::icons;
use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;
const TOP: usize = 10;

pub fn span(seconds: u64) -> String {
    match seconds {
        0 => "0m".into(),
        s if s < 60 => "< 1m".into(),
        s if s < 3600 => format!("{}m", s / 60),
        s => format!("{}h {:02}m", s / 3600, s % 3600 / 60),
    }
}

/// Room for four tiles that show a long time and an icon beside each other.
const ROOMY: f32 = 1000.0;

fn tile(
    roomy: bool,
    glyph: &'static Icon,
    name: &'static str,
    value: String,
    note: String,
    tint: Color,
) -> El {
    let badge = roomy.then(|| {
        el().size(48.0, 48.0)
            .radius(11.0)
            .center()
            .fill(tint.alpha(0.14))
            .child(icon(glyph, 22.0).color(tint))
    });
    panel().grow(1.0).shrink().padding(18.0).child(
        row()
            .w_full()
            .center_y()
            .child(
                col()
                    .shrink()
                    .gap(12.0)
                    .child(text(name).font(STRONG).color(muted()))
                    .child(text(value).font(TITLE).color(ink()))
                    .child(text(note).font(LABEL).color(muted()).truncate()),
            )
            .child(spacer())
            .children(badge),
    )
}

fn totals(s: &State, room: f32) -> El {
    let roomy = room >= ROOMY;
    let seconds = s.games.iter().map(|g| g.seconds).sum();
    let installed = s.games.iter().filter(|g| g.installed).count();
    let disk: f64 = s.games.iter().filter_map(|g| g.size_gb).sum();
    let played = s.games.iter().filter(|g| g.seconds > 0).count();
    let (remotes, said, tint) = match s.areas.library.days.remotes {
        Some((_, 0)) => ("None".to_string(), "Set one up in Settings", muted()),
        Some((ok, all)) if ok == all => (format!("{ok} of {all}"), "All working", green()),
        Some((ok, all)) => (format!("{ok} of {all}"), "Some need attention", amber()),
        None => (s.activity.remotes.to_string(), "Set up in Lapis", muted()),
    };
    let tiles = [
        tile(
            roomy,
            &icons::CLOCK,
            "Total playtime",
            span(seconds),
            format!("In {played} of {} games", s.games.len()),
            blue(),
        ),
        tile(
            roomy,
            &icons::CONTROLLER,
            "Installed games",
            installed.to_string(),
            format!("Of {} in the library", s.games.len()),
            green(),
        ),
        tile(
            roomy,
            &icons::DRIVE,
            "Size on disk",
            format!("{disk:.0} GB"),
            "On this computer".into(),
            blue(),
        ),
        tile(
            roomy,
            &icons::CLOUD,
            "Remotes working",
            remotes,
            said.into(),
            tint,
        ),
    ];
    let mut line = row().w_full().gap(14.0);
    for (place, tile) in tiles.into_iter().enumerate() {
        line = line.child(arrive(tile.key(format!("tile-{place}")), place));
    }
    line
}

/// The most played games: ever, or in the range the chart shows.
fn ranking(s: &State, room: f32) -> El {
    let index = memo::index(s);
    let in_range = s.form.unfolded.contains("stats.in-range");
    let ranked: Vec<(usize, u64)> = if in_range {
        let games = s.areas.library.days.series.games.iter();
        games
            .filter_map(|(record, seconds)| Some((index.place(record)?, *seconds)))
            .take(TOP)
            .collect()
    } else {
        let mut all: Vec<(usize, u64)> = s
            .games
            .iter()
            .enumerate()
            .filter(|(_, g)| g.seconds > 0)
            .map(|(i, g)| (i, g.seconds))
            .collect();
        all.sort_by_key(|&(i, seconds)| (std::cmp::Reverse(seconds), i));
        all.truncate(TOP);
        all
    };
    let whole: u64 = if in_range {
        s.areas.library.days.series.total
    } else {
        s.games.iter().map(|g| g.seconds).sum()
    };
    let most = ranked.first().map_or(1, |&(_, seconds)| seconds.max(1));
    let which = |key, name, on: bool| {
        chip(key, name, in_range == on).on_press(move |s: &mut State| {
            if s.form.unfolded.contains("stats.in-range") != on {
                s.form.fold("stats.in-range");
            }
        })
    };
    let mut card = panel().w_full().padding(18.0).gap(6.0).child(
        row()
            .w_full()
            .gap(6.0)
            .center_y()
            .child(text("Top games").font(HEADING).color(ink()))
            .child(spacer())
            .child(which("top-ever", "All time", false))
            .child(which("top-range", "In the range below", true)),
    );
    if ranked.is_empty() {
        let why = if in_range {
            "Nothing was played in this range. A longer one may show more."
        } else {
            "Play a game and it shows up here."
        };
        return card.child(text(why).font(BODY).color(muted()));
    }
    // The panel's padding, the rank, the name, the share and the time take the rest.
    let track = (room - 36.0 - 28.0 - 230.0 - 130.0 - 76.0).max(80.0);
    for (place, &(index, seconds)) in ranked.iter().enumerate() {
        card = card.child(ranked_line(s, place, index, seconds, (most, whole), track));
    }
    card
}

fn ranked_line(
    s: &State,
    place: usize,
    index: usize,
    seconds: u64,
    (most, whole): (u64, u64),
    track: f32,
) -> El {
    let game = &s.games[index];
    let share = seconds as f32 / most as f32;
    let line = row()
        .key(format!("top-{}", game.id))
        .role("button")
        .label(format!("{}, {}", game.title, span(seconds)))
        .focusable(true)
        .w_full()
        .h(36.0)
        .px(6.0)
        .gap(12.0)
        .radius(8.0)
        .center_y()
        .hover(veil(0.04))
        .on_press(move |s: &mut State| s.open(index, "stats"))
        .child(
            text(format!("#{}", place + 1))
                .font(LABEL)
                .color(muted())
                .w(24.0),
        )
        .child(picture(&game.art.thumb).size(46.0, 26.0).radius(5.0))
        .child(
            text(game.title.clone())
                .font(STRONG)
                .color(ink())
                .w(172.0)
                .truncate(),
        )
        .child(
            el().w(track).h(8.0).radius(4.0).fill(veil(0.04)).child(
                el().h(8.0)
                    .animated_width((track * share).max(8.0), Spring::new(0.8, 0.15))
                    .radius(4.0)
                    .fill(game.art.palette.accent()),
            ),
        )
        .child(spacer())
        .child(
            text(format!(
                "{:.0}%",
                seconds as f64 * 100.0 / whole.max(1) as f64
            ))
            .font(LABEL)
            .color(muted())
            .w(34.0),
        )
        .child(
            row()
                .w(68.0)
                .justify_end()
                .child(text(span(seconds)).font(STRONG).color(ink())),
        );
    menu::on(line, index)
}

/// Which days and whose play the chart is about.
fn choices(s: &State) -> El {
    let now = &s.areas.library.days;
    let mut line = row().w_full().gap(6.0).center_y();
    for (range, name) in RANGES {
        line = line.child(
            chip(&format!("range-{range}"), name, now.range == range)
                .on_press(move |s: &mut State| days::choose_range(s, range)),
        );
    }
    line = line.child(spacer());
    if now.state == Loading::Busy {
        line = line.child(text("Reading…").font(LABEL).color(muted()));
    }
    if now.devices.len() > 1 {
        line = line.child(
            button("stats-device", &icons::DEVICE, &device_name(s))
                .help("Whose play to count")
                .on_press(|s: &mut State, tx: &mut Tx| {
                    let now = &s.areas.library.days;
                    // An id of its own, since a device's may not be empty.
                    let every = [("every", "Every device")].into_iter();
                    let each = now.devices.iter();
                    let options =
                        every.chain(each.map(|d| (d.device_id.as_str(), d.name.as_str())));
                    let chosen = now.device.as_deref().unwrap_or("every");
                    let menu = PopupMenu::picker(options, chosen);
                    tx.popup_menu(menu, "stats-device", |s: &mut State, picked, _| {
                        if let Some(picked) = picked {
                            let device = (picked != "every").then(|| picked.to_string());
                            days::choose_device(s, device);
                        }
                    });
                }),
        );
    }
    line.child(
        button("stats-refresh", &icons::REFRESH, "Refresh")
            .on_press(|s: &mut State| days::enter(s)),
    )
}

fn device_name(s: &State) -> String {
    let now = &s.areas.library.days;
    let Some(id) = &now.device else {
        return "Every device".into();
    };
    let device = now.devices.iter().find(|d| &d.device_id == id);
    device.map_or("Unknown device".into(), |d| d.name.clone())
}

pub fn view(s: &State, width: f32) -> El {
    let room = width - PAD * 2.0;
    let mut page = col()
        .w_full()
        .px(PAD)
        .py(24.0)
        .gap(18.0)
        .child(text("Stats & Playtime").font(TITLE).color(ink()))
        .child(totals(s, room))
        .child(ranking(s, room))
        .child(choices(s));
    if let Loading::Failed(why) = &s.areas.library.days.state {
        page = page.child(
            text(format!(
                "The days could not be read: {why}. Press Refresh to try again."
            ))
            .font(BODY)
            .color(red())
            .wrap(),
        );
    }
    col()
        .key("stats")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(page.child(chart::view(s, room)))
}
