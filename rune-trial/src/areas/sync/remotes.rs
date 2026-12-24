//! What can be done to a remote: a pass, a test, signing in, its passphrase, removing it.

use lapis_engine::{RemoteDto, SyncPassReport};
use serde_json::{Value, json};

use super::words::count;
use super::{light, refresh, schema::STORE};
use crate::state::State;

/// One pass, of one remote or of all.
pub fn sync_now(s: &mut State, remote: Option<String>) {
    let store = &mut s.areas.sync;
    match &remote {
        Some(id) if !store.passing.insert(id.clone()) => return,
        None if std::mem::replace(&mut store.asked, true) => return,
        _ => {}
    }
    let one = remote.clone();
    s.ask(
        |backend| async move { backend.sync_now(one).await },
        move |s, answer| {
            match &remote {
                Some(id) => _ = s.areas.sync.passing.remove(id),
                None => s.areas.sync.asked = false,
            }
            match answer {
                Ok(report) => told(s, &report),
                Err(why) => s.toast_bad("The sync did not finish", why),
            }
            refresh(s);
        },
    );
}

/// The engine answers a pass of everything with success even when a remote failed.
fn told(s: &mut State, report: &SyncPassReport) {
    if report.remotes.is_empty() {
        let detail = "Connect storage or a server in Settings, under Sync & servers";
        return s.toast_bad("Nothing to sync with", detail);
    }
    let failed: Vec<String> = report
        .remotes
        .iter()
        .filter_map(|r| {
            let error = r.error.as_ref()?;
            let name = s.areas.sync.remote(&r.remote_id).map(|r| r.name.clone());
            Some(format!("{}: {}", name.unwrap_or_default(), error.message))
        })
        .collect();
    if !failed.is_empty() {
        s.toast_bad("The sync did not finish", failed.join("\n"));
        return;
    }
    let sum = |of: fn(&lapis_engine::RemotePassReport) -> u32| {
        report.remotes.iter().map(of).sum::<u32>() as usize
    };
    let (sent, got) = (sum(|r| r.pushed), sum(|r| r.pulled));
    let detail = match (sent, got) {
        (0, 0) => "Everything was already the same".into(),
        _ => format!("{} sent, {} received", count(sent, "change"), got),
    };
    s.toast("Synced", detail);
}

/// Calls a method of a remote; what came of it shows on its card.
fn call(
    s: &mut State,
    remote: &RemoteDto,
    method: &'static str,
    params: Value,
    then: impl FnOnce(&mut State, &str, Result<Value, String>) + Send + 'static,
) {
    let (extension, id) = (remote.extension_id.clone(), remote.remote_id.clone());
    let store = &mut s.areas.sync;
    if !store.busy.insert(id.clone()) {
        return;
    }
    store.said.remove(&id);
    let at = id.clone();
    s.ask(
        move |backend| async move {
            let answer = backend
                .remote_call(extension, id, method.into(), params)
                .await?;
            // The address holds the sign-in's one-time state, so it goes no further than here.
            if let Some(url) = sign_in_page(&answer).filter(|_| method == "authorize") {
                backend.open_external_url(url.to_string()).await?;
                return Ok(json!({ "opened": true }));
            }
            Ok(answer)
        },
        move |s, answer| {
            s.areas.sync.busy.remove(&at);
            then(s, &at, answer);
            refresh(s);
        },
    );
}

fn say(s: &mut State, id: &str, good: bool, words: impl Into<String>) {
    s.areas.sync.said.insert(id.into(), (good, words.into()));
}

fn sign_in_page(answer: &Value) -> Option<&str> {
    let names = ["authUrl", "url", "authorizationUrl"];
    let found = names.iter().find_map(|n| answer.get(n)?.as_str());
    found.filter(|url| url.starts_with("https://"))
}

pub fn test(s: &mut State, remote: &RemoteDto) {
    call(s, remote, "test", json!({}), |s, id, answer| match answer {
        // A failed test is a normal answer, not an error.
        Ok(result) if result["ok"] == false => {
            let why = result["message"].as_str().unwrap_or("No reason was given.");
            say(s, id, false, format!("The test failed. {why}"));
        }
        Ok(_) => say(s, id, true, "The test passed: Lapis can reach it."),
        Err(why) => say(s, id, false, format!("The test failed. {why}")),
    });
}

