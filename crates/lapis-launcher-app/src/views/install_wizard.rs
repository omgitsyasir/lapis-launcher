//! Smart Install wizard: source choice (Depot/Server), destination folder, build/depot/scope
//! options, disk-space check, and confirmation. Also drives the game update flow.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, PathPromptOptions, Render, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputState},
    scroll::ScrollableElement,
    theme::Theme,
};
use lapis_domain::{DepotRef, GameEntity, GameSource, GameSourceKind, TransferKind};
use lapis_engine::{EngineError, TransferRequestDto};

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};
use crate::widgets::{LapisIcon, format_bytes, status_pill};

/// Request stored in launcher state to open the install/update wizard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallWizardRequest {
    pub game_id: uuid::Uuid,
    pub update: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WizardStep {
    Source,
    Destination,
    Options,
    Confirm,
}

impl WizardStep {
    const ALL: [Self; 4] = [
        Self::Source,
        Self::Destination,
        Self::Options,
        Self::Confirm,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Source => "1 · Source",
            Self::Destination => "2 · Destination",
            Self::Options => "3 · Build & Scope",
            Self::Confirm => "4 · Confirm",
        }
    }

    fn next(self) -> Option<Self> {
        match self {
            Self::Source => Some(Self::Destination),
            Self::Destination => Some(Self::Options),
            Self::Options => Some(Self::Confirm),
            Self::Confirm => None,
        }
    }

    fn prev(self) -> Option<Self> {
        match self {
            Self::Source => None,
            Self::Destination => Some(Self::Source),
            Self::Options => Some(Self::Destination),
            Self::Confirm => Some(Self::Options),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InstallQuality {
    Full,
    Core,
    Custom,
}

impl InstallQuality {
    const ALL: [Self; 3] = [Self::Full, Self::Core, Self::Custom];

    fn label(self) -> &'static str {
        match self {
            Self::Full => "Full install",
            Self::Core => "Core files only",
            Self::Custom => "Custom / let driver decide",
        }
    }

    fn slug(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Core => "core",
            Self::Custom => "custom",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BuildChoice {
    label: String,
    build_id: Option<String>,
    branch: Option<String>,
    depots: Vec<DepotRef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DiskReport {
    destination: PathBuf,
    required: Option<u64>,
    free: Option<u64>,
    error: Option<String>,
}

impl DiskReport {
    fn insufficient(&self) -> bool {
        matches!((self.required, self.free), (Some(req), Some(free)) if req > free)
    }
}

type CloseCb = Rc<dyn Fn(&mut Window, &mut App)>;

/// Modal Smart Install / Update wizard.
pub struct InstallWizardView {
    state: Entity<LauncherState>,
    on_close: CloseCb,
    game_id: uuid::Uuid,
    update: bool,
    sources: Vec<GameSource>,
    source_idx: usize,
    step: WizardStep,
    dest_input: Entity<InputState>,
    builds: Vec<BuildChoice>,
    build_idx: usize,
    quality: InstallQuality,
    scope_all: bool,
    selected_depots: HashSet<String>,
    disk: Option<DiskReport>,
    disk_busy: bool,
    busy: bool,
    error: Option<String>,
    _dest_sub: gpui::Subscription,
}

fn deliverable_sources(game: &GameEntity) -> Vec<GameSource> {
    game.sources
        .iter()
        .filter(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server))
        .cloned()
        .collect()
}

fn default_destination(state: &LauncherState, game: &GameEntity, update: bool) -> PathBuf {
    if update && let Some(dir) = game.install_dir.clone() {
        return dir;
    }
    let data_dir = state
        .backend
        .data_dir()
        .unwrap_or_else(|| PathBuf::from("lapis-data"));
    data_dir
        .join("games")
        .join(game.canonical_id.to_string().replace(':', "-"))
}

fn build_choices(game: &GameEntity) -> Vec<BuildChoice> {
    let mut choices: Vec<BuildChoice> = Vec::new();
    let mut push = |choice: BuildChoice| {
        if choice.build_id.is_some()
            && !choices
                .iter()
                .any(|c| c.build_id == choice.build_id && c.branch == choice.branch)
        {
            choices.push(choice);
        }
    };
    if let Some(check) = game.version_check.as_ref() {
        push(BuildChoice {
            label: format!("Latest checked build {}", check.latest_build_id),
            build_id: Some(check.latest_build_id.clone()),
            branch: check.branch.clone(),
            depots: check.depots.clone(),
        });
    }
    if let Some(version) = game.available_version.as_ref() {
        let build = version.build_id.clone().unwrap_or_else(|| "unknown".into());
        push(BuildChoice {
            label: format!(
                "Available{} build {build}",
                version
                    .label
                    .as_ref()
                    .map(|l| format!(" {l}"))
                    .unwrap_or_default()
            ),
            build_id: version.build_id.clone(),
            branch: version.branch.clone(),
            depots: version.depots.clone(),
        });
    }
    if game.version_check.is_none() && game.available_version.is_none() {
        let installed = game
            .version
            .as_ref()
            .and_then(|v| v.build_id.clone())
            .or_else(|| game.probe.as_ref().and_then(|p| p.build_id.clone()));
        choices.push(BuildChoice {
            label: match installed.as_deref() {
                Some(build) => format!("Source default (library build {build})"),
                None => "Source default (newest build offered by the driver)".to_owned(),
            },
            build_id: installed,
            branch: game.version.as_ref().and_then(|v| v.branch.clone()),
            depots: game
                .version
                .as_ref()
                .map(|v| v.depots.clone())
                .unwrap_or_default(),
        });
    }
    choices
}

impl InstallWizardView {
    pub fn new(
        state: Entity<LauncherState>,
        request: InstallWizardRequest,
        on_close: CloseCb,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let game = state
            .read(cx)
            .games
            .iter()
            .find(|g| g.id == request.game_id)
            .cloned();
        let sources = game.as_ref().map(deliverable_sources).unwrap_or_default();
        let builds = game.as_ref().map(build_choices).unwrap_or_default();
        let default_dest = game
            .as_ref()
            .map(|g| default_destination(state.read(cx), g, request.update))
            .unwrap_or_default();
        let dest_text = default_dest.to_string_lossy().into_owned();
        let dest_input = cx.new(|cx| {
            let mut input = InputState::new(window, cx);
            input.set_placeholder(
                "Absolute destination folder, e.g. D:\\Games\\Title",
                window,
                cx,
            );
            if !dest_text.is_empty() {
                input.set_value(dest_text, window, cx);
            }
            input
        });
        let dest_sub = cx.subscribe(
            &dest_input,
            |this, _, _: &gpui_kit::component::input::InputEvent, cx| {
                this.disk = None;
                this.error = None;
                cx.notify();
            },
        );
        let selected_depots: HashSet<String> = builds
            .first()
            .map(|b| b.depots.iter().map(|d| d.depot_id.clone()).collect())
            .unwrap_or_default();
        Self {
            state,
            on_close,
            game_id: request.game_id,
            update: request.update,
            sources,
            source_idx: 0,
            step: WizardStep::Source,
            dest_input,
            builds,
            build_idx: 0,
            quality: InstallQuality::Full,
            scope_all: true,
            selected_depots,
            disk: None,
            disk_busy: false,
            busy: false,
            error: None,
            _dest_sub: dest_sub,
        }
    }

    fn game(&self, cx: &App) -> Option<GameEntity> {
        self.state
            .read(cx)
            .games
            .iter()
            .find(|g| g.id == self.game_id)
            .cloned()
    }

    fn destination(&self, cx: &App) -> PathBuf {
        PathBuf::from(self.dest_input.read(cx).value().trim())
    }

    fn browse_dest(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select install destination folder".into()),
        });
        let dest_input = self.dest_input.clone();
        cx.spawn_in(window, async move |_, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let text = path.to_string_lossy().into_owned();
            let _ = cx.update(|w, cx| {
                dest_input.update(cx, |i, cx| i.set_value(text, w, cx));
            });
        })
        .detach();
    }

    fn set_step(&mut self, step: WizardStep, cx: &mut Context<Self>) {
        self.step = step;
        self.error = None;
        cx.notify();
    }

    fn go_next(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.error = None;
        match self.step {
            WizardStep::Source => {
                if self.sources.is_empty() {
                    self.error = Some(
                        "No deliverable Depot or Server source is configured for this game.".into(),
                    );
                    cx.notify();
                    return;
                }
                self.step = WizardStep::Destination;
            }
            WizardStep::Destination => {
                let dest = self.destination(cx);
                if dest.as_os_str().is_empty() || !dest.is_absolute() {
                    self.error = Some("Enter an absolute destination folder path.".into());
                    cx.notify();
                    return;
                }
                self.run_disk_check(cx);
                self.step = WizardStep::Options;
            }
            WizardStep::Options => {
                self.run_disk_check(cx);
                self.step = WizardStep::Confirm;
            }
            WizardStep::Confirm => {}
        }
        cx.notify();
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Some(prev) = self.step.prev() {
            self.step = prev;
            self.error = None;
            cx.notify();
        }
    }

    fn run_disk_check(&mut self, cx: &mut Context<Self>) {
        let dest = self.destination(cx);
        if dest.as_os_str().is_empty() || !dest.is_absolute() {
            self.disk = Some(DiskReport {
                destination: dest,
                required: None,
                free: None,
                error: Some("Destination is not an absolute path.".into()),
            });
            cx.notify();
            return;
        }
        let required = self.game(cx).and_then(|g| g.install_size_bytes);
        self.disk_busy = true;
        cx.notify();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move {
                let probe = dest.clone();
                let free = tokio::task::spawn_blocking(move || free_space_bytes(&probe))
                    .await
                    .ok()
                    .flatten();
                DiskReport {
                    destination: dest,
                    required,
                    free,
                    error: None,
                }
            },
            move |report, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.disk_busy = false;
                    this.disk = Some(report);
                    cx.notify();
                });
            },
        );
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(game) = self.game(cx) else {
            return;
        };
        let Some(source) = self.sources.get(self.source_idx).cloned() else {
            self.error = Some("Choose a download source first.".into());
            cx.notify();
            return;
        };
        let destination = self.destination(cx);
        if destination.as_os_str().is_empty() || !destination.is_absolute() {
            self.error = Some("Destination must be an absolute folder path.".into());
            cx.notify();
            return;
        }
        let kind = match source.kind {
            GameSourceKind::Depot => TransferKind::Depot,
            _ => TransferKind::ServerDownload,
        };
        let build = self.builds.get(self.build_idx);
        let selected_depots: Vec<DepotRef> = build
            .map(|b| {
                b.depots
                    .iter()
                    .filter(|d| self.scope_all || self.selected_depots.contains(&d.depot_id))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let driver_state = serde_json::json!({
            "wizard": if self.update { "update" } else { "install" },
            "source": {
                "kind": format!("{:?}", source.kind),
                "driverKey": source.driver_key,
                "scope": source.scope,
                "externalKey": source.external_key,
            },
            "build": {
                "buildId": build.and_then(|b| b.build_id.clone()),
                "branch": build.and_then(|b| b.branch.clone()),
                "label": build.map(|b| b.label.clone()),
                "depots": selected_depots.iter().map(|d| serde_json::json!({
                    "depotId": d.depot_id,
                    "manifestId": d.manifest_id,
                })).collect::<Vec<_>>(),
            },
            "quality": self.quality.slug(),
            "scope": if self.scope_all { "all" } else { "selected" },
            "depotScope": if selected_depots.is_empty() { "driver-default" } else { "explicit" },
        })
        .to_string();
        let req = TransferRequestDto {
            canonical_id: game.canonical_id.clone(),
            title: game.title.clone(),
            source,
            driver_key: self.sources[self.source_idx].driver_key.clone(),
            kind,
            destination,
            expected_tree_hash: None,
            driver_state: Some(driver_state),
            metadata: game.metadata.clone(),
        };
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let game_id = self.game_id;
        let update = self.update;
        let win = window.window_handle();
        let on_close = self.on_close.clone();
        self.busy = true;
        self.error = None;
        cx.notify();
        spawn_with_result(
            cx,
            async move {
                let snapshot = if update {
                    Some(
                        backend
                            .snapshot_before_update(game_id, "preUpdate".to_owned())
                            .await?,
                    )
                } else {
                    None
                };
                let enqueued = backend.enqueue_transfer(req).await?;
                Ok::<_, EngineError>((snapshot, enqueued))
            },
            move |res, cx| match res {
                Ok((snapshot, enqueued)) => {
                    let title = enqueued.job.title.clone();
                    let already = enqueued.already_active;
                    let save_id = snapshot.and_then(|s| s.save_id);
                    state.update(cx, |s, cx| {
                        s.apply_transfer_job(enqueued.job, cx);
                        s.set_drawer_tab(crate::state::DrawerTab::Transfers, cx);
                        s.refresh_games(cx);
                        if update {
                            let snap = save_id
                                .as_deref()
                                .map(|id| format!(" · pre-update save snapshot {id}"))
                                .unwrap_or_else(|| {
                                    " · no save files found for pre-update snapshot".into()
                                });
                            s.log_event(format!("Update queued: {title}{snap}"));
                            s.push_toast(
                                format!("Update queued: {title}{snap}"),
                                ToastTone::Success,
                                cx,
                            );
                        } else if already {
                            s.push_toast(
                                format!("{title} is already downloading"),
                                ToastTone::Info,
                                cx,
                            );
                        } else {
                            s.log_event(format!("Download queued: {title}"));
                            s.push_toast(
                                format!("Download queued: {title}"),
                                ToastTone::Success,
                                cx,
                            );
                        }
                    });
                    let _ = cx.update_window(win, |_, w, cx| (on_close)(w, cx));
                }
                Err(err) => {
                    let msg = err.message;
                    state.update(cx, |s, cx| {
                        s.push_toast(
                            format!(
                                "{} failed: {msg}",
                                if update { "Update" } else { "Install" }
                            ),
                            ToastTone::Error,
                            cx,
                        )
                    });
                    // Closing on failure keeps the wizard simple: the toast carries the error.
                    let _ = cx.update_window(win, |_, w, cx| (on_close)(w, cx));
                }
            },
        );
    }
}

