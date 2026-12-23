//! Starts the HUD overlay beside a game, when it has been built.

use std::path::PathBuf;
use std::process::Command;

/// The simulated session is short, and so is its overlay.
const SECONDS: &str = "20";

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
    let [r, g, b] = accent;
    let spawned = Command::new(exe)
        .args([
            "--game",
            game,
            "--accent",
            &format!("{r:02x}{g:02x}{b:02x}"),
        ])
        .args(["--expanded", "--full-motion", "--for", SECONDS])
        .spawn();
    // The launch carries on without an overlay.
    drop(spawned);
}
