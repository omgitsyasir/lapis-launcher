//! Times and sizes as people say them.

use chrono::{DateTime, Local, Utc};

/// A moment by the clock on the wall. Unlike "5 minutes ago" it stays true while the window rests.
pub fn when(at: DateTime<Utc>) -> String {
    spoken(at.with_timezone(&Local), Local::now())
}

fn spoken<Tz: chrono::TimeZone>(at: DateTime<Tz>, now: DateTime<Tz>) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let days = (now.date_naive() - at.date_naive()).num_days();
    let clock = at.format("%H:%M");
    match days {
        0 => format!("today at {clock}"),
        1 => format!("yesterday at {clock}"),
        _ if at.format("%Y").to_string() == now.format("%Y").to_string() => {
            format!("{} at {clock}", at.format("%-d %b"))
        }
        _ => at.format("%-d %b %Y").to_string(),
    }
}

pub fn size(bytes: u64) -> String {
    let b = bytes as f64;
    match bytes {
        0..1_000 => format!("{bytes} B"),
        1_000..1_000_000 => format!("{:.0} KB", b / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1} MB", b / 1e6),
        _ => format!("{:.1} GB", b / 1e9),
    }
}

pub fn played(seconds: u64) -> String {
    match seconds / 60 {
        0 => "under a minute".into(),
        minutes @ 1..60 => format!("{minutes} min"),
        minutes => format!("{} h {} min", minutes / 60, minutes % 60),
    }
}

/// "1 change", "3 changes".
pub fn count(n: usize, one: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {one}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn moments_and_amounts_read_naturally() {
        let at = |d, h| Utc.with_ymd_and_hms(2026, 12, d, h, 5, 0).unwrap();
        let now = at(23, 12);
        assert_eq!(spoken(at(23, 9), now), "today at 09:05");
        assert_eq!(spoken(at(22, 23), now), "yesterday at 23:05");
        assert_eq!(spoken(at(3, 9), now), "3 Dec at 09:05");
        let old = Utc.with_ymd_and_hms(2025, 1, 2, 0, 0, 0).unwrap();
        assert_eq!(spoken(old, now), "2 Jan 2025");
        assert_eq!(size(999), "999 B");
        assert_eq!(size(65_536), "66 KB");
        assert_eq!(size(2_400_000_000), "2.4 GB");
        assert_eq!(played(14_200), "3 h 56 min");
        assert_eq!(count(1, "change"), "1 change");
        assert_eq!(count(0, "change"), "0 changes");
    }
}
