//! The update dialog and the "Updates & about" page.

use chrono::{DateTime, Local};
use lapis_launcher_core::updates::{CURRENT_VERSION, UpdateInfo};
use rune::{El, ScrollSpec, col, el, row, spacer, text};

use super::installing;
use super::updates::{self, Step};
use super::{storage, wrap};
use crate::icons;
use crate::logic::release_notes::Line;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

const REPOSITORY: &str = "https://github.com/omgitsyasir/lapis-launcher";

fn day(stamp: &str, form: &str) -> Option<String> {
    let at = DateTime::parse_from_rfc3339(stamp).ok()?;
    Some(at.with_timezone(&Local).format(form).to_string())
}

fn step_words(step: Step) -> &'static str {
    match step {
        Step::Checking => "Looking for updates…",
        Step::Downloading => "Downloading and checking the installer…",
        Step::Starting => "Closing Lapis for the installer…",
    }
}

fn notes(lines: &[Line]) -> El {
    if lines.is_empty() {
        return note("This release came without notes.");
    }
    let mut list = col().w_full().gap(7.0);
    for line in lines {
        list = list.child(match line {
            Line::Heading(words) => text(words.clone()).font(STRONG).color(ink()).wrap(),
            Line::Words(words) => text(words.clone())
                .font(BODY.lh(21.0))
                .color(muted())
                .wrap(),
            Line::Point(words) => row()
                .w_full()
                .gap(10.0)
                .child(text("•").font(BODY.lh(21.0)).color(blue()))
                .child(
                    text(words.clone())
                        .font(BODY.lh(21.0))
                        .color(muted())
                        .wrap()
                        .grow(1.0)
                        .shrink(),
                ),
        });
    }
    list
}

/// Whether the installer can be checked, in words.
fn safety(info: &UpdateInfo) -> String {
    if info.installer_url.is_none() {
        return "This release has no installer for this computer. See the release page.".into();
    }
    match &info.checksum {
        Some(_) => "The installer is compared with its published SHA-256 before it runs.".into(),
        None => "This release published no SHA-256, so Lapis will not install it by itself. \
                 See the release page."
            .into(),
    }
}

fn installable(info: &UpdateInfo) -> bool {
    info.checksum.is_some() && info.installer_url.is_some()
}

/// What an update brings, and the button that installs it.
pub fn dialog(s: &State) -> El {
    let state = &s.areas.system.updates;
    let close = button("update-close", &icons::BACK, "Close").h(38.0);
    let close = close.on_press(State::close_dialog);
    let Some(info) = &state.found else {
        return dialog_card("Updates", 520.0, note("Lapis is up to date."), close);
    };
    let date = info.date.as_deref().and_then(|d| day(d, "%d %B %Y"));
    let mut facts = format!("You have {CURRENT_VERSION}");
    if let Some(date) = date {
        facts += &format!("  ·  released {date}");
    }
    let body = col()
        .w_full()
        .gap(14.0)
        .child(note(facts))
        .child(
            el().key("update-notes")
                .w_full()
                .h(260.0)
                .scroll(ScrollSpec::default())
                .child(notes(&state.notes)),
        )
        .child(match (&state.step, &state.problem) {
            (Some(step), _) => note(step_words(*step)).color(blue()),
            (None, Some(problem)) => note(problem.clone()).color(red()),
            (None, None) => note(safety(info)),
        });
    let mut buttons = row().gap(10.0);
    if state.step.is_some() {
        buttons = buttons.child(close);
    } else {
        buttons = buttons
            .child(
                button("update-page", &icons::EXTERNAL, "Release page")
                    .h(38.0)
                    .on_press(open_release),
            )
            .child(
                button("update-later", &icons::CLOCK, "Remind me later")
                    .h(38.0)
                    .on_press(updates::remind_later),
            );
        if installable(info) {
            buttons =
                buttons.child(primary("update-now", "Update now").on_press(installing::update));
        }
    }
    let title = format!("Lapis {} is ready to install", info.version);
    dialog_card(&title, 600.0, body, buttons)
}

fn open_release(s: &mut State) {
    if let Some(info) = &s.areas.system.updates.found {
        crate::system::open_url(&info.html_url);
    }
}

fn status(s: &State) -> String {
    let state = &s.areas.system.updates;
    if let Some(step) = state.step {
        return step_words(step).into();
    }
    if let Some(problem) = &state.problem {
        return problem.clone();
    }
    match (&state.found, &state.staged) {
        (Some(info), _) => format!("Version {} is available.", info.version),
        (None, Some(staged)) => format!("Version {} is downloaded.", staged.version),
        _ if crate::mode::mocked() => "The mock library never looks for updates.".into(),
        _ if s.ui.last_update_check.is_none() => "Lapis has not looked for updates yet.".into(),
        _ => "Lapis is up to date.".into(),
    }
}

