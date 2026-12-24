//! The Artwork part: the five pictures a game wears, each from the store or the player's own.

use lapis_domain::{GameEntity, MediaOverride};
use lapis_engine::{ArtworkKind, MediaOverrideInput, UserDetailsInput};
use lapis_launcher_core::error::engine_error;
use rune::{El, SurfaceFit, col, row, text};

use super::pictures;
use super::{change, fresh, keep, picker};
use crate::icons;
use crate::logic::user_details::{is_web_url, user_details_input};
use crate::media::cache;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Slot {
    #[default]
    Cover,
    Background,
    Header,
    Logo,
    Icon,
}

impl Slot {
    pub const ALL: [Slot; 5] = [
        Slot::Cover,
        Slot::Background,
        Slot::Header,
        Slot::Logo,
        Slot::Icon,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Slot::Cover => "Cover",
            Slot::Background => "Banner",
            Slot::Header => "Wide card",
            Slot::Logo => "Logo",
            Slot::Icon => "Icon",
        }
    }

    fn help(self) -> &'static str {
        match self {
            Slot::Cover => "The tall poster in the library.",
            Slot::Background => "The wide picture at the top of the game's page.",
            Slot::Header => "The wide card on Home and in lists.",
            Slot::Logo => "Lies over the banner. Best with a clear background.",
            Slot::Icon => "The small square, also used by Discord.",
        }
    }

    pub fn kind(self) -> ArtworkKind {
        match self {
            Slot::Cover => ArtworkKind::Poster,
            Slot::Background => ArtworkKind::Hero,
            Slot::Header => ArtworkKind::Header,
            Slot::Logo => ArtworkKind::Logo,
            Slot::Icon => ArtworkKind::Icon,
        }
    }

    pub fn own(self, game: &GameEntity) -> Option<&MediaOverride> {
        let user = &game.user;
        match self {
            Slot::Cover => &user.cover,
            Slot::Background => &user.background,
            Slot::Header => &user.header,
            Slot::Logo => &user.logo,
            Slot::Icon => &user.icon,
        }
        .as_ref()
    }

    pub fn shown(self, game: &GameEntity) -> Option<String> {
        let now = &game.effective;
        let image = match self {
            Slot::Cover => &now.cover,
            Slot::Background => &now.background,
            Slot::Header => &now.header,
            Slot::Logo => &now.logo,
            Slot::Icon => &now.icon,
        };
        image.as_ref().and_then(pictures::source)
    }

    fn put(self, details: &mut UserDetailsInput, input: Option<MediaOverrideInput>) {
        *match self {
            Slot::Cover => &mut details.cover,
            Slot::Background => &mut details.background,
            Slot::Header => &mut details.header,
            Slot::Logo => &mut details.logo,
            Slot::Icon => &mut details.icon,
        } = input;
    }
}

pub fn enter(s: &mut State, game: usize) {
    let Some(entity) = s.entity(game) else { return };
    let shown: Vec<String> = Slot::ALL
        .iter()
        .filter_map(|slot| slot.shown(entity))
        .collect();
    pictures::want(s, shown);
}

/// What a typed or picked source is to the engine. Quotes come along when a path is copied
/// from Explorer.
pub fn input(source: &str) -> MediaOverrideInput {
    let source = source.trim().trim_matches('"');
    if is_web_url(source) {
        MediaOverrideInput::Url { url: source.into() }
    } else {
        MediaOverrideInput::File {
            source: source.into(),
        }
    }
}

/// Why this cannot be used as a picture. Blocks: it reads the file or downloads it.
pub fn refusal(source: &str) -> Option<String> {
    let source = source.trim().trim_matches('"');
    let Some(bytes) = cache::read(source) else {
        return Some(if is_web_url(source) {
            "The picture could not be downloaded. Check the address and your connection.".into()
        } else {
            format!("There is no file to read at {source}")
        });
    };
    let known = image::load_from_memory(&bytes).is_ok();
    (!known).then(|| "That is not a picture Lapis can show. Use a PNG, JPEG or WebP.".into())
}

