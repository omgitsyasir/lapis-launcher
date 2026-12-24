//! Store tags as the GPUI launcher draws them: an emoji and a colour of their own.

use rune::{Color, El, row, text};

use super::emoji::emoji;
use crate::theme::*;

/// Tags that name a genre; every other one is a theme or a mood.
const GENRES: [&str; 18] = [
    "Action",
    "Adventure",
    "RPG",
    "Strategy",
    "Simulation",
    "Casual",
    "Puzzle",
    "Platformer",
    "Racing",
    "Sports",
    "Shooter",
    "Survival",
    "Roguelike",
    "Indie",
    "Arcade",
    "Fighting",
    "Action-Adventure",
    "Action RPG",
];

pub fn is_genre(name: &str) -> bool {
    GENRES.iter().any(|g| g.eq_ignore_ascii_case(name))
}

fn colour(name: &str) -> Color {
    const PALETTE: [(u8, u8, u8); 12] = [
        (96, 165, 250),
        (52, 211, 153),
        (251, 191, 36),
        (244, 114, 182),
        (167, 139, 250),
        (34, 211, 238),
        (251, 113, 133),
        (163, 230, 53),
        (249, 115, 22),
        (45, 212, 191),
        (232, 121, 249),
        (147, 197, 253),
    ];
    let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    let (r, g, b) = PALETTE[(hash % PALETTE.len() as u64) as usize];
    rgb(r, g, b)
}

/// `count` is how many games carry the tag, shown when there is something to count.
pub fn chip(name: &str, count: Option<usize>, on: bool) -> El {
    let tint = colour(name);
    let mut chip = row()
        .h(34.0)
        .px(12.0)
        .gap(8.0)
        .radius(9.0)
        .center_y()
        .fill(tint.alpha(if on { 0.28 } else { 0.08 }))
        .border(1.0, tint.alpha(if on { 0.9 } else { 0.28 }))
        .child(text(emoji(name)).font(BODY))
        .child(text(name.to_string()).font(STRONG).color(tint));
    if let Some(count) = count {
        chip = chip.child(text(format!("({count})")).font(LABEL).color(muted()));
    }
    chip
}
