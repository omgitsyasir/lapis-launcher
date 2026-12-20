//! Steam's language names and the BCP 47 tags the engine's `host.language` holds.
//! The window and the legacy emulator settings use the Steam names.

/// (Steam name, BCP 47 tag), in the order Steam lists them.
pub const STEAM_LANGUAGES: &[(&str, &str)] = &[
    ("english", "en"),
    ("german", "de"),
    ("french", "fr"),
    ("spanish", "es-ES"),
    ("latam", "es-419"),
    ("italian", "it"),
    ("japanese", "ja"),
    ("koreana", "ko"),
    ("polish", "pl"),
    ("brazilian", "pt-BR"),
    ("portuguese", "pt-PT"),
    ("russian", "ru"),
    ("schinese", "zh-CN"),
    ("tchinese", "zh-TW"),
    ("turkish", "tr"),
    ("ukrainian", "uk"),
    ("dutch", "nl"),
    ("swedish", "sv"),
    ("danish", "da"),
    ("norwegian", "no"),
    ("finnish", "fi"),
    ("czech", "cs"),
    ("hungarian", "hu"),
    ("thai", "th"),
    ("vietnamese", "vi"),
    ("arabic", "ar"),
    ("greek", "el"),
    ("romanian", "ro"),
    ("bulgarian", "bg"),
    ("indonesian", "id"),
];

pub fn is_steam_language(name: &str) -> bool {
    STEAM_LANGUAGES.iter().any(|(steam, _)| *steam == name)
}

/// The tag for a Steam language name.
pub fn to_bcp47(steam: &str) -> Option<&'static str> {
    STEAM_LANGUAGES
        .iter()
        .find(|(name, _)| *name == steam)
        .map(|(_, tag)| *tag)
}

fn steam_of(tag: &str) -> Option<&'static str> {
    STEAM_LANGUAGES
        .iter()
        .find(|(_, t)| t.eq_ignore_ascii_case(tag))
        .map(|(name, _)| *name)
}

/// The Steam language that best fits a BCP 47 tag, any case.
pub fn from_bcp47(tag: &str) -> Option<&'static str> {
    let tag = tag.trim().replace('_', "-").to_ascii_lowercase();
    if let Some(found) = steam_of(&tag) {
        return Some(found);
    }
    let mut parts = tag.split('-');
    let primary = parts.next().unwrap_or_default();
    let rest: Vec<&str> = parts.collect();
    let has = |wanted: &[&str]| rest.iter().any(|p| wanted.contains(p));
    match primary {
        "zh" if has(&["hans", "sg"]) => Some("schinese"),
        "zh" if has(&["hant", "hk", "mo"]) => Some("tchinese"),
        "es" if !rest.is_empty() => Some("latam"),
        "es" => Some("spanish"),
        "pt" if rest.first() == Some(&"br") => Some("brazilian"),
        "pt" => Some("portuguese"),
        "nb" | "nn" => Some("norwegian"),
        _ => steam_of(primary),
    }
}

#[cfg(test)]
#[path = "steam_language_tests.rs"]
mod tests;
