//! Searching and browsing the catalogue.

use lapis_engine::{LibraryCandidate, TagGroup, TagKind};
use rune::{El, col, el, icon, row, spacer, text};

use super::search::{self, QUERY, picture_of};
use super::{empty, trouble};
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::badges::pill;
use crate::views::controls::*;
use crate::views::emoji::emoji;
use crate::views::widgets::{arrive, panel, picture};

const GAP: f32 = 14.0;
const CARD_W: f32 = 270.0;
/// Tags shown of a group until it is folded out.
const FEW: usize = 12;

/// `1.6k`.
fn short(count: u64) -> String {
    match count {
        c if c >= 1_000_000 => format!("{:.1}M", c as f64 / 1e6),
        c if c >= 1_000 => format!("{:.1}k", c as f64 / 1e3),
        c => c.to_string(),
    }
}

fn bar(s: &State) -> El {
    let search = &s.areas.get.search;
    let mut line = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            el().grow(1.0)
                .shrink()
                .child(field_enter(s, QUERY, "Search for a game", |s, _| {
                    search::run(s)
                })),
        )
        .child(
            button("search-go", &icons::SEARCH, "Search")
                .h(38.0)
                .on_press(|s: &mut State| search::run(s)),
        );
    if !search.words.is_empty() {
        line = line.child(
            button("search-clear", &icons::CLOSE, "Clear")
                .h(38.0)
                .on_press(|s: &mut State| search::clear(s)),
        );
    }
    line
}

fn group(s: &State, group: &TagGroup) -> El {
    let key = format!("get.tags.{}", group.id);
    let all = s.form.unfolded.contains(&key);
    let shown = if all { group.tags.len() } else { FEW };
    let mut chips = row().w_full().flex_wrap().gap(7.0);
    for tag in group.tags.iter().take(shown) {
        let on = s.areas.get.search.tag.as_ref() == Some(&tag.id);
        let mut name = format!("{}  {}", emoji(&tag.name), tag.name);
        if let Some(count) = tag.game_count {
            name += &format!("  {}", short(count));
        }
        let id = tag.id.clone();
        chips = chips.child(
            chip(&format!("tag-{id}"), &name, on)
                .label(tag.name.clone())
                .on_press(move |s: &mut State| search::browse(s, &id)),
        );
    }
    if group.tags.len() > FEW {
        let name = if all { "Fewer" } else { "More…" };
        chips = chips.child(
            chip(&format!("more-{}", group.id), name, false)
                .on_press(move |s: &mut State| s.form.fold(&key)),
        );
    }
    let name = match group.kind {
        _ if !group.title.is_empty() => group.title.as_str(),
        TagKind::Mood => "Moods",
        TagKind::Genre => "Genres",
        TagKind::Other => "Tags",
    };
    col()
        .w_full()
        .gap(8.0)
        .child(text(name.to_string()).font(LABEL).color(muted()))
        .child(chips)
}

fn card(s: &State, found: &LibraryCandidate, width: f32) -> El {
    let game = &found.candidate;
    let height = width * 215.0 / 460.0;
    let art = picture_of(found);
    let art = match s.areas.get.pictures.of(art.as_ref()) {
        Some(pixels) => picture(pixels).size(width, height),
        None => el()
            .size(width, height)
            .center()
            .fill(veil(0.04))
            .child(icon(&icons::LIBRARY, 26.0).color(muted())),
    };
    let mut facts: Vec<String> = game
        .release_year
        .map(|y| y.to_string())
        .into_iter()
        .collect();
    facts.extend(game.tags.iter().take(2).cloned());
    let mut foot = row()
        .w_full()
        .center_y()
        .child(
            text(game.canonical_id.to_string())
                .font(LABEL)
                .color(muted())
                .truncate(),
        )
        .child(spacer());
    if found.in_library.is_some() {
        foot = foot.child(pill(&icons::CHECK, "In library", green()));
    }
    let look = found.clone();
    panel()
        .key(format!("found-{}", game.canonical_id))
        .role("button")
        .label(format!("Look at {}", game.title))
        .focusable(true)
        .w(width)
        .clip_soft(0.0)
        .hover(veil(0.04))
        .press_scale(0.98)
        .on_press(move |s: &mut State| search::look(s, look.clone()))
        .child(art.radius(12.0))
        .child(
            col()
                .w_full()
                .padding(13.0)
                .gap(8.0)
                .child(
                    text(game.title.clone())
                        .font(STRONG)
                        .color(ink())
                        .truncate(),
                )
                .child(
                    text(facts.join("  ·  "))
                        .font(LABEL)
                        .color(muted())
                        .truncate(),
                )
                .child(foot.h(28.0)),
        )
}

fn grid(s: &State, room: f32) -> El {
    let columns = (((room + GAP) / (CARD_W + GAP)) as usize).max(1);
    let each = (room - GAP * (columns - 1) as f32) / columns as f32;
    let mut grid = row().w_full().flex_wrap().gap(GAP);
    for (place, found) in s.areas.get.search.results.iter().enumerate() {
        grid = grid.child(arrive(card(s, found, each - 0.5), place));
    }
    grid
}

fn nobody() -> El {
    empty(
        "No catalogue to search",
        "Searching needs a metadata extension, such as the Steam one. Turn one on in \
         Extensions, then try again. Games on this computer can be added without it.",
    )
    .child(
        row()
            .gap(8.0)
            .child(
                button("search-extensions", &icons::EXTENSIONS, "Open Extensions")
                    .on_press(|s: &mut State| s.visit(Page::Extensions)),
            )
            .child(
                button("search-again", &icons::REFRESH, "Try again")
                    .on_press(|s: &mut State| search::enter(s)),
            ),
    )
}

pub fn view(s: &State, room: f32) -> El {
    let search = &s.areas.get.search;
    let mut body = col().w_full().gap(16.0).child(bar(s));
    if search.providers.len() > 1 {
        let now = search.provider.as_ref().unwrap_or(&search.providers[0]);
        let names: Vec<(&str, &str)> = search
            .providers
            .iter()
            .map(|p| (p.as_str(), p.as_str()))
            .collect();
        body = body.child(choice("provider", &names, now, search::choose_provider));
    }
    if search.nobody {
        return body.child(nobody());
    }
    if let Some(error) = &search.error {
        body = body
            .child(trouble(format!("The catalogue did not answer. {error}")))
            .child(
                button("search-retry", &icons::REFRESH, "Try again").on_press(|s: &mut State| {
                    if s.form.filled(QUERY).is_some() {
                        search::run(s);
                    } else {
                        search::tags(s);
                    }
                }),
            );
    }
    if search.words.is_empty() {
        for tags in search.groups.iter().filter(|g| !g.tags.is_empty()) {
            body = body.child(group(s, tags));
        }
    }
    let line = if search.busy {
        "Searching…".to_string()
    } else if search.tags_busy {
        "Reading the tags…".to_string()
    } else if search.words.is_empty() {
        String::new()
    } else {
        match search.results.len() {
            0 if search.error.is_some() => String::new(),
            0 => format!(
                "Nothing found for “{}”. Try fewer words, or add it from its folder.",
                search.words
            ),
            1 => format!("1 game for “{}”", search.words),
            n => format!("{n} games for “{}”", search.words),
        }
    };
    if !line.is_empty() {
        body = body.child(note(line));
    }
    body.child(grid(s, room))
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_are_short() {
        assert_eq!(super::short(492), "492");
        assert_eq!(super::short(1625), "1.6k");
        assert_eq!(super::short(2_400_000), "2.4M");
    }
}
