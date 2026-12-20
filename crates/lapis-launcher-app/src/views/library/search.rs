//! Fuzzy library search, scopes, and visible match highlighting helpers.

use lapis_domain::{EffectiveDetails, GameEntity};
use serde::{Deserialize, Serialize};

/// Which game fields a library search query is matched against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchScope {
    #[default]
    All,
    Title,
    Tags,
    Developer,
    Genre,
    Publisher,
}

impl SearchScope {
    /// Short label for the scope button.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All fields",
            Self::Title => "Title",
            Self::Tags => "Tags",
            Self::Developer => "Developer",
            Self::Genre => "Genre",
            Self::Publisher => "Publisher",
        }
    }

    /// Stable preference key.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Title => "title",
            Self::Tags => "tags",
            Self::Developer => "developer",
            Self::Genre => "genre",
            Self::Publisher => "publisher",
        }
    }

    /// Parses a stored key, falling back to all fields.
    pub fn from_pref(raw: &str) -> Self {
        match raw {
            "title" => Self::Title,
            "tags" => Self::Tags,
            "developer" => Self::Developer,
            "genre" => Self::Genre,
            "publisher" => Self::Publisher,
            _ => Self::All,
        }
    }

    /// Advances to the next scope for a compact cycling selector.
    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Title,
            Self::Title => Self::Tags,
            Self::Tags => Self::Developer,
            Self::Developer => Self::Genre,
            Self::Genre => Self::Publisher,
            Self::Publisher => Self::All,
        }
    }
}

/// Lowercases a character while keeping a 1:1 character mapping for highlight indices.
fn fold_char(ch: char) -> char {
    ch.to_lowercase().next().unwrap_or(ch)
}

/// Scores `needle` as an in-order fuzzy subsequence of `haystack`.
///
/// Returns the score and the matched character indices in `haystack`, or `None` when the
/// needle is not a subsequence. Consecutive and word-start matches score higher.
pub fn fuzzy_match(needle: &str, haystack: &str) -> Option<(i32, Vec<usize>)> {
    let needle: Vec<char> = needle
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(fold_char)
        .collect();
    if needle.is_empty() {
        return None;
    }
    let hay: Vec<char> = haystack.chars().collect();
    if hay.is_empty() {
        return None;
    }
    let mut cursor = 0usize;
    let mut last_match: Option<usize> = None;
    let mut score = 0i32;
    let mut indices = Vec::with_capacity(needle.len());

    for ch in needle {
        let gap_start = cursor;
        let mut found = None;
        while cursor < hay.len() {
            if fold_char(hay[cursor]) == ch {
                found = Some(cursor);
                break;
            }
            cursor += 1;
        }
        let idx = found?;
        let consecutive = last_match.is_some_and(|prev| prev + 1 == idx);
        let word_start = idx == 0 || !hay[idx - 1].is_alphanumeric();
        score += 1;
        if consecutive {
            score += 5;
        }
        if word_start {
            score += 3;
        }
        score -= (idx - gap_start) as i32;
        indices.push(idx);
        last_match = Some(idx);
        cursor = idx + 1;
    }
    Some((score, indices))
}

fn best_in_fields(fields: &[&str], token: &str, weight: i32) -> Option<i32> {
    fields
        .iter()
        .filter_map(|field| fuzzy_match(token, field).map(|(score, _)| score * weight))
        .max()
}

fn title_fields(details: &EffectiveDetails, title: &str) -> Vec<String> {
    let mut out = vec![title.to_string()];
    if !details.sort_title.eq_ignore_ascii_case(title) {
        out.push(details.sort_title.clone());
    }
    out
}

/// Scores how well `query` matches `game` under `scope`. Tokens are AND-ed; each token may
/// match any field allowed by the scope.
pub fn score_game(game: &GameEntity, query: &str, scope: SearchScope) -> Option<i32> {
    let tokens: Vec<&str> = query.split_whitespace().collect();
    if tokens.is_empty() {
        return Some(0);
    }
    let details = EffectiveDetails::of(game);
    let title = title_fields(&details, &game.title);
    let mut total = 0i32;
    for token in tokens {
        let score = match scope {
            SearchScope::Title => {
                let fields: Vec<&str> = title.iter().map(String::as_str).collect();
                best_in_fields(&fields, token, 3)
            }
            SearchScope::Tags => {
                let mut values: Vec<&str> = details.tags.iter().map(String::as_str).collect();
                values.extend(game.metadata.collections.iter().map(String::as_str));
                best_in_fields(&values, token, 2)
            }
            SearchScope::Developer => {
                let values: Vec<&str> = details.developers.iter().map(String::as_str).collect();
                best_in_fields(&values, token, 2)
            }
            SearchScope::Genre => {
                let values: Vec<&str> = details.genres.iter().map(String::as_str).collect();
                best_in_fields(&values, token, 2)
            }
            SearchScope::Publisher => {
                let values: Vec<&str> = details.publishers.iter().map(String::as_str).collect();
                best_in_fields(&values, token, 2)
            }
            SearchScope::All => {
                let mut best = {
                    let fields: Vec<&str> = title.iter().map(String::as_str).collect();
                    best_in_fields(&fields, token, 3)
                };
                let devs: Vec<&str> = details.developers.iter().map(String::as_str).collect();
                let pubs: Vec<&str> = details.publishers.iter().map(String::as_str).collect();
                let genres: Vec<&str> = details.genres.iter().map(String::as_str).collect();
                let mut tags: Vec<&str> = details.tags.iter().map(String::as_str).collect();
                tags.extend(game.metadata.collections.iter().map(String::as_str));
                for (fields, weight) in [
                    (devs.as_slice(), 2),
                    (pubs.as_slice(), 2),
                    (genres.as_slice(), 2),
                    (tags.as_slice(), 1),
                ] {
                    if let Some(s) = best_in_fields(fields, token, weight) {
                        best = Some(best.map_or(s, |current| current.max(s)));
                    }
                }
                best
            }
        };
        total += score?;
    }
    Some(total)
}

