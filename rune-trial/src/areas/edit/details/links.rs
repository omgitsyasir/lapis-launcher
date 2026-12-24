//! The player's own links in the details form.

use lapis_domain::GameLink;
use rune::{El, row, text};

use super::super::draft::Refused;
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;
use crate::views::widgets::outline;

fn link_keys(row: usize) -> (String, String) {
    (
        format!("edit.link.{row}.label"),
        format!("edit.link.{row}.url"),
    )
}

pub fn set_links(s: &mut State, links: &[GameLink]) {
    s.form.forget("edit.link.");
    for (i, link) in links.iter().enumerate() {
        let (label, url) = link_keys(i);
        s.form.set(&label, link.label.clone());
        s.form.set(&url, link.url.clone());
    }
    s.areas.edit.details.links = links.len();
}

pub fn links(s: &State) -> Vec<GameLink> {
    let row = |i| {
        let (label, url) = link_keys(i);
        GameLink {
            label: s.form.get(&label).into(),
            url: s.form.get(&url).into(),
        }
    };
    (0..s.areas.edit.details.links).map(row).collect()
}

pub fn link_rows(s: &State) -> El {
    let details = &s.areas.edit.details;
    let mut card = section("Your links").gap(12.0).child(note(
        "Guides, wikis or a mod page. They show on the game's Overview.",
    ));
    for i in 0..details.links {
        let (label, url) = link_keys(i);
        card = card.child(
            row()
                .key(format!("edit-link-{i}"))
                .w_full()
                .gap(10.0)
                .center_y()
                .child(field(s, &label, "Name").w(220.0))
                .child(field(s, &url, "https://").grow(1.0).shrink())
                .child(
                    outline(&format!("edit-link-remove-{i}"), &icons::TRASH, "", muted())
                        .label("Remove this link")
                        .on_press(move |s: &mut State| {
                            let mut left = links(s);
                            left.remove(i);
                            set_links(s, &left);
                        }),
                ),
        );
        if let Some(Refused::Link(at, why)) = details.refused
            && at == i
        {
            card = card.child(text(why).font(LABEL).color(red()));
        }
    }
    let add = button("edit-link-add", &icons::ADD, "Add a link").on_press(|s: &mut State| {
        s.areas.edit.details.links += 1;
    });
    card.child(row().child(add))
}
