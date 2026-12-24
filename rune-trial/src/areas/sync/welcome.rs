//! The first run: four short steps for someone whose library is still empty.

use rune::{El, Spring, Transition, col, el, icon, row, spacer, text};

use super::{identity, identity_view, setup};
use crate::areas::Section;
use crate::icons;
use crate::logic::theme::LapisThemePreset;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::controls::{button, note, primary, section, setting};
use crate::views::widgets::fill;

const STEPS: [&str; 4] = [
    "Welcome to Lapis",
    "Who games see",
    "Keep your saves safe",
    "Add your first game",
];

/// Starts the welcome when the player has not seen it and the library holds nothing.
pub fn offer(s: &mut State) {
    let store = &s.areas.sync;
    if s.ui.onboarding_complete || !s.games.is_empty() || store.tour.is_some() {
        return;
    }
    s.ask(
        |backend| async move { Ok((backend.list_games().await?.is_empty(), backend.data_dir())) },
        |s, answer| {
            // The page may have read the library wrongly; the engine knows.
            if let Ok((empty, folder)) = answer {
                answered(s, empty, folder);
            }
        },
    );
}

pub fn answered(s: &mut State, empty: bool, folder: Option<std::path::PathBuf>) {
    if empty && s.games.is_empty() {
        s.areas.sync.folder = folder.map(|f| f.display().to_string());
        begin(s);
    }
}

fn begin(s: &mut State) {
    s.areas.sync.tour = Some(0);
    identity::enter(s);
}

/// Shows the welcome again, whatever the library holds.
pub fn replay(s: &mut State) {
    s.close_dialog();
    begin(s);
    s.ask(
        |backend| async move { Ok(backend.data_dir()) },
        |s, folder| {
            let folder = folder.ok().flatten();
            s.areas.sync.folder = folder.map(|f| f.display().to_string());
        },
    );
}

pub fn finish(s: &mut State) {
    s.areas.sync.tour = None;
    if !s.ui.onboarding_complete {
        s.ui.onboarding_complete = true;
        s.save_ui();
    }
}

pub fn step(s: &mut State, to: usize) {
    // Leaving the identity keeps what was typed there.
    if s.areas.sync.tour == Some(1) && identity::changed(s) {
        identity::save(s);
    }
    s.form.open = None;
    s.areas.sync.tour = Some(to.min(STEPS.len() - 1));
}

fn themes(s: &State) -> El {
    let mut tiles = row().w_full().flex_wrap().gap(12.0);
    for &preset in LapisThemePreset::ALL {
        let look = Look::preset(preset);
        let on = s.ui.preset() == preset;
        let dot = |color| el().size(14.0, 14.0).radius(7.0).fill(color);
        tiles = tiles.child(
            col()
                .key(format!("welcome-{}", preset.label()))
                .role("button")
                .label(format!("Theme {}", preset.label()))
                .focusable(true)
                .w(180.0)
                .padding(12.0)
                .gap(10.0)
                .radius(12.0)
                .fill(look.bg)
                .border(if on { 2.0 } else { 1.0 }, if on { blue() } else { edge() })
                .press_scale(0.97)
                .on_press(move |s: &mut State| {
                    s.ui.set_preset(preset);
                    s.save_ui();
                })
                .child(
                    row()
                        .gap(6.0)
                        .child(dot(look.surface))
                        .child(dot(look.elevated))
                        .child(dot(look.blue))
                        .child(dot(look.green)),
                )
                .child(text(preset.label()).font(STRONG).color(look.ink).truncate()),
        );
    }
    let mut body = col()
        .w_full()
        .gap(16.0)
        .child(words("All your games in one place, with their playtime, achievements and saves. Pick the colours you like; you can change them later."))
        .child(tiles);
    if let Some(folder) = &s.areas.sync.folder {
        body = body.child(note(format!("Your library is kept in {folder}")));
    }
    body
}

fn words(said: &str) -> El {
    text(said.to_string())
        .font(BODY.lh(22.0))
        .color(muted())
        .wrap()
}

