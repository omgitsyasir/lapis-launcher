//! Derives deliverable Depot sources from the enabled acquisition extensions.
//!
//! Acquisition extensions (for example `lapis-acquire-depot`, capability
//! `acquisition:depot`) can fetch a game's files, but catalog records do not carry a Depot
//! source until a transfer has been enqueued. These helpers expose the active acquisition
//! drivers so listed games show the usable Depot source immediately.

use lapis_domain::{GameEntity, GameSource, GameSourceKind};

/// Active acquisition provider extracted from the extension registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcquisitionDriver {
    /// Provider key matched against `GameSource::driver_key` (capability without the
    /// `acquisition:` prefix, e.g. `depot`).
    pub driver_key: String,
    /// Human label for the source picker (the extension's display name when known).
    pub label: Option<String>,
}

/// Extracts unique active acquisition drivers from `(extension_id, capability_key)` pairs
/// and resolves display labels from `(extension_id, display_name)` pairs.
pub fn acquisition_drivers(
    capabilities: &[(&str, &str)],
    labels: &[(String, String)],
) -> Vec<AcquisitionDriver> {
    let mut drivers: Vec<AcquisitionDriver> = Vec::new();
    for (extension_id, capability_key) in capabilities {
        let Some(key) = capability_key
            .strip_prefix("acquisition:")
            .map(str::trim)
            .filter(|key| !key.is_empty())
        else {
            continue;
        };
        if drivers
            .iter()
            .any(|driver| driver.driver_key.eq_ignore_ascii_case(key))
        {
            continue;
        }
        let label = labels
            .iter()
            .find(|(id, name)| id == extension_id && !name.trim().is_empty())
            .map(|(_, name)| name.trim().to_owned());
        drivers.push(AcquisitionDriver {
            driver_key: key.to_owned(),
            label,
        });
    }
    drivers
}

/// Whether `driver_key` can serve a game with `game`'s canonical id.
fn driver_supports_game(driver_key: &str, game: &GameEntity) -> bool {
    match driver_key.split('.').next().unwrap_or(driver_key) {
        // The depot provider speaks Steam app ids (`steam:<appId>`).
        "depot" => game.canonical_id.namespace() == "steam",
        // Other acquisition providers decide at acquire time.
        _ => true,
    }
}

/// Adds a Depot source for every active acquisition driver that can serve `game` and is not
/// already represented by an equivalent source on the record. Existing sources are kept.
pub fn ensure_acquisition_sources(game: &mut GameEntity, drivers: &[AcquisitionDriver]) {
    for driver in drivers {
        if !driver_supports_game(&driver.driver_key, game) {
            continue;
        }
        let external_key = game.canonical_id.key().to_owned();
        let canonical = game.canonical_id.to_string();
        let known = game.sources.iter().any(|source| {
            source.kind == GameSourceKind::Depot
                && source.driver_key.eq_ignore_ascii_case(&driver.driver_key)
                && (source.external_key == external_key || source.external_key == canonical)
        });
        if known {
            continue;
        }
        let mut source = GameSource::new(
            GameSourceKind::Depot,
            driver.driver_key.clone(),
            external_key,
        );
        source.label.clone_from(&driver.label);
        game.sources.push(source);
    }
}

/// Convenience wrapper applying [`ensure_acquisition_sources`] to an owned game record.
pub fn with_acquisition_sources(mut game: GameEntity, drivers: &[AcquisitionDriver]) -> GameEntity {
    ensure_acquisition_sources(&mut game, drivers);
    game
}

#[cfg(test)]
#[path = "acquisition_sources_tests.rs"]
mod tests;
