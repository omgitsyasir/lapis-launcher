//! A folder or program dragged onto the window becomes a game to add; on the Extensions
//! page a package becomes one to install.

use rune::{El, col, el, icon, text};

use super::{add, ext};
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::widgets::{fill, panel};

/// Makes the whole window take files.
pub fn catch(root: El) -> El {
    root.on_drop_files(|s: &mut State, paths: &[std::path::PathBuf], _| {
        s.areas.get.dragging = false;
        let Some(path) = paths.first().cloned() else {
            return;
        };
        if s.page == Page::Extensions {
            return ext::review_path(s, path);
        }
        if paths.len() > 1 {
            s.toast("One game at a time", "The first of them is being looked at");
        }
        add::look(s, path);
        s.visit(Page::Add);
    })
    .on_drop_hover(|s: &mut State, over, _| s.areas.get.dragging = over)
}

pub fn hint(s: &State) -> Option<El> {
    if !s.areas.get.dragging {
        return None;
    }
    let (title, detail) = if s.page == Page::Extensions {
        ("Drop to install", "An extension's .zip or its folder")
    } else {
        (
            "Drop to add a game",
            "Its folder, or the program that starts it",
        )
    };
    let card = panel()
        .padding(30.0)
        .gap(10.0)
        .center_y()
        .fill(elevated())
        .border(1.5, blue())
        .child(icon(&icons::ADD, 30.0).color(blue()))
        .child(text(title).font(HEADING).color(ink()))
        .child(text(detail).font(BODY).color(muted()));
    Some(
        fill(el())
            .key("drop-hint")
            .fill(rune::Color::BLACK.alpha(0.55))
            .child(col().w_full().h_full().center().child(card)),
    )
}
