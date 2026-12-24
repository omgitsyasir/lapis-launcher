//! Extensions: what is installed in Lapis, what each may touch and whether it is on.

use rune::{Color, El, Icon, ScrollSpec, col, el, icon, row, spacer, text};

use super::badges::pill;
use super::widgets::*;
use crate::extensions::{self, Extension};
use crate::icons;
use crate::state::State;
use crate::system;
use crate::theme::*;

const PAD: f32 = 28.0;
const GAP: f32 = 14.0;
const CARD_W: f32 = 420.0;

/// What a kind of extension is called, its icon and its colour.
fn kind(name: &str) -> (&'static str, &'static Icon, Color) {
    match name {
        "Acquisition" => ("Downloads", &icons::DOWNLOAD, blue()),
        "Overlay" => ("Emulator overlay", &icons::LIBRARY, rgb(167, 139, 250)),
        "Companion" => ("In-game companion", &icons::CONTROLLER, rgb(244, 114, 182)),
        "MetadataProvider" => ("Metadata", &icons::NEWS, rgb(251, 191, 36)),
        "Remote" => ("Cloud sync", &icons::CLOUD, green()),
        _ => ("Service", &icons::EXTENSIONS, rgb(34, 211, 238)),
    }
}

fn access(permission: &str) -> &str {
    match permission {
        "network" => "Uses the network",
        "library" => "Reads your library",
        "gameFiles" => "Changes game files",
        other => other,
    }
}

fn card(extension: &Extension, width: f32, live: bool) -> El {
    let (label, glyph, tint) = kind(&extension.kind);
    let state = if extension.problem.is_some() {
        pill(&icons::INFO, "Needs attention", rgb(251, 113, 133))
    } else if extension.enabled {
        pill(&icons::CHECK, "Enabled", green())
    } else {
        pill(&icons::PAUSE, "Disabled", muted())
    };
    let mut touches = row().w_full().flex_wrap().gap(8.0);
    for permission in &extension.permissions {
        touches = touches.child(
            el().px(9.0)
                .py(4.0)
                .radius(7.0)
                .fill(Color::WHITE.alpha(0.03))
                .child(
                    text(access(permission).to_string())
                        .font(LABEL)
                        .color(muted()),
                ),
        );
    }
    if extension.permissions.is_empty() {
        touches = touches.child(text("No special access").font(LABEL).color(muted()));
    }
    let id = extension.id.clone();
    let mut flip = super::settings::switch(extension.enabled)
        .key(format!("flip-{id}"))
        .role("switch")
        .label(format!("Use {}", extension.name));
    flip = if live {
        flip.focusable(true)
            .on_press(move |s: &mut State| s.flip_extension(&id))
    } else {
        flip.opacity(0.4)
    };
    let mut card = panel()
        .key(extension.id.clone())
        .w(width)
        .padding(18.0)
        .gap(14.0)
        .hover(Color::WHITE.alpha(0.015))
        .child(
            row()
                .w_full()
                .gap(12.0)
                .center_y()
                .child(
                    el().size(44.0, 44.0)
                        .radius(11.0)
                        .center()
                        .fill(tint.alpha(0.14))
                        .child(icon(glyph, 20.0).color(tint)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(5.0)
                        .child(
                            text(extension.name.clone())
                                .font(HEADING)
                                .color(ink())
                                .truncate(),
                        )
                        .child(
                            text(format!("{label}  ·  {}", extension.version))
                                .font(LABEL)
                                .color(muted()),
                        ),
                ),
        )
        .child(touches)
        .child(
            row()
                .w_full()
                .center_y()
                .child(state)
                .child(spacer())
                .child(flip),
        );
    if let Some(problem) = &extension.problem {
        card = card.child(text(problem.clone()).font(BODY).color(muted()).wrap());
    }
    card
}

pub fn view(s: &State, width: f32) -> El {
    let room = width - PAD * 2.0;
    let columns = (((room + GAP) / (CARD_W + GAP)) as usize).max(1);
    let each = (room - GAP * (columns - 1) as f32) / columns as f32;
    let live = s.live.engine.is_some() && s.live.closed.is_none();
    let mut grid = row().w_full().flex_wrap().gap(GAP);
    for (place, extension) in s.extensions.iter().enumerate() {
        grid = grid.child(arrive(card(extension, each, live), place));
    }
    let note = if s.extensions.is_empty() {
        "No installed extensions were found."
    } else {
        "Shared with your Lapis installation. Install and configure them there."
    };
    let folder = row()
        .key("extensions-folder")
        .role("button")
        .label("Open extensions folder")
        .focusable(true)
        .h(34.0)
        .px(13.0)
        .gap(8.0)
        .radius(9.0)
        .center_y()
        .fill(surface())
        .border(1.0, edge())
        .hover(Color::WHITE.alpha(0.05))
        .on_press(|_: &mut State| {
            if let Some(dir) = extensions::data_dir() {
                system::open_folder(&dir.join("extensions"));
            }
        })
        .child(icon(&icons::FOLDER, 14.0).color(ink()))
        .child(text("Open folder").font(STRONG).color(ink()));
    el().key("extensions")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(24.0)
                .gap(18.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(text("Extensions").font(TITLE).color(ink()))
                        .child(spacer())
                        .child(folder),
                )
                .child(text(note).font(BODY).color(muted()))
                .child(grid),
        )
}
