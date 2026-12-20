//! What an installed overlay pack replaces and adds, read from its manifest for display and
//! for finding the files it targets. The engine checks the pack again when it applies it.

use std::path::Path;

use lapis_domain::{AddRule, ExtensionManifest, OverlayRole};
use lapis_extensions::MANIFEST_NAME;
use serde::{Deserialize, Serialize};

const MAX_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackRules {
    pub replace_targets: Vec<String>,
    pub adds: Vec<String>,
    /// What the manifest says the pack is; `patch` when it names none.
    pub role: OverlayRole,
    /// The canonical-id namespace the pack stands in for, if it declares one.
    pub emulates: Option<String>,
    /// The pack stages its own files before each launch (`overlay.prepare`); the launcher
    /// then writes none for it. The fallback for a pack the registry omits (disabled): the
    /// registry's `CapabilityDto.prepare` wins for a listed one. False when the manifest does
    /// not say, or cannot be read.
    pub prepare: bool,
    /// False when the manifest was missing or not understood; the lists are then empty.
    pub readable: bool,
}

fn shown(add: &AddRule) -> String {
    let dir = add
        .beside
        .as_deref()
        .and_then(|beside| beside.rsplit_once('/'))
        .map(|(dir, _)| dir);
    match dir {
        Some(dir) if !dir.is_empty() => format!("{dir}/{}", add.path),
        _ => add.path.clone(),
    }
}

pub fn parse(bytes: &[u8]) -> PackRules {
    let Ok(manifest) = serde_json::from_slice::<ExtensionManifest>(bytes) else {
        return PackRules::default();
    };
    let overlay = manifest.overlay.unwrap_or_default();
    // Two adds beside libraries in the same folder land on the same path; show it once.
    let mut adds: Vec<String> = Vec::new();
    for path in overlay.add.iter().map(shown) {
        if !adds.contains(&path) {
            adds.push(path);
        }
    }
    PackRules {
        replace_targets: overlay.replace.into_iter().map(|r| r.target).collect(),
        adds,
        role: overlay.role,
        emulates: overlay.emulates,
        prepare: overlay.prepare,
        readable: true,
    }
}

/// Never an error: a pack that cannot be read has no rules to show.
pub fn read_overlay_rules(folder: &str) -> PackRules {
    let path = Path::new(folder).join(MANIFEST_NAME);
    let small = std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES);
    if !small {
        return PackRules::default();
    }
    std::fs::read(&path)
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "overlay_rules_tests.rs"]
mod tests;
