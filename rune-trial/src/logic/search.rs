//! Fuzzy library search, scopes, and visible match highlighting helpers.

use serde::{Deserialize, Serialize};

use super::facts::Facts;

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
    /// All scopes in menu display order.
    pub const ALL: &'static [Self] = &[
        Self::All,
        Self::Title,
        Self::Tags,
        Self::Developer,
        Self::Genre,
        Self::Publisher,
    ];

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
    // The word as written beats the same letters picked out from left to right.
    let whole = hay.windows(needle.len()).enumerate().filter(|(_, run)| {
        run.iter()
            .zip(&needle)
            .all(|(have, want)| fold_char(*have) == *want)
    });
    let starts = |at: usize| at == 0 || !hay[at - 1].is_alphanumeric();
    if let Some((at, _)) = whole.max_by_key(|(at, _)| (starts(*at), std::cmp::Reverse(*at))) {
        let run = needle.len() as i32;
        let score = run + (run - 1) * 5 + if starts(at) { 3 } else { 0 };
        return Some((score, (at..at + needle.len()).collect()));
    }
    // So few letters fit almost anything unless they are initials or a word's beginning.
    let short = needle.len() <= 3;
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
        if short && !consecutive && !word_start {
            return None;
        }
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

/// The best score among the titles. Letters scattered so far apart that the gaps outweigh
/// them are no match: otherwise three letters find half the library.
fn best_title(titles: &[&String], token: &str) -> Option<i32> {
    let scores = titles.iter().filter_map(|title| fuzzy_match(token, title));
    let best = scores.map(|(score, _)| score).max()?;
    (best > 0).then_some(best * 3)
}

/// The score of `needle`, already folded, where it stands unbroken in `field`. Nothing shows
/// why a tag or a studio fits, so scattered letters do not count there.
fn written_in(field: &str, needle: &[char]) -> Option<i32> {
    let run = needle.len() as i32;
    let mut before = None;
    let mut best = None;
    for (at, first) in field.char_indices() {
        let starts = !before.replace(first).is_some_and(char::is_alphanumeric);
        if best.is_some() && !starts {
            continue;
        }
        let mut have = field[at..].chars().map(fold_char);
        if needle.iter().all(|want| have.next() == Some(*want)) {
            if starts {
                return Some(run + (run - 1) * 5 + 3);
            }
            best = Some(run + (run - 1) * 5);
        }
    }
    best
}

fn best_written(fields: &[String], needle: &[char], weight: i32) -> Option<i32> {
    let scores = fields.iter().filter_map(|field| written_in(field, needle));
    scores.max().map(|score| score * weight)
}

/// How well a game fits every word of `query`; `None` when a word fits nothing.
pub fn score_game(facts: &Facts, query: &str, scope: SearchScope) -> Option<i32> {
    let mut titles = vec![&facts.title];
    titles.extend(&facts.sort_title);
    let mut total = 0;
    for token in query.split_whitespace() {
        let needle: Vec<char> = token.chars().map(fold_char).collect();
        let title = || best_title(&titles, token);
        let tags = |weight| best_written(&facts.tags, &needle, weight);
        let developers = || best_written(&facts.developers, &needle, 2);
        let publishers = || best_written(&facts.publishers, &needle, 2);
        let genres = || best_written(&facts.genres, &needle, 2);
        total += match scope {
            SearchScope::Title => title(),
            SearchScope::Tags => tags(2),
            SearchScope::Developer => developers(),
            SearchScope::Genre => genres(),
            SearchScope::Publisher => publishers(),
            SearchScope::All => [title(), developers(), publishers(), genres(), tags(1)]
                .into_iter()
                .flatten()
                .max(),
        }?;
    }
    Some(total)
}

/// Character indices in `title` to highlight for `query` (fuzzy tokens, deduplicated).
pub fn title_highlight_indices(title: &str, query: &str) -> Vec<usize> {
    let mut indices: Vec<usize> = Vec::new();
    for token in query.split_whitespace() {
        if let Some((score, matched)) = fuzzy_match(token, title)
            && score > 0
        {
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
    use lapis_domain::{CanonicalId, GameEntity, GameState};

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
    fn a_whole_word_is_marked_and_scattered_letters_do_not_count() {
        assert_eq!(
            title_highlight_indices("Grinding Ring", "ring"),
            [9, 10, 11, 12]
        );
        let far = Facts::of(&game("A very long name with letters far apart indeed"));
        assert!(score_game(&far, "avd", SearchScope::Title).is_none());
        assert!(score_game(&far, "letters", SearchScope::Title).is_some());
    }

    #[test]
    fn scopes_restrict_fields_and_require_all_tokens() {
        let mut g = game("Hollow Knight");
        g.metadata.developers = vec!["Team Cherry".into()];
        g.metadata.genres = vec!["Metroidvania".into()];
        g.metadata.tags = vec!["Indie".into()];
        let g = Facts::of(&g);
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

    #[test]
    fn a_few_letters_need_to_belong_together() {
        assert!(fuzzy_match("the", "Third Person").is_none());
        assert!(fuzzy_match("the", "Order of the Sinking Star").is_some());
        assert!(fuzzy_match("gta", "Grand Theft Auto").is_some());
    }

    #[test]
    fn a_tag_or_studio_must_hold_the_word_itself() {
        let word = |w: &str| w.chars().collect::<Vec<_>>();
        assert!(written_in("Dark Fantasy", &word("fan")) > written_in("Profane", &word("fan")));
        assert!(written_in("Strategy RPG", &word("star")).is_none());
        assert!(written_in("Éclair", &word("éc")).is_some());
    }
}
