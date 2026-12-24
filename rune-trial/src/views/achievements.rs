//! A game's achievements, which of them are unlocked, and its recent play sessions.

use rune::{Color, El, col, el, icon, row, spacer, text};

use super::controls::{button, chip, dialog_card, field, note};
use super::widgets::*;
use crate::data::Game;
use crate::icons;
use crate::records::{Achievement, Records, Which};
use crate::state::State;
use crate::theme::*;

const GAP: f32 = 12.0;
const CARD_W: f32 = 380.0;
const QUERY: &str = "launch.achievements.query";
/// Folded out, the whole list shows; a game can have thousands.
const ALL: &str = "launch.achievements.all";
const FIRST: usize = 60;

fn tier(rarity: f32) -> (&'static str, Color) {
    match rarity {
        r if r < 5.0 => ("Very rare", rgb(251, 191, 36)),
        r if r < 20.0 => ("Rare", rgb(167, 139, 250)),
        r if r < 50.0 => ("Uncommon", blue()),
        _ => ("Common", muted()),
    }
}

/// Hidden ones keep their secret until they are unlocked.
fn secret(item: &Achievement) -> bool {
    item.hidden && !item.unlocked
}

fn fits(item: &Achievement, which: Which, needle: &str) -> bool {
    let kind = match which {
        Which::All => true,
        Which::Unlocked => item.unlocked,
        Which::Locked => !item.unlocked,
        Which::Hidden => item.hidden,
    };
    let has = |words: &str| words.to_lowercase().contains(needle);
    // Searching must not give a hidden description away.
    kind && (needle.is_empty() || has(&item.name) || (!secret(item) && has(&item.description)))
}

fn art(item: &Achievement, side: f32) -> El {
    let frame = el().size(side, side).radius(10.0);
    match &item.icon {
        Some(pixels) => frame
            .clip_rounded(10.0)
            .child(picture(pixels).size(side, side)),
        None => frame
            .center()
            .fill(surface())
            .child(icon(&icons::STAR, side * 0.4).color(muted())),
    }
}

fn description(item: &Achievement) -> String {
    if secret(item) {
        "Hidden until you unlock it".into()
    } else {
        item.description.clone()
    }
}

fn rarity(item: &Achievement) -> Option<El> {
    let share = item.rarity?;
    let (label, tint) = tier(share);
    let words = text(format!("{label}  ·  {share:.1}% of players"));
    Some(words.font(LABEL).color(tint))
}

fn progress(item: &Achievement) -> Option<El> {
    if item.unlocked {
        let at = item.unlocked_at.as_deref();
        let words = at.map_or("Unlocked".into(), |at| format!("Unlocked {at}"));
        return Some(text(words).font(LABEL).color(green()));
    }
    let (now, all) = item.steps?;
    let words = text(format!("{now} of {all}"));
    Some(words.font(LABEL).color(ink()))
}

fn card(place: usize, item: &Achievement, width: f32) -> El {
    let picture = art(item, 52.0);
    let words = col()
        .grow(1.0)
        .shrink()
        .gap(5.0)
        .child(text(item.name.clone()).font(STRONG).color(ink()).truncate())
        .child(text(description(item)).font(LABEL).color(muted()).wrap())
        .children(rarity(item))
        .children(progress(item));
    row()
        .key(format!("achievement-{place}"))
        .role("button")
        .label(item.name.clone())
        .focusable(true)
        .w(width)
        .padding(12.0)
        .gap(12.0)
        .radius(12.0)
        .fill(Color::WHITE.alpha(if item.unlocked { 0.03 } else { 0.01 }))
        .border(
            1.0,
            if item.unlocked {
                green().alpha(0.3)
            } else {
                edge()
            },
        )
        .hover(Color::WHITE.alpha(0.03))
        .on_press(move |s: &mut State| {
            s.records.zoomed = place;
            s.show(zoom);
        })
        .child(if item.unlocked {
            picture
        } else {
            picture.opacity(0.55)
        })
        .child(words)
}

fn zoom(s: &State) -> El {
    let done = button("achievement-done", &icons::CLOSE, "Close")
        .h(38.0)
        .on_press(|s: &mut State| s.close_dialog());
    let Some(item) = s.records.achievements.get(s.records.zoomed) else {
        return dialog_card("Achievement", 360.0, col(), done);
    };
    let body = col()
        .w_full()
        .gap(12.0)
        .items_center()
        .child(art(item, 96.0))
        .child(text(description(item)).font(BODY).color(ink()).wrap())
        .children(rarity(item))
        .children(progress(item));
    dialog_card(&item.name, 400.0, body, done)
}

