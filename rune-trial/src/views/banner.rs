//! The top of a game page, after the Svelte launcher's: a hero band with the logo where
//! Steam pins it, then Play, the play stats and the status chips.

use rune::{El, Icon, Spring, Transition, col, el, icon, row, spacer, text};

use lapis_domain::{GameEntity, GameState, GameSyncKind};

use super::badges::pill;
use super::widgets::*;
use crate::areas::edit::{self, Part};
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::steam::Pin;
use crate::theme::*;

const PAD: f32 = 28.0;

pub fn view(s: &State, game: &Game, index: usize, room: f32, window: f32) -> El {
    let tall = (window * 0.38).clamp(260.0, 420.0);
    col()
        .w_full()
        .px(PAD)
        .py(12.0)
        .child(hero(s, game, room, tall))
        .child(actions(s, game, index))
        .child(chips(s, game, index))
}

/// The logo, contained in its share of the band and held at its pin.
fn logo(game: &Game, width: f32, height: f32) -> El {
    // The band's logo area: 24 left, 20 top and right, 52 bottom.
    let (left, top, area_w, area_h) = (24.0, 20.0, width - 44.0, height - 72.0);
    let spot = game.meta.logo;
    let Some((pixels, ratio)) = &game.art.logo else {
        return el()
            .pin(Some(left), None, None, Some(52.0))
            .child(text(game.title.clone()).font(HUGE).color(ink()));
    };
    let fitted = (area_w * spot.width).min(area_h * spot.height * ratio);
    let size = (fitted, fitted / ratio);
    let centre = left + (area_w - size.0) / 2.0;
    let (x, y) = match spot.pin {
        Pin::BottomLeft => (left, top + area_h - size.1),
        Pin::BottomCenter => (centre, top + area_h - size.1),
        Pin::CenterCenter => (centre, top + (area_h - size.1) / 2.0),
        Pin::UpperCenter => (centre, top),
        Pin::UpperLeft => (left, top),
    };
    el().pin(Some(x), Some(y), None, None)
        .label(game.title.clone())
        .size(size.0, size.1)
        .pixels_fit(pixels, rune::SurfaceFit::Fit)
}

fn hero(s: &State, game: &Game, width: f32, height: f32) -> El {
    let sideways = std::f32::consts::FRAC_PI_2;
    let shade = rgb(7, 7, 11);
    el().w_full()
        .h(height)
        .clip_rounded(16.0)
        .fill(bg())
        .child(
            fill(picture(&game.art.hero))
                .matched(format!("{}-{}", s.flight, game.id))
                .transition(Transition::opacity().combined(Transition::scale(1.03)))
                .transition_motion(Spring::new(0.9, 0.0), Spring::new(0.3, 0.0)),
        )
        // The left and bottom edges fade to the canvas.
        .child(fill(el()).linear_gradient(
            sideways,
            [
                (0.0, shade.alpha(0.75)),
                (0.55, shade.alpha(0.0)),
                (1.0, shade.alpha(0.0)),
            ],
        ))
        .child(fill(el()).linear_gradient(
            0.0,
            [(0.0, bg()), (0.45, bg().alpha(0.0)), (1.0, bg().alpha(0.0))],
        ))
        .child(logo(game, width, height))
        .child(
            el().pin(Some(24.0), None, None, Some(16.0)).child(
                text(game.developer.clone())
                    .font(BODY)
                    .color(ink().alpha(0.8)),
            ),
        )
}

fn fact(glyph: &'static Icon, value: String, label: &'static str) -> El {
    row()
        .gap(10.0)
        .center_y()
        .child(icon(glyph, 18.0).color(muted()))
        .child(
            col()
                .gap(3.0)
                .child(text(value).font(STRONG).color(ink()))
                .child(text(label).font(LABEL).color(muted())),
        )
}

