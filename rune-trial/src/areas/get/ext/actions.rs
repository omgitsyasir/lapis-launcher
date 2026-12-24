//! What the player does with installed extensions.

use lapis_launcher_core::Backend;

use super::{Store, dev, load};
use crate::state::State;

fn store(s: &mut State) -> &mut Store {
    &mut s.areas.get.ext
}

/// Reads the list the rest of the window keeps, such as whether a HUD is on.
pub fn reread(s: &mut State) {
    s.aside(crate::extensions::load, |s, found| {
        // Empty when there is no database to read, as with the mock library.
        if !found.is_empty() {
            s.extensions = found;
        }
    });
}

/// Does one thing to one extension, then reads the list again.
fn command<T: Send + 'static, F>(
    s: &mut State,
    id: &str,
    failed: &'static str,
    work: impl FnOnce(Backend, String) -> F + Send + 'static,
    then: impl FnOnce(&mut State, T) + Send + 'static,
) where
    F: Future<Output = Result<T, lapis_engine::EngineError>> + Send,
{
    if !store(s).busy.insert(id.to_string()) {
        return;
    }
    let (asked, id) = (id.to_string(), id.to_string());
    s.ask(
        move |backend| work(backend, asked),
        move |s, answer| {
            store(s).busy.remove(&id);
            match answer {
                Ok(done) => then(s, done),
                Err(error) => {
                    dev::log(s, format!("{id}: {error}"));
                    s.toast_bad(failed, error);
                }
            }
            load(s);
            reread(s);
        },
    );
}

pub fn flip(s: &mut State, id: &str, on: bool) {
    let word = if on { "enabled" } else { "disabled" };
    let line = format!("{id}: {word}");
    command(
        s,
        id,
        "The extension did not change",
        move |backend, id| async move { backend.set_extension_enabled(id, on).await },
        move |s, ()| dev::log(s, line),
    );
}

pub fn uninstall(s: &mut State, id: &str) {
    let (name, id) = (store(s).name(id), id.to_string());
    s.confirm(
        format!("Uninstall {name}?"),
        "Its program and any keys it saved in the keychain are removed, and that cannot be \
         undone. The folder with its own data stays.",
        "Uninstall",
        true,
        move |s| {
            command(
                s,
                &id,
                "It was not uninstalled",
                |backend, id| async move { backend.uninstall_extension(id).await },
                move |s, ()| s.toast("Uninstalled", name),
            );
        },
    );
}

pub fn check(s: &mut State) {
    if std::mem::replace(&mut store(s).checking, true) {
        return;
    }
    s.ask(
        |backend| async move { backend.check_extension_updates().await },
        |s, answer| {
            store(s).checking = false;
            match answer {
                Ok(found) => {
                    let failed = found.iter().filter(|u| u.error.is_some()).count();
                    let all = found.into_iter();
                    store(s).updates = all.map(|u| (u.extension_id.clone(), u)).collect();
                    let newer = store(s).outdated().len();
                    let title = match newer {
                        0 => "No updates found".to_string(),
                        1 => "1 update found".to_string(),
                        n => format!("{n} updates found"),
                    };
                    match failed {
                        0 => s.toast(title, "Extensions were checked"),
                        n => s.toast_bad(title, format!("{n} could not be checked")),
                    }
                }
                Err(error) => s.toast_bad("Updates could not be checked", error),
            }
        },
    );
}

pub fn update(s: &mut State, id: &str) {
    let (name, at) = (store(s).name(id), id.to_string());
    command(
        s,
        id,
        "It was not updated",
        |backend, id| async move { backend.update_extension(id).await },
        move |s, done| {
            store(s).updates.remove(&at);
            match done {
                Some(now) => s.toast(format!("Updated {name}"), format!("Now {}", now.version)),
                None => s.toast(name, "It was up to date already"),
            }
        },
    );
}

/// One after the other: they share the network and the install folder.
pub fn update_all(s: &mut State) {
    let mut ids = store(s).outdated();
    ids.retain(|id| !store(s).busy.contains(id));
    if ids.is_empty() {
        return;
    }
    store(s).busy.extend(ids.iter().cloned());
    let all = ids.clone();
    s.ask(
        |backend| async move {
            let mut failed = Vec::new();
            for id in ids {
                if let Err(error) = backend.update_extension(id.clone()).await {
                    failed.push((id, error.message));
                }
            }
            Ok(failed)
        },
        move |s, answer| {
            all.iter().for_each(|id| {
                store(s).busy.remove(id);
            });
            let failed = answer.unwrap_or_default();
            let bad = |id: &String| failed.iter().any(|(f, _)| f == id);
            store(s)
                .updates
                .retain(|id, _| !all.contains(id) || bad(id));
            match failed.first() {
                None => s.toast("Extensions updated", format!("{} of them", all.len())),
                Some((id, why)) => {
                    let title = format!("{} not updated", store(s).name(id));
                    s.toast_bad(title, why.clone());
                }
            }
            load(s);
            reread(s);
        },
    );
}

/// Looks through the extension folders again.
pub fn reload(s: &mut State) {
    if std::mem::replace(&mut store(s).reloading, true) {
        return;
    }
    s.ask(
        |backend| async move { backend.reload_extensions().await },
        |s, answer| {
            store(s).reloading = false;
            match answer {
                Ok(()) => dev::log(s, "Reloaded"),
                Err(error) => s.toast_bad("The extensions were not reloaded", error),
            }
            load(s);
            reread(s);
        },
    );
}
