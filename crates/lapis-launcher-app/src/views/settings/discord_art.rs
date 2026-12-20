//! Pure helpers for Discord Rich Presence art assets: uploaded asset keys, external https
//! image URLs, key validation, and the platform badge key naming the extension uses.

use serde::{Deserialize, Serialize};

/// Longest Discord asset key we accept (the extension sends keys in `large_image`/`small_image`).
pub(crate) const MAX_ASSET_KEY_CHARS: usize = 128;
/// Longest external image URL, matching the extension's `MAX_BUTTON_URL` byte limit.
pub(crate) const MAX_ART_URL_BYTES: usize = 512;
/// Longest display name for a saved external art URL.
pub(crate) const MAX_ART_NAME_CHARS: usize = 64;

/// Hint shown next to external URL inputs.
pub(crate) const EXTERNAL_ART_HINT: &str = "Direct https image URL, max 512 characters. Discord fetches it itself, so no portal upload is needed. Use a PNG/JPG/WebP under ~2 MB; 1024×1024 (or 512×512) works well for large images and 512×512 for badges. To make a URL the actual large image for a game, set it as that game's artwork (open the game → Artwork); lapis-discord sends remote https artwork URLs and ignores local files.";

/// One user-saved external image URL (stored in preferences, not in the extension config).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalArt {
    pub name: String,
    pub url: String,
}

/// Validates and normalizes a Discord artifact key (letters, digits, `-`, `_`).
pub(crate) fn validate_asset_key(key: &str) -> Result<String, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("Enter an asset key name, e.g. platform-steam or lapis.".to_owned());
    }
    if key.chars().count() > MAX_ASSET_KEY_CHARS {
        return Err(format!(
            "Asset keys must be {MAX_ASSET_KEY_CHARS} characters or fewer."
        ));
    }
    if !key
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(
            "Asset keys may only use ASCII letters, digits, hyphens, and underscores.".to_owned(),
        );
    }
    Ok(key.to_ascii_lowercase())
}

/// Validates an external image URL (https only, host present, no spaces, max 512 bytes).
pub(crate) fn validate_external_url(url: &str) -> Result<String, String> {
    let url = url.trim();
    if !url.starts_with("https://") {
        return Err("Image URL must start with https://.".to_owned());
    }
    if url.len() <= "https://".len() {
        return Err("Image URL needs a host after https://.".to_owned());
    }
    if url.len() > MAX_ART_URL_BYTES {
        return Err(format!(
            "Image URL must be {MAX_ART_URL_BYTES} bytes or fewer (yours is {}).",
            url.len()
        ));
    }
    if url.chars().any(char::is_whitespace) {
        return Err("Image URL cannot contain spaces.".to_owned());
    }
    Ok(url.to_owned())
}

/// Validates a saved external art entry.
pub(crate) fn validate_external_art(name: &str, url: &str) -> Result<ExternalArt, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Give this external image a short name.".to_owned());
    }
    if name.chars().count() > MAX_ART_NAME_CHARS {
        return Err(format!(
            "Image name must be {MAX_ART_NAME_CHARS} characters or fewer."
        ));
    }
    Ok(ExternalArt {
        name: name.to_owned(),
        url: validate_external_url(url)?,
    })
}

/// `platform-<platform>`: lowercase, spaces and `_` become `-`, other characters dropped.
pub(crate) fn platform_asset_key(platform: &str) -> Option<String> {
    let slug: String = platform
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'a'..='z' | '0'..='9' | '-' => Some(c),
            ' ' | '_' => Some('-'),
            _ => None,
        })
        .collect();
    (!slug.is_empty()).then(|| format!("platform-{slug}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_keys_are_normalized_and_validated() {
        assert_eq!(
            validate_asset_key("  Platform-Steam "),
            Ok("platform-steam".into())
        );
        assert!(validate_asset_key("").is_err());
        assert!(validate_asset_key("has space").is_err());
        assert!(validate_asset_key("bad/key").is_err());
        assert!(validate_asset_key(&"a".repeat(MAX_ASSET_KEY_CHARS + 1)).is_err());
    }

    #[test]
    fn external_urls_require_https_host_and_size_limit() {
        assert_eq!(
            validate_external_url(" https://cdn.example.com/a.png "),
            Ok("https://cdn.example.com/a.png".into())
        );
        assert!(validate_external_url("http://cdn.example.com/a.png").is_err());
        assert!(validate_external_url("https://").is_err());
        assert!(validate_external_url("https://cdn.example.com/a b.png").is_err());
        let long = format!("https://cdn.example.com/{}", "a".repeat(MAX_ART_URL_BYTES));
        assert!(validate_external_url(&long).is_err());
    }

    #[test]
    fn external_art_entries_need_a_name() {
        let art = validate_external_art(" Banner ", "https://cdn.example.com/banner.png");
        assert_eq!(
            art,
            Ok(ExternalArt {
                name: "Banner".into(),
                url: "https://cdn.example.com/banner.png".into(),
            })
        );
        assert!(validate_external_art("  ", "https://cdn.example.com/banner.png").is_err());
        assert!(
            validate_external_art(
                "x".repeat(MAX_ART_NAME_CHARS + 1).as_str(),
                "https://x.test/a.png"
            )
            .is_err()
        );
        assert!(validate_external_art("Banner", "ftp://x.test/a.png").is_err());
    }

    #[test]
    fn platform_asset_key_matches_the_extension_slug() {
        assert_eq!(platform_asset_key("Steam"), Some("platform-steam".into()));
        assert_eq!(
            platform_asset_key("Epic Games_Store"),
            Some("platform-epic-games-store".into())
        );
        assert_eq!(platform_asset_key("  "), None);
        assert_eq!(platform_asset_key("!!!"), None);
    }
}
