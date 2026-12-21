//! Gaming Stats & Playtime view: KPIs, Top Games bar chart, and 90-day activity strip.

use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::{Duration, Local, NaiveDate, Utc};
use gpui::{
    AnyElement, Context, Div, Entity, FontFeatures, Hsla, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Subscription, Window, div, px,
    relative,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, Size, StyledExt, button::Button, chart::BarChart,
    plot::shape::BarAlignment, scroll::ScrollableElement, spinner::Spinner, theme::Theme,
};
use lapis_domain::{PlaytimeDay, RemoteState};

use crate::routes::Route;
use crate::runtime::spawn_with_result;
use crate::state::LauncherState;
use crate::widgets::{LapisIcon, format_bytes, format_playtime};

const TOP_GAMES_LIMIT: usize = 10;
const ACTIVITY_WINDOW_DAYS: i64 = 90;

/// Gaming Stats & Playtime dashboard view.
pub struct StatsView {
    state: Entity<LauncherState>,
    days: Vec<PlaytimeDay>,
    days_loading: bool,
    days_error: Option<String>,
    last_sig: u64,
    _subscriptions: Vec<Subscription>,
}

impl StatsView {
    /// Creates a new [`StatsView`] and loads the last 90 days of playtime activity.
    pub fn new(state: Entity<LauncherState>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_sig = state.read(cx).games.iter().fold(0u64, |acc, g| {
            acc.wrapping_mul(31)
                .wrapping_add(g.playtime.total_seconds())
        });
        let sub = cx.observe(&state, move |this, state_entity, cx| {
            let sig = state_entity.read(cx).games.iter().fold(0u64, |acc, g| {
                acc.wrapping_mul(31)
                    .wrapping_add(g.playtime.total_seconds())
            });
            if sig != this.last_sig && !this.days_loading {
                this.last_sig = sig;
                this.load_playtime_days(cx);
            }
            cx.notify();
        });
        let mut view = Self {
            state,
            days: Vec::new(),
            days_loading: false,
            days_error: None,
            last_sig: initial_sig,
            _subscriptions: vec![sub],
        };
        view.load_playtime_days(cx);
        view
    }

    fn load_playtime_days(&mut self, cx: &mut Context<Self>) {
        self.days_loading = true;
        self.days_error = None;
        cx.notify();

        let to = Utc::now();
        let from = to - Duration::days(ACTIVITY_WINDOW_DAYS);
        let offset_minutes = Local::now().offset().local_minus_utc() / 60;
        let backend = self.state.read(cx).backend.clone();
        let weak = cx.entity().downgrade();

        spawn_with_result(
            cx,
            async move { backend.playtime_days(from, to, offset_minutes, None).await },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.days_loading = false;
                    match res {
                        Ok(days) => {
                            this.days = days;
                            this.days_error = None;
                        }
                        Err(err) => this.days_error = Some(err.message),
                    }
                    cx.notify();
                });
            },
        );
    }
}

impl Render for StatsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.state.read(cx);

        let total_secs: u64 = state.games.iter().map(|g| g.playtime.total_seconds()).sum();
        let installed_count = state.installed_game_count();
        let total_games = state.games.len();
        let total_disk_bytes: u64 = state
            .games
            .iter()
            .filter_map(|g| g.install_size_bytes)
            .sum();
        let active_remotes = state
            .remotes
            .iter()
            .filter(|r| r.status.state == RemoteState::Ok)
            .count();

        let kpis = div()
            .flex()
            .flex_wrap()
            .gap(px(12.0))
            .child(kpi_card(
                LapisIcon::Trophy,
                "Total Playtime",
                format_playtime(total_secs),
                format!("Across {total_games} title(s)"),
                theme.colors.primary,
                &theme,
            ))
            .child(kpi_card(
                LapisIcon::Gamepad,
                "Installed Games",
                installed_count.to_string(),
                format!("{total_games} in library"),
                theme.colors.success,
                &theme,
            ))
            .child(kpi_card(
                LapisIcon::Cartridge,
                "Total Disk Size",
                format_bytes(total_disk_bytes),
                "Local install footprint",
                theme.colors.info,
                &theme,
            ))
            .child(kpi_card(
                LapisIcon::ServerNode,
                "Active Remotes",
                format!("{active_remotes} / {}", state.remotes.len()),
                "Connected sync targets",
                theme.colors.cyan,
                &theme,
            ));

        let top_games = render_top_games(&self.state, state, &theme);

        div()
            .id("tools-stats-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(18.0))
            .child(render_header(cx, &theme))
            .child(kpis)
            .child(top_games)
            .child(render_activity_strip(
                &self.days,
                self.days_loading,
                self.days_error.as_deref(),
                &theme,
            ))
    }
}