fn summary(s: &State) -> El {
    let all = s.records.achievements.len();
    let done = s.records.unlocked();
    let share = done as f32 / all.max(1) as f32;
    let words = format!("{done} of {all} unlocked");
    panel()
        .w_full()
        .padding(18.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text(words).font(HEADING).color(ink()))
                .child(spacer())
                .child(
                    text(format!("{:.0}%", (share * 100.0).floor()))
                        .font(STRONG)
                        .color(muted()),
                ),
        )
        .child(
            row()
                .w_full()
                .h(6.0)
                .radius(3.0)
                .fill(edge())
                .child(el().h(6.0).radius(3.0).fill(green()).w_frac(share)),
        )
}

fn tools(s: &State, index: usize) -> El {
    let mut line = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(el().w(260.0).child(field(s, QUERY, "Search achievements")));
    for (which, name) in [
        (Which::All, "All"),
        (Which::Unlocked, "Unlocked"),
        (Which::Locked, "Locked"),
        (Which::Hidden, "Hidden"),
    ] {
        let on = s.records.which == which;
        line = line.child(
            chip(&format!("achievements-{name}"), name, on)
                .on_press(move |s: &mut State| s.records.which = which),
        );
    }
    line.child(crate::areas::launch::refresh_button(s, index))
}

pub fn view(s: &State, index: usize, room: f32) -> El {
    let columns = (((room + GAP) / (CARD_W + GAP)) as usize).max(1);
    let each = (room - GAP * (columns - 1) as f32) / columns as f32;
    let needle = s.form.get(QUERY).trim().to_lowercase();
    let list = s.records.achievements.iter().enumerate();
    let found: Vec<_> = list
        .filter(|(_, item)| fits(item, s.records.which, &needle))
        .collect();
    let most = if s.form.unfolded.contains(ALL) {
        found.len()
    } else {
        FIRST
    };
    let mut grid = row().w_full().flex_wrap().gap(GAP);
    for (shown, (place, item)) in found.iter().take(most).enumerate() {
        grid = grid.child(arrive(card(*place, item, each), shown));
    }
    let mut page = col()
        .w_full()
        .gap(14.0)
        .child(summary(s))
        .child(tools(s, index));
    if found.is_empty() {
        page = page.child(note(if s.records.achievements.is_empty() {
            "No achievements are known for this game. Refresh from the store to look for them."
        } else {
            "None fits. Clear the search or choose another group."
        }));
    }
    page = page.child(grid);
    if found.len() > most {
        let label = format!("Show all {}", found.len());
        let more = button("achievements-all", &icons::DOWN, &label);
        page = page.child(row().child(more.on_press(|s: &mut State| s.form.fold(ALL))));
    }
    page
}

pub fn sessions(game: &Game, records: &Records) -> El {
    let mut card = panel()
        .padding(22.0)
        .gap(8.0)
        .child(text("Recent sessions").font(STRONG).color(ink()));
    if records.sessions.is_empty() {
        card = card.child(text("No sessions recorded.").font(BODY).color(muted()));
    }
    for (place, session) in records.sessions.iter().enumerate() {
        let length = match session.seconds {
            s if s < 60 => format!("{s}s"),
            s if s < 3600 => format!("{}m {:02}s", s / 60, s % 60),
            s => format!("{}h {:02}m", s / 3600, s % 3600 / 60),
        };
        let line = row()
            .key(format!("session-{place}"))
            .w_full()
            .py(8.0)
            .gap(10.0)
            .center_y()
            .child(icon(&icons::CLOCK, 14.0).color(game.art.palette.accent()))
            .child(text(session.started.clone()).font(BODY).color(ink()))
            .child(spacer())
            .child(text(length).font(STRONG).color(ink()));
        card = card.child(arrive(line, place));
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hidden_one_is_not_found_by_what_it_hides() {
        let mut item = Achievement {
            name: "The end".into(),
            description: "Defeat the king".into(),
            hidden: true,
            ..Achievement::default()
        };
        assert!(fits(&item, Which::Hidden, "end"));
        assert!(!fits(&item, Which::All, "king"));
        item.unlocked = true;
        assert!(fits(&item, Which::Unlocked, "king"));
        assert!(!fits(&item, Which::Locked, ""));
    }
}
