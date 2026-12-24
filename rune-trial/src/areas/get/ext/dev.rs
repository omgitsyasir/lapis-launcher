//! Tools for people who write extensions: what a package declares, what its settings are
//! now, what happened, and reloading when its files change.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use lapis_engine::ExtensionConfigDto;

use super::{Part, actions};
use crate::state::State;

const LINES: usize = 200;
const EVERY: Duration = Duration::from_secs(3);
/// More files than any package has.
const FILES: usize = 5_000;

#[derive(Default)]
pub struct Dev {
    pub id: Option<String>,
    pub config: Option<ExtensionConfigDto>,
    /// The schema and the settings as text, made once when they arrive.
    pub texts: Option<(String, String)>,
    pub error: Option<String>,
    pub log: VecDeque<String>,
    pub watching: bool,
    /// Counts watches, so that a stopped one ends even if another began.
    watch: u64,
    seen: Option<SystemTime>,
}

pub fn log(s: &mut State, line: impl Into<String>) {
    let at = chrono::Local::now().format("%H:%M:%S");
    let log = &mut s.areas.get.ext.dev.log;
    log.push_back(format!("{at}  {}", line.into()));
    if log.len() > LINES {
        log.pop_front();
    }
}

pub fn inspect(s: &mut State, id: &str) {
    let store = &mut s.areas.get.ext;
    store.part = Part::Developer;
    store.dev.id = Some(id.to_string());
    store.dev.seen = None;
    read_config(s);
}

pub fn read_config(s: &mut State) {
    let dev = &mut s.areas.get.ext.dev;
    let Some(id) = dev.id.clone() else { return };
    dev.config = None;
    dev.texts = None;
    dev.error = None;
    let asked = id.clone();
    s.ask(
        move |backend| async move { backend.extension_config(asked).await },
        move |s, answer| {
            let dev = &mut s.areas.get.ext.dev;
            if dev.id.as_ref() != Some(&id) {
                return;
            }
            match answer {
                Ok(found) => {
                    let text = |v| serde_json::to_string_pretty(v).unwrap_or_default();
                    let schema = found.schema.as_ref().map(text);
                    let schema = schema.unwrap_or("It declares no configSchema.".into());
                    dev.texts = Some((schema, text(&found.value)));
                    dev.config = Some(found);
                }
                Err(error) => dev.error = Some(error),
            }
        },
    );
}

pub fn config_changed(s: &mut State, id: &str) {
    if s.areas.get.ext.dev.id.as_deref() == Some(id) {
        read_config(s);
    }
}

/// The latest change of any file under `folder`.
fn newest(folder: &Path) -> Option<SystemTime> {
    let mut folders = vec![folder.to_path_buf()];
    let (mut latest, mut count) = (None, 0);
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).ok()?.flatten() {
            count += 1;
            if count > FILES {
                return latest;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                folders.push(entry.path());
            } else if let Ok(at) = entry.metadata().and_then(|m| m.modified()) {
                latest = latest.max(Some(at));
            }
        }
    }
    latest
}

pub fn watch(s: &mut State) {
    let dev = &mut s.areas.get.ext.dev;
    dev.watching = !dev.watching;
    dev.watch += 1;
    dev.seen = None;
    let (on, number) = (dev.watching, dev.watch);
    log(s, if on { "Watching" } else { "Stopped watching" });
    if on {
        round(s, number);
    }
}

/// Looks at the package's files, and reloads when they changed since the last look.
fn round(s: &mut State, number: u64) {
    let dev = &s.areas.get.ext.dev;
    if !dev.watching || dev.watch != number {
        return;
    }
    let item = dev.id.as_ref().and_then(|id| s.areas.get.ext.item(id));
    let folder = item
        .and_then(|i| i.full.as_ref())
        .map(|f| PathBuf::from(&f.folder));
    s.ask(
        move |_| async move {
            tokio::time::sleep(EVERY).await;
            let look = move || folder.as_deref().and_then(newest);
            Ok(tokio::task::spawn_blocking(look).await.ok().flatten())
        },
        move |s, answer| {
            let dev = &mut s.areas.get.ext.dev;
            if !dev.watching || dev.watch != number {
                return;
            }
            // An engine that cannot be opened has nothing to reload.
            let Ok(now) = answer else {
                dev.watching = false;
                return;
            };
            let changed = dev.seen.is_some() && now.is_some() && dev.seen != now;
            dev.seen = now.or(dev.seen);
            if changed {
                log(s, "Its files changed");
                actions::reload(s);
                read_config(s);
            }
            round(s, number);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_file_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(newest(dir.path()), None);
        let file = dir.path().join("bin").join("x.exe");
        std::fs::create_dir(dir.path().join("bin")).unwrap();
        std::fs::write(&file, "1").unwrap();
        let first = newest(dir.path()).unwrap();
        let later = first + Duration::from_secs(5);
        let open = std::fs::File::options().write(true).open(&file).unwrap();
        open.set_modified(later).unwrap();
        assert!(newest(dir.path()).unwrap() > first);
    }
}
