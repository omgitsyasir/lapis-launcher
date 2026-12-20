//! Attributes of a run: what the launcher starts a game with.

use std::collections::BTreeMap;

/// The only key the launcher sends, and the only value it sends for it.
const PRIVATE_KEY: &str = "private";
const PRIVATE_ON: &str = "true";

/// What a launch may carry: `private: "true"` and nothing else. Never `private: "false"`;
/// a run that is not private simply has no attributes.
pub fn launch_attributes(requested: BTreeMap<String, String>) -> BTreeMap<String, String> {
    requested
        .into_iter()
        .filter(|(key, value)| key == PRIVATE_KEY && value == PRIVATE_ON)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn only_private_true_is_sent() {
        let sent = launch_attributes(map(&[("private", "true"), ("other", "x")]));
        assert_eq!(sent, map(&[("private", "true")]));
    }

    #[test]
    fn private_false_sends_nothing() {
        assert!(launch_attributes(map(&[("private", "false")])).is_empty());
        assert!(launch_attributes(BTreeMap::new()).is_empty());
    }
}