impl Render for InstallWizardView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let game = self.game(cx);
        let game_title = game
            .as_ref()
            .map(|g| g.title.clone())
            .unwrap_or_else(|| "Unknown game".to_owned());
        let busy = self.busy;
        let current_step = self.step;

        let steps = div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .flex_wrap()
            .children(WizardStep::ALL.iter().copied().map(|step| {
                let active = step == current_step;
                let reachable = step as usize <= current_step as usize;
                div()
                    .id(("install-step", step as usize))
                    .px(px(9.0))
                    .py(px(5.0))
                    .rounded(px(7.0))
                    .border_1()
                    .border_color(if active {
                        theme.colors.primary.opacity(0.7)
                    } else {
                        theme.colors.border
                    })
                    .bg(if active {
                        theme.colors.primary.opacity(0.16)
                    } else {
                        theme.colors.muted
                    })
                    .text_xs()
                    .text_color(if active {
                        theme.colors.primary
                    } else {
                        theme.colors.muted_foreground
                    })
                    .cursor_pointer()
                    .child(step.title())
                    .when(reachable && !busy, |d| {
                        d.on_click(cx.listener(move |this, _, _, cx| this.set_step(step, cx)))
                    })
            }));

        let body = match self.step {
            WizardStep::Source => self.render_source(&theme, cx),
            WizardStep::Destination => self.render_destination(&theme, cx),
            WizardStep::Options => self.render_options(&game, &theme, cx),
            WizardStep::Confirm => self.render_confirm(&game, &theme, cx),
        };

        let mut footer = div().flex().items_center().justify_between().gap(px(8.0));
        let cancel_close = self.on_close.clone();
        footer = footer.child(
            Button::new("install-wizard-cancel")
                .ghost()
                .disabled(busy)
                .label("Cancel")
                .on_click(move |_, w, cx| (cancel_close)(w, cx)),
        );
        let mut nav = div().flex().items_center().gap(px(8.0));
        if self.step.prev().is_some() {
            nav = nav.child(
                Button::new("install-wizard-back")
                    .outline()
                    .disabled(busy)
                    .label("Back")
                    .on_click(cx.listener(|this, _, _, cx| this.go_back(cx))),
            );
        }
        if self.step.next().is_some() {
            nav = nav.child(
                Button::new("install-wizard-next")
                    .primary()
                    .disabled(busy)
                    .label("Next")
                    .on_click(cx.listener(|this, _, _, cx| this.go_next(cx))),
            );
        } else {
            nav = nav.child(
                Button::new("install-wizard-confirm")
                    .primary()
                    .loading(busy)
                    .disabled(busy || self.sources.is_empty())
                    .label(if self.update {
                        "Snapshot & Update"
                    } else {
                        "Install Game"
                    })
                    .on_click(cx.listener(|this, _, w, cx| this.submit(w, cx))),
            );
        }
        footer = footer.child(nav);

        let modal = div()
            .id("install-wizard-card")
            .w(px(640.0))
            .max_h(px(660.0))
            .flex()
            .flex_col()
            .rounded(px(14.0))
            .bg(theme.colors.popover)
            .border_1()
            .border_color(theme.colors.border)
            .shadow_lg()
            .overflow_hidden()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(20.0))
                    .py(px(14.0))
                    .border_b_1()
                    .border_color(theme.colors.border)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                Icon::new(LapisIcon::DownloadBolt)
                                .with_size(px(18.0))
                                .text_color(theme.colors.primary),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.colors.foreground)
                                            .child(format!(
                                                "{} · {game_title}",
                                                if self.update { "Update Game" } else { "Smart Install" }
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.colors.muted_foreground)
                                            .child(if self.update {
                                                "Takes a pre-update save snapshot, then queues the download into the install folder."
                                            } else {
                                                "Choose a source, destination, and scope before queuing the download."
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        Button::new("install-wizard-close")
                            .ghost()
                            .xsmall()
                            .disabled(busy)
                            .label("×")
                            .on_click({
                                let close = self.on_close.clone();
                                move |_, w, cx| (close)(w, cx)
                            }),
                    ),
            )
            .child(div().px(px(20.0)).pt(px(14.0)).child(steps))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .p(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(body),
            )
            .when_some(self.error.clone(), |d, err| {
                d.child(
                    div()
                        .mx(px(20.0))
                        .mb(px(8.0))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(8.0))
                        .bg(theme.colors.danger.opacity(0.14))
                        .border_1()
                        .border_color(theme.colors.danger.opacity(0.4))
                        .text_xs()
                        .text_color(theme.colors.danger)
                        .child(err),
                )
            })
            .child(
                div()
                    .px(px(20.0))
                    .py(px(14.0))
                    .border_t_1()
                    .border_color(theme.colors.border)
                    .child(footer),
            );
        let close = self.on_close.clone();
        div()
            .id("install-wizard-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.colors.overlay.opacity(0.72))
            .on_click(move |_, w, cx| {
                if !busy {
                    (close)(w, cx);
                }
            })
            .child(modal)
            .into_any_element()
    }
}

