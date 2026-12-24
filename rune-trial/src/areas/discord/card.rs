//! A profile card that looks like Discord's.

use rune::{Color, El, col, el, icon, row, text};

use crate::data::Game;
use crate::icons;
use crate::logic::discord_activity::{Art, PreviewImage, PreviewOutput};
use crate::state::State;
use crate::theme::*;
use crate::views::widgets::{fill, picture};

const WIDTH: f32 = 312.0;
const LARGE: f32 = 76.0;

// Discord's own dark colours, whatever theme Lapis wears.
const CARD: Color = hex(0x232428);
const BOX: Color = hex(0x2b2d31);
const PRESS: Color = hex(0x4e5058);
const INK: Color = hex(0xf2f3f5);
const DIM: Color = hex(0xb5bac1);
const ONLINE: Color = hex(0x23a55a);
const BLURPLE: Color = hex(0x5865f2);

/// The size of an uploaded image or artwork, said in words below the card.
fn caption(what: &str, image: &PreviewImage) -> String {
    let source = match image.art {
        Some(Art::Cover) => "the game's cover".to_owned(),
        Some(Art::Hero) => "the game's banner".to_owned(),
        Some(Art::Icon) => "the game's icon".to_owned(),
        Some(Art::Logo) => "the game's logo".to_owned(),
        None => format!("the uploaded image “{}”", image.value),
    };
    match &image.text {
        Some(text) => format!("{what}: {source}, with “{text}” on hover."),
        None => format!("{what}: {source}."),
    }
}

pub fn captions(out: &PreviewOutput) -> Vec<String> {
    let mut lines = vec![caption("Large picture", &out.large_image)];
    lines.extend(out.small_image.as_ref().map(|i| caption("Badge", i)));
    lines
}

fn clock(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    match hours {
        0 => format!("{minutes}:{seconds:02} elapsed"),
        _ => format!("{hours}:{minutes:02}:{seconds:02} elapsed"),
    }
}

fn gem(s: &State, size: f32) -> El {
    el().size(size, size)
        .pixels_fit(&s.gem, rune::SurfaceFit::Fit)
}

fn initials(title: &str) -> String {
    let words = title.split_whitespace();
    let firsts = words.filter_map(|word| word.chars().next());
    firsts.take(2).collect::<String>().to_uppercase()
}

fn artwork(game: Option<&Game>, art: Art, title: &str) -> El {
    let frame = el().size(LARGE, LARGE).radius(8.0).clip_rounded(8.0);
    let Some(game) = game else {
        return frame
            .gradient(BLURPLE, hex(0x3b2f7a))
            .center()
            .child(text(initials(title)).font(TITLE).color(INK));
    };
    let shown = match art {
        Art::Cover | Art::Icon => &game.art.poster,
        Art::Hero => &game.art.hero,
        Art::Logo => match &game.art.logo {
            Some((logo, _)) => {
                return frame.fill(PRESS).center().child(
                    el().size(64.0, 64.0)
                        .pixels_fit(logo, rune::SurfaceFit::Fit),
                );
            }
            None => &game.art.card,
        },
    };
    frame.child(fill(
        el().pixels_fit(shown, rune::SurfaceFit::Fill).radius(8.0),
    ))
}

fn badge(s: &State, image: &PreviewImage) -> El {
    let glyph = match image.value.as_str() {
        "lapis" => gem(s, 18.0),
        "device" => icon(&icons::DEVICE, 15.0).color(INK),
        "platform-steam" => icon(&icons::STEAM, 15.0).color(INK),
        _ => icon(&icons::CONTROLLER, 15.0).color(INK),
    };
    el().pin(None, None, Some(-6.0), Some(-6.0))
        .size(28.0, 28.0)
        .radius(14.0)
        .fill(CARD)
        .border(3.0, BOX)
        .center()
        .child(glyph)
}

fn pictures(s: &State, out: &PreviewOutput) -> El {
    let game = s.areas.discord.preview.game.and_then(|at| s.games.get(at));
    let large = match out.large_image.art {
        Some(art) => artwork(game, art, &out.activity_name),
        None => el()
            .size(LARGE, LARGE)
            .radius(8.0)
            .fill(CARD)
            .center()
            .child(gem(s, 54.0)),
    };
    let frame = el().size(LARGE, LARGE).child(large);
    match &out.small_image {
        Some(small) => frame.child(badge(s, small)),
        None => frame,
    }
}

