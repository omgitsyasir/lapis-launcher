//! Release notes as plain lines: GitHub's Markdown without its marks.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Heading(String),
    Point(String),
    Words(String),
}

/// `[name](address)` as its name, and no asterisks or backticks.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let link = rest[open..].find("](").and_then(|middle| {
            let end = rest[open + middle..].find(')')?;
            Some((open + middle, open + middle + end))
        });
        let Some((middle, end)) = link else { break };
        out += &rest[..open];
        out += &rest[open + 1..middle];
        rest = &rest[end + 1..];
    }
    out += rest;
    out.replace("**", "").replace("__", "").replace('`', "")
}

pub fn lines(notes: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    for raw in notes.lines().map(str::trim) {
        let rule = raw.len() > 2 && raw.chars().all(|c| matches!(c, '-' | '*' | '_'));
        if raw.is_empty() || rule || raw.starts_with("<!--") {
            continue;
        }
        let point = ["- ", "* ", "+ "]
            .iter()
            .find_map(|mark| raw.strip_prefix(mark));
        lines.push(if raw.starts_with('#') {
            Line::Heading(plain(raw.trim_start_matches('#').trim()))
        } else if let Some(point) = point {
            Line::Point(plain(point.trim()))
        } else {
            Line::Words(plain(raw))
        });
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_loses_its_marks() {
        let notes =
            "## New\n\n- **Faster** `start`\n* See [the page](https://x.test/a) now\n---\nBye";
        assert_eq!(
            lines(notes),
            [
                Line::Heading("New".into()),
                Line::Point("Faster start".into()),
                Line::Point("See the page now".into()),
                Line::Words("Bye".into()),
            ]
        );
    }

    #[test]
    fn a_lone_bracket_is_left_alone() {
        assert_eq!(lines("a [b] c [d"), [Line::Words("a [b] c [d".into())]);
    }
}