fn chip(
    id: (&'static str, usize),
    label: &str,
    active: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(7.0))
        .border_1()
        .border_color(if active {
            theme.colors.primary.opacity(0.7)
        } else {
            theme.colors.border
        })
        .bg(if active {
            theme.colors.primary.opacity(0.16)
        } else {
            theme.colors.muted
        })
        .text_xs()
        .text_color(if active {
            theme.colors.primary
        } else {
            theme.colors.muted_foreground
        })
        .cursor_pointer()
        .child(label.to_owned())
}

fn info_line(label: &'static str, value: String, theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .w(px(120.0))
                .flex_shrink_0()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_color(theme.colors.foreground)
                .child(value),
        )
}

impl InstallWizardView {
    fn render_source(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap(px(8.0)).child(
            div()
                .text_sm()
                .text_color(theme.colors.foreground)
                .child("Choose where the files come from"),
        );
        if self.sources.is_empty() {
            col = col.child(
                div()
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(theme.colors.warning.opacity(0.45))
                    .bg(theme.colors.warning.opacity(0.10))
                    .text_xs()
                    .text_color(theme.colors.warning)
                    .child("No deliverable Depot or Server source is configured for this game yet. Add a source via Extensions or Settings → Server & Sync, then retry."),
            );
        }
        for (idx, source) in self.sources.iter().enumerate() {
            let selected = idx == self.source_idx;
            let kind_label = match source.kind {
                GameSourceKind::Depot => "Depot",
                GameSourceKind::Server => "Server",
                _ => "Source",
            };
            col = col.child(
                div()
                    .id(("install-source", idx))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(if selected {
                        theme.colors.primary.opacity(0.7)
                    } else {
                        theme.colors.border
                    })
                    .bg(if selected {
                        theme.colors.primary.opacity(0.10)
                    } else {
                        theme.colors.secondary.opacity(0.45)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.source_idx = idx;
                        this.error = None;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div().text_sm().text_color(theme.colors.foreground).child(
                                    source
                                        .label
                                        .clone()
                                        .filter(|l| !l.trim().is_empty())
                                        .unwrap_or_else(|| source.driver_key.clone()),
                                ),
                            )
                            .child(status_pill(
                                kind_label,
                                if selected {
                                    theme.colors.primary
                                } else {
                                    theme.colors.info
                                },
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(format!(
                                "driver: {} · external key: {}{}",
                                source.driver_key,
                                source.external_key,
                                if source.scope.is_empty() {
                                    String::new()
                                } else {
                                    format!(" · scope: {}", source.scope)
                                }
                            )),
                    ),
            );
        }
        col.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("Depot sources usually come from a depot acquisition tool; Server sources come from a configured Lapis/LANCommander server."),
        )
        .into_any_element()
    }

    fn render_destination(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let game = self.game(cx);
        let estimate = game.as_ref().and_then(|g| g.install_size_bytes);
        let dest = self.destination(cx);
        let disk_box = self.render_disk_box(theme);
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.foreground)
                    .child("Destination folder"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .child(Input::new(&self.dest_input).cleanable(false)),
                    )
                    .child(
                        Button::new("install-wizard-browse")
                            .outline()
                            .disabled(self.busy)
                            .label("Browse…")
                            .on_click(cx.listener(|this, _, w, cx| this.browse_dest(w, cx))),
                    ),
            )
            .child(info_line("Destination", dest.to_string_lossy().into_owned(), theme))
            .child(info_line(
                "Estimated size",
                estimate
                    .map(format_bytes)
                    .unwrap_or_else(|| "Unknown until the source reports it".to_owned()),
                theme,
            ))
            .child(disk_box)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Button::new("install-wizard-check-disk")
                            .outline()
                            .small()
                            .loading(self.disk_busy)
                            .disabled(self.disk_busy || self.busy)
                            .label("Re-check disk space")
                            .on_click(cx.listener(|this, _, _, cx| this.run_disk_check(cx))),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child("Disk space is read from your OS; updating an installed game defaults to its current folder."),
                    ),
            )
            .into_any_element()
    }

    fn render_disk_box(&self, theme: &Theme) -> AnyElement {
        let Some(report) = &self.disk else {
            return div()
                .p(px(12.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.secondary.opacity(0.45))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(if self.disk_busy {
                    "Checking free disk space…"
                } else {
                    "Disk space has not been checked for this folder yet."
                })
                .into_any_element();
        };
        let (color, headline) = if let Some(err) = report.error.as_ref() {
            (theme.colors.danger, format!("Disk check error: {err}"))
        } else if report.insufficient() {
            (
                theme.colors.danger,
                "Not enough free space for the estimated size.".to_owned(),
            )
        } else if report.free.is_some() {
            (
                theme.colors.success,
                "Enough free space for the estimated size (or size unknown).".to_owned(),
            )
        } else {
            (
                theme.colors.warning,
                "Free disk space could not be read on this system.".to_owned(),
            )
        };
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .p(px(12.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(color.opacity(0.45))
            .bg(color.opacity(0.08))
            .child(div().text_xs().text_color(color).child(headline))
            .child(info_line(
                "Required",
                report
                    .required
                    .map(format_bytes)
                    .unwrap_or_else(|| "Unknown".to_owned()),
                theme,
            ))
            .child(info_line(
                "Free space",
                report
                    .free
                    .map(format_bytes)
                    .unwrap_or_else(|| "Unknown".to_owned()),
                theme,
            ))
            .into_any_element()
    }

    fn render_options(
        &self,
        game: &Option<GameEntity>,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let _ = game;
        let build = self.builds.get(self.build_idx);
        let known_depots: Vec<(String, Option<String>)> = build
            .map(|b| {
                b.depots
                    .iter()
                    .map(|d| (d.depot_id.clone(), d.manifest_id.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("These choices are sent to the acquisition driver in driverState; the engine stores them as opaque driver detail, so the driver decides which hints it honors."),
            );

        // Build / branch choice.
        let mut build_chips = div().flex().items_center().flex_wrap().gap(px(6.0));
        if self.builds.is_empty() {
            build_chips = build_chips.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("No builds known yet — check latest version or let the driver pick."),
            );
        } else {
            for (idx, choice) in self.builds.iter().enumerate() {
                let active = idx == self.build_idx;
                build_chips = build_chips.child(
                    chip(("install-build", idx), &choice.label, active, theme).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.build_idx = idx;
                            let depots = this
                                .builds
                                .get(idx)
                                .map(|b| b.depots.iter().map(|d| d.depot_id.clone()).collect())
                                .unwrap_or_default();
                            this.selected_depots = depots;
                            cx.notify();
                        }),
                    ),
                );
            }
        }
        col = col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.colors.foreground)
                        .child("Build / branch"),
                )
                .child(build_chips),
        );

        // Quality.
        let mut quality_chips = div().flex().items_center().flex_wrap().gap(px(6.0));
        for quality in InstallQuality::ALL {
            let active = quality == self.quality;
            quality_chips = quality_chips.child(
                chip(
                    ("install-quality", quality as usize),
                    quality.label(),
                    active,
                    theme,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.quality = quality;
                    cx.notify();
                })),
            );
        }
        col = col.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.colors.foreground)
                        .child("Quality / content"),
                )
                .child(quality_chips),
        );

        // Depot scope.
        let mut scope_col = div().flex().flex_col().gap(px(6.0)).child(
            div()
                .text_sm()
                .text_color(theme.colors.foreground)
                .child("Depot scope"),
        );
        if known_depots.is_empty() {
            scope_col = scope_col.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("No depot list is exposed for this build. The driver chooses the full depot set."),
            );
        } else {
            scope_col = scope_col
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(6.0))
                        .child(
                            chip(
                                ("install-scope", 0),
                                &format!("All depots ({})", known_depots.len()),
                                self.scope_all,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.scope_all = true;
                                cx.notify();
                            })),
                        )
                        .child(
                            chip(
                                ("install-scope", 1),
                                &format!("Selected ({})", self.selected_depots.len()),
                                !self.scope_all,
                                theme,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.scope_all = false;
                                cx.notify();
                            })),
                        ),
                )
                .child(
                    div().flex().flex_col().gap(px(4.0)).children(
                        known_depots
                            .iter()
                            .enumerate()
                            .map(|(idx, (depot_id, manifest_id))| {
                                let id = depot_id.clone();
                                let checked =
                                    self.scope_all || self.selected_depots.contains(depot_id);
                                let meta = manifest_id
                                    .as_ref()
                                    .map(|m| format!("manifest {m}"))
                                    .unwrap_or_else(|| "default manifest".to_owned());
                                Checkbox::new(("install-depot", idx))
                                    .checked(checked)
                                    .disabled(self.scope_all || self.busy)
                                    .label(format!("Depot {depot_id} · {meta}"))
                                    .on_click(cx.listener(move |this, next: &bool, _, cx| {
                                        if *next {
                                            this.selected_depots.insert(id.clone());
                                        } else {
                                            this.selected_depots.remove(&id);
                                        }
                                        cx.notify();
                                    }))
                            }),
                    ),
                );
        }
        col = col.child(scope_col);
        col.into_any_element()
    }

    fn render_confirm(
        &self,
        game: &Option<GameEntity>,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = game
            .as_ref()
            .map(|g| g.title.clone())
            .unwrap_or_else(|| "Unknown game".to_owned());
        let source = self.sources.get(self.source_idx);
        let source_text = source
            .map(|s| {
                format!(
                    "{:?} · {} · {}",
                    s.kind,
                    s.label.clone().unwrap_or_else(|| s.driver_key.clone()),
                    s.scope
                )
            })
            .unwrap_or_else(|| "—".to_owned());
        let dest = self.destination(cx);
        let build = self.builds.get(self.build_idx);
        let build_text = build
            .map(|b| {
                format!(
                    "{} · branch {} · build {}",
                    b.label,
                    b.branch.clone().unwrap_or_else(|| "default".into()),
                    b.build_id
                        .clone()
                        .unwrap_or_else(|| "driver default".into())
                )
            })
            .unwrap_or_else(|| "Driver default".to_owned());
        let depot_count = build
            .map(|b| {
                if self.scope_all {
                    b.depots.len()
                } else {
                    b.depots
                        .iter()
                        .filter(|d| self.selected_depots.contains(&d.depot_id))
                        .count()
                }
            })
            .unwrap_or(0);
        let disk_text = self
            .disk
            .as_ref()
            .map(|d| {
                if let Some(err) = d.error.as_ref() {
                    format!("Disk check error: {err}")
                } else {
                    format!(
                        "required {} · free {}",
                        d.required
                            .map(format_bytes)
                            .unwrap_or_else(|| "unknown".into()),
                        d.free.map(format_bytes).unwrap_or_else(|| "unknown".into())
                    )
                }
            })
            .unwrap_or_else(|| "Not checked".to_owned());
        let warning = self.disk.as_ref().is_some_and(DiskReport::insufficient);
        let update_note = self.update.then(|| {
            div()
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.info.opacity(0.45))
                .bg(theme.colors.info.opacity(0.08))
                .text_xs()
                .text_color(theme.colors.info)
                .child("Update flow: pins current saves as a preUpdate snapshot, then queues the download over the install folder. The backend has no rollback API: the snapshot ID is shown in the toast and the previous build would need a manual reinstall.")
        });
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.colors.foreground)
                    .child(format!(
                        "{} {title}",
                        if self.update { "Review update for" } else { "Review install for" }
                    )),
            )
            .child(info_line("Source", source_text, theme))
            .child(info_line("Destination", dest.to_string_lossy().into_owned(), theme))
            .child(info_line("Build", build_text, theme))
            .child(info_line(
                "Quality",
                format!(
                    "{} · scope {} · {} depot(s)",
                    self.quality.label(),
                    if self.scope_all { "all" } else { "selected" },
                    depot_count
                ),
                theme,
            ))
            .child(info_line("Disk space", disk_text, theme))
            .when(warning, |d| {
                d.child(
                    div()
                        .p(px(10.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(theme.colors.danger.opacity(0.45))
                        .bg(theme.colors.danger.opacity(0.10))
                        .text_xs()
                        .text_color(theme.colors.danger)
                        .child("Free space is below the estimated install size. You can still queue it, but the transfer may fail with disk.full."),
                )
            })
            .when_some(update_note, |d, note| d.child(note))
            .into_any_element()
    }
}

/// Reads available free bytes for the volume that holds `dest` (nearest existing ancestor).
pub fn free_space_bytes(dest: &Path) -> Option<u64> {
    let mut probe = dest.to_path_buf();
    loop {
        if probe.exists() {
            break;
        }
        if !probe.pop() || probe.as_os_str().is_empty() {
            return None;
        }
    }
    #[cfg(target_os = "windows")]
    {
        let escaped = probe.to_string_lossy().replace('\'', "''");
        let script = format!(
            "$r=[System.IO.Path]::GetPathRoot('{escaped}'); $d=[System.IO.DriveInfo]::new($r); [string]$d.AvailableFreeSpace"
        );
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse::<u64>()
            .ok()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let output = std::process::Command::new("df")
            .arg("-Pk")
            .arg(&probe)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let line = text.lines().last()?;
        let avail_kb = line.split_whitespace().nth(3)?.parse::<u64>().ok()?;
        Some(avail_kb.saturating_mul(1024))
    }
}
