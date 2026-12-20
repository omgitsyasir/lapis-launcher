//! Human-readable formatting helpers for playtime, file sizes, transfer speeds, and times.

use chrono::{DateTime, Utc};

/// Formats a duration in seconds as `12m`, `3h 14m`, or `42h`.
pub fn format_playtime(seconds: u64) -> String {
    if seconds == 0 {
        return "Unplayed".to_string();
    }
    let minutes = seconds / 60;
    if minutes < 1 {
        return "< 1m".to_string();
    }
    let hours = minutes / 60;
    let rem_min = minutes % 60;
    if hours == 0 {
        format!("{minutes}m")
    } else if rem_min == 0 || hours >= 100 {
        format!("{hours}h")
    } else {
        format!("{hours}h {rem_min}m")
    }
}

/// Formats bytes using SI-like decimal units (`B`, `KB`, `MB`, `GB`, `TB`).
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut idx = 0;
    while value >= 1000.0 && idx < UNITS.len() - 1 {
        value /= 1000.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else if value >= 100.0 {
        format!("{value:.0} {}", UNITS[idx])
    } else {
        format!("{value:.1} {}", UNITS[idx])
    }
}

/// Formats a transfer rate in bytes/sec as `12.5 MB/s`.
pub fn format_speed(bytes_per_sec: f64) -> String {
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 0.0 {
        return "—".to_string();
    }
    format!("{}/s", format_bytes(bytes_per_sec.round() as u64))
}

/// Formats a UTC timestamp relative to `now` (e.g., `just now`, `12m ago`, `3h ago`, `2d ago`).
pub fn format_relative(ts: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let secs = now.signed_duration_since(ts).num_seconds();
    if secs < 45 {
        return "just now".to_string();
    }
    let mins = secs / 60;
    if mins < 60 {
        return format!("{mins}m ago");
    }
    let hours = mins / 60;
    if hours < 24 {
        return format!("{hours}h ago");
    }
    let days = hours / 24;
    if days < 30 {
        return format!("{days}d ago");
    }
    let months = days / 30;
    if months < 12 {
        return format!("{months}mo ago");
    }
    format!("{}y ago", months / 12)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn formats_playtime_ranges() {
        assert_eq!(format_playtime(0), "Unplayed");
        assert_eq!(format_playtime(30), "< 1m");
        assert_eq!(format_playtime(720), "12m");
        assert_eq!(format_playtime(5420), "1h 30m");
        assert_eq!(format_playtime(360_000), "100h");
    }

    #[test]
    fn formats_bytes_and_speed() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(24_576), "24.6 KB");
        assert_eq!(format_bytes(1_280_000_000), "1.3 GB");
        assert_eq!(format_speed(12_500_000.0), "12.5 MB/s");
        assert_eq!(format_speed(0.0), "—");
    }

    #[test]
    fn formats_relative_times() {
        let now = Utc::now();
        assert_eq!(
            format_relative(now - Duration::seconds(10), now),
            "just now"
        );
        assert_eq!(format_relative(now - Duration::minutes(12), now), "12m ago");
        assert_eq!(format_relative(now - Duration::hours(3), now), "3h ago");
        assert_eq!(format_relative(now - Duration::days(2), now), "2d ago");
    }
}
