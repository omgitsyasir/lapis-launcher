//! What the store tells of a game before it is in the library: trailers, screenshots, the long
//! description, achievements and DLC.

use lapis_launcher_core::GameDetails;
use rune::{Color, El, SurfaceFit, col, el, row, text};

use crate::areas::launch::unfold;
use crate::icons;
use crate::state::State;
use crate::system;
use crate::theme::*;
use crate::views::controls::*;
use crate::views::widgets::picture;

const SHOTS: usize = 6;
const LISTED: usize = 30;

/// The addresses of every picture the preview shows.
pub fn pictures(details: &GameDetails) -> Vec<String> {
    let shots = details.screenshots.iter().take(SHOTS);
    shots.map(|s| s.thumb.clone()).collect()
}

fn heading(words: &str) -> El {
    text(words.to_string()).font(STRONG).color(ink())
}

fn trailers(s: &State, details: &GameDetails, width: f32) -> Option<El> {
    if details.trailers.is_empty() {
        return None;
    }
    let theatre = &s.theatre;
    let mut part = col().w_full().gap(10.0).child(heading("Trailers"));
    if let Some(player) = &theatre.picture {
        let screen = el()
            .key("look-screen")
            .size(width, width * 9.0 / 16.0)
            .clip_rounded(12.0)
            .fill(Color::BLACK);
        part = part.child(
            screen.child(
                el().size(width, width * 9.0 / 16.0)
                    .video(player, SurfaceFit::Fit),
            ),
        );
    }
    let mut line = row().w_full().gap(8.0).flex_wrap();
    if theatre.picture.is_some() {
        let (glyph, label) = if theatre.playing {
            (&icons::PAUSE, "Pause")
        } else {
            (&icons::PLAY, "Resume")
        };
        line = line.child(
            button("look-toggle", glyph, label).on_press(|s: &mut State| s.theatre.toggle()),
        );
    }
    for (at, trailer) in details.trailers.iter().take(4).enumerate() {
        let here = trailer.hls.clone().or_else(|| trailer.mp4.clone());
        let Some(url) = here.clone().or_else(|| trailer.webm.clone()) else {
            continue;
        };
        let label = if theatre.loading && theatre.trailer == at {
            "Opening…".to_string()
        } else {
            format!("Trailer {}", at + 1)
        };
        line = line.child(
            button(&format!("look-trailer-{at}"), &icons::FILM, &label)
                .help(trailer.name.clone())
                .on_press(move |s: &mut State| {
                    if here.is_some() {
                        s.theatre.start(at, &url);
                    } else {
                        system::open_url(&url);
                    }
                }),
        );
    }
    part = part.child(line);
    let failed = theatre.failed.as_ref();
    Some(part.children(failed.map(|why| note(format!("Trailer unavailable: {why}")))))
}

fn screenshots(s: &State, details: &GameDetails, width: f32) -> Option<El> {
    if details.screenshots.is_empty() {
        return None;
    }
    let each = (width - 20.0) / 3.0;
    let mut grid = row().w_full().gap(10.0).flex_wrap();
    for (at, shot) in details.screenshots.iter().take(SHOTS).enumerate() {
        let full = shot.full.clone();
        let tile = match s.areas.get.pictures.of(Some(&shot.thumb)) {
            Some(pixels) => picture(pixels),
            None => el().fill(veil(0.04)),
        };
        grid = grid.child(
            tile.key(format!("look-shot-{at}"))
                .role("button")
                .label(format!("Open screenshot {} in the browser", at + 1))
                .focusable(true)
                .size(each, each * 215.0 / 460.0)
                .radius(8.0)
                .on_press(move |_: &mut State| system::open_url(&full)),
        );
    }
    Some(
        col()
            .w_full()
            .gap(10.0)
            .child(heading("Screenshots"))
            .child(grid),
    )
}

/// The store's own text can come with markup, which means nothing here.
pub fn plain(words: &str) -> Vec<String> {
    let broken = ["<br>", "<br/>", "<br />", "</p>", "</li>", "</h1>", "</h2>"];
    let words = broken
        .iter()
        .fold(words.to_string(), |words, tag| words.replace(tag, "\n"));
    let (mut clean, mut inside) = (String::new(), false);
    let mut left = words.chars().peekable();
    while let Some(c) = left.next() {
        let tag = |c: &char| c.is_ascii_alphabetic() || *c == '/';
        match c {
            '<' if left.peek().is_some_and(tag) => inside = true,
            '>' if inside => inside = false,
            c if !inside => clean.push(c),
            _ => {}
        }
    }
    let marks = [
        ("&nbsp;", " "),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&amp;", "&"),
    ];
    let clean = marks
        .iter()
        .fold(clean, |c, (from, to)| c.replace(from, to));
    let lines = clean.lines().map(str::trim).filter(|l| !l.is_empty());
    lines.map(str::to_string).collect()
}

fn listing(names: Vec<(String, String)>) -> El {
    let rest = names.len().saturating_sub(LISTED);
    let mut list = col().w_full().gap(8.0);
    for (name, more) in names.into_iter().take(LISTED) {
        let mut line = col()
            .w_full()
            .gap(2.0)
            .child(text(name).font(BODY).color(ink()).wrap());
        if !more.is_empty() {
            line = line.child(text(more).font(LABEL).color(muted()).wrap());
        }
        list = list.child(line);
    }
    if rest > 0 {
        list = list.child(note(format!("and {rest} more")));
    }
    list
}

pub fn all(s: &State, details: &GameDetails, width: f32) -> Vec<El> {
    let mut parts: Vec<El> = Vec::new();
    parts.extend(trailers(s, details, width));
    parts.extend(screenshots(s, details, width));
    let about = details.about.as_deref().map(plain).unwrap_or_default();
    if !about.is_empty() {
        parts.push(unfold(s, "look.about", "Full description", || {
            about.iter().fold(col().w_full().gap(9.0), |list, line| {
                list.child(text(line.clone()).font(BODY.lh(21.0)).color(ink()).wrap())
            })
        }));
    }
    if !details.achievements.is_empty() {
        let title = format!("Achievements ({})", details.achievements.len());
        parts.push(unfold(s, "look.achievements", &title, || {
            let lines = details.achievements.iter().map(|a| {
                let more = if a.hidden {
                    "Hidden until you unlock it".to_string()
                } else {
                    a.description.clone().unwrap_or_default()
                };
                (a.name.clone(), more)
            });
            listing(lines.collect())
        }));
    }
    if !details.dlc.is_empty() {
        let title = format!("DLC ({})", details.dlc.len());
        parts.push(unfold(s, "look.dlc", &title, || {
            let lines = details.dlc.iter();
            let lines = lines.map(|d| (d.name.clone(), d.release_date.clone().unwrap_or_default()));
            listing(lines.collect())
        }));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn markup_is_left_out() {
        let lines = plain("<h2>About</h2><p>Fight &amp; win<br>now</p>");
        assert_eq!(lines, ["About", "Fight & win", "now"]);
        assert_eq!(plain("2 < 3 players"), ["2 < 3 players"]);
    }

    #[test]
    fn escaped_marks_are_not_undone_twice() {
        assert_eq!(plain("a &amp;lt; b"), ["a &lt; b"]);
    }
}
