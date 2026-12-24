//! Whether Discord hears Lapis, and the application Lapis speaks through.

use rune::{Color, El, Tx, col, el, row, spacer, text};

use super::{options, status};
use crate::icons;
use crate::logic::discord_health::{Fix, Tone};
use crate::logic::discord_values::app_id;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::controls::*;

const FIELD: &str = "discord.app";

pub fn load(s: &mut State) {
    s.ask(
        |backend| async move { backend.get_discord_app_id().await },
        |s, answer| {
            // A failure shows in the status already.
            if let Ok(id) = answer {
                let before = s.areas.discord.app_id.clone().unwrap_or_default();
                // What the player is typing stays.
                if s.form.get(FIELD) == before {
                    s.form.set(FIELD, id.clone().unwrap_or_default());
                }
                s.areas.discord.app_id = id;
            }
        },
    );
}

pub(super) fn save_id(s: &mut State) {
    match app_id(s.form.get(FIELD)) {
        Ok(id) => send_id(s, id),
        Err(wrong) => s.areas.discord.app_id_wrong = Some(wrong),
    }
}

fn send_id(s: &mut State, id: Option<String>) {
    let store = &mut s.areas.discord;
    store.app_id_wrong = None;
    if store.app_id_busy || store.app_id == id {
        return;
    }
    store.app_id_busy = true;
    s.ask(
        move |backend| async move { backend.set_discord_app_id(id).await },
        |s, answer| {
            s.areas.discord.app_id_busy = false;
            match answer {
                Ok(id) => {
                    s.form.set(FIELD, id.clone().unwrap_or_default());
                    s.areas.discord.app_id = id;
                    status::look_later(s, status::AFTER_A_CHANGE);
                }
                Err(error) => s.areas.discord.app_id_wrong = Some(format!("Not saved: {error}")),
            }
        },
    );
}

fn colour(tone: Tone) -> Color {
    match tone {
        Tone::Good => green(),
        Tone::Calm => blue(),
        Tone::Attention => amber(),
        Tone::Bad => red(),
    }
}

pub fn dot(tint: Color) -> El {
    el().size(9.0, 9.0).radius(4.5).fill(tint)
}

fn repair(fix: Fix) -> Option<El> {
    match fix {
        Fix::TurnOnExtension => {
            Some(primary("discord-turn-on", "Switch it on").on_press(options::turn_on))
        }
        Fix::OpenExtensions => Some(
            button("discord-extensions", &icons::EXTENSIONS, "Open Extensions")
                .on_press(|s: &mut State| s.visit(Page::Extensions)),
        ),
        // Its field is right below.
        Fix::ApplicationId => None,
    }
}

pub fn card(s: &State) -> El {
    let store = &s.areas.discord;
    let (tint, title, detail, fix) = match (status::health(s), &store.status_error) {
        (_, Some(error)) => (
            red(),
            "Lapis could not ask about Discord",
            format!("{error} Try again in a moment."),
            None,
        ),
        (Some(h), None) => (colour(h.tone), h.title, h.detail, h.fix),
        (None, None) => (muted(), "Asking Discord…", String::new(), None),
    };
    let asking = store.checking;
    let head = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(dot(tint))
        .child(text(title).font(HEADING).color(ink()).wrap().shrink())
        .child(spacer())
        .child(
            button(
                "discord-refresh",
                &icons::REFRESH,
                if asking { "Checking…" } else { "Check again" },
            )
            .on_press(status::look),
        );
    let mut card = section("Connection").child(head);
    if !detail.is_empty() {
        card = card.child(note(detail));
    }
    if let Some(repair) = fix.and_then(repair) {
        card = card.child(row().pt(6.0).child(repair));
    }
    card.child(application(s))
}

fn application(s: &State) -> El {
    let store = &s.areas.discord;
    let own = store.app_id.is_some();
    let help = if own {
        "Lapis uses your application. Discord shows its name and the images you uploaded to it."
    } else if store.status.is_none() {
        "Leave it empty to use the application Lapis comes with."
    } else if store
        .status
        .as_ref()
        .is_some_and(|status| status.application_id_configured)
    {
        "Lapis uses the application it comes with, so you can leave this empty. Enter one from Discord's developer portal to use your own name and images."
    } else {
        "This build comes without an application. Make one in Discord's developer portal and enter its ID."
    };
    let field = field_enter(s, FIELD, "17 to 20 digits", |s: &mut State, _: &mut Tx| {
        save_id(s)
    });
    let mut line = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(el().w(260.0).child(field));
    if store.app_id_busy {
        line = line.child(note("Saving…"));
    } else if s.form.get(FIELD).trim() != store.app_id.as_deref().unwrap_or_default() {
        line = line.child(primary("discord-app-save", "Save").on_press(save_id));
    } else if own {
        line = line.child(
            button(
                "discord-app-clear",
                &icons::CLOSE,
                "Use the one Lapis comes with",
            )
            .on_press(|s: &mut State| send_id(s, None)),
        );
    }
    let mut whole =
        col()
            .w_full()
            .pt(12.0)
            .gap(8.0)
            .child(labelled("Discord application ID", help, line));
    if let Some(wrong) = &store.app_id_wrong {
        whole = whole.child(text(wrong.clone()).font(LABEL).color(amber()).wrap());
    }
    whole
}
