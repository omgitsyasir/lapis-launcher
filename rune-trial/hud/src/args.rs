//! The command line. A companion started by the engine gets none.

use std::time::Duration;

use crate::accent::Accent;
use crate::placement::Corner;

pub const USAGE: &str = "\
usage: lapis-rune-hud                       beside a game started by Lapis (LAPIS_IPC_* set)
       lapis-rune-hud --game <name>         on its own, for a game named here
       lapis-rune-hud --demo                on its own, with a made-up game
         --for <seconds>                    exits by itself after this long
options: --accent <rrggbb>  --played <seconds>  --expanded  --hidden  --full-motion
         --corner <top-left|top-right|bottom-left|bottom-right>
         --toggle-key <keys>  --mode-key <keys>";

pub const TOGGLE_KEY: &str = "Ctrl+Alt+H";
pub const MODE_KEY: &str = "Ctrl+Alt+J";

#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    /// The game's name when no engine says it.
    pub game: Option<String>,
    pub accent: Option<Accent>,
    pub played: Duration,
    pub expanded: bool,
    pub hidden: bool,
    /// Slide and resize even where Windows has animations turned off.
    pub full_motion: bool,
    /// Exit after this long; `None` runs until stopped.
    pub lasts: Option<Duration>,
    pub corner: Corner,
    pub toggle_key: String,
    pub mode_key: String,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            game: None,
            accent: None,
            played: Duration::ZERO,
            expanded: false,
            hidden: false,
            full_motion: false,
            lasts: None,
            corner: Corner::default(),
            toggle_key: TOGGLE_KEY.into(),
            mode_key: MODE_KEY.into(),
        }
    }
}

/// `Err` names the argument that can't be used.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut args = args.into_iter();
    let mut parsed = Args::default();
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--demo" => parsed.game = Some("Hollow Knight".into()),
            "--game" => parsed.game = Some(value()?).filter(|name| !name.trim().is_empty()),
            "--accent" => {
                let text = value()?;
                let accent = Accent::from_hex(&text);
                parsed.accent = Some(accent.ok_or(format!("not a colour: {text}"))?);
            }
            "--played" => {
                let text = value()?;
                let seconds = text.parse::<u32>();
                let seconds = seconds.map_err(|_| format!("not a number of seconds: {text}"))?;
                parsed.played = Duration::from_secs(seconds.into());
            }
            "--for" => {
                let text = value()?;
                let seconds = text.parse::<u32>();
                let seconds = seconds.map_err(|_| format!("not a number of seconds: {text}"))?;
                parsed.lasts = Some(Duration::from_secs(seconds.into()));
            }
            "--corner" => {
                let text = value()?;
                parsed.corner = Corner::parse(&text).ok_or(format!("not a corner: {text}"))?;
            }
            "--toggle-key" => parsed.toggle_key = value()?,
            "--mode-key" => parsed.mode_key = value()?,
            "--expanded" => parsed.expanded = true,
            "--hidden" => parsed.hidden = true,
            "--full-motion" => parsed.full_motion = true,
            _ => return Err(format!("unknown argument: {flag}")),
        }
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> Result<Args, String> {
        parse(args.iter().map(ToString::to_string))
    }

    #[test]
    fn a_companion_has_no_arguments() {
        assert_eq!(parsed(&[]), Ok(Args::default()));
    }

    #[test]
    fn a_game_can_be_described() {
        let args = parsed(&[
            "--game",
            "Celeste",
            "--accent",
            "#ff0080",
            "--played",
            "90",
            "--corner",
            "bottom-left",
            "--expanded",
        ]);
        let args = args.unwrap();
        assert_eq!(args.game.as_deref(), Some("Celeste"));
        assert_eq!(args.accent, Some(Accent([255, 0, 128])));
        assert_eq!(args.played, Duration::from_secs(90));
        assert_eq!(args.corner, Corner::BottomLeft);
        assert!(args.expanded && !args.hidden);
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        for args in [
            &["--game"][..],
            &["--accent", "red"],
            &["--played", "-1"],
            &["--corner", "middle"],
            &["what"],
        ] {
            assert!(parsed(args).is_err(), "{args:?}");
        }
    }
}
