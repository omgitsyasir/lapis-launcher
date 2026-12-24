//! One screenshot over the whole window: zoom, move, step through, save a copy.

use std::path::Path;

use image::imageops::FilterType;
use rune::{
    Color, Drag, El, FileDialogOptions, Icon, Key, KeyEvent, Phase, Pixels, Spring, SurfaceFit,
    Transition, Tx, WheelEvent, col, el, row, spacer, text,
};

use crate::icons;
use crate::logic::user_details::is_web_url;
use crate::media::cache;
use crate::state::{Page, State};
use crate::system;
use crate::theme::*;
use crate::views::widgets::{fill, outline, picture};

const CLOSEST: f32 = 4.0;
/// Sharp on any screen, without keeping a camera's whole resolution.
const LARGEST: (u32, u32) = (2560, 1440);

#[derive(Default)]
pub struct Store {
    at: usize,
    zoom: f32,
    moved: (f32, f32),
    /// Where the picture was when the drag began.
    held: (f32, f32),
    full: Option<(String, Option<Pixels>)>,
}

fn game(s: &State) -> Option<&crate::data::Game> {
    match s.page {
        Page::Game(index) => s.games.get(index),
        _ => None,
    }
}

fn count(s: &State) -> usize {
    game(s).map_or(0, |g| g.meta.full_shots.len())
}

fn read(source: &str) -> Option<Pixels> {
    let img = image::load_from_memory(&cache::read(source)?).ok()?;
    let img = if img.width() > LARGEST.0 || img.height() > LARGEST.1 {
        img.resize(LARGEST.0, LARGEST.1, FilterType::CatmullRom)
    } else {
        img
    };
    let img = img.into_rgba8();
    let (w, h) = img.dimensions();
    Some(Pixels::from_rgba(w, h, img.into_raw()))
}

/// Opens the screenshot at `at` of the game on the page.
pub fn open(s: &mut State, at: usize) {
    let Some(source) = game(s).and_then(|g| g.meta.full_shots.get(at).cloned()) else {
        return;
    };
    s.areas.edit.light = Store {
        at,
        zoom: 1.0,
        ..Store::default()
    };
    s.show(view);
    let wanted = source.clone();
    s.aside(
        move || read(&source),
        move |s, pixels| {
            // Only for the one still looked at.
            let now = game(s).and_then(|g| g.meta.full_shots.get(s.areas.edit.light.at));
            if now == Some(&wanted) {
                s.areas.edit.light.full = Some((wanted, pixels));
            }
        },
    );
}

fn step(s: &mut State, later: bool) {
    let count = count(s).max(1);
    let by = if later { 1 } else { count - 1 };
    open(s, (s.areas.edit.light.at + by) % count);
}

fn zoom(s: &mut State, by: f32) {
    let light = &mut s.areas.edit.light;
    light.zoom = (light.zoom * by).clamp(1.0, CLOSEST);
    if light.zoom == 1.0 {
        light.moved = (0.0, 0.0);
    }
}

/// Moves a close picture with the pointer, never past its own edges.
fn drag(s: &mut State, drag: &mut Drag) {
    let light = &mut s.areas.edit.light;
    if drag.phase == Phase::Down {
        light.held = light.moved;
    }
    let far = |size: f32| size * (light.zoom - 1.0) / 2.0;
    let (x, y) = (light.held.0 + drag.dx, light.held.1 + drag.dy);
    light.moved = (
        x.clamp(-far(drag.w), far(drag.w)),
        y.clamp(-far(drag.h), far(drag.h)),
    );
}

fn key(s: &mut State, event: &KeyEvent) -> bool {
    match event.key {
        Key::Left => step(s, false),
        Key::Right => step(s, true),
        Key::Text(ref typed) if matches!(typed.as_str(), "+" | "=") => zoom(s, 1.4),
        Key::Text(ref typed) if typed == "-" => zoom(s, 1.0 / 1.4),
        _ => return false,
    }
    true
}

/// A name Windows takes, with the ending the picture has.
fn file_name(title: &str, at: usize, source: &str) -> String {
    let title: String = title
        .chars()
        .filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c))
        .collect();
    let path = source.split('?').next().unwrap_or(source);
    let ending = Path::new(path).extension().and_then(|e| e.to_str());
    let known = ending.filter(|e| ["png", "jpg", "jpeg", "webp"].contains(e));
    format!("{} - {}.{}", title.trim(), at + 1, known.unwrap_or("jpg"))
}

fn save(s: &mut State, tx: &mut Tx) {
    let at = s.areas.edit.light.at;
    let Some((title, source)) =
        game(s).and_then(|g| Some((g.title.clone(), g.meta.full_shots.get(at)?.clone())))
    else {
        return;
    };
    // Windows asks before an existing file is replaced.
    let mut options = FileDialogOptions::new().filter("Pictures", super::picker::PICTURES);
    options.title = "Save the screenshot".into();
    options.file_name = Some(file_name(&title, at, &source));
    tx.save_file(options, move |s: &mut State, picked, _| {
        let path = match picked {
            Ok(Some(path)) => path,
            Ok(None) => return,
            Err(error) => return s.toast_bad("The screenshot was not saved", error.to_string()),
        };
        let shown = path.display().to_string();
        s.aside(
            move || {
                let bytes = cache::read(&source).ok_or("It could not be downloaded.")?;
                std::fs::write(&path, bytes).map_err(|e| e.to_string())
            },
            move |s, done| match done {
                Ok(()) => s.toast("Screenshot saved", shown),
                Err(why) => s.toast_bad("The screenshot was not saved", why),
            },
        );
    });
}

