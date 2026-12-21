//! Gaming Stats & Playtime view: KPIs, Top Games bar chart, and 90-day activity strip.

use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::{Duration, Local, NaiveDate, Utc};
use gpui::{
    AnyElement, Context, Div, Entity, FontFeatures, Hsla, InteractiveElement, IntoElement,
    ObjectFit, ParentElement, Render, StatefulInteractiveElement, Styled, StyledImage,
    Subscription, Window, div, img, prelude::FluentBuilder, px, relative,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, Size, StyledExt, button::Button, scroll::ScrollableElement,
    spinner::Spinner, theme::Theme,
};
use lapis_domain::{PlaytimeDay, RemoteState};

use crate::routes::Route;
use crate::runtime::spawn_with_result;
use crate::state::LauncherState;
use crate::widgets::{LapisIcon, format_bytes, format_playtime};

const TOP_GAMES_LIMIT: usize = 10;
type DaySegment = (uuid::Uuid, u64);
type DayActivity = (NaiveDate, Vec<DaySegment>, u64);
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
        let header = render_header(cx, &theme);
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
            .child(header)
            .child(kpis)
            .child(top_games)
            .child(render_activity_strip(
                &self.days,
                self.days_loading,
                self.days_error.as_deref(),
                state,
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
    let media_root = state.backend.media_root();
    let mut ranked: Vec<_> = state
        .games
        .iter()
        .filter_map(|g| {
            let secs = g.playtime.total_seconds();
            (secs > 0).then(|| {
                let icon =
                    crate::views::library::filter::resolve_game_icon_path(g, media_root.as_deref());
                (g.id, g.title.clone(), secs, icon)
            })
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
    for (idx, (game_id, title, secs, icon)) in ranked.into_iter().enumerate() {
        let accent = crate::theme::game_accent_color(&title, game_id.as_u64_pair().1);
        let ratio = (secs as f32 / max_secs as f32).clamp(0.03, 1.0);
        let nav = state_entity.clone();
        let icon_el: AnyElement = match icon {
            Some(path) => img(path)
                .w(px(18.0))
                .h(px(18.0))
                .rounded(px(4.0))
                .object_fit(ObjectFit::Cover)
                .flex_shrink_0()
                .into_any_element(),
            None => div()
                .w(px(18.0))
                .h(px(18.0))
                .rounded(px(4.0))
                .bg(accent.opacity(0.16))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(
                    Icon::new(LapisIcon::Gamepad)
                        .with_size(px(11.0))
                        .text_color(accent),
                )
                .into_any_element(),
        };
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
                        .w(px(200.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .min_w_0()
                        .cursor_pointer()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .hover(move |s| s.text_color(accent))
                        .on_click(move |_, _, cx| {
                            nav.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx))
                        })
                        .child(icon_el)
                        .child(div().truncate().child(title)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(80.0))
                        .h(px(10.0))
                        .rounded_full()
                        .bg(theme.colors.background)
                        .overflow_hidden()
                        .child(div().h_full().w(relative(ratio)).rounded_full().bg(accent)),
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
    state: &LauncherState,
    theme: &Theme,
) -> AnyElement {
    // date -> [(game_id, seconds)] so each day's bar can be stacked by game colour.
    let mut by_day: BTreeMap<NaiveDate, Vec<(uuid::Uuid, u64)>> = BTreeMap::new();
    for entry in days {
        if entry.seconds == 0 {
            continue;
        }
        by_day
            .entry(entry.date)
            .or_default()
            .push((entry.game_id, entry.seconds));
    }

    let today = Utc::now().date_naive();
    let start = today - Duration::days(ACTIVITY_WINDOW_DAYS - 1);
    let series: Vec<DayActivity> = (0..ACTIVITY_WINDOW_DAYS)
        .map(|offset| {
            let date = start + Duration::days(offset);
            let mut segments = by_day.get(&date).cloned().unwrap_or_default();
            segments.sort_by_key(|s| std::cmp::Reverse(s.1));
            let total = segments.iter().map(|(_, secs)| *secs).sum();
            (date, segments, total)
        })
        .collect();

    let total_90d: u64 = series.iter().map(|(_, _, s)| *s).sum();
    let active_days = series.iter().filter(|(_, _, s)| *s > 0).count();
    let peak_secs = series.iter().map(|(_, _, s)| *s).max().unwrap_or(0);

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

    let titles: std::collections::HashMap<uuid::Uuid, &str> = state
        .games
        .iter()
        .map(|g| (g.id, g.title.as_str()))
        .collect();
    let accents: std::collections::HashMap<uuid::Uuid, Hsla> = state
        .games
        .iter()
        .map(|g| {
            (
                g.id,
                crate::theme::game_accent_color(&g.title, g.id.as_u64_pair().1),
            )
        })
        .collect();
    let max_bar = peak_secs.max(1) as f32;
    let idle = theme.colors.border.opacity(0.6);
    let bar_area = 88.0f32;

    let mut bars = div()
        .flex()
        .flex_row()
        .items_end()
        .gap(px(2.0))
        .h(px(bar_area))
        .w_full();
    for (idx, (date, segments, total)) in series.iter().enumerate() {
        let tip = if *total == 0 {
            format!("{} · No playtime", date.format("%b %d"))
        } else {
            let mut lines = vec![format!(
                "{} · {}",
                date.format("%a, %b %d"),
                format_playtime(*total)
            )];
            for (gid, secs) in segments {
                let title = titles.get(gid).copied().unwrap_or("Unknown game");
                lines.push(format!("{} · {}", title, format_playtime(*secs)));
            }
            lines.join("\n")
        };
        let tip: gpui::SharedString = tip.into();
        let mut col = div()
            .id(("stats-day-bar", idx))
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .justify_end()
            .gap(px(1.0))
            .rounded(px(2.0))
            .tooltip(move |window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
            });
        if *total == 0 {
            col = col.child(div().w_full().h(px(2.0)).rounded(px(1.0)).bg(idle));
        } else {
            for (gid, secs) in segments {
                let accent = accents.get(gid).copied().unwrap_or(theme.colors.primary);
                let h = ((*secs as f32 / max_bar) * bar_area).max(2.0);
                col = col.child(div().w_full().h(px(h)).rounded(px(1.5)).bg(accent));
            }
        }
        bars = bars.child(col);
    }

    let mut axis = div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .w_full()
        .px(px(4.0));
    const TICKS: usize = 7;
    for i in 0..TICKS {
        let pick = i * (series.len().saturating_sub(1)) / (TICKS - 1).max(1);
        let date = series.get(pick).map(|(d, _, _)| *d).unwrap_or(today);
        axis = axis.child(
            div()
                .text_xs()
                .font_features(tabular_nums())
                .text_color(theme.colors.muted_foreground)
                .child(date.format("%b %d").to_string()),
        );
    }

    let mut legend = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(10.0));
    for (gid, accent) in &accents {
        if !series
            .iter()
            .any(|(_, segs, _)| segs.iter().any(|(id, _)| id == gid))
        {
            continue;
        }
        let title = titles.get(gid).copied().unwrap_or("Unknown game");
        legend = legend.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(div().w(px(8.0)).h(px(8.0)).rounded_full().bg(*accent))
                .child(title.to_owned()),
        );
    }

    card.child(
        div()
            .w_full()
            .rounded(px(8.0))
            .bg(theme.colors.background)
            .px(px(8.0))
            .py(px(8.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(bars)
            .child(axis)
            .when(legend_has_entries(&series), |c| c.child(legend)),
    )
    .into_any_element()
}

fn legend_has_entries(series: &[DayActivity]) -> bool {
    series.iter().any(|(_, segs, _)| !segs.is_empty())
}

fn tabular_nums() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_string(), 1)]))
}