/// Opens the storage's own sign-in page in the browser. The answer comes later as `signed_in`.
pub fn authorize(s: &mut State, remote: &RemoteDto) {
    call(
        s,
        remote,
        "authorize",
        json!({}),
        |s, id, answer| match answer {
            Ok(done) if done["opened"] == true => {
                s.areas.sync.signing_in.insert(id.into());
            }
            Ok(_) => say(
                s,
                id,
                false,
                "The storage did not give a sign-in page. Test it, then try again.",
            ),
            Err(why) => say(s, id, false, format!("Signing in did not start. {why}")),
        },
    );
}

/// The browser's part of a sign-in ended.
pub fn signed_in(s: &mut State, params: &Value) {
    let Some(id) = params["remoteId"].as_str() else {
        return;
    };
    s.areas.sync.signing_in.remove(id);
    if params["ok"] == true {
        say(s, id, true, "Signed in.");
        s.toast("Signed in", "Lapis can use the storage now");
    } else {
        let why = params["message"].as_str().unwrap_or("Try again.");
        say(s, id, false, format!("Signing in did not finish. {why}"));
        s.toast_bad("Signing in did not finish", why.to_string());
    }
    refresh(s);
}

pub const PASS: &str = "dialog.sync.pass";
pub const AGAIN: &str = "dialog.sync.again";

/// Opens an encrypted remote with the typed passphrase, or sets it up on an empty one.
pub fn unlock(s: &mut State, remote: &RemoteDto, create: bool) {
    let id = remote.remote_id.clone();
    let passphrase = s.form.get(PASS).to_string();
    if passphrase.is_empty() {
        return say(s, &id, false, "Type a passphrase first.");
    }
    if create && passphrase != s.form.get(AGAIN) {
        return say(s, &id, false, "The two passphrases are not the same.");
    }
    s.form.forget(PASS);
    s.form.forget(AGAIN);
    let params = json!({ "create": create, "passphrase": passphrase });
    call(s, remote, "unlock", params, |s, id, answer| match answer {
        Ok(_) => {
            say(s, id, true, "Unlocked. Your things sync encrypted.");
            sync_now(s, Some(id.to_string()));
        }
        Err(why) => say(s, id, false, why),
    });
}

pub fn lock(s: &mut State, remote: &RemoteDto) {
    let remote = remote.clone();
    s.confirm(
        format!("Lock {}?", remote.name),
        "This computer forgets the passphrase. Syncing with this remote waits until you type it again.",
        "Lock",
        false,
        move |s| {
            call(s, &remote, "lock", json!({}), |s, id, answer| match answer {
                Ok(_) => say(s, id, true, "Locked on this computer."),
                Err(why) => say(s, id, false, why),
            });
        },
    );
}

pub fn remove(s: &mut State, remote: &RemoteDto) {
    let (id, name) = (remote.remote_id.clone(), remote.name.clone());
    s.confirm(
        format!("Remove {name}?"),
        what_stays(remote),
        "Remove",
        true,
        move |s| {
            s.areas.sync.busy.insert(id.clone());
            let gone = id.clone();
            s.ask(
                |backend| async move { backend.remove_remote(id).await },
                move |s, answer| {
                    s.areas.sync.busy.remove(&gone);
                    match answer {
                        Ok(()) => {
                            s.toast(format!("Removed {name}"), "What it holds is still there")
                        }
                        Err(why) => s.toast_bad(format!("Could not remove {name}"), why),
                    }
                    refresh(s);
                },
            );
        },
    );
}

fn what_stays(remote: &RemoteDto) -> String {
    let place = match light::backend(remote) {
        "gdrive" => "in your Google Drive",
        "onedrive" => "in your OneDrive",
        "dropbox" => "in your Dropbox",
        "s3" => "in the bucket",
        "fs" => "in the folder",
        _ => "on the server",
    };
    let mut words = format!(
        "Lapis stops syncing with it and forgets its sign-in and settings on this computer. \
         Your games and saves here are not touched, and everything already stored stays {place}. \
         Delete it there yourself if you want it gone."
    );
    let plain = remote.config.get("encryption").is_some_and(|e| e == "none");
    if remote.extension_id == STORE && !plain {
        words += " To connect to it again you need its passphrase.";
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_secure_page_is_opened() {
        let page = |v: Value| sign_in_page(&v).map(str::to_string);
        assert_eq!(
            page(json!({"authUrl": "https://a/x"})).as_deref(),
            Some("https://a/x")
        );
        assert_eq!(page(json!({"authUrl": "http://a/x"})), None);
        assert_eq!(page(json!({"authUrl": "file:///c:/x"})), None);
        assert_eq!(page(json!({"ok": true})), None);
    }
}