fn actions(s: &State, game: &Game, index: usize) -> El {
    let p = game.art.palette;
    let main = super::primary::button(s, index, "primary");
    let tint = if s.prefs.favourites.contains(&game.id) {
        p.accent()
    } else {
        muted()
    };
    let favourite = outline("favourite", &icons::STAR, "", tint)
        .h(42.0)
        .on_press(move |s: &mut State| s.toggle_favourite(index));
    let remove = outline("uninstall", &icons::TRASH, "", muted())
        .h(42.0)
        .label("Uninstall or remove")
        .help("Uninstall or remove")
        .on_press(move |s: &mut State| edit::go(s, index, Part::Removal));
    let played = match game.seconds {
        0 => "None yet".into(),
        t if t < 3600 => format!("{}m", (t / 60).max(1)),
        t => format!("{}h {:02}m", t / 3600, t % 3600 / 60),
    };
    let size = game
        .size_gb
        .map_or_else(|| "Unknown".into(), |gb| format!("{gb:.1} GB"));
    row()
        .w_full()
        .py(16.0)
        .gap(12.0)
        .center_y()
        .child(main)
        .child(favourite)
        .child(edit::refresh_button(s, index).h(42.0))
        .child(remove)
        .child(spacer())
        .child(
            row()
                .gap(28.0)
                .child(fact(&icons::CLOCK, played, "Played"))
                .child(fact(&icons::CALENDAR, game.last_date(), "Last played"))
                .child(fact(&icons::DRIVE, size, "On disk")),
        )
}

/// What the engine says of the game now, when that is more than installed or not.
fn standing(s: &State, game: &Game, entity: Option<&GameEntity>) -> El {
    if s.run(game).is_some() {
        return pill(&icons::PLAY, "Running", green());
    }
    if s.job(game).is_some() {
        return pill(&icons::DOWNLOAD, "Downloading", blue());
    }
    match entity.map(|e| e.state) {
        Some(GameState::Running) => pill(&icons::PLAY, "Running", green()),
        Some(GameState::Suspended) => pill(&icons::PAUSE, "Suspended", amber()),
        Some(GameState::Staged) => pill(&icons::WARNING, "Needs setup", amber()),
        Some(GameState::Broken) => pill(&icons::WARNING, "Needs repair", red()),
        _ if game.installed => pill(&icons::CHECK, "Installed", green()),
        _ => pill(&icons::DOWNLOAD, "Not installed", muted()),
    }
}

/// Where the game's records and saves stand between devices.
fn synced(entity: &GameEntity) -> El {
    let last = entity.sync.last_synced_at.map(edit::moment);
    let (glyph, words, tint) = match entity.sync.state {
        GameSyncKind::NotSynced => (&icons::CLOUD, "Not synced".to_string(), muted()),
        GameSyncKind::Synced => (&icons::CLOUD, "Synced".into(), green()),
        GameSyncKind::Syncing => (&icons::REFRESH, "Syncing".into(), blue()),
        GameSyncKind::Conflict => (&icons::WARNING, "Saves need a choice".into(), red()),
        GameSyncKind::Pending => (
            &icons::UP,
            match entity.sync.pending_ops {
                1 => "1 change to sync".into(),
                n => format!("{n} changes to sync"),
            },
            amber(),
        ),
    };
    let chip = pill(glyph, words, tint);
    match last {
        Some(at) => chip.help(format!("Last synced {at}")),
        None => chip,
    }
}

fn chips(s: &State, game: &Game, index: usize) -> El {
    let entity = s.entity(index);
    let mut line = row()
        .w_full()
        .gap(8.0)
        .flex_wrap()
        .child(standing(s, game, entity));
    if let Some(entity) = entity {
        line = line.child(synced(entity));
        if edit::newer_version(entity) {
            line = line.child(
                pill(&icons::DOWNLOAD, "Update available", amber())
                    .key("banner-update")
                    .role("button")
                    .label("Update available")
                    .focusable(true)
                    .on_press(move |s: &mut State| edit::go(s, index, Part::Version)),
            );
        }
        // Why it needs attention, when the engine knows.
        if let Some(why) = entity.state_detail.as_deref().filter(|w| !w.is_empty()) {
            line = line.child(text(why.to_string()).font(LABEL).color(amber()).wrap());
        }
    } else if s.drive {
        line = line.child(pill(&icons::GOOGLE_DRIVE, "Google Drive", green()));
    }
    line
}