fn render_header(cx: &mut Context<StatsView>, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Library playtime breakdown, storage usage, and 90-day cadence"),
        )
        .child(
            Button::new("stats-refresh-btn")
                .outline()
                .with_size(Size::Small)
                .label("Refresh 90d")
                .on_click(cx.listener(|this, _, _, cx| this.load_playtime_days(cx))),
        )
}

fn kpi_card(
    icon: LapisIcon,
    label: &'static str,
    value: String,
    caption: impl Into<String>,
    accent: Hsla,
    theme: &Theme,
) -> Div {
    div()
        .flex_1()
        .min_w(px(190.0))
        .p(px(16.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.muted)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .min_w_0()
                .child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.muted_foreground)
                        .child(label),
                )
                .child(
                    div()
                        .text_xl()
                        .font_bold()
                        .font_features(tabular_nums())
                        .text_color(theme.colors.foreground)
                        .child(value),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(caption.into()),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .w(px(54.0))
                .h(px(54.0))
                .rounded(px(12.0))
                .bg(accent.opacity(0.10))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(icon)
                        .with_size(px(32.0))
                        .text_color(accent.opacity(0.92)),
                ),
        )
}

fn render_top_games(
    state_entity: &Entity<LauncherState>,
    state: &LauncherState,
    theme: &Theme,
) -> AnyElement {
    let mut ranked: Vec<_> = state
        .games
        .iter()
        .filter_map(|g| {
            let secs = g.playtime.total_seconds();
            (secs > 0).then_some((g.id, g.title.clone(), secs))
        })
        .collect();
    ranked.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
    ranked.truncate(TOP_GAMES_LIMIT);

    let card = div()
        .p(px(18.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.muted)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Icon::new(LapisIcon::Leaderboard)
                                .with_size(px(16.0))
                                .text_color(theme.colors.primary),
                        )
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(theme.colors.foreground)
                                .child("Top Games"),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("Top {}", ranked.len())),
                ),
        );

    if ranked.is_empty() {
        return card
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.muted_foreground)
                    .child("Play a game to populate your playtime leaderboard."),
            )
            .into_any_element();
    }

    let max_secs = ranked.first().map(|r| r.2).unwrap_or(1).max(1);
    let mut rows = div().flex().flex_col().gap(px(10.0));
    for (idx, (game_id, title, secs)) in ranked.into_iter().enumerate() {
        let ratio = (secs as f32 / max_secs as f32).clamp(0.03, 1.0);
        let nav = state_entity.clone();
        rows = rows.child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .w(px(22.0))
                        .text_xs()
                        .font_features(tabular_nums())
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("#{}", idx + 1)),
                )
                .child(
                    div()
                        .id(("stats-top-game", idx))
                        .w(px(180.0))
                        .flex_shrink_0()
                        .cursor_pointer()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .truncate()
                        .hover(|s| s.text_color(theme.colors.primary))
                        .on_click(move |_, _, cx| {
                            nav.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx))
                        })
                        .child(title),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(80.0))
                        .h(px(10.0))
                        .rounded_full()
                        .bg(theme.colors.background)
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(relative(ratio))
                                .rounded_full()
                                .bg(theme.colors.primary),
                        ),
                )
                .child(
                    div()
                        .w(px(76.0))
                        .text_right()
                        .text_xs()
                        .font_medium()
                        .font_features(tabular_nums())
                        .text_color(theme.colors.foreground)
                        .child(format_playtime(secs)),
                ),
        );
    }
    card.child(rows).into_any_element()
}

