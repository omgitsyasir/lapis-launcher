//! Starts the HUD overlay beside a game, when it is there.

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;

/// The overlay last started.
static RUNNING: Mutex<Option<Child>> = Mutex::new(None);

const NAME: &str = "lapis-rune-hud.exe";

/// Beside the launcher when it is installed; else `hud/target/<profile>/` beside the source
/// tree's own `target`, where the release build is preferred.
fn exe() -> Option<PathBuf> {
    let own = std::env::current_exe().ok()?;
    find(&own)
}

fn find(own: &Path) -> Option<PathBuf> {
    let beside = own.with_file_name(NAME);
    if beside.is_file() {
        return Some(beside);
    }
    let trial = own.ancestors().nth(3)?;
    ["release", "debug"]
        .into_iter()
        .map(|profile| trial.join(format!("hud/target/{profile}/{NAME}")))
        .find(|path| path.is_file())
}

pub fn present() -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_installed_overlay_comes_before_a_built_one() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("target/debug/lapis.exe");
        let built = dir.path().join("hud/target/release").join(NAME);
        for file in [&own, &built] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        assert_eq!(find(&own), Some(built));
        let beside = own.with_file_name(NAME);
        std::fs::write(&beside, "").unwrap();
        assert_eq!(find(&own), Some(beside));
    }
}
