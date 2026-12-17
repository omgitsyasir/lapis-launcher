//! Reads the source: only `device_pairing.rs` may name the daemon's role method
//! (`v1.peer.role`), and no `v1.peer.set` call may carry a `"role"` key anywhere (the daemon
//! refuses it there). Test files and inline test modules are not read.

use std::path::{Path, PathBuf};

const ALLOWED: &str = "device_pairing.rs";
/// The daemon method that changes a role. Only `ALLOWED` may name it.
const ROLE_METHOD: &str = "\"v1.peer.role\"";

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn is_test_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    name.ends_with("_tests.rs") || name.ends_with("_fakes.rs")
}

/// The file's text up to its inline `#[cfg(test)] mod name {` module (which runs to the end of
/// the file by this repo's layout); `#[cfg(test)] mod name;` lines and other items stay.
fn production(source: &str) -> &str {
    for (at, _) in source.match_indices("#[cfg(test)]") {
        let rest = source[at + "#[cfg(test)]".len()..].trim_start();
        let head = rest.split('\n').next().unwrap_or_default();
        if rest.starts_with("mod ") && head.trim_end().ends_with('{') {
            return &source[..at];
        }
    }
    source
}

/// How many `v1.peer.set` calls in `source` carry a `"role"` key (up to the statement's `;`).
fn role_sends(source: &str) -> usize {
    source
        .match_indices("\"v1.peer.set\"")
        .filter(|(at, _)| {
            let rest = &source[*at..];
            rest[..rest.find(';').unwrap_or(rest.len())].contains("\"role\"")
        })
        .count()
}

#[test]
fn the_detector_sees_a_role_in_a_peer_set_call() {
    assert!(r#"call("v1.peer.role", x)"#.contains(ROLE_METHOD));
    let bad = r#"link.call("v1.peer.set", json!({"peer": id, "role": "full"}), T).await?;"#;
    assert_eq!(role_sends(bad), 1);
    let multi =
        "link.call(\n \"v1.peer.set\",\n json!({\"peer\": id,\n \"role\": r}),\n T)\n.await?;";
    assert_eq!(role_sends(multi), 1);
    let name = r#"link.call("v1.peer.set", json!({"peer": id, "name": n}), T).await?;"#;
    assert_eq!(role_sends(name), 0);
    let read = r#"let r = text(peer, "role"); link.call("v1.peer.set", json!({"peer": id}), T);"#;
    assert_eq!(role_sends(read), 0);
    let tests = "a\n#[cfg(test)]\nmod tests {\n \"v1.peer.set\" \"role\";\n}";
    assert_eq!(role_sends(production(tests)), 0);
    let later = "#[cfg(test)]\nmod x_tests;\nfn f() { \"v1.peer.set\"; \"role\"; }\nfn g() { call(\"v1.peer.set\", \"role\"); }";
    assert_eq!(
        role_sends(production(later)),
        1,
        "items after a test mod line still count"
    );
}

#[test]
fn only_device_pairing_sends_a_role() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for folder in ["p2p", "commands"] {
        sources(&root.join(folder), &mut files);
    }
    assert!(
        files.len() > 20,
        "the guard found only {} files",
        files.len()
    );
    let (mut uses_role_call, mut role_in_set) = (Vec::new(), Vec::new());
    let mut owner = String::new();
    for path in files.iter().filter(|p| !is_test_file(p)) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let full = std::fs::read_to_string(path).unwrap_or_default();
        let source = production(&full);
        if role_sends(source) > 0 {
            role_in_set.push(path.display().to_string());
        }
        if name == ALLOWED {
            owner = source.to_owned();
        } else if source.contains(ROLE_METHOD) {
            uses_role_call.push(path.display().to_string());
        }
    }
    assert!(
        role_in_set.is_empty(),
        "v1.peer.set carries a role in: {role_in_set:?}"
    );
    assert!(
        uses_role_call.is_empty(),
        "these files call v1.peer.role: {uses_role_call:?}"
    );
    assert!(
        owner.contains(ROLE_METHOD),
        "{ALLOWED} must hold the role call"
    );
}

/// The production text of every connection file and the connection commands, by file name.
fn connection_sources() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for folder in ["p2p", "commands"] {
        sources(&root.join(folder), &mut files);
    }
    files
        .iter()
        .filter(|p| !is_test_file(p))
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?.to_owned();
            let ours = name.starts_with("connection_") || name == "p2p_connection.rs";
            let text = std::fs::read_to_string(p).ok()?;
            ours.then(|| (name, production(&text).to_owned()))
        })
        .collect()
}

#[test]
fn no_connection_file_sends_a_role_and_only_connection_edit_sets_config() {
    let all = connection_sources();
    assert!(all.len() >= 8, "found only {} connection files", all.len());
    for (name, text) in &all {
        assert!(!text.contains(ROLE_METHOD), "{name} names v1.peer.role");
        let sets = text.contains("\"v1.config.set\"");
        assert_eq!(sets, name == "connection_edit.rs", "{name} v1.config.set");
    }
}

#[test]
fn connection_edit_names_no_other_override_and_no_role() {
    let all = connection_sources();
    let edit = all.iter().find(|(name, _)| name == "connection_edit.rs");
    let text = edit.map(|(_, t)| t.as_str()).unwrap_or_default();
    assert!(text.contains("canDiscover") && text.contains("canRelay"));
    for forbidden in [
        "canExit",
        "allowLAN",
        "autoAcceptTransfers",
        "autoAccept",
        "introducer",
        "\"role\"",
    ] {
        assert!(
            !text.contains(forbidden),
            "connection_edit.rs names {forbidden}"
        );
    }
}
