//! The system tray: reopen the window, start a recent game, or quit.

use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::installed;
use crate::state::State;

const PLAY: &str = "play:";

fn menu() -> Vec<TrayItem> {
    let mut items = vec![TrayItem::action("open", "Open Lapis"), TrayItem::Separator];
    let games = installed::library().unwrap_or_default();
    let recent = games.iter().filter(|g| g.installed).take(5);
    let before = items.len();
    items.extend(
        recent.map(|g| TrayItem::action(format!("{PLAY}{}", g.title), format!("Play {}", g.title))),
    );
    if items.len() > before {
        items.push(TrayItem::Separator);
    }
    items.push(TrayItem::action("quit", "Quit Lapis"));
    items
}

fn icon() -> Option<TrayIcon> {
    let bytes = include_bytes!("../../crates/lapis-launcher-app/assets/brand/lapis-gem.png");
    let image = image::load_from_memory(bytes).ok()?;
    let image = image
        .resize(32, 32, image::imageops::FilterType::Lanczos3)
        .into_rgba8();
    let (width, height) = image.dimensions();
    Some(TrayIcon::rgba(width, height, image.into_raw()))
}

fn chosen(app: &AppHandle<State>, id: &str) {
    match id {
        "open" => app.open(),
        "quit" => app.quit(),
        _ => {
            if let Some(title) = id.strip_prefix(PLAY) {
                let title = title.to_string();
                app.open();
                app.update(move |s, tx| {
                    if let Some(game) = s.games.iter().position(|g| g.title == title) {
                        s.focus = game;
                        s.play(game, tx);
                    }
                });
            }
        }
    }
}

/// The tray icon lives as long as the returned value. `None` when there is no tray to use.
pub fn install(app: AppHandle<State>) -> Option<Tray> {
    let spec = TraySpec::new("dev.lapis.rune-trial", "Lapis", icon()?)
        .tooltip("Lapis")
        .menu(menu());
    let made = Tray::new(spec, move |event| match event {
        TrayEvent::Activate { .. } => app.open(),
        TrayEvent::Menu(id) => chosen(&app, id.as_str()),
        _ => {}
    });
    made.inspect_err(|e| eprintln!("tray unavailable: {e}"))
        .ok()
}
