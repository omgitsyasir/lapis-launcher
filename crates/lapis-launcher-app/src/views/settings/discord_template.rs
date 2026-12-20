//! Pure Rich Presence template rendering that mirrors the `lapis-discord` extension:
//! `{title}`, `{status}`, `{field:<key>}`, `{achievements}`, `{playtime}`, `{session}`,
//! `{platform}`, and `{device}` tokens, `{{`/`}}` literal braces, and separator tidying.

use std::collections::BTreeMap;

/// The values a template may use; `None` means "no value" (renders empty).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Vars {
    pub title: Option<String>,
    pub status: Option<String>,
    /// Rich-presence fields allowed by the Steam-fields filter.
    pub fields: BTreeMap<String, String>,
    pub achievements: Option<(u32, u32)>,
    pub playtime_seconds: Option<u64>,
    pub session_seconds: Option<u64>,
    pub platform: Option<String>,
    pub device: Option<String>,
}

/// Separators trimmed from the ends of a rendered line.
pub(crate) const SEPARATORS: [&str; 3] = ["·", "-", "|"];

/// The activity name / text limits Discord applies when the extension builds the payload.
pub(crate) const MIN_TEXT: usize = 2;
pub(crate) const MAX_TEXT: usize = 128;
pub(crate) const MAX_LABEL: usize = 32;

/// `34 h`, or `45 min` under an hour.
pub(crate) fn format_playtime(seconds: u64) -> String {
    let hours = seconds / 3600;
    if hours >= 1 {
        format!("{hours} h")
    } else {
        format!("{} min", seconds / 60)
    }
}

/// `1 h 05 min`, or `5 min` under an hour.
pub(crate) fn format_session(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    if hours >= 1 {
        format!("{hours} h {minutes:02} min")
    } else {
        format!("{minutes} min")
    }
}

impl Vars {
    /// `Some(value)` for a known variable (`Some(None)` when it has no value), `None` when unknown.
    fn lookup(&self, name: &str) -> Option<Option<String>> {
        if let Some(key) = name.strip_prefix("field:") {
            return Some(self.fields.get(key).cloned());
        }
        let value = match name {
            "title" => self.title.clone(),
            "status" => self.status.clone(),
            "achievements" => self
                .achievements
                .map(|(unlocked, total)| format!("{unlocked}/{total}")),
            "playtime" => self.playtime_seconds.map(format_playtime),
            "session" => self.session_seconds.map(format_session),
            "platform" => self.platform.clone(),
            "device" => self.device.clone(),
            _ => return None,
        };
        Some(value)
    }
}

/// Renders `template` with `vars`, then tidies the result.
pub(crate) fn render(template: &str, vars: &Vars) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(i) = rest.find(['{', '}']) {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        if tail.starts_with("{{") || tail.starts_with("}}") {
            out.push_str(&tail[..1]);
            rest = &tail[2..];
        } else if let Some(after) = tail.strip_prefix('}') {
            out.push('}');
            rest = after;
        } else if let Some(end) = tail.find('}') {
            let name = &tail[1..end];
            match vars.lookup(name) {
                Some(value) => out.push_str(value.as_deref().unwrap_or("")),
                None => out.push_str(&tail[..=end]),
            }
            rest = &tail[end + 1..];
        } else {
            out.push_str(tail);
            rest = "";
        }
    }
    out.push_str(rest);
    tidy(&out)
}

/// Collapses whitespace, drops a separator that directly follows another, and trims separators.
pub(crate) fn tidy(text: &str) -> String {
    let mut words: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        let is_sep = SEPARATORS.contains(&word);
        if is_sep && words.last().is_some_and(|w| SEPARATORS.contains(w)) {
            continue;
        }
        words.push(word);
    }
    while words.first().is_some_and(|w| SEPARATORS.contains(w)) {
        words.remove(0);
    }
    while words.last().is_some_and(|w| SEPARATORS.contains(w)) {
        words.pop();
    }
    words.join(" ")
}

/// Cuts `text` to `max` characters, ending in `…` when cut.
pub(crate) fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// A text field: trimmed, cut to 128 characters, dropped under 2 characters.
pub(crate) fn text_field(text: &str) -> Option<String> {
    let text = text.trim();
    (text.chars().count() >= MIN_TEXT).then(|| truncate(text, MAX_TEXT))
}

/// The activity name: trimmed, 1 to 128 characters, dropped when empty.
pub(crate) fn name_field(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| truncate(text, MAX_TEXT))
}

/// A button label: trimmed, cut to 32 characters, dropped when empty.
pub(crate) fn label_field(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| truncate(text, MAX_LABEL))
}

/// The template for a line preset, mirroring the extension's wire parser.
pub(crate) fn preset_template(preset: &str, custom_template: &str) -> String {
    match preset {
        "title" => "{title}".to_owned(),
        "status" => "{status}".to_owned(),
        "achievements" => "{achievements}".to_owned(),
        "playtime" => "{playtime} played".to_owned(),
        "none" => String::new(),
        "custom" => custom_template.to_owned(),
        _ => "{status}".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars {
        let mut fields = BTreeMap::new();
        fields.insert("mode".to_owned(), "Survival".to_owned());
        Vars {
            title: Some("Hollow Knight".to_owned()),
            status: Some("Exploring Greenpath".to_owned()),
            fields,
            achievements: Some((12, 40)),
            playtime_seconds: Some(12 * 3600 + 5 * 60),
            session_seconds: Some(3600 + 5 * 60),
            platform: Some("Steam".to_owned()),
            device: Some("Deck".to_owned()),
        }
    }

    #[test]
    fn renders_known_tokens_and_tidies_empty_values() {
        let v = vars();
        assert_eq!(
            render("{title} · {status}", &v),
            "Hollow Knight · Exploring Greenpath"
        );
        assert_eq!(
            render("{title} - {missing} - {status}", &v),
            "Hollow Knight - {missing} - Exploring Greenpath"
        );
        // A known `field:` prefix with a missing key renders empty (matching the extension).
        assert_eq!(
            render("{title} · {field:missing} · {status}", &v),
            "Hollow Knight · Exploring Greenpath"
        );
        assert_eq!(
            render("{title} · {field:mode}", &v),
            "Hollow Knight · Survival"
        );
        assert_eq!(render("{title} · ", &v), "Hollow Knight");
        assert_eq!(render("{{literal}} {title}", &v), "{literal} Hollow Knight");
        assert_eq!(
            render("{achievements} unlocked · {playtime} played", &v),
            "12/40 unlocked · 12 h played"
        );
        assert_eq!(render("{session}", &v), "1 h 05 min");
        assert_eq!(render("{platform} / {device}", &v), "Steam / Deck");
    }

    #[test]
    fn formats_and_limits_match_the_extension() {
        assert_eq!(format_playtime(34 * 3600), "34 h");
        assert_eq!(format_playtime(45 * 60), "45 min");
        assert_eq!(format_session(3600 + 5 * 60), "1 h 05 min");
        assert_eq!(format_session(5 * 60), "5 min");
        assert_eq!(text_field(" x "), None);
        assert_eq!(text_field(" ok "), Some("ok".to_owned()));
        let long = "a".repeat(200);
        let cut = text_field(&long).unwrap_or_default();
        assert_eq!(cut.chars().count(), MAX_TEXT);
        assert!(cut.ends_with('…'));
        assert_eq!(label_field("   "), None);
        assert_eq!(name_field("  "), None);
        assert_eq!(preset_template("playtime", ""), "{playtime} played");
        assert_eq!(preset_template("custom", "{title}"), "{title}");
        assert_eq!(preset_template("none", "{title}"), "");
    }
}