/// Puts a picture in the slot, or with `None` goes back to the store's.
pub fn set(s: &mut State, game: usize, slot: Slot, source: Option<String>) {
    change(
        s,
        game,
        "artwork",
        move |b, id| async move {
            if let Some(source) = source.clone() {
                let checked = tokio::task::spawn_blocking(move || refusal(&source)).await;
                if let Ok(Some(why)) = checked {
                    return Err(engine_error("artwork.unreadable", why));
                }
            }
            let mut details = user_details_input(&fresh(&b, id).await?);
            slot.put(&mut details, source.as_deref().map(input));
            b.set_user_details(id, details).await
        },
        move |s, open, answer| match answer {
            Ok(saved) => {
                keep(s, saved);
                if let Some(game) = open {
                    enter(s, game);
                }
                s.areas.edit.picker.problem = None;
                s.close_dialog();
                s.toast(format!("{} changed", slot.name()), "");
                s.reload_library();
            }
            // Said in the dialog when that is where it was asked.
            Err(why) if s.dialog.is_some() => s.areas.edit.picker.problem = Some(why),
            Err(why) => s.toast_bad("The picture was not changed", why),
        },
    );
}

fn status(own: Option<&MediaOverride>, shown: bool) -> String {
    match own {
        Some(MediaOverride::Remote { url }) => format!("Yours, from {url}"),
        Some(MediaOverride::Local { .. }) => "Yours, kept with your library".into(),
        None if shown => "From the store".into(),
        None => "The store has none".into(),
    }
}

fn card(s: &State, game: usize, entity: &GameEntity, slot: Slot, width: f32) -> El {
    let shown = slot.shown(entity);
    let own = slot.own(entity);
    let busy = s.areas.edit.is_busy("artwork", &s.areas.edit.game);
    let fit = match slot {
        Slot::Background | Slot::Header => SurfaceFit::Fill,
        _ => SurfaceFit::Fit,
    };
    let inner = width - 32.0;
    let mut buttons = row().w_full().gap(8.0).flex_wrap();
    if busy {
        buttons = buttons.h(36.0).center_y().child(note("Saving…"));
    } else {
        buttons = buttons.child(
            button(&format!("art-{}", slot.name()), &icons::EDIT, "Change…")
                .on_press(move |s: &mut State| picker::open(s, game, slot)),
        );
        if own.is_some() {
            buttons = buttons.child(
                button(
                    &format!("art-reset-{}", slot.name()),
                    &icons::REFRESH,
                    "Use the store's",
                )
                .on_press(move |s: &mut State| set(s, game, slot, None)),
            );
        }
    }
    crate::views::widgets::panel()
        .key(format!("slot-{}", slot.name()))
        .w(width)
        .padding(16.0)
        .gap(12.0)
        .child(pictures::show(s, shown.as_deref(), inner, 150.0, fit))
        .child(
            col()
                .w_full()
                .gap(5.0)
                .child(text(slot.name()).font(STRONG).color(ink()))
                .child(note(slot.help()))
                .child(
                    text(status(own, shown.is_some()))
                        .font(LABEL)
                        .color(if own.is_some() { blue() } else { muted() })
                        .truncate(),
                ),
        )
        .child(buttons)
}

pub fn view(s: &State, game: usize, entity: &GameEntity, room: f32) -> El {
    let columns = ((room + 18.0) / 318.0).floor().clamp(1.0, 5.0);
    let width = ((room - 18.0 * (columns - 1.0)) / columns).floor();
    let mut grid = row().w_full().gap(18.0).flex_wrap();
    for slot in Slot::ALL {
        grid = grid.child(card(s, game, entity, slot, width));
    }
    col()
        .w_full()
        .gap(16.0)
        .child(note(
            "Pictures of your own go over the store's. Refreshing the game's details never \
             replaces them.",
        ))
        .child(grid)
}