fn tool(key: &str, glyph: &'static Icon, label: &str) -> El {
    outline(key, glyph, "", ink())
        .label(label.to_string())
        .help(label.to_string())
}

fn tools(s: &State) -> El {
    let light = &s.areas.edit.light;
    let count = count(s);
    let link = game(s).and_then(|g| g.meta.full_shots.get(light.at).cloned());
    let mut line = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            tool("light-back", &icons::BACK, "Previous").on_press(|s: &mut State| step(s, false)),
        )
        .child(
            text(format!("{} of {count}", light.at + 1))
                .font(STRONG)
                .color(ink()),
        )
        .child(tool("light-next", &icons::FORWARD, "Next").on_press(|s: &mut State| step(s, true)))
        .child(spacer())
        .child(
            tool("light-out", &icons::MINUS, "Zoom out")
                .on_press(|s: &mut State| zoom(s, 1.0 / 1.4)),
        )
        .child(
            text(format!("{:.0}%", light.zoom * 100.0))
                .font(LABEL)
                .color(muted()),
        )
        .child(tool("light-in", &icons::ADD, "Zoom in").on_press(|s: &mut State| zoom(s, 1.4)))
        .child(spacer())
        .child(
            outline("light-save", &icons::SAVE, "Save a copy…", ink())
                .on_press(|s: &mut State, tx: &mut Tx| save(s, tx)),
        );
    if let Some(url) = link.filter(|l| is_web_url(l)) {
        line = line.child(
            outline("light-open", &icons::EXTERNAL, "Open in browser", ink())
                .on_press(move |_: &mut State| system::open_url(&url)),
        );
    }
    line.child(
        outline("light-close", &icons::CLOSE, "Close", ink())
            .on_press(|s: &mut State| s.close_dialog()),
    )
}

fn strip(s: &State) -> El {
    let mut line = row().gap(8.0);
    for (at, pixels) in &s.theatre.shots {
        let at = *at;
        let on = at == s.areas.edit.light.at;
        line = line.child(
            picture(pixels)
                .key(format!("light-{at}"))
                .role("button")
                .label(format!("Screenshot {}", at + 1))
                .focusable(true)
                .size(96.0, 54.0)
                .radius(7.0)
                .border(2.0, if on { blue() } else { Color::TRANSPARENT })
                .opacity(if on { 1.0 } else { 0.6 })
                .on_press(move |s: &mut State| open(s, at)),
        );
    }
    el().w_full().h(58.0).scroll_x().child(line)
}

pub fn view(s: &State) -> El {
    let light = &s.areas.edit.light;
    let small = s.theatre.shots.get(&light.at);
    let (shown, words) = match &light.full {
        Some((_, Some(full))) => (Some(full), ""),
        Some((_, None)) => (small, "The full size could not be opened."),
        None => (small, "Opening the full size…"),
    };
    let mut stage = el()
        .key("light-stage")
        .label("Screenshot. Scroll to zoom, drag to move.")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .clip_rounded(12.0)
        .fill(Color::BLACK)
        .on_wheel(|s: &mut State, event: WheelEvent, _: &mut Tx| {
            zoom(s, if event.dy > 0.0 { 1.15 } else { 1.0 / 1.15 });
            true
        })
        .on_drag(|s: &mut State, moved: &mut Drag, _: &mut Tx| drag(s, moved));
    if let Some(pixels) = shown {
        stage = stage.child(
            fill(el())
                .pixels_fit(pixels, SurfaceFit::Fit)
                .scale(light.zoom)
                .offset(light.moved.0, light.moved.1),
        );
    }
    if !words.is_empty() {
        stage = stage.child(
            el().pin(Some(14.0), None, None, Some(12.0))
                .child(text(words).font(LABEL).color(Color::WHITE.alpha(0.8))),
        );
    }
    col()
        .key("lightbox")
        .role("dialog")
        .label("Screenshot")
        .modal(true, |s: &mut State| s.close_dialog())
        .on_key(|s: &mut State, event: &KeyEvent, _: &mut Tx| key(s, event))
        .w_frac(0.94)
        .h_frac(0.92)
        .padding(16.0)
        .gap(12.0)
        .radius(20.0)
        .fill(elevated())
        .border(1.0, edge())
        .transition(Transition::scale(0.97).combined(Transition::opacity()))
        .transition_motion(Spring::new(0.3, 0.1), Spring::new(0.15, 0.0))
        .child(stage)
        .child(strip(s))
        .child(tools(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_copy_gets_a_name_windows_takes() {
        let url = "https://example.test/ss_1.1920x1080.jpg?t=17";
        assert_eq!(file_name("Who? Me: Again", 2, url), "Who Me Again - 3.jpg");
        assert_eq!(file_name("A", 0, "C:/x/y.png"), "A - 1.png");
        assert_eq!(file_name("A", 0, "C:/x/y"), "A - 1.jpg");
    }

    #[test]
    fn zoom_stays_in_bounds_and_centres_when_far() {
        let mut s = State::default();
        s.areas.edit.light.zoom = 1.0;
        for _ in 0..20 {
            zoom(&mut s, 1.4);
        }
        assert_eq!(s.areas.edit.light.zoom, CLOSEST);
        s.areas.edit.light.moved = (50.0, 20.0);
        for _ in 0..20 {
            zoom(&mut s, 0.5);
        }
        assert_eq!(s.areas.edit.light.zoom, 1.0);
        assert_eq!(s.areas.edit.light.moved, (0.0, 0.0));
    }
}
