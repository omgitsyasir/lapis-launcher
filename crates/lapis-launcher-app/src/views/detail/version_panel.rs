//! Version & update panel for the Media & DLC tab: installed build, latest known build,
//! update status, changelog link, latest-version check, and pre-update save snapshot.

use gpui::{Context, Div, ParentElement, Styled, div, prelude::FluentBuilder, px};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use lapis_domain::{GameEntity, GameSourceKind, VersionSource};

use super::{GameDetailView, detail_card, lucide_icon};
use crate::widgets::{format_relative, status_pill};

fn version_label(game: &GameEntity) -> String {
    let from_version = game.version.as_ref().map(|v| {
        let label = v.label.clone().unwrap_or_default();
        let build = v.build_id.clone().unwrap_or_default();
        match (label.is_empty(), build.is_empty()) {
            (false, false) if label != build => format!("{label} (build {build})"),
            (false, _) => label,
            (true, false) => format!("build {build}"),
            _ => String::new(),
        }
    });
    from_version
        .filter(|s| !s.is_empty())
        .or_else(|| {
            game.probe
                .as_ref()
                .and_then(|p| p.build_id.clone())
                .map(|b| format!("build {b} (probe)"))
        })
        .unwrap_or_else(|| "Unknown".to_owned())
}

pub fn render_version_panel(
    view: &GameDetailView,
    game: &GameEntity,
    accent: gpui::Hsla,
    cx: &mut Context<GameDetailView>,
) -> Div {
    let theme = cx.theme().clone();
    let (card_bg, border, fg, muted) = (
        theme.colors.secondary,
        theme.colors.border,
        theme.colors.foreground,
        theme.colors.muted_foreground,
    );
    let success = theme.colors.success;
    let warning = theme.colors.warning;
    let now = chrono::Utc::now();
    let busy = view.version_busy;

    let branch = game
        .version
        .as_ref()
        .and_then(|v| v.branch.clone())
        .or_else(|| game.version_check.as_ref().and_then(|c| c.branch.clone()))
        .unwrap_or_else(|| "default".to_owned());
    let source = match game.version.as_ref().and_then(|v| v.source) {
        Some(VersionSource::Manual) => "manual",
        Some(VersionSource::Provider) => "provider",
        None => "—",
    };
    let updated = game
        .version
        .as_ref()
        .and_then(|v| v.updated_at)
        .map(|t| format!("{} UTC", t.format("%Y-%m-%d %H:%M")))
        .unwrap_or_else(|| "—".to_owned());

    let check = game.version_check.as_ref();
    let update_available = check.is_some_and(|c| c.update_available);
    let installed_build = game.version.as_ref().and_then(|v| v.build_id.clone());
    let latest_text = check
        .map(|c| {
            format!(
                "build {} · branch {} · checked {}",
                c.latest_build_id,
                c.branch.clone().unwrap_or_else(|| "default".to_owned()),
                format_relative(c.checked_at, now)
            )
        })
        .or_else(|| {
            game.available_version.as_ref().map(|v| {
                format!(
                    "{} · build {}",
                    v.label.clone().unwrap_or_else(|| "Available".to_owned()),
                    v.build_id.clone().unwrap_or_else(|| "—".to_owned())
                )
            })
        })
        .unwrap_or_else(|| "Not checked yet".to_owned());

    let (status_text, status_color) = if update_available {
        ("Update available", warning)
    } else if check.is_some() {
        ("Up to date", success)
    } else {
        ("Not checked", muted)
    };

    let app_id = game
        .canonical_id
        .to_string()
        .strip_prefix("steam:")
        .map(str::to_owned);
    let changelog_url = app_id
        .as_ref()
        .map(|id| format!("https://store.steampowered.com/news/app/{id}"))
        .or_else(|| game.metadata.store_url.clone())
        .or_else(|| game.metadata.website.clone());
    let has_snapshot = !view.save_history.is_empty();
    let has_source = game
        .sources
        .iter()
        .any(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server));
    let has_files = game.state.has_files();
    let update_running = view.update_flow.as_ref().is_some_and(|flow| flow.running);

    let mut card = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(lucide_icon("icons/hard-drive.svg", 15.0).text_color(accent))
                        .child(
                            div()
                                .text_base()
                                .text_color(fg)
                                .child("Version & Updates"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(status_pill(status_text, status_color))
                        .child(status_pill(format!("Branch: {branch}"), accent)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Installed version"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(fg)
                        .child(format!(
                            "{} · source: {source} · updated {updated}",
                            version_label(game)
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Latest known version"),
                )
                .child(div().text_sm().text_color(fg).child(latest_text))
                .when(update_available, |c| {
                    let latest = check
                        .map(|c| c.latest_build_id.clone())
                        .unwrap_or_default();
                    let installed = installed_build.clone().unwrap_or_else(|| "unknown".into());
                    c.child(
                        div()
                            .text_xs()
                            .text_color(warning)
                            .child(format!(
                                "Installed build {installed} differs from the latest build {latest}. A pre-update snapshot pins your saves before updating."
                            )),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new("ver-check-latest")
                        .outline()
                        .small()
                        .loading(busy)
                        .disabled(busy)
                        .icon(lucide_icon("icons/refresh-cw.svg", 12.0).text_color(fg))
                        .label("Check latest")
                        .on_click(cx.listener(|this, _, _, cx| this.check_latest_version(cx))),
                )
                .child(
                    Button::new("ver-pre-update-snapshot")
                        .when(update_available || !has_snapshot, |b| b.primary())
                        .when(!update_available && has_snapshot, |b| b.outline())
                        .small()
                        .disabled(busy)
                        .icon(super::lucide_icon("icons/cloud-save.svg", 12.0).text_color(fg))
                        .label("Pre-update snapshot")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.snapshot_before_update(cx)
                        })),
                )
                .when(update_available && has_files && has_source, |row| {
                    row.child(
                        Button::new("ver-update-now")
                            .primary()
                            .small()
                            .loading(update_running)
                            .disabled(busy || update_running)
                            .icon(super::lucide_icon("icons/download.svg", 12.0).text_color(theme.colors.primary_foreground))
                            .label("Update now")
                            .tooltip("Pins a preUpdate save snapshot, then queues the update into the install folder")
                            .on_click(cx.listener(|this, _, _, cx| this.start_update_flow(cx))),
                    )
                    .child(
                        Button::new("ver-update-options")
                            .outline()
                            .small()
                            .disabled(busy || update_running)
                            .label("Update options…")
                            .tooltip("Open the Smart Install wizard in update mode to choose source, destination, build and scope")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let game_id = this.game_id;
                                this.state.update(cx, |s, cx| {
                                    s.open_install_wizard(game_id, true, cx)
                                });
                            })),
                    )
                })
                .when_some(changelog_url, |row, url| {
                    row.child(
                        Button::new("ver-changelog")
                            .ghost()
                            .small()
                            .icon(lucide_icon("icons/external-link.svg", 12.0).text_color(muted))
                            .label("Changelog & news")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_external_url(url.clone(), cx)
                            })),
                    )
                }),
        );
    if update_available && has_files && !has_source {
        card = card.child(
            div()
                .text_xs()
                .text_color(warning)
                .child("An update is known, but this game has no deliverable Depot or Server source to download it from. Snapshot your saves separately, then restore/reinstall the build through your own source."),
        );
    }
    if let Some(flow) = view.render_update_flow(&theme) {
        card = card.child(flow);
    }
    if has_snapshot {
        card = card.child(
            div()
                .text_xs()
                .text_color(muted)
                .child(format!(
                    "{} save snapshot(s) recorded · snapshots are taken with reason \"preUpdate\" before installing an update.",
                    view.save_history.len()
                )),
        );
    }
    card
}