fn update_card(s: &State) -> El {
    let state = &s.areas.system.updates;
    let checked = s.ui.last_update_check.as_deref();
    let checked = checked.and_then(|at| day(at, "%d %B, %H:%M"));
    let idle = state.step.is_none();
    let words = note(status(s)).color(if idle && state.problem.is_some() {
        red()
    } else {
        ink()
    });
    let mut buttons = wrap();
    if idle && (state.staged.is_some() || state.found.as_ref().is_some_and(installable)) {
        buttons = buttons.child(primary("about-update", "Update now").on_press(installing::update));
    }
    if state.found.is_some() {
        buttons = buttons.child(
            button("about-notes", &icons::INFO, "What is new")
                .h(38.0)
                .on_press(|s: &mut State| s.show(dialog)),
        );
    }
    if idle {
        buttons = buttons.child(
            button("about-check", &icons::REFRESH, "Check now")
                .h(38.0)
                .on_press(|s: &mut State| updates::check(s, true)),
        );
    }
    let channel = choice(
        "channel",
        &[("beta", "Beta"), ("pre-release", "Pre-release")],
        lapis_launcher_core::updates::UpdateChannel::from_pref(&s.ui.update_channel).as_str(),
        updates::choose_channel,
    );
    let mut card = section("Updates")
        .child(fact("Installed version", CURRENT_VERSION))
        .child(fact(
            "Last check",
            checked.unwrap_or_else(|| "Never".into()),
        ));
    if let Some(version) = &s.ui.snoozed_update_version
        && state.found.as_ref().is_some_and(|i| &i.version == version)
    {
        card = card.child(fact("Reminding you later about", version.clone()));
    }
    card.child(words)
        .child(buttons.py(6.0))
        .child(super::ui_toggle(
            "auto-updates",
            "Look for updates by itself",
            "When Lapis starts and every six hours after. Nothing installs without you.",
            s.ui.auto_check_updates,
            |ui| ui.auto_check_updates = !ui.auto_check_updates,
        ))
        .child(setting(
            "Channel",
            "Pre-releases come earlier and more often, and may have rough edges.",
            channel,
        ))
}

fn installers(s: &State) -> El {
    let state = &s.areas.system.updates;
    let mut body = col().w_full().gap(10.0);
    match &state.staged {
        Some(staged) => {
            let size = storage::size(staged.size_bytes);
            let sum: String = staged.sha256.chars().take(16).collect();
            body = body
                .child(fact("Downloaded", format!("{}  ·  {size}", staged.version)))
                .child(fact("SHA-256", format!("{sum}…  matches")))
                .child(
                    wrap()
                        .child(
                            button("staged-run", &icons::PLAY, "Install it")
                                .on_press(installing::install_staged),
                        )
                        .child(
                            button("staged-delete", &icons::TRASH, "Delete it")
                                .on_press(installing::discard),
                        ),
                );
        }
        None => body = body.child(note("No update is downloaded.")),
    }
    if state.found.as_ref().is_some_and(installable) {
        body = body.child(
            wrap().child(
                button(
                    "staged-again",
                    &icons::DOWNLOAD,
                    "Download without installing",
                )
                .on_press(|s: &mut State| installing::download(s, false)),
            ),
        );
    }
    match &state.back {
        Some(back) => body.child(
            row()
                .w_full()
                .center_y()
                .gap(12.0)
                .child(note("If this version gives trouble, install the one before."))
                .child(spacer())
                .child(
                    button("go-back", &icons::BACK, &format!("Go back to {}", back.version))
                        .on_press(installing::go_back),
                ),
        ),
        None => body.child(note(
            "There is no earlier installer to go back to. Lapis keeps the last one after an update.",
        )),
    }
}

pub fn about(s: &State) -> El {
    let library = match crate::mode::now() {
        m if m.library != crate::mode::Library::Real => "Invented games (mock)",
        m if m.portable => "Portable, beside the program",
        _ => "Installed",
    };
    let engine = match &s.live.closed {
        Some(reason) => reason.clone(),
        None if s.live.engine.is_some() => "Running".into(),
        None => "Not running".into(),
    };
    let link = |key: &str, name: &str, url: String| {
        button(key, &icons::EXTERNAL, name)
            .on_press(move |_: &mut State| crate::system::open_url(&url))
    };
    let about = section("About Lapis")
        .child(fact("Version", CURRENT_VERSION))
        .child(fact("Library", library))
        .child(fact("Engine", engine))
        .child(
            wrap()
                .py(6.0)
                .child(link("about-source", "Source code", REPOSITORY.into()))
                .child(link(
                    "about-issues",
                    "Report a problem",
                    format!("{REPOSITORY}/issues"),
                )),
        );
    col()
        .w_full()
        .gap(16.0)
        .child(update_card(s))
        .child(folding(s, "system.installers", "Installers", || {
            installers(s)
        }))
        .child(about)
}
