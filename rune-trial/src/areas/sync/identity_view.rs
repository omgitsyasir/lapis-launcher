//! The Steam identity part of Settings.

use lapis_launcher_core::steam_language::{STEAM_LANGUAGES, to_bcp47};
use rune::{El, Tx, col, row, spacer, text};

use super::identity::{
    ID, LANGUAGE, NAME, PROFILE, changed, delete_profile, keep_profile, regenerate, save,
    switch_profile,
};
use super::overview::{badge, resting};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{
    button, dropdown, field, field_enter, labelled, note, primary, section,
};

fn language_name(steam: &str) -> String {
    match steam {
        "schinese" => "Chinese (simplified)".into(),
        "tchinese" => "Chinese (traditional)".into(),
        "latam" => "Spanish (Latin America)".into(),
        "spanish" => "Spanish (Spain)".into(),
        "brazilian" => "Portuguese (Brazil)".into(),
        "portuguese" => "Portuguese (Portugal)".into(),
        "koreana" => "Korean".into(),
        other => {
            let mut letters = other.chars();
            let first = letters.next().map(|c| c.to_uppercase().to_string());
            first.unwrap_or_default() + letters.as_str()
        }
    }
}

/// The name, ID and language; the welcome shows them too.
pub fn fields(s: &State) -> El {
    let busy = s.areas.sync.identity.busy;
    let languages: Vec<(String, String)> = STEAM_LANGUAGES
        .iter()
        .map(|(steam, _)| (steam.to_string(), language_name(steam)))
        .collect();
    let language = s.form.get(LANGUAGE);
    let tag = to_bcp47(language).unwrap_or("en");
    let enter = |s: &mut State, _: &mut Tx| save(s);
    let id = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(field_enter(s, ID, "17 digits", enter).w(260.0).shrink())
        .child(
            resting(button("new-id", &icons::REFRESH, "New ID"), busy)
                .h(38.0)
                .on_press(|s: &mut State| regenerate(s)),
        );
    col()
        .w_full()
        .gap(18.0)
        .child(labelled(
            "Name",
            "What games call you, up to 32 characters.",
            field_enter(s, NAME, "Player", enter).max_w(360.0),
        ))
        .child(labelled(
            "Steam ID",
            "Many games keep their saves under this number, so keep the one you have.",
            id,
        ))
        .child(labelled(
            "Language",
            &format!("The language games start in, where they have it ({tag})."),
            dropdown(s, LANGUAGE, &languages, language, |s, value| {
                s.form.set(LANGUAGE, value);
            })
            .max_w(360.0),
        ))
}

pub fn save_button(s: &State) -> El {
    let busy = s.areas.sync.identity.busy;
    let label = if busy { "Saving…" } else { "Save" };
    resting(primary("save-identity", label), busy || !changed(s)).on_press(|s: &mut State| save(s))
}

fn who(s: &State) -> El {
    let store = &s.areas.sync.identity;
    let card = section("Who games see").gap(16.0).child(note(
        "Games that run with a Steam emulator see this instead of a Steam account. It is not your real account and nothing here signs in to Steam.",
    ));
    if let Some(why) = &store.trouble {
        return card.child(text(why.clone()).font(BODY).color(red()).wrap());
    }
    let Some(now) = &store.now else {
        return card.child(note("Reading the identity…"));
    };
    let words = if changed(s) {
        "Not saved yet."
    } else if now.generated {
        "Made up by Lapis until you save your own."
    } else {
        "In use."
    };
    card.child(fields(s)).child(
        row()
            .w_full()
            .gap(14.0)
            .center_y()
            .child(save_button(s))
            .child(note(words).grow(1.0).shrink()),
    )
}

fn profiles(s: &State) -> El {
    let store = &s.areas.sync.identity;
    let mut card = section("Profiles").gap(14.0).child(note(
        "Keep several identities and switch between them, for example one for each person who plays here.",
    ));
    for profile in &s.ui.identity_profiles {
        let active = store
            .now
            .as_ref()
            .is_some_and(|now| profile.matches_identity(now));
        let (use_, gone) = (profile.name.clone(), profile.name.clone());
        let about = format!(
            "{}  ·  {}  ·  {}",
            profile.account_name,
            profile.short_steam_id(),
            language_name(&profile.language)
        );
        let act = if active {
            row()
                .h(36.0)
                .px(12.0)
                .center_y()
                .child(text("In use").font(STRONG).color(green()))
        } else {
            resting(
                button(&format!("use-{use_}"), &icons::CHECK, "Use").label(format!("Use {use_}")),
                store.busy,
            )
            .on_press(move |s: &mut State| switch_profile(s, &use_))
        };
        card = card.child(
            row()
                .key(format!("profile-{}", profile.name))
                .w_full()
                .gap(14.0)
                .center_y()
                .child(badge(
                    &icons::USER,
                    if active { green() } else { muted() },
                    36.0,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(4.0)
                        .child(
                            text(profile.name.clone())
                                .font(STRONG)
                                .color(ink())
                                .truncate(),
                        )
                        .child(text(about).font(LABEL).color(muted()).truncate()),
                )
                .child(act)
                .child(
                    button(&format!("delete-{gone}"), &icons::TRASH, "")
                        .label(format!("Delete the profile {gone}"))
                        .help("Delete")
                        .on_press(move |s: &mut State| delete_profile(s, &gone)),
                ),
        );
    }
    card.child(labelled(
        "Keep the identity above as a profile",
        "",
        row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(
                field(s, PROFILE, "Profile name, such as Main")
                    .w(300.0)
                    .shrink(),
            )
            .child(
                button("keep-profile", &icons::ADD, "Keep")
                    .h(38.0)
                    .on_press(|s: &mut State| keep_profile(s)),
            )
            .child(spacer()),
    ))
}

pub fn view(s: &State) -> El {
    col().w_full().gap(16.0).child(who(s)).child(profiles(s))
}
