//! The side cards: what is installed, where saves live and the game's extra content.

use rune::{Color, El, col, icon, row, text};

use super::widgets::*;
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::system;
use crate::theme::*;

fn line(name: &'static str, value: String) -> El {
    row()
        .w_full()
        .gap(12.0)
        .child(text(name).font(BODY).color(muted()).w(92.0))
        .child(
            text(value)
                .font(STRONG)
                .color(ink())
                .grow(1.0)
                .shrink()
                .wrap(),
        )
}

fn button(key: String, glyph: &'static rune::Icon, label: &str) -> El {
    row()
        .key(key)
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(32.0)
        .px(12.0)
        .gap(8.0)
        .radius(8.0)
        .center_y()
        .fill(surface())
        .border(1.0, edge())
        .hover(Color::WHITE.alpha(0.05))
        .press_scale(0.97)
        .child(icon(glyph, 14.0).color(ink()))
        .child(text(label.to_string()).font(STRONG).color(ink()))
}

fn card(title: &'static str, glyph: &'static rune::Icon, tint: Color) -> El {
    panel().padding(18.0).gap(12.0).child(
        row()
            .gap(10.0)
            .center_y()
            .child(icon(glyph, 16.0).color(tint))
            .child(text(title).font(STRONG).color(ink())),
    )
}

fn about_install(game: &Game) -> El {
    let meta = &game.meta;
    let tint = game.art.palette.accent();
    let mut info = card("Game info", &icons::INFO, tint);
    for (name, value) in [
        ("Developer", game.developer.clone()),
        ("Publisher", meta.publisher.clone()),
        ("Released", meta.released.clone()),
    ] {
        if !value.is_empty() {
            info = info.child(line(name, value));
        }
    }
    let mut buttons = row().w_full().flex_wrap().gap(8.0);
    if let Some(folder) = &meta.install_dir {
        info = info.child(line("Installed in", folder.display().to_string()));
        let folder = folder.clone();
        buttons = buttons.child(
            button("open-folder".into(), &icons::FOLDER, "Open folder")
                .on_press(move |_: &mut State| system::open_folder(&folder)),
        );
    }
    if let Some(url) = &meta.store_url {
        let url = url.clone();
        buttons = buttons.child(
            button("open-store".into(), &icons::EXTERNAL, "Store page")
                .on_press(move |_: &mut State| system::open_url(&url)),
        );
    }
    info.child(buttons)
}

fn recess() -> El {
    col()
        .w_full()
        .padding(12.0)
        .gap(6.0)
        .radius(9.0)
        .fill(Color::WHITE.alpha(0.025))
}

pub fn view(game: &Game) -> El {
    let details = &game.meta.details;
    let tint = game.art.palette.accent();
    let mut side = col().w_full().gap(20.0).child(about_install(game));
    if !details.saves.is_empty() {
        let mut saves = card("Save locations", &icons::SAVE, tint);
        for rule in &details.saves {
            saves = saves.child(
                recess()
                    .child(text(rule.root.clone()).font(LABEL).color(tint))
                    .child(text(rule.path.clone()).font(BODY).color(ink()).wrap())
                    .child(text(rule.pattern.clone()).font(LABEL).color(muted())),
            );
        }
        side = side.child(saves);
    }
    if !details.dlc.is_empty() {
        let mut extra = card("Downloadable content", &icons::DOWNLOAD, tint);
        for dlc in details.dlc.iter().take(8) {
            extra = extra.child(
                recess()
                    .child(text(dlc.name.clone()).font(STRONG).color(ink()).wrap())
                    .child(text(dlc.kind.clone()).font(LABEL).color(muted())),
            );
        }
        side = side.child(extra);
    }
    side
}