fn sync(s: &State) -> El {
    let mut body = col().w_full().gap(16.0).child(words(
        "Connect Google Drive, a folder, WebDAV or S3 storage, and your saves, playtime and library follow you to every computer. Without it everything stays on this one.",
    ));
    for remote in s.areas.sync.remotes() {
        body = body.child(
            row()
                .key(format!("welcome-{}", remote.remote_id))
                .gap(10.0)
                .center_y()
                .child(icon(&icons::CLOUD, 16.0).color(blue()))
                .child(text(remote.name.clone()).font(STRONG).color(ink())),
        );
    }
    body.child(
        row().child(
            button("welcome-connect", &icons::ADD, "Connect storage")
                .on_press(|s: &mut State| setup::add(s)),
        ),
    )
}

fn leave(s: &mut State, section: Section) {
    finish(s);
    s.section = section;
    s.visit(Page::Settings);
}

fn first_game() -> El {
    let link = |key: &'static str, glyph, label: &'static str, to: Section| {
        button(key, glyph, label).on_press(move |s: &mut State| leave(s, to))
    };
    col()
        .w_full()
        .gap(16.0)
        .child(words(
            "Add a game that is already on this computer by its folder, or look one up by name.",
        ))
        .child(row().child(
            primary("welcome-add", "Add a game").on_press(|s: &mut State| {
                finish(s);
                s.visit(Page::Add);
            }),
        ))
        .child(note("There is more to set up when you want it:"))
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(10.0)
                .child(link(
                    "welcome-discord",
                    &icons::DISCORD,
                    "Show games in Discord",
                    Section::Discord,
                ))
                .child(link(
                    "welcome-tools",
                    &icons::SETTINGS,
                    "How games start",
                    Section::Launching,
                )),
        )
}

/// The row in Settings that shows the welcome again.
pub fn again() -> El {
    section("Welcome").child(setting(
        "Show the welcome again",
        "Colours, identity, sync and adding a game, step by step.",
        button("welcome-again", &icons::REFRESH, "Show").on_press(|s: &mut State| replay(s)),
    ))
}

pub fn view(s: &State) -> Option<El> {
    let at = s.areas.sync.tour?;
    let body = match at {
        0 => themes(s),
        1 => col()
            .w_full()
            .gap(16.0)
            .child(words("Games that run with a Steam emulator ask for a name, an ID and a language. Lapis made some up; change what you like."))
            .child(identity_view::fields(s)),
        2 => sync(s),
        _ => first_game(),
    };
    let mut dots = row().gap(7.0).center_y();
    for place in 0..STEPS.len() {
        let on = place == at;
        dots = dots.child(
            el().h(6.0)
                .w(if on { 20.0 } else { 6.0 })
                .radius(3.0)
                .fill(if on { blue() } else { veil(0.18) }),
        );
    }
    let last = at + 1 == STEPS.len();
    let mut foot = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(dots)
        .child(spacer());
    if !last {
        foot = foot.child(
            button("welcome-skip", &icons::CLOSE, "Skip")
                .h(38.0)
                .on_press(|s: &mut State| finish(s)),
        );
    }
    if at > 0 {
        foot = foot.child(
            button("welcome-back", &icons::BACK, "Back")
                .h(38.0)
                .on_press(move |s: &mut State| step(s, at - 1)),
        );
    }
    foot = foot.child(if last {
        button("welcome-done", &icons::CHECK, "Look around first")
            .h(38.0)
            .on_press(|s: &mut State| finish(s))
    } else {
        primary("welcome-next", "Next").on_press(move |s: &mut State| step(s, at + 1))
    });
    let card = col()
        .key("welcome")
        .role("dialog")
        .label("Welcome")
        .w(660.0)
        .padding(32.0)
        .gap(22.0)
        .child(
            text(format!("Step {} of {}", at + 1, STEPS.len()))
                .font(LABEL)
                .color(muted()),
        )
        .child(
            text(STEPS.get(at).copied().unwrap_or_default())
                .font(TITLE)
                .color(ink()),
        )
        .child(
            col()
                .key(format!("welcome-step-{at}"))
                .w_full()
                .child(body)
                .transition(Transition::offset(14.0, 0.0).combined(Transition::opacity()))
                .transition_motion(Spring::new(0.35, 0.0), Spring::new(0.12, 0.0)),
        )
        .child(foot);
    Some(
        fill(el())
            .key("welcome-page")
            .fill(bg())
            .transition(Transition::opacity())
            .child(col().w_full().h_full().center().child(card)),
    )
}
