//! Shelves that fill themselves, and under them the saved filters and recent searches.

use rune::{El, icon, row, text};

use super::PAD;
use crate::areas::library::{choose, memo};
use crate::icons;
use crate::logic::shelves::SmartShelf;
use crate::state::State;
use crate::theme::*;

/// Tags beyond these are in the filter panel.
const TAGS: usize = 20;

fn pill(key: String, name: &str, note: Option<usize>, on: bool) -> El {
    let mut pill = row()
        .key(key)
        .role("button")
        .label(name.to_string())
        .focusable(true)
        .h(28.0)
        .px(11.0)
        .gap(6.0)
        .radius(8.0)
        .center()
        .fill(if on { blue().alpha(0.16) } else { veil(0.03) })
        .hover(veil(0.06))
        .press_scale(0.96)
        .child(
            text(name.to_string())
                .font(LABEL)
                .color(if on { blue() } else { muted() }),
        );
    if let Some(note) = note {
        pill = pill.child(text(note.to_string()).font(LABEL).color(muted().alpha(0.6)));
    }
    pill
}

pub fn view(s: &State) -> El {
    let now = &s.areas.library.shelf;
    let index = memo::index(s);
    let mut line = row().px(PAD).py(9.0).gap(6.0).center_y();
    for (at, shelf) in SmartShelf::BUILTIN.iter().enumerate() {
        line = line.child(
            pill(format!("shelf-{at}"), &shelf.label(), None, now == shelf)
                .on_press(move |s: &mut State| choose::shelf(s, shelf.clone())),
        );
    }
    for (tag, count) in index.tags().iter().take(TAGS) {
        let shelf = SmartShelf::Tag(tag.clone());
        line = line.child(
            pill(format!("shelf-tag-{tag}"), tag, Some(*count), *now == shelf)
                .on_press(move |s: &mut State| choose::shelf(s, shelf.clone())),
        );
    }
    row().key("shelves").w_full().scroll_x().child(line)
}

/// Saved filters, and what was searched for before while the field is empty.
pub fn kept(s: &State) -> El {
    let saved = &s.ui.library_saved_filters;
    let recents = &s.ui.library_search_recents;
    let searching = !s.query.text.trim().is_empty();
    if saved.is_empty() && (recents.is_empty() || searching) {
        return row();
    }
    let mut line = row().px(PAD).gap(6.0).center_y();
    if !saved.is_empty() {
        line = line.child(text("Saved").font(LABEL).color(muted()));
    }
    for filter in saved {
        let (id, gone) = (filter.id.clone(), filter.id.clone());
        line = line.child(
            pill(format!("saved-{}", filter.id), &filter.name, None, false)
                .on_press(move |s: &mut State| choose::apply_filter(s, &id))
                .child(
                    row()
                        .key("drop")
                        .role("button")
                        .label(format!("Remove the saved filter {}", filter.name))
                        .size(16.0, 16.0)
                        .center()
                        .on_press(move |s: &mut State| choose::drop_filter(s, &gone))
                        .child(icon(&icons::CLOSE, 9.0).color(muted())),
                ),
        );
    }
    if !recents.is_empty() && !searching {
        line = line.child(text("Recent searches").font(LABEL).color(muted()));
        for (at, words) in recents.iter().enumerate() {
            let again = words.clone();
            line = line.child(
                pill(format!("recent-search-{at}"), words, None, false)
                    .on_press(move |s: &mut State| choose::search_for(s, &again)),
            );
        }
        line = line.child(
            pill("recent-forget".into(), "Forget these", None, false)
                .on_press(choose::forget_searches),
        );
    }
    row()
        .key("library-kept")
        .w_full()
        .py(3.0)
        .scroll_x()
        .child(line)
}
