//! DLC & Add-ons panel: per-DLC active toggle, follow-install reset, store page, app ids
//! and probe-detected status, with Steam snapshot descriptions and header art.

use gpui::{
    Context, Div, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable,
    button::{Button, ButtonVariants},
};
use lapis_domain::GameEntity;

use super::{GameDetailView, lucide_icon};
use crate::image_cache::CachedImage;
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::{LapisIcon, status_pill};

impl GameDetailView {
    fn reset_dlc_active(&mut self, dlc_id: String, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.set_dlc_active(game_id, dlc_id, None).await },
            move |res, cx| match res {
                Ok(_) => {
                    state.update(cx, |s, cx| {
                        s.push_toast("DLC follows installed state again", ToastTone::Info, cx);
                        s.refresh_games(cx);
                    });
                }
                Err(err) => state.update(cx, |s, cx| {
                    s.push_toast(
                        format!("DLC update failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    )
                }),
            },
        );
    }
}

fn store_url_for(app_id: &str) -> Option<String> {
    if !app_id.is_empty() && app_id.bytes().all(|b| b.is_ascii_digit()) {
        Some(format!("https://store.steampowered.com/app/{app_id}/"))
    } else {
        None
    }
}

pub fn render_dlc_panel(
    view: &GameDetailView,
    game: &GameEntity,
    accent: gpui::Hsla,
    cx: &mut Context<GameDetailView>,
) -> Div {
    let theme = cx.theme().clone();
    let (card_bg, border, fg, muted, success) = (
        theme.colors.secondary,
        theme.colors.border,
        theme.colors.foreground,
        theme.colors.muted_foreground,
        theme.colors.success,
    );
    let probe_ids: Vec<String> = game
        .probe
        .as_ref()
        .map(|p| p.detected_dlc_ids.clone())
        .unwrap_or_default();
    let snap_dlc = view
        .snapshot
        .as_ref()
        .map(|s| s.dlc.as_slice())
        .unwrap_or(&[]);
    let active_count = game.dlc.iter().filter(|d| d.effective_active()).count();
    let probe_count = game
        .dlc
        .iter()
        .filter(|d| {
            d.canonical_id
                .as_ref()
                .map(|c| c.to_string())
                .and_then(|s| s.strip_prefix("steam:").map(str::to_owned))
                .is_some_and(|id| probe_ids.iter().any(|p| p == &id))
        })
        .count();

    let total = game.dlc.len().max(snap_dlc.len());
    let mut card = div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(18.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(border)
        .bg(card_bg)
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
                        .child(
                            Icon::new(LapisIcon::ModChip)
                                .with_size(px(15.0))
                                .text_color(accent),
                        )
                        .child(
                            div()
                                .text_base()
                                .text_color(fg)
                                .child(format!("DLC & Add-ons ({total})")),
                        ),
                )
                .child(div().text_xs().text_color(muted).child(format!(
                    "{active_count} active · {} owned · {probe_count} detected by probe",
                    game.dlc.iter().filter(|d| d.owned).count()
                ))),
        );

    if game.dlc.is_empty() && snap_dlc.is_empty() {
        return card.child(
            div()
                .text_sm()
                .text_color(muted)
                .child("No DLC entries for this title."),
        );
    }

    for (i, entry) in game.dlc.iter().enumerate() {
        let canonical = entry.canonical_id.as_ref().map(|c| c.to_string());
        let app_id = entry
            .canonical_id
            .as_ref()
            .and_then(|c| c.to_string().strip_prefix("steam:").map(str::to_owned))
            .unwrap_or_default();
        let snap = snap_dlc.iter().find(|d| d.id == app_id);
        let kind = snap.map(|s| s.kind.clone());
        let store_url = store_url_for(&app_id);
        let probe_detected = !app_id.is_empty() && probe_ids.iter().any(|p| p == &app_id);
        let active = entry.effective_active();
        let override_active = entry.active_override;
        let header_src: Option<String> = entry
            .header
            .as_ref()
            .and_then(|h| {
                h.local_path
                    .clone()
                    .filter(|p| !p.is_empty())
                    .or_else(|| h.remote_url.clone().filter(|u| !u.is_empty()))
            })
            .or_else(|| snap.and_then(|s| s.header_image.clone()));
        let cached = header_src
            .as_deref()
            .and_then(|src| view.image_cache.get(src));
        let art = match cached {
            Some(CachedImage::Ready(r)) => img(r.clone())
                .w_full()
                .h_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            _ => lucide_icon("icons/package.svg", 22.0)
                .text_color(muted)
                .into_any_element(),
        };
        let description = entry
            .description
            .clone()
            .or_else(|| snap.and_then(|s| s.short_description.clone()));
        let release = entry
            .released_on
            .map(|d| d.format("%Y-%m-%d").to_string())
            .or_else(|| snap.and_then(|s| s.release_date.clone()));

        let mut pills = div().flex().items_center().flex_wrap().gap(px(5.0));
        if let Some(kind) = kind {
            pills = pills.child(status_pill(
                kind.clone(),
                if kind == "Soundtrack" {
                    accent
                } else {
                    success
                },
            ));
        }
        pills = pills
            .child(status_pill(
                if entry.active { "Active" } else { "Inactive" },
                if entry.active { success } else { muted },
            ))
            .child(status_pill(
                if entry.installed {
                    "Installed"
                } else {
                    "Not installed"
                },
                if entry.installed { success } else { muted },
            ))
            .when(entry.owned, |p| p.child(status_pill("Owned", accent)))
            .when(probe_detected, |p| {
                p.child(status_pill("Probe detected", success))
            })
            .when(override_active.is_some(), |p| {
                p.child(status_pill("Override", theme.colors.warning))
            });

        let toggle: gpui::AnyElement = match canonical.clone() {
            Some(cid) => {
                let next = !active;
                let cid_str = cid.clone();
                Button::new(("dlc-toggle", i))
                    .small()
                    .when(!active, |b| b.primary())
                    .when(active, |b| b.outline())
                    .label(if active { "Deactivate" } else { "Activate" })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_dlc_active(cid_str.clone(), next, cx)
                    }))
                    .into_any_element()
            }
            None => div()
                .text_xs()
                .text_color(muted)
                .child("No canonical id")
                .into_any_element(),
        };
        let follow: Option<gpui::AnyElement> = if override_active.is_some() {
            canonical.clone().map(|cid| {
                Button::new(("dlc-follow", i))
                    .ghost()
                    .small()
                    .label("Follow install")
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.reset_dlc_active(cid.clone(), cx)),
                    )
                    .into_any_element()
            })
        } else {
            None
        };
        let store: Option<gpui::AnyElement> = store_url.map(|url| {
            Button::new(("dlc-store", i))
                .outline()
                .small()
                .icon(lucide_icon("icons/brand-steam.svg", 11.0).text_color(fg))
                .label("Store page")
                .on_click(
                    cx.listener(move |this, _, _, cx| this.open_external_url(url.clone(), cx)),
                )
                .into_any_element()
        });
        let id_line = match (&canonical, app_id.is_empty()) {
            (Some(cid), false) => format!("App ID {app_id} · {cid}"),
            (Some(cid), true) => format!("Canonical id {cid}"),
            (None, _) => "No canonical id".to_owned(),
        };
        card = card.child(
            div()
                .flex()
                .flex_row()
                .items_stretch()
                .min_h(px(104.0))
                .gap(px(14.0))
                .rounded(px(10.0))
                .overflow_hidden()
                .border_1()
                .border_color(border)
                .bg(theme.colors.background)
                .child(
                    div()
                        .w(px(200.0))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .bg(card_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(art),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .py(px(10.0))
                        .pr(px(12.0))
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_sm()
                                        .text_color(fg)
                                        .truncate()
                                        .child(entry.name.clone()),
                                )
                                .child(pills),
                        )
                        .child(div().text_xs().text_color(muted).child(id_line))
                        .when_some(description, |c, desc| {
                            c.child(div().text_xs().text_color(muted).child(desc))
                        })
                        .when_some(release, |c, date| {
                            c.child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("Released {date}")),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(6.0))
                                .child(toggle)
                                .when_some(follow, |r, el| r.child(el))
                                .when_some(store, |r, el| r.child(el)),
                        ),
                ),
        );
    }

    let listed_ids: Vec<String> = game
        .dlc
        .iter()
        .filter_map(|d| {
            d.canonical_id
                .as_ref()
                .and_then(|c| c.to_string().strip_prefix("steam:").map(str::to_owned))
        })
        .collect();
    let extra: Vec<_> = snap_dlc
        .iter()
        .filter(|d| !listed_ids.iter().any(|id| id == &d.id))
        .collect();
    if !extra.is_empty() {
        card = card.child(div().pt(px(4.0)).text_xs().text_color(muted).child(format!(
            "More DLC listed by Steam ({}) — add it to the library DLC list to control it here",
            extra.len()
        )));
        for d in extra {
            let detected = probe_ids.iter().any(|id| id == &d.id);
            let store_url = store_url_for(&d.id);
            let mut row = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(border)
                .bg(theme.colors.background)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(fg)
                                        .truncate()
                                        .child(d.name.clone()),
                                )
                                .child(status_pill(d.kind.clone(), accent))
                                .when(detected, |r| {
                                    r.child(status_pill("Probe detected", success))
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(format!("View item {} · App ID {}", d.id, d.id)),
                        ),
                );
            if let Some(url) = store_url {
                row = row.child(
                    Button::new(format!("dlc-store-extra-{}", d.id))
                        .outline()
                        .xsmall()
                        .icon(lucide_icon("icons/brand-steam.svg", 11.0).text_color(fg))
                        .label("Store page")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_external_url(url.clone(), cx)
                        })),
                );
            }
            card = card.child(row);
        }
    }
    card
}
