//! Who the emulator says the player is, and what was found out about the game's Steam side.

use lapis_domain::ConfigTarget;
use rune::{El, col, row};

use super::{load, shared::*};
use crate::logic::identity_profiles::short_steam_id;
use crate::state::State;
use crate::views::controls::{chip, fact, folding, note};

fn apply(s: &mut State, name: &str) {
    let profile = s.ui.identity_profiles.iter().find(|p| p.name == name);
    let Some(profile) = profile.cloned() else {
        return;
    };
    let identity = profile.to_identity();
    act(
        s,
        "identity",
        "The identity was not changed",
        move |b| async move { b.set_identity(identity).await },
        move |s, now| {
            s.ui.active_identity_profile = Some(profile.name.clone());
            s.save_ui();
            s.areas.launch.game.identity = Loaded::Ready(now);
            s.toast(
                format!("Playing as {}", profile.name),
                "Every emulated game uses this identity from its next start.",
            );
            load::save_dir(s);
        },
    );
}

fn target(target: &ConfigTarget) -> String {
    match target {
        ConfigTarget::Default => "every device".into(),
        ConfigTarget::Device { device_id } => format!("device {device_id}"),
        ConfigTarget::StreamingClient { client_id } => format!("streaming client {client_id}"),
    }
}

pub fn card(s: &State, index: usize) -> El {
    folding(s, "launch.identity", "Identity and detection", || {
        body(s, index)
    })
}

fn body(s: &State, index: usize) -> El {
    let Some(game) = s.entity(index) else {
        return col();
    };
    let page = &s.areas.launch.game;
    let mut body = col().w_full().gap(4.0);
    body = body.child(page.identity.view("Reading your identity…", |who| {
        let id = short_steam_id(&who.steam_id64);
        fact(
            "You play as",
            format!("{}  ·  {id}  ·  {}", who.account_name, who.language),
        )
    }));
    let now = page.identity.ready();
    if s.ui.identity_profiles.is_empty() {
        body = body.child(note(
            "Save profiles under Settings, Steam identity to switch between them here.",
        ));
    } else {
        let mut chips = row().w_full().py(6.0).flex_wrap().gap(6.0);
        for profile in &s.ui.identity_profiles {
            let on = now.is_some_and(|who| profile.matches_identity(who));
            let name = profile.name.clone();
            chips = chips.child(
                chip(&format!("identity-{name}"), &name, on)
                    .on_press(move |s: &mut State| apply(s, &name)),
            );
        }
        body = body.child(chips);
    }
    body = body.child(fact("Library ID", game.canonical_id.to_string()));
    if let Some(app) = page
        .emulator
        .ready()
        .and_then(|e| e.suggested_app_id.clone())
    {
        body = body.child(fact("Suggested app ID", app));
    }
    if let Some(probe) = &game.probe {
        let from = probe.app_id_source.as_ref();
        let from = from.map(|f| format!("  ·  from {f}")).unwrap_or_default();
        let app = probe.detected_app_id.as_ref();
        let app = app.map_or("Not found".into(), |id| format!("{id}{from}"));
        body = body.child(fact("App ID in the folder", app));
        if let Some(variant) = &probe.variant {
            let marks = variant.markers.join(", ");
            let marks = if marks.is_empty() {
                marks
            } else {
                format!(" ({marks})")
            };
            body = body.child(fact("Kind of copy", format!("{}{marks}", variant.kind)));
        }
        if !probe.detected_dlc_ids.is_empty() {
            body = body.child(fact("DLC in the folder", probe.detected_dlc_ids.join(", ")));
        }
    }
    for profile in &game.config_profiles {
        let files = count(profile.files.len(), "file");
        let value = format!("{}  ·  {files}", target(&profile.target));
        body = body.child(fact(&format!("Config profile “{}”", profile.name), value));
    }
    body.child(note(format!(
        "Detected by Lapis in the game's own files. {}",
        if game.probe.is_some() {
            "The folder was looked at when the game was added or changed."
        } else {
            "The folder has not been looked at yet."
        }
    )))
}
