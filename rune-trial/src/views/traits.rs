//! What the store says about playing a game: reviews, devices, languages, protection.

use lapis_domain::{Compatibility, CompatibilityLevel, ControllerSupport, GameMetadata, Rating};
use rune::{Color, El, col, icon, row, text};

use super::facts::{card, line};
use crate::data::Game;
use crate::icons;
use crate::theme::*;

/// `843923` as `843,923`.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn source(name: &str) -> String {
    match name {
        "steam" => "Steam players".into(),
        "metacritic" => "Metacritic".into(),
        other => other.into(),
    }
}

fn rating(rating: &Rating) -> Option<(String, Color, String)> {
    let share = rating.percent.map(u32::from);
    let value = share.or(rating.score)?;
    let tint = match value {
        75.. => green(),
        50..75 => amber(),
        _ => red(),
    };
    let shown = match share {
        Some(share) => format!("{share}%"),
        None => value.to_string(),
    };
    let count = rating.count.map(|n| format!("{} reviews", grouped(n)));
    let words: Vec<String> = rating.label.clone().into_iter().chain(count).collect();
    Some((shown, tint, words.join(", ")))
}

fn ratings(facts: &GameMetadata, tint: Color) -> Option<El> {
    let shown: Vec<_> = facts
        .ratings
        .iter()
        .filter_map(|r| Some((r, rating(r)?)))
        .collect();
    if shown.is_empty() {
        return None;
    }
    let mut block = card("Ratings", &icons::STAR, tint);
    for (from, (value, tint, words)) in shown {
        let mut names = col()
            .gap(5.0)
            .grow(1.0)
            .shrink()
            .child(text(source(&from.source)).font(STRONG).color(ink()));
        if !words.is_empty() {
            names = names.child(text(words).font(LABEL).color(muted()).wrap());
        }
        block = block.child(
            row()
                .key(format!("rating-{}", from.source))
                .w_full()
                .gap(14.0)
                .center_y()
                .child(
                    row()
                        .w(58.0)
                        .h(38.0)
                        .radius(9.0)
                        .center()
                        .fill(tint.alpha(0.1))
                        .border(1.0, tint.alpha(0.25))
                        .child(text(value).font(STRONG).color(tint)),
                )
                .child(names),
        );
    }
    Some(block)
}

fn target(name: &str) -> String {
    match name.to_lowercase().as_str() {
        "steamdeck" => "Steam Deck".into(),
        "steamos" => "SteamOS".into(),
        "linux" => "Linux".into(),
        "macos" => "macOS".into(),
        _ => name.into(),
    }
}

fn level(item: &Compatibility) -> Option<(&'static str, Color)> {
    match item.level {
        CompatibilityLevel::Unknown => None,
        CompatibilityLevel::Unsupported => Some(("Not supported", red())),
        CompatibilityLevel::Playable => Some(("Playable", amber())),
        CompatibilityLevel::Verified => Some(("Verified", green())),
    }
}

fn marked(name: String, value: &str, tint: Color) -> El {
    row()
        .w_full()
        .gap(12.0)
        .child(text(name).font(BODY).color(muted()).w(92.0))
        .child(text(value.to_string()).font(STRONG).color(tint))
}

fn compatibility(game: &Game, tint: Color) -> Option<El> {
    let (meta, facts) = (&game.meta, &game.meta.facts);
    let mut lines: Vec<El> = Vec::new();
    for item in &facts.compatibility {
        if let Some((word, tint)) = level(item) {
            lines.push(marked(target(&item.target), word, tint));
        }
    }
    match facts.controller_support {
        Some(ControllerSupport::Full) => {
            lines.push(marked("Controller".into(), "Full support", green()));
        }
        Some(ControllerSupport::Partial) => {
            lines.push(marked("Controller".into(), "Partial support", amber()));
        }
        _ => {}
    }
    let systems = [
        (meta.windows, "Windows"),
        (meta.mac, "macOS"),
        (meta.linux, "Linux"),
    ];
    let systems: Vec<&str> = systems
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, n)| *n)
        .collect();
    if !systems.is_empty() {
        lines.push(line("Runs on", systems.join(", ")));
    }
    if let Some(age) = &facts.age_rating {
        lines.push(line(
            "Age rating",
            format!("{} {}", age.board.to_uppercase(), age.rating),
        ));
    }
    if lines.is_empty() {
        return None;
    }
    let block = card("Compatibility", &icons::DEVICE, tint);
    Some(lines.into_iter().fold(block, El::child))
}