fn facts(out: &PreviewOutput) -> El {
    let link = |part: &str| out.clickable.contains(&part);
    let line = |words: &str, part: &str| {
        let line = text(words.to_owned()).font(LABEL).truncate();
        line.color(if link(part) { hex(0x00a8fc) } else { DIM })
    };
    let mut facts = col().grow(1.0).shrink().gap(3.0).child(
        text(out.activity_name.clone())
            .font(STRONG)
            .color(INK)
            .truncate(),
    );
    if let Some(details) = &out.details {
        facts = facts.child(line(details, "title"));
    }
    let state = match (&out.state, out.party) {
        (Some(state), Some((size, max))) => Some(format!("{state} ({size} of {max})")),
        (None, Some((size, max))) => Some(format!("In a party ({size} of {max})")),
        (state, None) => state.clone(),
    };
    if let Some(state) = state {
        facts = facts.child(line(&state, "line2"));
    }
    if let Some(seconds) = out.timer_seconds {
        facts = facts.child(text(clock(seconds)).font(LABEL).color(ONLINE));
    }
    facts
}

fn activity(s: &State, out: &PreviewOutput) -> El {
    let shell = col()
        .w_full()
        .padding(12.0)
        .gap(12.0)
        .radius(10.0)
        .fill(BOX);
    if let Some(reason) = &out.hidden_reason {
        return shell
            .child(text("Nothing is shown").font(STRONG).color(INK))
            .child(text(reason.clone()).font(LABEL.lh(18.0)).color(DIM).wrap());
    }
    let mut shell = shell.child(text("Playing").font(LABEL).color(DIM)).child(
        row()
            .w_full()
            .gap(14.0)
            .center_y()
            .child(pictures(s, out))
            .child(facts(out)),
    );
    for button in &out.buttons {
        shell = shell.child(
            row()
                .w_full()
                .h(32.0)
                .px(10.0)
                .radius(6.0)
                .center()
                .fill(PRESS)
                .child(text(button.label.clone()).font(LABEL).color(INK).truncate()),
        );
    }
    shell
}

/// How the same person looks in a server's member list.
fn member(s: &State, name: &str, out: &PreviewOutput) -> El {
    let mut words = col()
        .grow(1.0)
        .shrink()
        .gap(2.0)
        .child(text(name.to_owned()).font(STRONG).color(INK).truncate());
    if out.hidden_reason.is_none() {
        let line = text(out.member_line.clone());
        words = words.child(line.font(LABEL).color(DIM).truncate());
    }
    col()
        .w_full()
        .gap(7.0)
        .child(text("In the member list").font(LABEL).color(DIM))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(face(s, 32.0, BOX))
                .child(words),
        )
}

fn face(s: &State, size: f32, around: Color) -> El {
    let dot = (size * 0.3).max(11.0);
    el().size(size, size)
        .radius(size / 2.0)
        .fill(hex(0x0b1020))
        .center()
        .child(gem(s, size * 0.56))
        .child(
            el().pin(None, None, Some(-1.0), Some(-1.0))
                .size(dot, dot)
                .radius(dot / 2.0)
                .fill(ONLINE)
                .border(2.5, around),
        )
}

pub fn view(s: &State) -> El {
    let store = &s.areas.discord;
    let out = &store.preview.out;
    let name = store.player.as_deref().unwrap_or("You");
    let banner = match store.preview.game.and_then(|at| s.games.get(at)) {
        Some(game) => picture(&game.art.hero).w_full().h(84.0),
        None => el().w_full().h(84.0).gradient(BLURPLE, hex(0x3b2f7a)),
    };
    let body = col()
        .w_full()
        .px(14.0)
        .pt(0.0)
        .pb(16.0)
        .gap(12.0)
        .child(
            row().mt(-34.0).child(
                el().size(76.0, 76.0)
                    .radius(38.0)
                    .fill(CARD)
                    .center()
                    .child(face(s, 66.0, CARD)),
            ),
        )
        .child(text(name.to_owned()).font(HEADING).color(INK).truncate())
        .child(activity(s, out))
        .child(member(s, name, out));
    col()
        .w(WIDTH)
        .radius(14.0)
        .clip_rounded(14.0)
        .fill(CARD)
        .border(1.0, edge())
        .child(banner)
        .child(body)
}
