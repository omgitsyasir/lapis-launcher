//! The trial's own settings and favourites, kept apart from the installed launcher's data.

use std::collections::HashSet;
use std::path::PathBuf;

use serde_json::{Value, json};

#[derive(Clone)]
pub struct Prefs {
    pub carousel: bool,
    pub glow: bool,
    /// Animate even where Windows has animation effects turned off.
    pub motion: bool,
    /// Show the HUD while a game runs.
    pub hud: bool,
    /// Draw on the CPU, leaving the graphics driver alone.
    pub low_power: bool,
    /// Closing the window keeps Lapis in the tray.
    pub to_tray: bool,
    pub favourites: HashSet<String>,
}

impl Default for Prefs {
    fn default() -> Prefs {
        Prefs {
            carousel: true,
            glow: true,
            motion: true,
            hud: true,
            low_power: false,
            to_tray: true,
            favourites: HashSet::new(),
        }
    }
}

fn file() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("dev.lapis.rune-trial/prefs.json"))
}

impl Prefs {
    fn from_json(value: &Value) -> Prefs {
        let flag = |key: &str| value[key].as_bool().unwrap_or(true);
        Prefs {
            carousel: flag("carousel"),
            glow: flag("glow"),
            motion: flag("motion"),
            hud: flag("hud"),
            low_power: value["lowPower"].as_bool().unwrap_or(false),
            to_tray: flag("toTray"),
            favourites: value["favourites"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
        }
    }

    fn to_json(&self) -> Value {
        let mut favourites: Vec<&String> = self.favourites.iter().collect();
        favourites.sort();
        json!({
            "carousel": self.carousel,
            "glow": self.glow,
            "motion": self.motion,
            "hud": self.hud,
            "lowPower": self.low_power,
            "toTray": self.to_tray,
            "favourites": favourites,
        })
    }

    pub fn load() -> Prefs {
        file()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .map_or_else(Prefs::default, |value| Prefs::from_json(&value))
    }

    /// A failed write only means the choice is forgotten on the next start.
    pub fn save(&self) {
        let Some(path) = file() else { return };
        if let Some(folder) = path.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let _ = std::fs::write(path, self.to_json().to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_survive_a_round_trip() {
        let mut prefs = Prefs {
            glow: false,
            ..Prefs::default()
        };
        prefs.favourites.insert("a".into());
        let back = Prefs::from_json(&prefs.to_json());
        assert!(back.carousel && !back.glow);
        assert!(back.favourites.contains("a"));
    }
}
