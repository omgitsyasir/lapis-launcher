//! A device code is the daemon's code or invite link plus a launcher-level marker: `D-<code>`,
//! or `kind=device` on the link. The daemon invite itself is unchanged. The marker keeps the two
//! pairing flows apart: the friend flow refuses a marked code, the device flow refuses a plain one.

use lapis_engine::EngineError;

use crate::library_edit::error;

/// The prefix of a device code as the launcher shows it: `D-<daemon code>`.
const CODE_MARK: &str = "D-";
/// The query parameter of a device invite link.
const URI_MARK: &str = "kind=device";

pub fn mark_code(code: &str) -> String {
    format!("{CODE_MARK}{code}")
}

pub fn mark_uri(uri: &str) -> String {
    let join = if uri.contains('?') { '&' } else { '?' };
    format!("{uri}{join}{URI_MARK}")
}

fn split_uri(uri: &str) -> Option<(&str, Vec<&str>)> {
    let (base, query) = uri.split_once('?')?;
    Some((base, query.split('&').collect()))
}

/// Whether the text is a device code or a device invite link.
pub fn is_device_code(input: &str) -> bool {
    let text = input.trim();
    is_prefixed(text) || split_uri(text).is_some_and(|(_, query)| query.contains(&URI_MARK))
}

/// The daemon's own code or link inside a device code; `None` if it is not one.
pub fn unmark(input: &str) -> Option<String> {
    let text = input.trim();
    if is_prefixed(text) {
        return text.get(CODE_MARK.len()..).map(str::to_owned);
    }
    let (base, query) = split_uri(text)?;
    if !query.contains(&URI_MARK) {
        return None;
    }
    let kept: Vec<&str> = query.into_iter().filter(|p| *p != URI_MARK).collect();
    Some(if kept.is_empty() {
        base.to_owned()
    } else {
        format!("{base}?{}", kept.join("&"))
    })
}

fn is_prefixed(text: &str) -> bool {
    text.get(..CODE_MARK.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(CODE_MARK))
}

pub fn not_a_device_code() -> EngineError {
    error(
        "p2p.notADeviceCode",
        "This is a friend code. To add a friend, use the Friends view.",
    )
}

pub fn device_code() -> EngineError {
    error(
        "p2p.deviceCode",
        "This code links your own device; open Settings > Devices.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_code_is_marked_and_unmarked_for_codes_and_links() {
        assert_eq!(mark_code("K7Q2-9XPM"), "D-K7Q2-9XPM");
        assert_eq!(unmark(" D-K7Q2-9XPM ").as_deref(), Some("K7Q2-9XPM"));
        assert_eq!(unmark("d-k7q2-9xpm").as_deref(), Some("k7q2-9xpm"));
        assert_eq!(unmark("K7Q2-9XPM"), None);
        let uri = mark_uri("lapis://pair?v=1&id=x");
        assert_eq!(uri, "lapis://pair?v=1&id=x&kind=device");
        assert_eq!(unmark(&uri).as_deref(), Some("lapis://pair?v=1&id=x"));
        assert_eq!(mark_uri("lapis://pair"), "lapis://pair?kind=device");
        assert_eq!(
            unmark("lapis://pair?kind=device").as_deref(),
            Some("lapis://pair")
        );
        assert!(is_device_code(&uri) && is_device_code("D-ABCD-EFGH"));
        for friend in [
            "K7Q2-9XPM",
            "lapis://pair?v=1&id=x",
            "lapis://pair?kind=devices",
            "",
        ] {
            assert!(!is_device_code(friend), "{friend}");
            assert_eq!(unmark(friend), None, "{friend}");
        }
    }
}
