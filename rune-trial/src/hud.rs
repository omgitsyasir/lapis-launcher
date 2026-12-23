//! Starts the HUD overlay beside a game, when it has been built.

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::Mutex;

/// The overlay last started.
static RUNNING: Mutex<Option<Child>> = Mutex::new(None);

/// `hud/target/<profile>/` beside the trial's own `target`; the release build is preferred.
fn exe() -> Option<PathBuf> {
    let own = std::env::current_exe().ok()?;
    let trial = own.ancestors().nth(3)?;
    ["release", "debug"]
        .into_iter()
        .map(|profile| trial.join(format!("hud/target/{profile}/lapis-rune-hud.exe")))
        .find(|path| path.is_file())
}

pub fn built() -> bool {
    exe().is_some()
}

pub fn show(game: &str, accent: [u8; 3]) {
    let Some(exe) = exe() else { return };
    let Ok(mut running) = RUNNING.lock() else {
        return;
    };
    if let Some(child) = running.as_mut()
        && matches!(child.try_wait(), Ok(None))
    {
        return;
    }
    let [r, g, b] = accent;
    // A failed start leaves the launch without an overlay.
    *running = Command::new(exe)
        .args([
            "--game",
            game,
            "--accent",
            &format!("{r:02x}{g:02x}{b:02x}"),
        ])
        .args(["--expanded", "--full-motion"])
        .spawn()
        .ok();
}

/// Ends the overlay with its game.
pub fn hide() {
    let running = RUNNING.lock().ok().and_then(|mut running| running.take());
    if let Some(mut child) = running {
        // It may have been closed already.
        let _ = child.kill();
        let _ = child.wait();
    }
}
