//! Per-game Steam emulator tab: binding, candidates, identity, targets, config profiles and
//! the emulated save folder.

use gpui::{
    Context, Div, Hsla, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Sizable, Size,
    alert::Alert,
    button::{Button, ButtonVariants},
};
use lapis_domain::{ConfigTarget, EmulatorSaves, GameEntity, GameState};

use super::{GameDetailView, detail_card, lucide_icon};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::{LapisIcon, status_pill};

impl GameDetailView {
    pub(super) fn set_emulator_saves_mode(&mut self, mode: EmulatorSaves, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move { backend.set_emulator_saves_mode(mode).await },
            move |res, cx| match res {
                Ok(()) => {
                    state.update(cx, |s, cx| {
                        s.push_toast("Emulator save location updated", ToastTone::Success, cx);
                    });
                    entity.update(cx, |this, cx| this.reload_all(cx));
                }
                Err(err) => state.update(cx, |s, cx| {
                    s.push_toast(
                        format!("Save mode failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    );
                }),
            },
        );
    }
}

fn row(label: &'static str, value: impl IntoElement, fg: Hsla, muted: Hsla) -> Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(16.0))
        .py(px(5.0))
        .border_b_1()
        .border_color(muted.opacity(0.15))
        .child(
            div()
                .flex_shrink_0()
                .w(px(150.0))
                .text_xs()
                .text_color(muted)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .text_xs()
                .text_color(fg)
                .child(value),
        )
}

fn profile_target(target: &ConfigTarget) -> String {
    match target {
        ConfigTarget::Default => "Default profile".to_owned(),
        ConfigTarget::Device { device_id } => format!("Device {device_id}"),
        ConfigTarget::StreamingClient { client_id } => format!("Streaming client {client_id}"),
    }
}

pub fn render_emulator_tab(
    view: &GameDetailView,
    game: &GameEntity,
    cx: &mut Context<GameDetailView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let (card_bg, border, fg, muted) = (
        theme.colors.secondary,
        theme.colors.border,
        theme.colors.foreground,
        theme.colors.muted_foreground,
    );
    let accent = crate::theme::game_accent_color(&game.title, game.id.as_u64_pair().1);
    let success = theme.colors.success;
    let warning = theme.colors.warning;

    let status = view.emulator_status.as_ref();
    let binding = status.and_then(|s| s.binding.as_ref());
    let binding_candidate = binding.and_then(|b| {
        status.and_then(|s| {
            s.candidates
                .iter()
                .find(|c| c.id.eq_ignore_ascii_case(&b.extension_id))
        })
    });

    let mut binding_card = detail_card(card_bg, border).child(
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
                        gpui_kit::component::Icon::new(LapisIcon::EmulatorShield)
                            .with_size(px(16.0))
                            .text_color(accent),
                    )
                    .child(div().text_base().text_color(fg).child("Steam Emulator"))
                    .when(binding.is_some(), |r| {
                        r.child(super::status_badge("Bound", success, border))
                    })
                    .when(binding.is_none(), |r| {
                        r.child(super::status_badge("Not bound", muted, border))
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .when(view.emulator_status.is_some(), |r| {
                        r.child(
                            Button::new("emu-tab-bind")
                                .when(binding.is_none(), |b| b.primary())
                                .when(binding.is_some(), |b| b.outline())
                                .small()
                                .label(if binding.is_some() {
                                    "Rebind emulator"
                                } else {
                                    "Bind emulator"
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_emu_dialog(window, cx)
                                })),
                        )
                    })
                    .when(binding.is_some(), |r| {
                        r.child(
                            Button::new("emu-tab-clear")
                                .danger()
                                .small()
                                .label("Unbind emulator")
                                .on_click(cx.listener(|this, _, _, cx| this.clear_emulator(cx))),
                        )
                    }),
            ),
    );
    binding_card = match status {
        None => binding_card.child(
            div()
                .text_sm()
                .text_color(muted)
                .child("Loading emulator status…"),
        ),
        Some(status) => {
            let mut card = binding_card;
            if let Some(b) = binding.as_ref() {
                let package = binding_candidate
                    .map(|c| format!("{} v{}", c.display_name, c.version))
                    .unwrap_or_else(|| b.extension_id.clone());
                card = card
                    .child(row("Bound package", div().child(package), fg, muted))
                    .child(row(
                        "Extension ID",
                        div().child(b.extension_id.clone()),
                        fg,
                        muted,
                    ))
                    .child(row(
                        "Steam App ID",
                        div().child(b.app_id.clone().unwrap_or_else(|| "—".to_owned())),
                        fg,
                        muted,
                    ))
                    .child(row(
                        "Confirmed",
                        div().child(if b.confirmed { "Yes" } else { "No" }),
                        fg,
                        muted,
                    ));
                for note in &b.notes {
                    card = card.child(div().text_xs().text_color(muted).child(note.clone()));
                }
            } else {
                card = card.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No emulator binding active for this title."),
                );
            }
            if let Some(err) = status.scan_error.as_ref() {
                card = card.child(
                    div()
                        .text_xs()
                        .text_color(warning)
                        .child(err.message.clone()),
                );
            }
            if !status.conflicts.is_empty() {
                let files = status.conflicts.join(", ");
                let message = if binding.is_some() {
                    format!(
                        "This game ships its own Steam emulator or crack ({files}). It cannot \
                         launch while the Lapis emulator is bound — unbind it to play the game \
                         as it is."
                    )
                } else {
                    format!(
                        "This game ships its own Steam emulator or crack ({files}). Binding the \
                         Lapis emulator would replace those files and can crash the game, so \
                         binding is disabled."
                    )
                };
                card =
                    card.child(Alert::warning("emu-tab-conflicts", message).with_size(Size::Small));
            }
            card
        }
    };

    // Installed emulator candidates.
    let candidates_card =
        detail_card(card_bg, border)
            .child(div().text_base().text_color(fg).child(format!(
                "Installed emulator packages ({})",
                status.map(|s| s.candidates.len()).unwrap_or(0)
            )))
            .map(|card| match status {
                Some(status) if !status.candidates.is_empty() => {
                    card.children(status.candidates.iter().map(|c| {
                        let (badge, color) = if c.usable {
                            ("Ready", success)
                        } else if !c.enabled {
                            ("Disabled", warning)
                        } else {
                            ("Unavailable", theme.colors.danger)
                        };
                        let is_bound =
                            binding.is_some_and(|b| b.extension_id.eq_ignore_ascii_case(&c.id));
                        let hover_border = if is_bound { accent } else { border };
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(border.opacity(0.0))
                            .hover(move |s| s.border_color(hover_border))
                            .bg(theme.colors.background)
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
                                            .gap(px(6.0))
                                            .child(div().text_sm().text_color(fg).child(format!(
                                                "{} v{}",
                                                c.display_name, c.version
                                            )))
                                            .when(is_bound, |r| {
                                                r.child(status_pill("Active binding", accent))
                                            }),
                                    )
                                    .child(status_pill(badge, color)),
                            )
                            .child(div().text_xs().text_color(muted).child(format!(
                                "id: {} · emulates: {} · target files: {}",
                                c.id,
                                c.emulates.as_deref().unwrap_or("—"),
                                if c.replaces.is_empty() {
                                    "—".to_string()
                                } else {
                                    c.replaces.join(", ")
                                }
                            )))
                            .when_some(c.problem.clone(), |d, problem| {
                                d.child(div().text_xs().text_color(warning).child(problem))
                            })
                    }))
                }
                _ => card.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("No emulator extensions installed."),
                ),
            });

    let detected_app = game
        .probe
        .as_ref()
        .and_then(|p| p.detected_app_id.clone())
        .map(
            |id| match game.probe.as_ref().and_then(|p| p.app_id_source.clone()) {
                Some(src) => format!("{id} · from {src}"),
                None => id,
            },
        )
        .unwrap_or_else(|| "Not detected".to_owned());
    let suggested = status
        .and_then(|s| s.suggested_app_id.clone())
        .unwrap_or_else(|| "—".to_owned());
    let variant = game
        .probe
        .as_ref()
        .and_then(|p| p.variant.as_ref())
        .map(|v| {
            if v.markers.is_empty() {
                v.kind.clone()
            } else {
                format!("{} ({})", v.kind, v.markers.join(", "))
            }
        })
        .unwrap_or_else(|| "Unknown".to_owned());

    let (current_identity, identity_profiles, active_profile) = {
        let st = view.state.read(cx);
        (
            st.identity.clone(),
            st.identity_profiles.clone(),
            st.active_identity_profile.clone(),
        )
    };
    let current_identity_text = match current_identity.as_ref() {
        Some(id) => format!(
            "{} · {} · {}",
            id.account_name,
            crate::identity_profiles::short_steam_id(&id.steam_id64),
            id.language
        ),
        None => "Not loaded yet".to_owned(),
    };
    let mut identity_card = detail_card(card_bg, border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(lucide_icon("icons/lock.svg", 15.0).text_color(accent))
                .child(
                    div()
                        .text_base()
                        .text_color(fg)
                        .child("Identity, profiles & targets"),
                ),
        )
        .child(row(
            "Current identity",
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(current_identity_text.clone())
                .when_some(active_profile.clone(), |r, name| {
                    r.child(status_pill(format!("Profile: {name}"), accent))
                }),
            fg,
            muted,
        ));
    if identity_profiles.is_empty() {
        identity_card = identity_card.child(row(
            "Identity profiles",
            div().child("No named profiles yet. Add them in Settings → Steam & Profile to quick-switch here."),
            fg,
            muted,
        ));
    } else {
        let mut chips = div().flex().items_center().flex_wrap().gap(px(6.0));
        for (idx, profile) in identity_profiles.iter().enumerate() {
            let apply_name = profile.name.clone();
            let is_active = active_profile
                .as_deref()
                .is_some_and(|active| active.eq_ignore_ascii_case(&profile.name))
                || current_identity
                    .as_ref()
                    .is_some_and(|id| profile.matches_identity(id));
            let state_entity = view.state.clone();
            chips = chips.child(
                Button::new(("emu-profile-apply", idx))
                    .when(is_active, |b| b.primary())
                    .when(!is_active, |b| b.outline())
                    .small()
                    .label(profile.name.clone())
                    .tooltip(format!(
                        "{} · {} · {}",
                        profile.account_name,
                        profile.short_steam_id(),
                        profile.language
                    ))
                    .on_click(move |_, _, cx| {
                        let name = apply_name.clone();
                        state_entity.update(cx, |s, cx| s.apply_identity_profile(&name, cx));
                    }),
            );
        }
        identity_card = identity_card.child(row(
            "Identity profiles",
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Quick switch applies the profile to the backend identity (configs.user.ini and {StoreUserId} saves); it takes effect at the next launch."),
                )
                .child(chips),
            fg,
            muted,
        ));
    }
    identity_card = identity_card
        .child(row(
            "Canonical ID",
            div().child(game.canonical_id.to_string()),
            fg,
            muted,
        ))
        .child(row("Detected App ID", div().child(detected_app), fg, muted))
        .child(row("Suggested App ID", div().child(suggested), fg, muted))
        .child(row("Probe variant", div().child(variant), fg, muted));
    if let Some(p) = game.probe.as_ref() {
        let dp = p.detected_dlc_ids.join(", ");
        identity_card = identity_card.child(row(
            "Detected DLC IDs",
            div().child(if dp.is_empty() { "—".to_owned() } else { dp }),
            fg,
            muted,
        ));
    }
    let profiles = &game.config_profiles;
    identity_card = identity_card.child(row(
        "Config profiles",
        if profiles.is_empty() {
            div().child("No config profiles")
        } else {
            div().children(profiles.iter().map(|p| {
                div().child(format!(
                    "{} · {} · {} file(s)",
                    p.name,
                    profile_target(&p.target),
                    p.files.len()
                ))
            }))
        },
        fg,
        muted,
    ));
    if let Some(status) = status {
        let targets: Vec<String> = status.targets.clone().unwrap_or_default();
        identity_card = identity_card.child(row(
            "Bind targets",
            if targets.is_empty() {
                div().child("No matching library folders found")
            } else {
                div().children(targets.into_iter().map(|t| div().child(t)))
            },
            fg,
            muted,
        ));
        let info = &status.info;
        if !info.overlay_blocked.is_empty() {
            identity_card = identity_card.child(
                div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(theme.colors.danger.opacity(0.12))
                    .border_1()
                    .border_color(theme.colors.danger.opacity(0.4))
                    .text_xs()
                    .text_color(theme.colors.danger)
                    .child(format!(
                        "Overlay blocked by protection: {}",
                        info.overlay_blocked.join(", ")
                    )),
            );
        }
        if info.overlay_ask_first {
            identity_card = identity_card.child(
                div()
                    .text_xs()
                    .text_color(warning)
                    .child("Anti-cheat or DRM is recorded: Lapis will ask before applying the emulator at launch."),
            );
        }
        if let Some(notice) = info.protection_notice.as_ref() {
            identity_card =
                identity_card.child(div().text_xs().text_color(muted).child(notice.clone()));
        }
        if matches!(info.install_origin, lapis_domain::InstallOrigin::Adopted) {
            identity_card = identity_card.child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child("Install folder is adopted (not delivered by a transfer)."),
            );
        }
    }

    // Emulated save folder & mode.
    let mode = view
        .emulator_save_dir
        .as_ref()
        .map(|d| d.mode)
        .unwrap_or_default();
    let mut saves_card = detail_card(card_bg, border).child(
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(lucide_icon("icons/folder-open.svg", 15.0).text_color(accent))
            .child(
                div()
                    .text_base()
                    .text_color(fg)
                    .child("Emulator save folder"),
            ),
    );
    match view.emulator_save_dir.as_ref() {
        Some(dir) => {
            saves_card = saves_card
                .child(row(
                    "Save folder",
                    div().child(dir.path.to_string_lossy().into_owned()),
                    fg,
                    muted,
                ))
                .child(row(
                    "Folder exists",
                    div().child(if dir.exists {
                        "Yes"
                    } else {
                        "No (created on first emulated launch)"
                    }),
                    fg,
                    muted,
                ));
        }
        None => {
            saves_card = saves_card.child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child("Loading emulator save folder…"),
            );
        }
    }
    let per_game = mode == EmulatorSaves::PerGame;
    let shared = mode == EmulatorSaves::Shared;
    saves_card = saves_card
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(6.0))
                .child(
                    Button::new("emu-mode-per-game")
                        .small()
                        .when(per_game, |b| b.primary())
                        .when(!per_game, |b| b.outline())
                        .label("One folder per game")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_emulator_saves_mode(EmulatorSaves::PerGame, cx)
                        })),
                )
                .child(
                    Button::new("emu-mode-shared")
                        .small()
                        .when(shared, |b| b.primary())
                        .when(!shared, |b| b.outline())
                        .label("Emulator shared folder")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_emulator_saves_mode(EmulatorSaves::Shared, cx)
                        })),
                )
                .child(
                    Button::new("emu-open-save-dir")
                        .outline()
                        .small()
                        .icon(lucide_icon("icons/folder-open.svg", 12.0).text_color(fg))
                        .label("Open save folder")
                        .on_click(cx.listener(|this, _, _, cx| this.open_emulator_save_dir(cx))),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child("The save mode takes effect at the next emulated launch; snapshots capture this folder either way."),
        );
    let state_pill = if game.state.has_files() {
        status_pill("Files present", success)
    } else {
        status_pill(
            match game.state {
                GameState::Catalog => "Catalog only",
                GameState::Available => "No files",
                _ => "Not installed",
            },
            muted,
        )
    };
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("Storefront emulator binding for this game"),
                )
                .child(state_pill),
        )
        .child(binding_card)
        .child(candidates_card)
        .child(identity_card)
        .child(saves_card)
}
