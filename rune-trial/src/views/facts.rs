//! The side cards: what the game is, what is installed, where saves live and its DLC.

use rune::{Color, El, Icon, col, icon, row, text};

use super::widgets::*;
use crate::areas::edit::{self, Part};
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::system;
use crate::theme::*;

pub fn line(name: &str, value: impl Into<String>) -> El {
    row()
        .w_full()
        .gap(12.0)
        .child(text(name.to_string()).font(BODY).color(muted()).w(92.0))
        .child(
            text(value.into())
                .font(STRONG)
                .color(ink())
                .grow(1.0)
                .shrink()
                .wrap_anywhere(),
        )
}

fn button(key: &str, glyph: &'static Icon, label: &str) -> El {
    outline(key, glyph, label, ink()).h(32.0)
}

fn link(key: &str, label: &str, url: &str) -> El {
    let url = url.to_string();
    button(key, &icons::EXTERNAL, label).on_press(move |_: &mut State| system::open_url(&url))
}

pub fn card(title: &str, glyph: &'static Icon, tint: Color) -> El {
    panel().padding(18.0).gap(12.0).child(
        row()
            .gap(10.0)
            .center_y()
            .child(icon(glyph, 16.0).color(tint))
            .child(text(title.to_string()).font(STRONG).color(ink())),
    )
}

/// What a scan of the game's folder found, in plain words.
fn variant(kind: &str) -> Option<&'static str> {
    match kind {
        "clean" => Some("Original files"),
        "dlc-unlocker" => Some("With a DLC unlocker"),
        "emulated" => Some("With a store emulator"),
        _ => None,
    }
}

fn about_install(s: &State, index: usize, game: &Game) -> El {
    let (meta, facts) = (&game.meta, &game.meta.facts);
    let probe = s.entity(index).and_then(|e| e.probe.as_ref());
    let entity = s.entity(index);
    let mut lines: Vec<(&str, String)> = vec![
        ("Developer", facts.developers.join(", ")),
        ("Publisher", meta.publisher.clone()),
        ("Released", meta.released.clone()),
        ("Genres", facts.genres.join(", ")),
    ];
    if facts.developers.is_empty() {
        lines[0].1.clone_from(&game.developer);
    }
    if let Some(entity) = entity {
        let status = edit::status_name(entity.user.completion_status);
        lines.push(("Status", status.to_string()));
        if entity.version.is_some() || probe.is_some_and(|p| p.build_id.is_some()) {
            lines.push(("Version", edit::installed_version(entity)));
        }
    }
    let engine = probe
        .and_then(|p| p.engine.clone())
        .or(facts.engine.clone());
    lines.push(("Engine", engine.unwrap_or_default()));
    if let Some(probe) = probe {
        lines.push(("Built for", probe.architecture.clone().unwrap_or_default()));
        let kind = probe.variant.as_ref().and_then(|v| variant(&v.kind));
        lines.push(("Files", kind.unwrap_or_default().into()));
    }
    if let Some(folder) = &meta.install_dir {
        lines.push(("Installed in", folder.display().to_string()));
    }
    let mut info = card("Game info", &icons::INFO, game.art.palette.accent());
    for (name, value) in lines {
        if !value.is_empty() {
            info = info.child(line(name, value));
        }
    }
    let mut buttons = row().w_full().flex_wrap().gap(8.0);
    if let Some(folder) = meta.install_dir.clone() {
        buttons = buttons.child(
            button("open-folder", &icons::FOLDER, "Open folder")
                .on_press(move |_: &mut State| system::open_folder(&folder)),
        );
    }
    if let Some(url) = &meta.store_url {
        buttons = buttons.child(link("open-store", "Store page", url));
    }
    if let Some(url) = &facts.website {
        buttons = buttons.child(link("open-website", "Website", url));
    }
    for (i, own) in meta.links.iter().enumerate() {
        buttons = buttons.child(link(&format!("own-link-{i}"), &own.label, &own.url));
    }
    info.child(buttons)
}

fn recess() -> El {
    col()
        .w_full()
        .padding(12.0)
        .gap(6.0)
        .radius(9.0)
        .fill(veil(0.025))
}

fn saves(game: &Game, tint: Color) -> El {
    let mut saves = card("Save locations", &icons::SAVE, tint);
    for (i, rule) in game.meta.details.saves.iter().enumerate() {
        let place = match &rule.folder {
            Some(folder) => folder.display().to_string(),
            None => format!("{} / {}", rule.root, rule.path),
        };
        let mut block = recess()
            .child(text(place).font(BODY).color(ink()).w_full().wrap_anywhere())
            .child(
                text(format!("Files: {}", rule.pattern))
                    .font(LABEL)
                    .color(muted()),
            );
        if let Some(folder) = rule.folder.clone() {
            block = block.child(
                row().child(
                    button(&format!("open-saves-{i}"), &icons::FOLDER, "Open")
                        .label(format!("Open {}", folder.display()))
                        .on_press(move |s: &mut State| {
                            // The folder only exists once the game has saved.
                            if folder.is_dir() {
                                system::open_folder(&folder);
                            } else {
                                s.toast(
                                    "There are no saves here yet",
                                    folder.display().to_string(),
                                );
                            }
                        }),
                ),
            );
        }
        saves = saves.child(block);
    }
    saves
}

/// The first few by name; all of them have a page of their own.
fn dlc(s: &State, index: usize, game: &Game, tint: Color) -> Option<El> {
    const SHOWN: usize = 5;
    let known = s
        .entity(index)
        .map(|e| e.dlc.as_slice())
        .unwrap_or_default();
    let listed = &game.meta.details.dlc;
    let count = known.len().max(listed.len());
    if count == 0 {
        return None;
    }
    let mut extra = card(&format!("DLC ({count})"), &icons::DOWNLOAD, tint);
    if known.is_empty() {
        for item in listed.iter().take(SHOWN) {
            extra = extra.child(line_of(&item.name, &item.kind, muted()));
        }
    }
    for item in known.iter().take(SHOWN) {
        let (word, tint) = if item.active {
            ("Active", green())
        } else {
            ("Inactive", muted())
        };
        extra = extra.child(line_of(&item.name, word, tint));
    }
    Some(
        extra.child(
            row().child(
                button("dlc-all", &icons::EDIT, "Show and manage all")
                    .on_press(move |s: &mut State| edit::go(s, index, Part::Dlc)),
            ),
        ),
    )
}

fn line_of(name: &str, word: &str, tint: Color) -> El {
    row()
        .w_full()
        .gap(12.0)
        .child(
            text(name.to_string())
                .font(BODY)
                .color(ink())
                .grow(1.0)
                .shrink()
                .wrap(),
        )
        .child(text(word.to_string()).font(LABEL).color(tint))
}

pub fn view(s: &State, index: usize, game: &Game) -> El {
    let tint = game.art.palette.accent();
    let found = s.entity(index).and_then(|e| e.probe.as_ref());
    let found = found.map(|p| p.anti_cheat.as_slice()).unwrap_or_default();
    let mut side = col()
        .w_full()
        .gap(20.0)
        .child(about_install(s, index, game));
    for block in super::traits::view(game, found) {
        side = side.child(block);
    }
    if !game.meta.details.saves.is_empty() {
        side = side.child(saves(game, tint));
    }
    match dlc(s, index, game, tint) {
        Some(extra) => side.child(extra),
        None => side,
    }
}