/// Character indices in `title` to highlight for `query` (fuzzy tokens, deduplicated).
pub fn title_highlight_indices(title: &str, query: &str) -> Vec<usize> {
    let mut indices: Vec<usize> = Vec::new();
    for token in query.split_whitespace() {
        if let Some((_, matched)) = fuzzy_match(token, title) {
            indices.extend(matched);
        }
    }
    indices.sort_unstable();
    indices.dedup();
    indices
}

/// Splits `text` into `(run, matched)` fragments for visible search highlighting.
pub fn highlight_runs(text: &str, indices: &[usize]) -> Vec<(String, bool)> {
    if indices.is_empty() || text.is_empty() {
        return vec![(text.to_string(), false)];
    }
    let mut runs: Vec<(String, bool)> = Vec::new();
    let mut current = String::new();
    let mut current_matched = false;
    for (idx, ch) in text.chars().enumerate() {
        let matched = indices.binary_search(&idx).is_ok();
        if !current.is_empty() && matched != current_matched {
            runs.push((std::mem::take(&mut current), current_matched));
        }
        current_matched = matched;
        current.push(ch);
    }
    if !current.is_empty() {
        runs.push((current, current_matched));
    }
    runs
}

/// Adds a query to a most-recent-first list, deduplicating case-insensitively.
pub fn push_recent(recents: &mut Vec<String>, query: &str, max: usize) {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return;
    }
    recents.retain(|entry| !entry.eq_ignore_ascii_case(trimmed));
    recents.insert(0, trimmed.to_string());
    recents.truncate(max);
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapis_domain::{CanonicalId, GameState};

    fn game(title: &str) -> GameEntity {
        let mut g = GameEntity::new(CanonicalId::steam(0), title);
        g.state = GameState::Catalog;
        g
    }

    #[test]
    fn fuzzy_matches_subsequences_and_prefers_word_starts() {
        let (score, idx) = fuzzy_match("hk", "Hollow Knight").unwrap_or((-1, Vec::new()));
        assert_eq!(idx, vec![0, 7]);
        assert!(score > 0);
        assert!(fuzzy_match("xyz", "Hollow Knight").is_none());
        assert!(fuzzy_match("  ", "anything").is_none());
        // Out-of-order characters do not match.
        assert!(fuzzy_match("ko", "Hollow Knight").is_none());
    }

    #[test]
    fn scopes_restrict_fields_and_require_all_tokens() {
        let mut g = game("Hollow Knight");
        g.metadata.developers = vec!["Team Cherry".into()];
        g.metadata.genres = vec!["Metroidvania".into()];
        g.metadata.tags = vec!["Indie".into()];
        assert!(score_game(&g, "hkn", SearchScope::Title).is_some());
        assert!(score_game(&g, "cherry", SearchScope::Title).is_none());
        assert!(score_game(&g, "cherry", SearchScope::Developer).is_some());
        assert!(score_game(&g, "indie", SearchScope::Tags).is_some());
        assert!(score_game(&g, "hollow indie", SearchScope::All).is_some());
        assert!(score_game(&g, "hollow cherry", SearchScope::All).is_some());
        assert!(score_game(&g, "hollow metroid", SearchScope::Title).is_none());
    }

    #[test]
    fn highlight_runs_mark_fuzzy_positions() {
        let idx = title_highlight_indices("Hollow Knight", "hkn");
        assert_eq!(idx, vec![0, 7, 8]);
        let runs = highlight_runs("Hollow Knight", &idx);
        assert_eq!(
            runs,
            vec![
                ("H".to_string(), true),
                ("ollow ".to_string(), false),
                ("Kn".to_string(), true),
                ("ight".to_string(), false),
            ]
        );
        assert_eq!(
            highlight_runs("Plain", &[]),
            vec![("Plain".to_string(), false)]
        );
    }

    #[test]
    fn recent_queries_dedupe_and_cap() {
        let mut recents = vec!["hades".to_string()];
        push_recent(&mut recents, "Hades", 4);
        push_recent(&mut recents, "  ", 4);
        push_recent(&mut recents, "celeste", 4);
        assert_eq!(recents, vec!["celeste".to_string(), "Hades".to_string()]);
        assert_eq!(SearchScope::from_pref("tags"), SearchScope::Tags);
        assert_eq!(SearchScope::from_pref("nope"), SearchScope::All);
    }
}
