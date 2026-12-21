//! Atmospheric hero band for the Game Detail View.

use chrono::Utc;
use gpui::{
    Context, Hsla, InteractiveElement, IntoElement, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, div, img, linear_color_stop, linear_gradient,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    button::{Button, ButtonVariants},
};
use lapis_domain::{ArtworkKind, EffectiveDetails, GameEntity, GameState, GameSyncKind};

use crate::state::Route;
use crate::views::detail::{GameDetailView, local_path_if_exists, lucide_icon};
use crate::widgets::{
    LapisIcon, SyncBadgeTone, format_bytes, format_playtime, format_relative, status_pill,
    sync_indicator,
};

pub fn render_hero(
    view: &GameDetailView,
    game: &GameEntity,
    cx: &mut Context<GameDetailView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let (bg, surface, primary, fg, muted, border) = (
        theme.colors.background,
        theme.colors.secondary,
        theme.colors.primary,
        theme.colors.foreground,
        theme.colors.muted_foreground,
        theme.colors.border,
    );
    let (success, warning) = (theme.colors.success, theme.colors.warning);
    let game_accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);

    let hero_path = game
        .artwork
        .first(ArtworkKind::Hero)
        .and_then(|a| local_path_if_exists(a.local_path.as_deref()))
        .or_else(|| {
            view.details
                .as_ref()
                .and_then(|d| local_path_if_exists(d.art.hero.as_deref()))
        });
    let cover_path = game
        .artwork
        .first(ArtworkKind::Poster)
        .and_then(|a| local_path_if_exists(a.local_path.as_deref()))
        .or_else(|| {
            view.details
                .as_ref()
                .and_then(|d| local_path_if_exists(d.art.cover.as_deref()))
        });
    // User artwork overrides win over the provider's files (local copy or cached remote URL).
    let override_image = |art: Option<&lapis_domain::ArtworkImage>| -> Option<gpui::AnyElement> {
        let art = art?;
        if let Some(path) = local_path_if_exists(art.local_path.as_deref()) {
            return Some(
                img(path)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .into_any_element(),
            );
        }
        let url = art.remote_url.as_deref().filter(|u| !u.is_empty())?;
        match view.image_cache.get(url) {
            Some(crate::image_cache::CachedImage::Ready(render)) => Some(
                img(render.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .into_any_element(),
            ),
            _ => None,
        }
    };
    let custom_hero = override_image(game.effective.background.as_ref());
    let custom_cover = override_image(game.effective.cover.as_ref());
    let hero_el: Option<gpui::AnyElement> = custom_hero.or_else(|| {
        hero_path.map(|path| {
            img(path)
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        })
    });
    let cover_el: Option<gpui::AnyElement> = custom_cover.or_else(|| {
        cover_path.map(|path| {
            img(path)
                .size_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element()
        })
    });

    let devs = if !game.metadata.developers.is_empty() {
        game.metadata.developers.join(", ")
    } else {
        view.details
            .as_ref()
            .map(|d| d.developers.join(", "))
            .unwrap_or_default()
    };
    let pubs = if !game.metadata.publishers.is_empty() {
        game.metadata.publishers.join(", ")
    } else {
        view.details
            .as_ref()
            .map(|d| d.publishers.join(", "))
            .unwrap_or_default()
    };
    let subtitle = match (devs.is_empty(), pubs.is_empty()) {
        (false, false) if devs != pubs => format!("{devs} · {pubs}"),
        (false, _) => devs,
        (_, false) => pubs,
        _ => game.canonical_id.to_string(),
    };

    let scale = view.state.read(cx).ui_scale;
    let is_running = game.state.is_running();
    let has_source = crate::views::library::card_parts::has_deliverable_source(game);
    let primary_btn: gpui::AnyElement = if is_running {
        Button::new("hero-stop-btn")
            .danger()
            .icon(
                lucide_icon("icons/square.svg", 14.0 * scale)
                    .text_color(theme.colors.danger_foreground),
            )
            .label("Stop")
            .on_click(cx.listener(|this, _, _, cx| this.stop_game(cx)))
            .into_any_element()
    } else if game.state.has_files() {
        div()
            .id("hero-play-btn")
            .flex()
            .items_center()
            .gap(px(7.0 * scale))
            .px(px(16.0 * scale))
            .py(px(7.0 * scale))
            .rounded(px(8.0))
            .bg(game_accent)
            .text_sm()
            .text_color(gpui::rgb(0x050811))
            .cursor_pointer()
            .hover(|s| s.opacity(0.90))
            .on_click(cx.listener(|this, _, window, cx| this.launch_with_action(None, window, cx)))
            .child(lucide_icon("icons/play.svg", 14.0 * scale).text_color(gpui::rgb(0x050811)))
            .child("Play")
            .into_any_element()
    } else if has_source {
        div()
            .id("hero-install-btn")
            .flex()
            .items_center()
            .gap(px(7.0 * scale))
            .px(px(16.0 * scale))
            .py(px(7.0 * scale))
            .rounded(px(8.0))
            .bg(game_accent)
            .text_sm()
            .text_color(gpui::rgb(0x050811))
            .cursor_pointer()
            .hover(|s| s.opacity(0.90))
            .on_click(cx.listener(|this, _, _, cx| {
                let game_id = this.game_id;
                this.state
                    .update(cx, |s, cx| s.open_install_wizard(game_id, false, cx));
            }))
            .child(
                Icon::new(LapisIcon::DownloadBolt)
                    .with_size(px(14.0 * scale))
                    .text_color(gpui::rgb(0x050811)),
            )
            .child("Install")
            .into_any_element()
    } else {
        div()
            .id("hero-no-source-btn")
            .flex()
            .items_center()
            .gap(px(7.0 * scale))
            .px(px(14.0 * scale))
            .py(px(7.0 * scale))
            .rounded(px(8.0))
            .border_1()
            .border_color(border)
            .bg(surface.opacity(0.75))
            .text_sm()
            .text_color(muted)
            .tooltip(|window, cx| {
                gpui_kit::component::tooltip::Tooltip::new(
                    "Enable and configure an acquisition extension or server source to install.",
                )
                .build(window, cx)
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.update(cx, |s, cx| {
                    s.push_toast(
                        "No download source configured. Enable an acquisition extension or add a server source.",
                        crate::state::ToastTone::Info,
                        cx,
                    );
                });
            }))
            .child(
                Icon::new(LapisIcon::DownloadBolt)
                    .with_size(px(14.0 * scale))
                    .text_color(muted),
            )
            .child("No download source")
            .into_any_element()
    };

    let now = Utc::now();
    let has_remote = !view.state.read(cx).remotes.is_empty();
    let has_snapshot = !view.save_history.is_empty();
    let has_host_save = view
        .host_scan
        .as_ref()
        .is_some_and(|h| h.discovered_saves.iter().any(|d| d.file_count > 0));
    let (sync_tone, sync_label) = if game.sync.state == GameSyncKind::Conflict {
        (SyncBadgeTone::Danger, "Save conflict".to_string())
    } else if game.sync.state == GameSyncKind::Syncing {
        (SyncBadgeTone::Syncing, "Syncing…".to_string())
    } else if !has_remote {
        (SyncBadgeTone::Offline, "Local only".to_string())
    } else if has_snapshot && has_host_save && game.sync.state == GameSyncKind::Synced {
        let label = game
            .sync
            .last_synced_at
            .map(|ts| format!("Synced {}", format_relative(ts, now)))
            .unwrap_or_else(|| "Synced".to_string());
        (SyncBadgeTone::Ok, label)
    } else if has_host_save && !has_snapshot {
        (SyncBadgeTone::Warning, "Upload save".to_string())
    } else if !has_host_save && has_snapshot {
        (SyncBadgeTone::Syncing, "Update save".to_string())
    } else if game.sync.state == GameSyncKind::Pending && game.sync.pending_ops > 0 {
        (
            SyncBadgeTone::Warning,
            format!("{} pending", game.sync.pending_ops),
        )
    } else {
        (SyncBadgeTone::Offline, "Not synced".to_string())
    };

    let state_pill = match game.state {
        GameState::Running => status_pill(SharedString::from("Running"), success),
        GameState::Suspended => status_pill(SharedString::from("Suspended"), warning),
        GameState::Installed => {
            let txt = game
                .install_size_bytes
                .map(|b| format!("Installed · {}", format_bytes(b)))
                .unwrap_or_else(|| "Installed".to_string());
            status_pill(SharedString::from(txt), success)
        }
        GameState::Staged => status_pill(SharedString::from("Staged"), warning),
        GameState::Transferring | GameState::Queued => {
            status_pill(SharedString::from("Transferring"), primary)
        }
        GameState::Broken => status_pill(SharedString::from("Needs repair"), theme.colors.danger),
        _ => status_pill(SharedString::from("Not installed"), muted),
    };

    let has_emu = view
        .emulator_status
        .as_ref()
        .and_then(|e| e.binding.as_ref())
        .is_some();
    let play_privately = view.play_privately;
    let total_play = format_playtime(game.playtime.total_seconds());
    let last_played = game
        .playtime
        .last_played()
        .map(|ts| format_relative(ts, now))
        .unwrap_or_else(|| "Never".to_string());
    let disk_text = game
        .install_size_bytes
        .map(format_bytes)
        .unwrap_or_else(|| "—".to_string());
    let state_back = view.state.clone();

    div()
        .relative()
        .w_full()
        .flex_shrink_0()
        .min_h(px(250.0))
        .overflow_hidden()
        .border_b_1()
        .border_color(border)
        .bg(linear_gradient(
            135.0,
            linear_color_stop(game_accent.opacity(0.24), 0.0),
            linear_color_stop(bg, 0.78),
        ))
        .when_some(hero_el, |this, el| {
            this.child(el)
                .child(div().absolute().inset_0().bg(linear_gradient(
                    180.0,
                    linear_color_stop(bg.opacity(0.28), 0.0),
                    linear_color_stop(bg.opacity(0.96), 1.0),
                )))
        })
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .justify_between()
                .w_full()
                .px(px(28.0))
                .pt(px(20.0))
                .pb(px(26.0))
                .gap(px(20.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            Button::new("hero-back-btn")
                                .ghost()
                                .small()
                                .icon(lucide_icon("icons/arrow-left.svg", 14.0).text_color(fg))
                                .label("Library")
                                .on_click(move |_, _, cx| {
                                    state_back.update(cx, |s, cx| s.navigate(Route::Library, cx))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child({
                                    let fav_state = view.state.clone();
                                    let game_id = game.id;
                                    let is_fav = EffectiveDetails::of(game).favorite;
                                    Button::new("hero-fav-btn")
                                        .ghost()
                                        .small()
                                        .label(if is_fav {
                                            "\u{2605} Favorite"
                                        } else {
                                            "\u{2606} Favorite"
                                        })
                                        .on_click(move |_, _, cx| {
                                            fav_state
                                                .update(cx, |s, cx| s.toggle_favorite(game_id, cx));
                                        })
                                })
                                .child({
                                    let pin_state = view.state.clone();
                                    let game_id = game.id;
                                    let is_pinned =
                                        view.state.read(cx).pinned_games.contains(&game_id);
                                    Button::new("hero-pin-btn")
                                        .ghost()
                                        .small()
                                        .label(if is_pinned { "Unpin" } else { "Pin" })
                                        .on_click(move |_, _, cx| {
                                            pin_state.update(cx, |s, cx| s.toggle_pin(game_id, cx));
                                        })
                                })
                                .child(
                                    Button::new("hero-edit-btn")
                                        .ghost()
                                        .small()
                                        .label("Edit game")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.open_edit_page(
                                                super::edit_page::EditTab::Details,
                                                window,
                                                cx,
                                            )
                                        })),
                                )
                                .child(
                                    Button::new("hero-artwork-btn")
                                        .ghost()
                                        .small()
                                        .label("Artwork")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.open_artwork_dialog(window, cx)
                                        })),
                                )
                                .child(
                                    Button::new("hero-uninstall-btn")
                                        .ghost()
                                        .small()
                                        .label("Uninstall")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.open_uninstall_dialog(window, cx)
                                        })),
                                )
                                .child(
                                    Button::new("hero-refresh-btn")
                                        .ghost()
                                        .small()
                                        .loading(view.loading)
                                        .icon(
                                            lucide_icon("icons/refresh-cw.svg", 13.0)
                                                .text_color(muted),
                                        )
                                        .label("Refresh")
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.refresh_metadata(cx)),
                                        ),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(22.0 * scale))
                        .child(
                            div()
                                .w(px(136.0 * scale))
                                .h(px(192.0 * scale))
                                .rounded(px(10.0))
                                .overflow_hidden()
                                .flex_shrink_0()
                                .border_1()
                                .border_color(border)
                                .bg(surface)
                                .flex()
                                .items_center()
                                .justify_center()
                                .map(|cover| match cover_el {
                                    Some(el) => cover.child(el),
                                    None => cover
                                        .bg(linear_gradient(
                                            145.0,
                                            linear_color_stop(game_accent.opacity(0.32), 0.0),
                                            linear_color_stop(surface, 1.0),
                                        ))
                                        .border_color(game_accent.opacity(0.35))
                                        .child(
                                            Icon::new(LapisIcon::Cartridge)
                                                .with_size(px(40.0 * scale))
                                                .text_color(game_accent),
                                        ),
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .min_w_0()
                                .flex_1()
                                .child(
                                    div()
                                        .text_3xl()
                                        .text_color(fg)
                                        .truncate()
                                        .child(game.title.clone()),
                                )
                                .child(div().text_sm().text_color(muted).truncate().child(subtitle))
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(primary_btn)
                                        .when(!is_running, |row| {
                                            row.child(
                                                Button::new("hero-private-toggle")
                                                    .ghost()
                                                    .small()
                                                    .icon(
                                                        lucide_icon("icons/eye-off.svg", 13.0)
                                                            .text_color(if play_privately {
                                                                primary
                                                            } else {
                                                                muted
                                                            }),
                                                    )
                                                    .label(if play_privately {
                                                        "Private: On"
                                                    } else {
                                                        "Play privately"
                                                    })
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.play_privately = !this.play_privately;
                                                        cx.notify();
                                                    })),
                                            )
                                        })
                                        .child(state_pill)
                                        .child(sync_indicator(sync_tone, sync_label, &theme))
                                        .when(has_emu, |row| {
                                            row.child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(5.0))
                                                    .px(px(8.0))
                                                    .py(px(4.0))
                                                    .rounded(px(6.0))
                                                    .border_1()
                                                    .border_color(game_accent.opacity(0.35))
                                                    .bg(game_accent.opacity(0.14))
                                                    .text_xs()
                                                    .text_color(game_accent)
                                                    .child(
                                                        Icon::new(LapisIcon::EmulatorShield)
                                                            .with_size(px(13.0))
                                                            .text_color(game_accent),
                                                    )
                                                    .child("Steam Emulator"),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(28.0))
                                        .pt(px(8.0))
                                        .pb(px(2.0))
                                        .child(stat_item("PLAYTIME", total_play, fg, muted))
                                        .child(stat_item("LAST PLAYED", last_played, fg, muted))
                                        .child(stat_item("ON DISK", disk_text, fg, muted)),
                                ),
                        ),
                ),
        )
}

fn stat_item(label: &'static str, value: String, fg: Hsla, muted: Hsla) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(div().text_xs().text_color(muted).child(label))
        .child(div().text_sm().text_color(fg).child(value))
}
