//! Recently-played indicators and daily playtime sparklines for library cards.

use chrono::{DateTime, Utc};
use gpui::{Div, ParentElement, Styled, div, px};
use gpui_kit::component::theme::Theme;
use lapis_domain::PlaytimeDay;
use uuid::Uuid;

use crate::widgets::format_relative;

/// Number of days drawn in a banner-row sparkline.
pub const SPARK_DAYS: usize = 14;

/// Buckets a game's playtime into `SPARK_DAYS` daily totals ending at `now` (oldest first).
pub fn sparkline_buckets(game_id: Uuid, days: &[PlaytimeDay], now: DateTime<Utc>) -> Vec<u64> {
    let today = now.date_naive();
    let mut buckets = vec![0u64; SPARK_DAYS];
    for day in days.iter().filter(|d| d.game_id == game_id) {
        let diff = (today - day.date).num_days();
        if (0..SPARK_DAYS as i64).contains(&diff) {
            let idx = SPARK_DAYS - 1 - diff as usize;
            buckets[idx] = buckets[idx].saturating_add(day.seconds);
        }
    }
    buckets
}

/// Renders a compact 14-day activity sparkline from daily buckets.
pub fn render_sparkline(buckets: &[u64], theme: &Theme) -> Div {
    let max = buckets.iter().copied().max().unwrap_or(0);
    let mut row = div().flex().flex_row().items_end().gap(px(2.0)).h(px(18.0));
    for &value in buckets {
        let height = if max == 0 || value == 0 {
            2.0
        } else {
            3.0 + (value as f32 / max as f32) * 15.0
        };
        let color = if max > 0 && value > 0 {
            theme.colors.primary.opacity(0.85)
        } else {
            theme.colors.muted_foreground.opacity(0.28)
        };
        row = row.child(div().w(px(3.0)).h(px(height)).rounded(px(1.0)).bg(color));
    }
    row
}

/// Short "Played 2d ago" / "Never played" label for a game.
pub fn played_indicator(last_played: Option<DateTime<Utc>>, now: DateTime<Utc>) -> String {
    match last_played {
        Some(ts) => format!("Played {}", format_relative(ts, now)),
        None => "Never played".to_string(),
    }
}

/// Total seconds played across the sparkline window.
pub fn window_total(buckets: &[u64]) -> u64 {
    buckets.iter().copied().fold(0u64, u64::saturating_add)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn buckets_map_days_oldest_to_newest() {
        let now = Utc::now();
        let today = now.date_naive();
        let game = Uuid::from_u128(7);
        let days = vec![
            PlaytimeDay {
                date: today,
                game_id: game,
                seconds: 300,
            },
            PlaytimeDay {
                date: today - Duration::days(2),
                game_id: game,
                seconds: 100,
            },
            PlaytimeDay {
                date: today - Duration::days(40),
                game_id: game,
                seconds: 999,
            },
            PlaytimeDay {
                date: today,
                game_id: Uuid::from_u128(8),
                seconds: 5000,
            },
        ];
        let buckets = sparkline_buckets(game, &days, now);
        assert_eq!(buckets.len(), SPARK_DAYS);
        assert_eq!(buckets[SPARK_DAYS - 1], 300);
        assert_eq!(buckets[SPARK_DAYS - 3], 100);
        assert_eq!(window_total(&buckets), 400);
        assert_eq!(
            sparkline_buckets(Uuid::from_u128(9), &days, now)
                .iter()
                .sum::<u64>(),
            0
        );
    }

    #[test]
    fn played_indicator_formats_relative_and_never() {
        let now = Utc::now();
        assert_eq!(played_indicator(None, now), "Never played");
        let label = played_indicator(Some(now - Duration::hours(3)), now);
        assert!(label.starts_with("Played "));
        assert!(label.contains("3h ago"));
    }
}