fn render_activity_strip(
    days: &[PlaytimeDay],
    loading: bool,
    error: Option<&str>,
    theme: &Theme,
) -> AnyElement {
    let mut totals_by_day: BTreeMap<NaiveDate, u64> = BTreeMap::new();
    for entry in days {
        *totals_by_day.entry(entry.date).or_insert(0) += entry.seconds;
    }

    let today = Utc::now().date_naive();
    let start = today - Duration::days(ACTIVITY_WINDOW_DAYS - 1);
    let series: Vec<(NaiveDate, u64)> = (0..ACTIVITY_WINDOW_DAYS)
        .map(|offset| {
            let date = start + Duration::days(offset);
            (date, totals_by_day.get(&date).copied().unwrap_or(0))
        })
        .collect();

    let total_90d: u64 = series.iter().map(|(_, s)| *s).sum();
    let active_days = series.iter().filter(|(_, s)| *s > 0).count();
    let peak_secs = series.iter().map(|(_, s)| *s).max().unwrap_or(0);

    let card = div()
        .p(px(18.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.muted)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Icon::new(LapisIcon::Gamepad)
                                .with_size(px(16.0))
                                .text_color(theme.colors.primary),
                        )
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(theme.colors.foreground)
                                .child("Last 90 Days Activity"),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .font_features(tabular_nums())
                        .text_color(theme.colors.muted_foreground)
                        .child(format!(
                            "{} total · {active_days} / 90 active days · Peak {}",
                            format_playtime(total_90d),
                            format_playtime(peak_secs)
                        )),
                ),
        );

    if loading {
        return card
            .child(
                div()
                    .h(px(56.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(Spinner::new().with_size(Size::Small))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child("Loading 90-day playtime history…"),
                    ),
            )
            .into_any_element();
    }

    if let Some(err) = error {
        return card
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.danger)
                    .child(format!("Could not load activity history: {err}")),
            )
            .into_any_element();
    }

    let max_bar = peak_secs.max(1) as f32;
    let primary = theme.colors.primary;
    let idle = theme.colors.border.opacity(0.6);
    let series_for_chart = series.clone();
    let chart = BarChart::new(series)
        .id("stats-activity-chart")
        .accessibility_label("Playtime per day over the last 90 days")
        .band(|(date, _)| date.format("%b %d").to_string())
        .value(|(_, secs)| *secs as f64)
        .label(|(date, _)| date.format("%b %d").to_string())
        .label_axis(true)
        .band_tick_count(7)
        .tick_margin(7)
        .value_axis(false)
        .grid(false)
        .alignment(BarAlignment::Bottom)
        .corner_radii(gpui::Corners::all(px(2.0)))
        .padding_inner(0.2)
        .padding_outer(0.02)
        .max_band_width(px(10.0))
        .min_length(2.0)
        .appear_key(series_for_chart.len())
        .tooltip_title(|(date, _)| date.format("%A, %b %d").to_string().into())
        .tooltip_value(|_, value| format_playtime(value.max(0.0) as u64).into())
        .fill(move |(_, secs), _, _, _| {
            if *secs == 0 {
                idle
            } else {
                let ratio = (*secs as f32 / max_bar).clamp(0.18, 1.0);
                primary.opacity(0.45 + 0.55 * ratio)
            }
        });

    card.child(
        div()
            .h(px(110.0))
            .w_full()
            .rounded(px(8.0))
            .bg(theme.colors.background)
            .px(px(8.0))
            .py(px(6.0))
            .child(chart),
    )
    .into_any_element()
}

fn tabular_nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_string(), 1)]))
}