/// The name of a language code, or the code itself.
fn language(code: &str) -> &str {
    const NAMES: [(&str, &str); 30] = [
        ("ar", "Arabic"),
        ("bg", "Bulgarian"),
        ("cs", "Czech"),
        ("da", "Danish"),
        ("de", "German"),
        ("el", "Greek"),
        ("en", "English"),
        ("es", "Spanish"),
        ("es-419", "Spanish (Latin America)"),
        ("fi", "Finnish"),
        ("fr", "French"),
        ("hu", "Hungarian"),
        ("id", "Indonesian"),
        ("it", "Italian"),
        ("ja", "Japanese"),
        ("ko", "Korean"),
        ("nl", "Dutch"),
        ("no", "Norwegian"),
        ("pl", "Polish"),
        ("pt", "Portuguese"),
        ("pt-BR", "Portuguese (Brazil)"),
        ("ro", "Romanian"),
        ("ru", "Russian"),
        ("sv", "Swedish"),
        ("th", "Thai"),
        ("tr", "Turkish"),
        ("uk", "Ukrainian"),
        ("vi", "Vietnamese"),
        ("zh-Hans", "Chinese (Simplified)"),
        ("zh-Hant", "Chinese (Traditional)"),
    ];
    NAMES
        .iter()
        .find(|(c, _)| *c == code)
        .map_or(code, |(_, name)| name)
}

fn languages(facts: &GameMetadata, tint: Color) -> Option<El> {
    if facts.languages.is_empty() {
        return None;
    }
    let mut block = card("Languages", &icons::NEWS, tint).gap(9.0);
    for item in &facts.languages {
        let parts = [
            (item.interface, "text"),
            (item.audio, "voices"),
            (item.subtitles, "subtitles"),
        ];
        let parts: Vec<&str> = parts
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, n)| *n)
            .collect();
        block = block.child(
            row()
                .w_full()
                .gap(12.0)
                .child(
                    text(language(&item.code).to_string())
                        .font(BODY)
                        .color(ink())
                        .grow(1.0)
                        .shrink()
                        .wrap(),
                )
                .child(text(parts.join(", ")).font(LABEL).color(muted())),
        );
    }
    Some(block)
}

fn protection(facts: &GameMetadata, found: &[String], tint: Color) -> Option<El> {
    let known = &facts.protection;
    let mut cheat = known.anti_cheat.clone();
    cheat.extend(
        found
            .iter()
            .filter(|name| !known.anti_cheat.contains(name))
            .cloned(),
    );
    if !known.is_known() && cheat.is_empty() {
        return None;
    }
    let mut block = card("Protection", &icons::SHIELD, tint);
    if !known.drm.is_empty() {
        block = block.child(line("DRM", known.drm.join(", ")));
    }
    if !cheat.is_empty() {
        block = block.child(line("Anti-cheat", cheat.join(", ")));
    }
    if known.requires_third_party_account {
        block = block.child(
            row()
                .w_full()
                .gap(10.0)
                .child(icon(&icons::USER, 14.0).color(amber()))
                .child(
                    text("Needs an account with the publisher")
                        .font(BODY)
                        .color(ink())
                        .wrap()
                        .shrink(),
                ),
        );
    }
    if let Some(notice) = known.notice.as_deref().filter(|n| !n.trim().is_empty()) {
        block = block.child(
            text(notice.trim().to_string())
                .font(LABEL.lh(18.0))
                .color(muted())
                .wrap(),
        );
    }
    Some(block)
}

/// `found` are the anti-cheat products seen in the game's own files.
pub fn view(game: &Game, found: &[String]) -> Vec<El> {
    let (facts, tint) = (&game.meta.facts, game.art.palette.accent());
    let blocks = [
        ratings(facts, tint),
        compatibility(game, tint),
        protection(facts, found, tint),
        languages(facts, tint),
    ];
    blocks.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_grouped_by_three() {
        assert_eq!(grouped(7), "7");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(843_923), "843,923");
        assert_eq!(grouped(1_234_567), "1,234,567");
    }

    #[test]
    fn a_share_shows_before_a_score() {
        let steam = Rating {
            source: "steam".into(),
            percent: Some(93),
            count: Some(843_923),
            label: Some("Very Positive".into()),
            ..Rating::default()
        };
        let (value, _, words) = rating(&steam).unwrap();
        assert_eq!(
            (value.as_str(), words.as_str()),
            ("93%", "Very Positive, 843,923 reviews")
        );
        assert!(rating(&Rating::default()).is_none());
    }
}
