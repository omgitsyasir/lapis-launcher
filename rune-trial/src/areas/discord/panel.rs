//! The preview on the page: the card, whose card it is, and why it looks as it does.

use rune::{El, col, row, text};
use serde_json::Value;

use super::preview::{Preview, likely, refresh};
use super::{Scope, card, keep, status, window};
use crate::icons;
use crate::logic::discord_preview_parts::privacy_label;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, chip, dropdown, labelled, note, section};

const SAMPLES: &[(&str, &str)] = &[
    ("hollow-knight", "Example: Hollow Knight"),
    ("celeste", "Example: Celeste, just after an achievement"),
    ("nsfw", "Example: a game tagged NSFW"),
    ("browsing", "Browsing, no game running"),
];

/// Shows “Browsing library” on Discord now, turning on what that needs.
fn show_now(s: &mut State) {
    if status::extension_on(s) == Some(false) {
        let why = "Switch it on under Connection, at the top of this page, and try again.";
        s.toast_bad("The Discord extension is switched off", why);
        return;
    }
    keep::change(s, Scope::All, |map| {
        map.insert("enabled".into(), true.into());
        map.insert("browsing".into(), true.into());
        if map.get("privacy").and_then(Value::as_str) == Some("off") {
            map.insert("privacy".into(), "full".into());
        }
    });
    window::insist(s);
    status::look_later(s, status::AFTER_A_CHANGE);
    s.toast(
        "Showing “Browsing library”",
        "Look at your profile in Discord. It shows while no game runs and this window is open.",
    );
}

fn situations(s: &State, scope: Scope) -> El {
    let preview = &s.areas.discord.preview;
    let one = |key: &str, name: &str, on: bool, flip: fn(&mut Preview)| {
        chip(key, name, on).on_press(move |s: &mut State| {
            flip(&mut s.areas.discord.preview);
            refresh(s, scope);
        })
    };
    row()
        .w_full()
        .flex_wrap()
        .gap(6.0)
        .child(one(
            "discord-if-away",
            "I stepped away",
            preview.away,
            |p| {
                p.away = !p.away;
            },
        ))
        .child(one(
            "discord-if-unfocused",
            "Another window is in front",
            preview.unfocused,
            |p| p.unfocused = !p.unfocused,
        ))
        .child(one(
            "discord-if-private",
            "I play privately",
            preview.private,
            |p| p.private = !p.private,
        ))
        .child(one(
            "discord-if-unreadable",
            "The status is unreadable",
            preview.unreadable,
            |p| p.unreadable = !p.unreadable,
        ))
}

fn subjects(s: &State) -> El {
    let mut options = vec![(
        String::new(),
        match likely(s) {
            Some(at) => format!("Your latest game: {}", s.games[at].title),
            None => "Example: Hollow Knight".into(),
        },
    )];
    options.extend(SAMPLES.iter().map(|(v, n)| (v.to_string(), n.to_string())));
    let mut games: Vec<_> = s.games.iter().collect();
    games.sort_by_key(|g| g.title.to_lowercase());
    let games = games.iter();
    options.extend(games.map(|g| (g.record().to_string(), g.title.clone())));
    let now = &s.areas.discord.preview.pick;
    dropdown(s, "discord-subject", &options, now, |s, pick| {
        s.areas.discord.preview.pick = pick.into();
        refresh(s, Scope::All);
    })
}

/// Why the card looks as it does.
fn reasons(s: &State, scope: Scope) -> El {
    let out = &s.areas.discord.preview.out;
    let mut lines = vec![format!("Friends see: {}.", privacy_label(&out.privacy))];
    if !out.matched_rules.is_empty() {
        lines.push(format!(
            "Because of a rule: {}.",
            out.matched_rules.join("; ")
        ));
    }
    if out.hidden_reason.is_none() {
        lines.extend(card::captions(out));
    }
    lines.extend(out.skipped_buttons.iter().map(|why| format!("{why}.")));
    if out.flash.is_some() {
        lines.push("An achievement was just unlocked, so it takes the second line.".into());
    }
    if !scope.layer(s).typed.is_empty() {
        lines.push("Includes text you have not saved yet.".into());
    }
    let lines = lines.into_iter().map(note);
    lines.fold(col().w_full().gap(5.0), El::child)
}

pub fn view(s: &State, scope: Scope, width: f32) -> El {
    let mut side = col().grow(1.0).shrink().gap(16.0);
    if scope == Scope::All {
        side = side.child(labelled("Preview", "", subjects(s)));
    }
    side = side
        .child(labelled("What if…", "", situations(s, scope)))
        .child(reasons(s, scope));
    if scope == Scope::All {
        side = side.child(
            row().child(
                button(
                    "discord-show-now",
                    &icons::DISCORD,
                    "Show it on Discord now",
                )
                .on_press(show_now),
            ),
        );
    }
    let card = card::view(s);
    let both = if width >= 660.0 {
        row()
            .w_full()
            .gap(24.0)
            .items_start()
            .child(card)
            .child(side.w_full())
    } else {
        col().w_full().gap(20.0).child(card).child(side)
    };
    section("How it looks")
        .child(
            text("Drawn here from your settings. The real card can differ a little: the running game adds its status, party and achievements.")
                .font(LABEL.lh(18.0))
                .color(muted())
                .wrap(),
        )
        .child(both.pt(8.0))
}
