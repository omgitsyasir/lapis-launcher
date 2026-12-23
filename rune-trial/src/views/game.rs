//! One game's page: backdrop, landscape capsule, actions, facts and tabs.

use rune::{Color, El, ScrollSpec, Spring, Transition, col, el, row, spacer, text};

use super::widgets::*;
use crate::art::CARD;
use crate::data::Game;
use crate::icons;
use crate::state::{State, Tab};
use crate::theme::*;

const PAD: f32 = 28.0;

pub fn view(s: &State, index: usize, width: f32, height: f32) -> El {
    let Some(game) = s.games.get(index) else {
        return el();
    };
    let room = width - PAD * 2.0;
    let ratio = CARD.1 as f32 / CARD.0 as f32;
    // The capsule scales with the window, bounded so the tabs stay in view.
    let capsule = (room * 0.32)
        .min((height - 320.0) / ratio)
        .clamp(340.0, 640.0);
    col()
        .key(format!("game-{index}"))
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(header(s, game, index, capsule))
        .child(tabs(s, game))
        .child(body(s, game, room, height))
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(8.0)
                .gap(16.0)
                .child(text("More from your library").font(HEADING).color(TEXT))
                .child(super::home::shelf(s, room)),
        )
}

fn header(s: &State, game: &Game, index: usize, capsule: f32) -> El {
    let p = game.art.palette;
    let favourite = s.favourites.contains(&game.id);
    let art = picture(&game.art.card)
        .key("capsule")
        .size(capsule, capsule * CARD.1 as f32 / CARD.0 as f32)
        .radius(14.0)
        .border(1.0, Color::WHITE.alpha(0.1))
        .shadow(20.0, 60.0, p.accent().alpha(0.35))
        .matched(format!("{}-{}", s.flight, game.id));
    let (glyph, label) = if game.installed {
        (&icons::PLAY, "Play")
    } else {
        (&icons::DOWNLOAD, "Install")
    };
    let main = action("primary", glyph, label, p)
        .on_press(move |s: &mut State, tx: &mut rune::Tx| s.play(index, tx));
    let size = game
        .size_gb
        .map_or_else(|| "–".into(), |gb| format!("{gb:.1} GB"));
    let status = if game.installed {
        status_dot(GREEN, format!("Installed · {size}"))
    } else {
        status_dot(MUTED, "Not installed".into())
    };
    let last = game.days_ago.map_or_else(
        || "Never".into(),
        |d| match d {
            0 => "Today".into(),
            d => format!("{d}d ago"),
        },
    );
    let facts = col()
        .grow(1.0)
        .shrink()
        .gap(16.0)
        .justify_center()
        .child(title_art(game, capsule, capsule * 0.27))
        .child(text(game.developer.clone()).font(BODY).color(MUTED))
        .child(row().gap(10.0).center_y().child(main).child(status))
        .child(super::badges::all(&game.meta, s.drive))
        .child(
            row()
                .gap(34.0)
                .child(stat("PLAYTIME", game.played().replace(" played", "")))
                .child(stat("LAST PLAYED", last))
                .child(stat("ON DISK", size)),
        );
    let tint = if favourite { p.accent() } else { MUTED };
    let top = row()
        .w_full()
        .gap(10.0)
        .child(
            outline("back", &icons::BACK, "Library", p.accent()).on_press(|s: &mut State| s.back()),
        )
        .child(spacer())
        .child(
            outline("favourite", &icons::STAR, "Favorite", tint)
                .on_press(move |s: &mut State| s.toggle_favourite(index)),
        );
    el().w_full()
        .child(
            fill(picture(&game.art.hero))
                .opacity(0.55)
                .transition(Transition::opacity().combined(Transition::scale(1.06)))
                .transition_motion(Spring::new(0.7, 0.0), Spring::new(0.3, 0.0)),
        )
        .child(fill(el()).linear_gradient(
            std::f32::consts::PI,
            [(0.0, BG.alpha(0.15)), (0.6, BG.alpha(0.7)), (1.0, BG)],
        ))
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(18.0)
                .gap(20.0)
                .child(top)
                .child(row().w_full().gap(26.0).child(art).child(facts)),
        )
}

fn tabs(s: &State, game: &Game) -> El {
    let p = game.art.palette;
    let mut bar = row().w_full().px(PAD).gap(24.0);
    for (tab, key, label) in [
        (Tab::Overview, "tab-overview", "Overview"),
        (Tab::Media, "tab-media", "Trailers & screenshots"),
        (Tab::Activity, "tab-activity", "Activity"),
    ] {
        let on = s.tab == tab;
        let mut line = el().w_full().h(2.0).radius(1.0);
        if on {
            line = line.fill(p.accent());
        }
        bar = bar.child(
            col()
                .key(key)
                .role("tab")
                .label(label)
                .focusable(true)
                .gap(9.0)
                .on_press(move |s: &mut State| s.tab = tab)
                .child(
                    text(label)
                        .font(STRONG)
                        .color(if on { TEXT } else { MUTED }),
                )
                .child(line),
        );
    }
    col()
        .w_full()
        .child(bar)
        .child(el().w_full().h(1.0).fill(LINE))
}

/// Wide windows show the description and the week side by side under Overview.
fn body(s: &State, game: &Game, room: f32, height: f32) -> El {
    let about = || {
        let mut card = panel().padding(22.0).gap(12.0).child(
            text(game.genres.clone())
                .font(LABEL)
                .color(game.art.palette.accent()),
        );
        for line in game.description.lines().filter(|l| !l.trim().is_empty()) {
            card = card.child(
                text(line.to_string())
                    .font(BODY.lh(23.0))
                    .color(TEXT)
                    .max_w(720.0)
                    .wrap(),
            );
        }
        card
    };
    let week = || {
        panel()
            .padding(22.0)
            .gap(16.0)
            .child(text("Last 7 days").font(STRONG).color(TEXT))
            .child(week_chart(&game.week, game.art.palette, 140.0))
    };
    let (key, page) = match s.tab {
        Tab::Overview if room >= 1250.0 => (
            "overview",
            row()
                .gap(20.0)
                .child(about().grow(1.0).shrink())
                .child(week().w(room * 0.38)),
        ),
        Tab::Overview => ("overview", about()),
        Tab::Media => ("media", super::media::view(s, game, room, height)),
        Tab::Activity => ("activity", week()),
    };
    col().w_full().px(PAD).py(20.0).child(
        page.key(key)
            .w_full()
            .transition(Transition::offset(0.0, 12.0).combined(Transition::opacity()))
            .transition_motion(Spring::new(0.4, 0.1), Spring::new(0.01, 0.0)),
    )
}
