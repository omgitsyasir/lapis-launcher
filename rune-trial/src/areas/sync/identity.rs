//! The Steam identity games see, and the named ones to switch between.

use lapis_launcher_core::Identity;
use lapis_launcher_core::identity::validate;

use crate::logic::identity_profiles::{
    IdentityProfile, MAX_IDENTITY_PROFILES, find_profile, remove_profile, upsert_profile,
};
use crate::state::State;

pub const NAME: &str = "sync.identity.name";
pub const ID: &str = "sync.identity.id";
pub const LANGUAGE: &str = "sync.identity.language";
pub const PROFILE: &str = "sync.identity.profile";

#[derive(Default)]
pub struct Store {
    /// What the engine keeps.
    pub now: Option<Identity>,
    pub busy: bool,
    pub trouble: Option<String>,
}

pub fn typed(s: &State) -> Identity {
    Identity {
        account_name: s.form.get(NAME).trim().into(),
        steam_id64: s.form.get(ID).trim().into(),
        language: s.form.get(LANGUAGE).into(),
        generated: false,
    }
}

/// Whether the fields say something the engine does not know yet.
pub fn changed(s: &State) -> bool {
    let now = s.areas.sync.identity.now.as_ref();
    now.is_some_and(|now| {
        let typed = typed(s);
        (typed.account_name, typed.steam_id64, typed.language)
            != (
                now.account_name.clone(),
                now.steam_id64.clone(),
                now.language.clone(),
            )
    })
}

fn fill(s: &mut State, identity: &Identity) {
    s.form.set(NAME, identity.account_name.clone());
    s.form.set(ID, identity.steam_id64.clone());
    s.form.set(LANGUAGE, identity.language.clone());
}

pub fn enter(s: &mut State) {
    s.ask(
        |backend| async move { backend.get_identity().await },
        |s, answer| match answer {
            Ok(found) => {
                // What the player is typing stays.
                let keep = changed(s);
                s.areas.sync.identity.trouble = None;
                s.areas.sync.identity.now = Some(found.clone());
                if !keep {
                    fill(s, &found);
                }
            }
            Err(why) => s.areas.sync.identity.trouble = Some(why),
        },
    );
}

/// Takes in what the engine now keeps, and which profile that is.
fn settled(s: &mut State, now: Identity) {
    let same =
        s.ui.identity_profiles
            .iter()
            .find(|p| p.matches_identity(&now));
    let active = same.map(|p| p.name.clone());
    s.areas.sync.identity.now = Some(now);
    if s.ui.active_identity_profile != active {
        s.ui.active_identity_profile = active;
        s.save_ui();
    }
}

fn apply(s: &mut State, identity: Identity, done: String) {
    if std::mem::replace(&mut s.areas.sync.identity.busy, true) {
        return;
    }
    s.ask(
        |backend| async move { backend.set_identity(identity).await },
        |s, answer| {
            s.areas.sync.identity.busy = false;
            match answer {
                Ok(now) => {
                    fill(s, &now);
                    settled(s, now);
                    s.toast(done, "Games see it the next time they start");
                }
                Err(why) => s.toast_bad("The identity did not change", why),
            }
        },
    );
}

/// The fields as an identity, or a word about what is wrong with them.
fn checked(s: &mut State) -> Option<Identity> {
    match validate(&typed(s)) {
        Ok(identity) => Some(identity),
        Err(error) => {
            s.toast_bad("The identity cannot be used", error.message);
            None
        }
    }
}

pub fn save(s: &mut State) {
    if let Some(identity) = checked(s) {
        apply(s, identity, "Identity saved".into());
    }
}

pub fn regenerate(s: &mut State) {
    s.confirm(
        "Make a new Steam ID?",
        "Many games keep their saves under the ID, so they may start afresh with a new one. The old saves stay where they are: to use them again, put the old ID back. Save it as a profile first if you want to keep it.",
        "Make a new one",
        true,
        |s| {
            if std::mem::replace(&mut s.areas.sync.identity.busy, true) {
                return;
            }
            s.ask(
                |backend| async move { backend.regenerate_steam_id().await },
                |s, answer| {
                    s.areas.sync.identity.busy = false;
                    match answer {
                        Ok(now) => {
                            // Only the ID is new; a name being typed stays.
                            s.form.set(ID, now.steam_id64.clone());
                            settled(s, now);
                            s.toast("New Steam ID", "Games see it the next time they start");
                        }
                        Err(why) => s.toast_bad("The Steam ID did not change", why),
                    }
                },
            );
        },
    );
}

/// Keeps the fields under a name.
pub fn keep_profile(s: &mut State) {
    let Some(name) = s.form.filled(PROFILE) else {
        s.toast_bad(
            "The profile has no name",
            "Type one, such as Main or Testing",
        );
        return;
    };
    let Some(identity) = checked(s) else { return };
    let profile = IdentityProfile::from_identity(&name, &identity);
    if find_profile(&s.ui.identity_profiles, &name).is_some() {
        s.confirm(
            format!("Replace {name}?"),
            "There is a profile of that name already. It takes the name, ID and language shown now.",
            "Replace",
            false,
            move |s| store_profile(s, profile),
        );
    } else {
        store_profile(s, profile);
    }
}

fn store_profile(s: &mut State, profile: IdentityProfile) {
    let name = profile.name.clone();
    if !upsert_profile(&mut s.ui.identity_profiles, profile) {
        let most = format!("There is room for {MAX_IDENTITY_PROFILES}. Delete one first");
        s.toast_bad("The profile was not kept", most);
        return;
    }
    s.form.set(PROFILE, "");
    if let Some(now) = s.areas.sync.identity.now.clone() {
        settled(s, now);
    }
    s.save_ui();
    s.toast(format!("Kept {name}"), "Switch to it here at any time");
}

pub fn delete_profile(s: &mut State, name: &str) {
    let name = name.to_string();
    s.confirm(
        format!("Delete the profile {name}?"),
        "The identity in use and your saves do not change.",
        "Delete",
        true,
        move |s| {
            remove_profile(&mut s.ui.identity_profiles, &name);
            let active = s.ui.active_identity_profile.take();
            s.ui.active_identity_profile = active.filter(|a| !a.eq_ignore_ascii_case(&name));
            s.save_ui();
        },
    );
}

/// Makes a named identity the one games see.
pub fn switch_profile(s: &mut State, name: &str) {
    if let Some(profile) = find_profile(&s.ui.identity_profiles, name).cloned() {
        apply(s, profile.to_identity(), format!("Now {}", profile.name));
    }
}
