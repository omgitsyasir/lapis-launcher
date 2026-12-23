//! How long this session has lasted, counted on between the engine's answers.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct Session {
    /// The time as last told or stopped.
    base: Duration,
    /// Since when it counts on; `None` while the game is suspended.
    since: Option<Instant>,
}

impl Session {
    pub fn new(played: Duration, now: Instant) -> Self {
        Self {
            base: played,
            since: Some(now),
        }
    }

    pub fn played(&self, now: Instant) -> Duration {
        let running = self.since.map(|since| now.saturating_duration_since(since));
        self.base + running.unwrap_or_default()
    }

    /// The engine's own count replaces ours, suspended or not.
    pub fn told(&mut self, played: Duration, now: Instant) {
        self.base = played;
        self.since = self.since.map(|_| now);
    }

    pub fn set_paused(&mut self, paused: bool, now: Instant) {
        if paused != self.is_paused() {
            self.base = self.played(now);
            self.since = (!paused).then_some(now);
        }
    }

    pub fn is_paused(&self) -> bool {
        self.since.is_none()
    }
}

/// `12m`, `1h 04m`.
pub fn short(time: Duration) -> String {
    let minutes = time.as_secs() / 60;
    match minutes / 60 {
        0 => format!("{minutes}m"),
        hours => format!("{hours}h {:02}m", minutes % 60),
    }
}

/// `12:05`, `1:04:09`.
pub fn long(time: Duration) -> String {
    let seconds = time.as_secs();
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    match hours {
        0 => format!("{minutes}:{seconds:02}"),
        _ => format!("{hours}:{minutes:02}:{seconds:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn s(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    #[test]
    fn it_counts_on_but_not_while_paused() {
        let start = Instant::now();
        let mut session = Session::new(s(100), start);
        assert_eq!(session.played(start + s(5)), s(105));
        session.set_paused(true, start + s(5));
        session.set_paused(true, start + s(8));
        assert_eq!(session.played(start + s(50)), s(105));
        session.set_paused(false, start + s(50));
        assert_eq!(session.played(start + s(51)), s(106));
    }

    #[test]
    fn the_engine_corrects_it() {
        let start = Instant::now();
        let mut session = Session::new(s(0), start);
        session.told(s(754), start + s(9));
        assert_eq!(session.played(start + s(10)), s(755));
        session.set_paused(true, start + s(10));
        session.told(s(700), start + s(20));
        assert_eq!(session.played(start + s(30)), s(700));
    }

    #[test]
    fn times_are_written_short_and_long() {
        assert_eq!((short(s(59)), long(s(59))), ("0m".into(), "0:59".into()));
        assert_eq!(
            (short(s(3849)), long(s(3849))),
            ("1h 04m".into(), "1:04:09".into())
        );
    }
}
