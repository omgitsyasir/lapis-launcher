//! What the overlay shows. No windows and no input here.

use std::time::{Duration, Instant};

use rune::Pixels;

use crate::accent::{self, Accent};
use crate::args::Args;
use crate::placement::Corner;
use crate::session::{self, Session};
use crate::system::{Memory, Readings};

pub struct Hud {
    /// Whether the card is there; it enters and leaves as this changes.
    pub shown: bool,
    pub expanded: bool,
    pub corner: Corner,
    pub full_motion: bool,
    pub game: Option<String>,
    pub icon: Option<Pixels>,
    pub accent: Accent,
    pub session: Session,
    pub clock: String,
    /// The playtime as last drawn, short or long after the mode.
    pub played: String,
    pub readings: Readings,
    /// How the user gets rid of the HUD, for the expanded card.
    pub hint: String,
    /// The accent was given on the command line, so nothing else sets it.
    accent_given: bool,
}

impl Hud {
    pub fn new(args: &Args, now: Instant) -> Self {
        let name = args.game.as_deref();
        let guess = name.map_or(accent::DEFAULT, |name| Accent::from_name(name, None));
        let mut hud = Self {
            shown: false,
            expanded: args.expanded,
            corner: args.corner,
            full_motion: args.full_motion,
            game: args.game.clone(),
            icon: None,
            accent: args.accent.unwrap_or(guess),
            session: Session::new(args.played, now),
            clock: String::new(),
            played: String::new(),
            readings: Readings::default(),
            hint: format!("{} hide   {} resize", args.toggle_key, args.mode_key),
            accent_given: args.accent.is_some(),
        };
        hud.refresh_played(now);
        hud
    }

    /// Once a second. True when something on screen changed.
    pub fn tick(&mut self, now: Instant, clock: String, readings: Option<Readings>) -> bool {
        let mut changed = self.refresh_played(now);
        if self.clock != clock {
            self.clock = clock;
            changed = true;
        }
        if let Some(readings) = readings.filter(|readings| *readings != self.readings) {
            self.readings = readings;
            changed |= self.expanded;
        }
        changed
    }

    /// True when the text changed.
    pub fn refresh_played(&mut self, now: Instant) -> bool {
        let time = self.session.played(now);
        let text = if self.expanded {
            session::long(time)
        } else {
            session::short(time)
        };
        let changed = self.played != text;
        self.played = text;
        changed
    }

    pub fn set_expanded(&mut self, expanded: bool, now: Instant) {
        self.expanded = expanded;
        self.refresh_played(now);
    }

    /// What the engine or the icon says about the game.
    pub fn describe(&mut self, name: Option<String>, accent: Accent) {
        if name.is_some() {
            self.game = name;
        }
        if !self.accent_given {
            self.accent = accent;
        }
    }
}

/// A made-up game for headless pictures: the same on every machine and at any time.
pub fn sample(hud: &mut Hud, now: Instant) {
    hud.shown = true;
    hud.game = Some("Hollow Knight".into());
    hud.accent = Accent([96, 150, 235]);
    hud.clock = "21:47".into();
    hud.session = Session::new(Duration::from_secs(4449), now);
    hud.session.set_paused(true, now);
    hud.readings = Readings {
        cpu: Some(23),
        ram: Some(Memory {
            used: 142,
            total: 319,
        }),
        gpu: Some(71),
    };
    hud.refresh_played(now);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_can_be_seen_redraws() {
        let start = Instant::now();
        let mut hud = Hud::new(&Args::default(), start);
        let at = |s| start + Duration::from_secs(s);
        assert!(hud.tick(at(1), "10:00".into(), None));
        assert!(!hud.tick(at(2), "10:00".into(), None));
        assert!(hud.tick(at(60), "10:00".into(), None));
        // Readings aren't on the compact card.
        let readings = Readings {
            cpu: Some(5),
            ..Readings::default()
        };
        assert!(!hud.tick(at(61), "10:00".into(), Some(readings)));
        hud.set_expanded(true, at(61));
        assert_eq!(hud.played, "1:01");
        assert!(hud.tick(at(62), "10:00".into(), None));
    }

    #[test]
    fn a_given_accent_stays() {
        let args = Args {
            accent: Some(Accent([1, 2, 3])),
            ..Args::default()
        };
        let mut hud = Hud::new(&args, Instant::now());
        hud.describe(Some("Celeste".into()), Accent([9, 9, 9]));
        assert_eq!(hud.accent, Accent([1, 2, 3]));
        assert_eq!(hud.game.as_deref(), Some("Celeste"));
    }
}
