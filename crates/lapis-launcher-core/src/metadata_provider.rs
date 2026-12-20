//! Which metadata provider answers a search: the one the window asks for, else the engine
//! registry's first. No provider is named in this app; the registry says what exists.

use lapis_engine::{EngineError, RegistryDto};

use crate::error::engine_error;

const PREFIX: &str = "metadata:";

/// `steam` of `metadata:steam`; anything that is not a metadata key has none.
pub fn namespace_of(key: &str) -> Option<&str> {
    key.strip_prefix(PREFIX).filter(|ns| !ns.is_empty())
}

fn namespaces(registry: &RegistryDto) -> impl Iterator<Item = &str> {
    registry
        .metadata
        .iter()
        .filter_map(|c| namespace_of(&c.key))
}

/// The namespace to search: `requested` when the registry lists it, else (with no request) the
/// first listed. `metadata.noProvider` when nothing fits.
pub fn resolve(registry: &RegistryDto, requested: Option<&str>) -> Result<String, EngineError> {
    let found = match requested {
        Some(wanted) => namespaces(registry).find(|ns| *ns == wanted),
        None => namespaces(registry).next(),
    };
    found.map(str::to_owned).ok_or_else(|| {
        engine_error(
            "metadata.noProvider",
            "No metadata provider is installed for this search. Enable one in Extensions.",
        )
    })
}

#[cfg(test)]
#[path = "metadata_provider_tests.rs"]
mod tests;
