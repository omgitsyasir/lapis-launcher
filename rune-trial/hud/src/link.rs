//! From the engine's events to the overlay, on a thread of its own.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::sync::Mutex;
use std::time::Instant;

use image::imageops::FilterType;
use rune::{AppHandle, OverlayHandle, Pixels};

use crate::accent::Accent;
use crate::control::{Control, FADE};
use crate::hud::Hud;
use crate::ipc::{self, Config, Event, SessionInfo, Stopped, Timing};

const MAX_ICON_BYTES: u64 = 8 * 1024 * 1024;
/// Enough for the card's icon on a screen at 200%.
const ICON_SIZE: u32 = 64;

/// What was last heard about the game, so that only news reaches the overlay.
#[derive(Default)]
struct Known {
    game_id: Option<String>,
    name: Option<String>,
    icon_path: Option<String>,
}

/// Follows the engine; when the run is over the HUD leaves and the app quits.
pub fn spawn(
    config: Config,
    overlay: OverlayHandle<Hud>,
    app: AppHandle<Control>,
) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let follow = move || {
        let known = Mutex::new(Known::default());
        let told = |event| on_event(event, &known, &overlay);
        let stopped = runtime.block_on(ipc::run(config, Timing::default(), told));
        if stopped != Stopped::RunOver {
            eprintln!("lapis-rune-hud: no run to follow: {stopped:?}");
        }
        app.update(|control, _| control.set_visible(false));
        std::thread::sleep(FADE * 2);
        app.quit();
    };
    std::thread::Builder::new()
        .name("hud-ipc".into())
        .spawn(follow)
        .map(drop)
}

fn on_event(event: Event, known: &Mutex<Known>, overlay: &OverlayHandle<Hud>) {
    let mut known = known
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match event {
        Event::Connected { game_id } => known.game_id = Some(game_id),
        Event::Suspended(suspended) => overlay.update_if(move |hud, _| {
            let changed = hud.session.is_paused() != suspended;
            hud.session.set_paused(suspended, Instant::now());
            changed
        }),
        Event::Session(info) => on_session(info, &mut known, overlay),
    }
}

fn on_session(info: SessionInfo, known: &mut Known, overlay: &OverlayHandle<Hud>) {
    let news = info.name != known.name || info.icon_path != known.icon_path;
    let played = info.played;
    if !news {
        overlay.update_if(move |hud, _| {
            hud.session.told(played, Instant::now());
            hud.refresh_played(Instant::now())
        });
        return;
    }
    known.name.clone_from(&info.name);
    known.icon_path.clone_from(&info.icon_path);
    let icon = info
        .icon_path
        .as_deref()
        .and_then(|path| load_icon(Path::new(path)));
    let named = Accent::from_name(info.name.as_deref().unwrap_or(""), known.game_id.as_deref());
    let accent = icon.as_ref().and_then(|icon| Accent::from_rgba(icon));
    let accent = accent.unwrap_or(named);
    overlay.update(move |hud, _| {
        hud.session.told(played, Instant::now());
        hud.refresh_played(Instant::now());
        hud.describe(info.name, accent);
        hud.icon = icon.map(|icon| {
            let (width, height) = icon.dimensions();
            Pixels::from_rgba(width, height, icon.into_raw())
        });
    });
}

/// `None` for anything but a readable picture on this machine.
fn load_icon(path: &Path) -> Option<image::RgbaImage> {
    // A network path would send the user's credentials to whoever it names.
    if !path.is_absolute() || path.to_string_lossy().starts_with(r"\\") {
        return None;
    }
    let mut bytes = Vec::new();
    let file = File::open(path).ok()?;
    file.take(MAX_ICON_BYTES).read_to_end(&mut bytes).ok()?;
    let mut reader = image::ImageReader::new(io::Cursor::new(bytes));
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    let picture = reader.with_guessed_format().ok()?.decode().ok()?;
    let filled = picture.resize_to_fill(ICON_SIZE, ICON_SIZE, FilterType::CatmullRom);
    Some(filled.into_rgba8())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_is_read_and_anything_else_is_not() {
        let folder = std::env::temp_dir();
        let file = folder.join(format!("lapis-rune-hud-{}.png", std::process::id()));
        let red = image::RgbaImage::from_pixel(100, 50, image::Rgba([220, 20, 20, 255]));
        red.save(&file).unwrap();
        let icon = load_icon(&file);
        std::fs::remove_file(&file).unwrap();
        let icon = icon.unwrap();
        assert_eq!(icon.dimensions(), (ICON_SIZE, ICON_SIZE));
        assert!(Accent::from_rgba(&icon).is_some_and(|accent| accent.0[0] > 200));

        assert!(load_icon(&file).is_none());
        assert!(load_icon(Path::new("relative.png")).is_none());
        assert!(load_icon(Path::new(r"\\server\share\icon.png")).is_none());
    }
}
