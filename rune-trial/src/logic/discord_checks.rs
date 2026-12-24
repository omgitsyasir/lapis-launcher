//! What Discord and the extension accept, checked before anything is saved.

use super::discord_config::{
    DiscordButton, DiscordRule, MAX_BUTTON_LABEL, MAX_RULE_VALUE, MAX_URL_BYTES,
};

/// Whether `url` may be sent to Discord: trimmed, `https://` with a host, at most 512 bytes.
pub fn url_is_sendable(url: &str) -> bool {
    url.trim() == url
        && url
            .strip_prefix("https://")
            .is_some_and(|rest| !rest.is_empty())
        && url.len() <= MAX_URL_BYTES
        && !url.chars().any(char::is_whitespace)
}

/// Validates a privacy rule against the extension schema limits.
pub fn validate_rule(kind: &str, value: &str, privacy: &str) -> Result<DiscordRule, String> {
    if !matches!(kind, "tag" | "collection") {
        return Err("A rule is for a tag or a collection.".to_owned());
    }
    let value = value.trim();
    if value.is_empty() {
        return Err("Enter the name of a tag or collection.".to_owned());
    }
    if value.chars().count() > MAX_RULE_VALUE {
        return Err(format!("A name has at most {MAX_RULE_VALUE} characters."));
    }
    if !matches!(privacy, "full" | "gameOnly" | "generic" | "off") {
        return Err("Pick what friends see at most.".to_owned());
    }
    Ok(DiscordRule {
        kind: kind.to_owned(),
        value: value.to_owned(),
        privacy: privacy.to_owned(),
    })
}

/// Validates a button against the extension schema (two buttons max, enforced by the caller).
pub fn validate_button(kind: &str, label: &str, url: &str) -> Result<DiscordButton, String> {
    match kind {
        "store" | "website" | "pcgamingwiki" => Ok(DiscordButton::preset(kind)),
        "custom" => {
            let label = label.trim();
            if label.is_empty() {
                return Err("Give your own link a label.".to_owned());
            }
            if label.chars().count() > MAX_BUTTON_LABEL {
                return Err(format!(
                    "A link's label has at most {MAX_BUTTON_LABEL} characters."
                ));
            }
            let url = url.trim();
            if !url.starts_with("https://") {
                return Err("A link's address starts with https://.".to_owned());
            }
            if url.len() <= "https://".len() {
                return Err("The address needs a site after https://.".to_owned());
            }
            if url.len() > MAX_URL_BYTES {
                return Err(format!(
                    "The address is too long: at most {MAX_URL_BYTES} bytes, and this has {}.",
                    url.len()
                ));
            }
            if url.chars().any(char::is_whitespace) {
                return Err("The address cannot contain spaces.".to_owned());
            }
            Ok(DiscordButton {
                kind: "custom".to_owned(),
                label: label.to_owned(),
                url: url.to_owned(),
            })
        }
        _ => Err("Pick what the link opens.".to_owned()),
    }
}
