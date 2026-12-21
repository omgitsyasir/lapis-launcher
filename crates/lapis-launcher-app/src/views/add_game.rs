//! Obsidian-themed 3-step modal wizard for adding a local game folder to the library.

use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, PathPromptOptions, Render, StatefulInteractiveElement, Styled, Subscription,
    Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, Sizable, Size,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
    spinner::Spinner,
    theme::Theme,
};
use lapis_engine::{GameProbe, LibraryCandidate, ProbeTarget};
use lapis_launcher_core::EmulatorStatus;
use lapis_launcher_core::library_edit::AddGameInput;
use uuid::Uuid;

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, Route, ToastTone};
use crate::widgets::{LapisIcon, status_pill};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WizardStep {
    Folder,
    Match,
    Assets,
}
impl WizardStep {
    const ALL: [Self; 3] = [Self::Folder, Self::Match, Self::Assets];
    fn number(self) -> &'static str {
        match self {
            Self::Folder => "1",
            Self::Match => "2",
            Self::Assets => "3",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Folder => "Folder & Scan",
            Self::Match => "Executable & Match",
            Self::Assets => "Assets & Emulator",
        }
    }
}

type CloseCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Modal overlay wizard for adding a game from disk with explicit store-ID matching,
/// live asset pull terminal, and optional Steam Emulator binding.
pub struct AddGameView {
    state: Entity<LauncherState>,
    on_close: CloseCallback,
    step: WizardStep,
    folder_input: Entity<InputState>,
    title_input: Entity<InputState>,
    search_input: Entity<InputState>,
    probe: Option<GameProbe>,
    selected_exe: Option<String>,
    candidates: Vec<LibraryCandidate>,
    selected_canonical_id: Option<String>,
    probing: bool,
    searching: bool,
    submitting: bool,
    import_done: bool,
    import_progress: f32,
    import_logs: Vec<(String, String)>,
    added_game_id: Option<Uuid>,
    emulator_status: Option<EmulatorStatus>,
    binding_emu: bool,
    error: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl AddGameView {
    /// Creates the Add Game from Disk wizard modal.
    pub fn new(
        state: Entity<LauncherState>,
        on_close: CloseCallback,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let folder_input = make_input("C:\\Games\\My Game", window, cx);
        let title_input = make_input("Game title", window, cx);
        let search_input = make_input("Search Steam catalog to link metadata…", window, cx);
        let search_sub = cx.subscribe(&search_input, |this, _, event: &InputEvent, cx| {
            if matches!(
                event,
                InputEvent::PressEnter {
                    secondary: false,
                    ..
                }
            ) {
                this.search_matches(cx);
            }
        });
        let folder_sub = cx.subscribe(&folder_input, |this, _, event: &InputEvent, cx| {
            if matches!(
                event,
                InputEvent::PressEnter {
                    secondary: false,
                    ..
                }
            ) {
                this.scan_folder(cx);
            }
        });
        Self {
            state,
            on_close,
            step: WizardStep::Folder,
            folder_input,
            title_input,
            search_input,
            probe: None,
            selected_exe: None,
            candidates: Vec::new(),
            selected_canonical_id: None,
            probing: false,
            searching: false,
            submitting: false,
            import_done: false,
            import_progress: 0.0,
            import_logs: Vec::new(),
            added_game_id: None,
            emulator_status: None,
            binding_emu: false,
            error: None,
            _subscriptions: vec![search_sub, folder_sub],
        }
    }

    fn browse_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select game folder".into()),
        });
        let (folder_input, title_input, search_input) = (
            self.folder_input.clone(),
            self.title_input.clone(),
            self.search_input.clone(),
        );
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let path_str = path.to_string_lossy().to_string();
            let inferred = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            let _ = cx.update(|window, cx| {
                folder_input.update(cx, |s, cx| s.set_value(path_str, window, cx));
                if title_input.read(cx).value().trim().is_empty() && !inferred.is_empty() {
                    title_input.update(cx, |s, cx| s.set_value(inferred.clone(), window, cx));
                    search_input.update(cx, |s, cx| s.set_value(inferred, window, cx));
                }
            });
            let _ = this.update(cx, |v, cx| {
                v.error = None;
                cx.notify();
            });
        })
        .detach();
    }

    fn scan_folder(&mut self, cx: &mut Context<Self>) {
        let folder = self.folder_input.read(cx).value().trim().to_string();
        if folder.is_empty() {
            self.error = Some("Enter or browse to a game folder first.".to_string());
            cx.notify();
            return;
        }
        self.probing = true;
        self.error = None;
        cx.notify();
        let (backend, entity) = (self.state.read(cx).backend.clone(), cx.entity());
        spawn_with_result(
            cx,
            async move {
                backend
                    .probe_game_folder(ProbeTarget::Path(PathBuf::from(folder)))
                    .await
            },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    this.probing = false;
                    match res {
                        Ok(probe) => {
                            if this.selected_canonical_id.is_none()
                                && let Some(app_id) = &probe.detected_app_id
                            {
                                this.selected_canonical_id = Some(format!("steam:{app_id}"));
                            }
                            this.selected_exe =
                                probe.exe_candidates.first().map(|c| c.path.clone());
                            this.probe = Some(probe);
                            this.step = WizardStep::Match;
                        }
                        Err(err) => this.error = Some(err.message),
                    }
                    cx.notify();
                });
            },
        );
    }

    fn search_matches(&mut self, cx: &mut Context<Self>) {
        let query = self.search_input.read(cx).value().trim().to_string();
        if query.is_empty() {
            return;
        }
        self.searching = true;
        self.error = None;
        cx.notify();
        let (backend, entity) = (self.state.read(cx).backend.clone(), cx.entity());
        spawn_with_result(
            cx,
            async move { backend.search_games(query, 8, None).await },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    this.searching = false;
                    match res {
                        Ok(r) => this.candidates = r.candidates,
                        Err(err) => this.error = Some(err.message),
                    }
                    cx.notify();
                });
            },
        );
    }

    fn start_import_and_pull(&mut self, cx: &mut Context<Self>) {
        let (install_dir, title) = (
            self.folder_input.read(cx).value().trim().to_string(),
            self.title_input.read(cx).value().trim().to_string(),
        );
        if install_dir.is_empty() || title.is_empty() {
            self.error = Some("Folder path and game title are required.".to_string());
            cx.notify();
            return;
        }
        let cid_opt = self.selected_canonical_id.clone();
        let input = AddGameInput {
            title: title.clone(),
            install_dir: install_dir.clone(),
            canonical_id: cid_opt.clone(),
            executable: self.selected_exe.clone(),
        };
        self.step = WizardStep::Assets;
        self.submitting = true;
        self.import_done = false;
        self.import_progress = 15.0;
        self.import_logs.clear();
        self.import_logs
            .push(("info".into(), format!("Adding \"{title}\" to library…")));
        self.error = None;
        cx.notify();

        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        let data_dir = backend.data_dir();
        let is_mock = backend.is_mock();
        spawn_with_result(
            cx,
            async move {
                let mut logs: Vec<(String, String)> = Vec::new();
                let game = backend.add_local_game(input).await?;
                let id = game.id;
                logs.push(("ok".into(), format!("Added \"{}\" (id: {id})", game.title)));

                let cid = game.canonical_id.to_string();
                let steam_app_id = cid.strip_prefix("steam:").map(str::to_owned);
                if let Some(app_id) = &steam_app_id {
                    logs.push(("ok".into(), format!("Linked Steam App ID {app_id}")));
                } else {
                    logs.push((
                        "warn".into(),
                        "No Steam App ID linked — local metadata only".into(),
                    ));
                }

                // Pull metadata & artwork immediately during import.
                match backend.refresh_metadata(id, false).await {
                    Ok(_) => logs.push(("ok".into(), "Metadata & store artwork pulled".into())),
                    Err(err) => {
                        logs.push(("warn".into(), format!("Metadata refresh: {}", err.message)))
                    }
                }

                // Fetch details to report what was found vs missing.
                match backend.game_details(cid.clone()).await {
                    Ok(Some(d)) => {
                        logs.push((
                            if d.art.cover.is_some() { "ok" } else { "miss" }.into(),
                            if d.art.cover.is_some() {
                                "Cover poster found".into()
                            } else {
                                "Cover poster missing".into()
                            },
                        ));
                        logs.push((
                            if d.art.hero.is_some() { "ok" } else { "miss" }.into(),
                            if d.art.hero.is_some() {
                                "Hero banner found".into()
                            } else {
                                "Hero banner missing".into()
                            },
                        ));
                        logs.push((
                            if d.short_description.is_some() {
                                "ok"
                            } else {
                                "miss"
                            }
                            .into(),
                            if d.short_description.is_some() {
                                "Store description found".into()
                            } else {
                                "Store description missing".into()
                            },
                        ));
                        logs.push((
                            if !d.achievements.is_empty() {
                                "ok"
                            } else {
                                "miss"
                            }
                            .into(),
                            format!("Achievements: {} found", d.achievements.len()),
                        ));
                        logs.push((
                            if !d.screenshots.is_empty() {
                                "ok"
                            } else {
                                "miss"
                            }
                            .into(),
                            format!(
                                "Media: {} trailer(s), {} screenshot(s)",
                                d.trailers.len(),
                                d.screenshots.len()
                            ),
                        ));
                    }
                    _ => logs.push((
                        "miss".into(),
                        "Store details not returned by provider".into(),
                    )),
                }

                // Warm Steam snapshot cache + host scan (redistributables & save dirs).
                if !is_mock && let Some(app_id) = steam_app_id {
                    let dir_opt = Some(PathBuf::from(install_dir));
                    let snap = tokio::task::spawn_blocking(move || {
                        lapis_launcher_core::steam_snapshot::load_or_fetch(
                            data_dir.as_deref(),
                            &app_id,
                            false,
                        )
                    })
                    .await
                    .ok()
                    .flatten();
                    if let Some(s) = snap {
                        logs.push((
                            "ok".into(),
                            format!(
                                "Steam snapshot cached ({} save rule(s), {} DLC, {} depot(s))",
                                s.save_rules.len(),
                                s.dlc.len(),
                                s.depots.len()
                            ),
                        ));
                        let rules = s.save_rules.clone();
                        if let Ok(scan) = tokio::task::spawn_blocking(move || {
                            lapis_launcher_core::host_scan::scan_host(&rules, dir_opt.as_deref())
                        })
                        .await
                        {
                            let present =
                                scan.redistributables.iter().filter(|r| r.present).count();
                            logs.push((
                                "ok".into(),
                                format!(
                                    "Host scan: {present}/{} runtime(s) present, {} save dir(s) found",
                                    scan.redistributables.len(),
                                    scan.discovered_saves.len()
                                ),
                            ));
                        }
                    } else {
                        logs.push(("miss".into(), "Steam snapshot cache unavailable".into()));
                    }
                }

                let emu = backend.emulator_status(id).await.ok();
                if let Some(e) = &emu {
                    logs.push((
                        if e.candidates.is_empty() {
                            "miss"
                        } else {
                            "ok"
                        }
                        .into(),
                        format!("Steam Emulator: {} candidate(s) ready", e.candidates.len()),
                    ));
                }

                Ok::<
                    (Uuid, String, Vec<(String, String)>, Option<EmulatorStatus>),
                    lapis_engine::EngineError,
                >((id, game.title, logs, emu))
            },
            move |res, cx| match res {
                Ok((id, name, logs, emu)) => {
                    state.update(cx, |s, cx| {
                        s.refresh_games(cx);
                        s.push_toast(format!("Added {name}"), ToastTone::Success, cx);
                        s.import_existing_saves(id, false, cx);
                    });
                    let _ = weak.update(cx, |this, cx| {
                        this.submitting = false;
                        this.import_done = true;
                        this.import_progress = 100.0;
                        this.import_logs.extend(logs);
                        this.added_game_id = Some(id);
                        this.emulator_status = emu;
                        cx.notify();
                    });
                }
                Err(err) => {
                    let _ = weak.update(cx, |this, cx| {
                        this.submitting = false;
                        this.import_logs
                            .push(("err".into(), format!("Import failed: {}", err.message)));
                        this.error = Some(err.message);
                        cx.notify();
                    });
                }
            },
        );
    }

    fn bind_emu_candidate(&mut self, ext_id: String, cx: &mut Context<Self>) {
        let Some(game_id) = self.added_game_id else {
            return;
        };
        let app_id = self
            .selected_canonical_id
            .as_deref()
            .and_then(|cid| cid.strip_prefix("steam:"))
            .map(str::to_owned)
            .unwrap_or_default();
        self.binding_emu = true;
        cx.notify();
        let (backend, state, weak) = (
            self.state.read(cx).backend.clone(),
            self.state.clone(),
            cx.entity().downgrade(),
        );
        spawn_with_result(
            cx,
            async move {
                backend
                    .bind_emulator(game_id, ext_id.clone(), app_id, true, None)
                    .await?;
                Ok::<Option<EmulatorStatus>, lapis_engine::EngineError>(
                    backend.emulator_status(game_id).await.ok(),
                )
            },
            move |res, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.binding_emu = false;
                    match res {
                        Ok(status) => {
                            this.emulator_status = status;
                            this.import_logs
                                .push(("ok".into(), "Bound Steam emulator".into()));
                        }
                        Err(err) => {
                            this.import_logs
                                .push(("err".into(), format!("Bind failed: {}", err.message)));
                            this.error = Some(err.message);
                        }
                    }
                    cx.notify();
                });
                state.update(cx, |s, cx| s.refresh_games(cx));
            },
        );
    }

    fn open_added_game(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.added_game_id {
            self.state.update(cx, |s, cx| {
                s.navigate(Route::GameDetail(id), cx);
            });
        }
        (self.on_close)(window, cx);
    }
}

impl Render for AddGameView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let (on_close, close_btn) = (self.on_close.clone(), self.on_close.clone());

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(20.0))
            .py(px(16.0))
            .border_b_1()
            .border_color(theme.colors.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        Icon::new(LapisIcon::Cartridge)
                            .with_size(px(18.0))
                            .text_color(theme.colors.primary),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.colors.foreground)
                            .child("Add Game from Disk"),
                    ),
            )
            .child(
                Button::new("add-game-close")
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(IconName::Close))
                    .on_click(move |_, w, cx| (close_btn)(w, cx)),
            );

        let stepper = div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(20.0))
            .py(px(12.0))
            .border_b_1()
            .border_color(theme.colors.border)
            .children(WizardStep::ALL.iter().map(|s| {
                let active = *s == self.step;
                let done = (*s as u8) < (self.step as u8);
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .bg(if active || done {
                                theme.colors.primary
                            } else {
                                theme.colors.secondary
                            })
                            .text_color(if active || done {
                                theme.colors.primary_foreground
                            } else {
                                theme.colors.muted_foreground
                            })
                            .child(s.number()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(if active {
                                theme.colors.foreground
                            } else {
                                theme.colors.muted_foreground
                            })
                            .child(s.label()),
                    )
            }));

        let body: AnyElement = match self.step {
            WizardStep::Folder => self.render_step_folder(&theme, cx),
            WizardStep::Match => self.render_step_match(&theme, cx),
            WizardStep::Assets => self.render_step_assets(&theme, cx),
        };

        let error_bar = self.error.as_ref().map(|msg| {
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
                .child(msg.clone())
        });
        let modal = div()
            .id("add-game-modal")
            .w(px(640.0))
            .max_h(px(640.0))
            .flex()
            .flex_col()
            .rounded(px(14.0))
            .bg(theme.colors.popover)
            .border_1()
            .border_color(theme.colors.border)
            .overflow_hidden()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(header)
            .child(stepper)
            .child(
                div()
                    .flex_1()
                    .overflow_y_scrollbar()
                    .p(px(20.0))
                    .child(body),
            )
            .when_some(error_bar, |d, bar| d.child(bar))
            .child(self.render_footer(&theme, cx));
        div()
            .id("add-game-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.colors.background.opacity(0.76))
            .on_click(move |_, w, cx| (on_close)(w, cx))
            .child(modal)
    }
}

impl AddGameView {
    fn render_step_folder(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.muted_foreground)
                    .child("Select an installed game directory to scan for executables."),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_1().child(Input::new(&self.folder_input)))
                    .child(
                        Button::new("add-game-browse")
                            .outline()
                            .label("Browse…")
                            .on_click(cx.listener(|t, _, w, cx| t.browse_folder(w, cx))),
                    ),
            )
            .when(self.probing, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(Spinner::new().with_size(Size::Small))
                        .child("Scanning folder…"),
                )
            })
            .into_any_element()
    }

    fn render_step_match(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let exes = self
            .probe
            .as_ref()
            .map(|p| p.exe_candidates.as_slice())
            .unwrap_or(&[]);
        let mut exe_list = div().flex().flex_col().gap(px(6.0));
        if exes.is_empty() {
            exe_list = exe_list.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("No executables detected; you can configure launch actions later."),
            );
        } else {
            for (idx, exe) in exes.iter().take(6).enumerate() {
                let selected = self.selected_exe.as_deref() == Some(exe.path.as_str());
                let path = exe.path.clone();
                exe_list = exe_list.child(
                    div()
                        .id(("add-exe", idx))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(if selected {
                            theme.colors.primary
                        } else {
                            theme.colors.border
                        })
                        .bg(if selected {
                            theme.colors.primary.opacity(0.12)
                        } else {
                            theme.colors.secondary.opacity(0.5)
                        })
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected_exe = Some(path.clone());
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.foreground)
                                .child(exe.path.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(format!("score {}", exe.score)),
                        ),
                );
            }
        }

        let matched_badge = self.selected_canonical_id.as_ref().map(|cid| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(8.0))
                .bg(theme.colors.primary.opacity(0.14))
                .border_1()
                .border_color(theme.colors.primary.opacity(0.45))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.primary)
                        .child(format!("Matched: {cid}")),
                )
                .child(
                    Button::new("clear-match")
                        .ghost()
                        .xsmall()
                        .label("Clear match")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.selected_canonical_id = None;
                            cx.notify();
                        })),
                )
        });

        let mut cand_list = div().flex().flex_col().gap(px(4.0));
        for (idx, item) in self.candidates.iter().enumerate() {
            let (cid, title) = (
                item.candidate.canonical_id.to_string(),
                item.candidate.title.clone(),
            );
            let selected = self.selected_canonical_id.as_deref() == Some(cid.as_str());
            let (cid_click, title_click) = (cid.clone(), title.clone());
            cand_list = cand_list.child(
                div()
                    .id(("add-match", idx))
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(7.0))
                    .border_1()
                    .border_color(if selected {
                        theme.colors.primary
                    } else {
                        theme.colors.border
                    })
                    .bg(if selected {
                        theme.colors.primary.opacity(0.12)
                    } else {
                        gpui::transparent_black()
                    })
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.selected_canonical_id = Some(cid_click.clone());
                        this.title_input
                            .update(cx, |s, cx| s.set_value(title_click.clone(), w, cx));
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(cid),
                    ),
            );
        }

        let probe_pills = self.probe.as_ref().map(|p| {
            let mut row = div().flex().flex_wrap().gap(px(6.0));
            let pill = |label: String, bg: gpui::Hsla, fg: gpui::Hsla| {
                div()
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(bg.opacity(0.16))
                    .border_1()
                    .border_color(bg.opacity(0.4))
                    .text_xs()
                    .text_color(fg)
                    .child(label)
            };
            if let Some(app_id) = &p.detected_app_id {
                let src = p.app_id_source.as_deref().unwrap_or("offline");
                row = row.child(pill(
                    format!("App ID {app_id} ({src})"),
                    theme.colors.primary,
                    theme.colors.primary,
                ));
            }
            if let Some(build) = &p.build_id {
                row = row.child(pill(
                    format!("Build {build}"),
                    theme.colors.info,
                    theme.colors.info,
                ));
            }
            if let Some(arch) = &p.architecture {
                row = row.child(pill(
                    arch.clone(),
                    theme.colors.muted_foreground,
                    theme.colors.foreground,
                ));
            }
            if let Some(engine) = &p.engine {
                row = row.child(pill(
                    engine.clone(),
                    theme.colors.muted_foreground,
                    theme.colors.foreground,
                ));
            }
            if let Some(variant) = &p.variant
                && variant.kind != "unknown"
            {
                let color = if variant.kind == "emulated" {
                    theme.colors.warning
                } else {
                    theme.colors.info
                };
                row = row.child(pill(format!("Variant: {}", variant.kind), color, color));
            }
            if !p.detected_dlc_ids.is_empty() {
                row = row.child(pill(
                    format!("{} DLC/depot ID(s)", p.detected_dlc_ids.len()),
                    theme.colors.success,
                    theme.colors.success,
                ));
            }
            row
        });

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .when_some(probe_pills, |d, row| d.child(row))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(field_label("Primary Executable", theme))
                    .child(exe_list),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(field_label("Game Title", theme))
                    .child(Input::new(&self.title_input)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(field_label("Optional Steam Match", theme))
                    .when_some(matched_badge, |d, b| d.child(b))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(div().flex_1().child(Input::new(&self.search_input)))
                            .child(
                                Button::new("add-game-search")
                                    .outline()
                                    .label(if self.searching {
                                        "Searching…"
                                    } else {
                                        "Search"
                                    })
                                    .disabled(self.searching)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.search_matches(cx)),
                                    ),
                            ),
                    )
                    .child(cand_list),
            )
            .into_any_element()
    }

    fn render_step_assets(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut terminal = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .p(px(12.0))
            .rounded(px(8.0))
            .bg(theme.colors.background)
            .border_1()
            .border_color(theme.colors.border)
            .max_h(px(210.0))
            .overflow_y_scrollbar();
        for (level, line) in &self.import_logs {
            let (tag, color) = match level.as_str() {
                "ok" => ("[ok]", theme.colors.success),
                "warn" => ("[warn]", theme.colors.warning),
                "err" => ("[err]", theme.colors.danger),
                "miss" => ("[miss]", theme.colors.muted_foreground),
                _ => ("[..]", theme.colors.primary),
            };
            terminal = terminal.child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .text_xs()
                    .child(div().flex_shrink_0().text_color(color).child(tag))
                    .child(
                        div()
                            .min_w_0()
                            .text_color(theme.colors.foreground.opacity(0.9))
                            .child(line.clone()),
                    ),
            );
        }

        let emu_card = if self.import_done {
            let status = self.emulator_status.as_ref();
            let bound_id = status
                .and_then(|s| s.binding.as_ref())
                .map(|b| b.extension_id.clone());
            let candidates = status.map(|s| s.candidates.as_slice()).unwrap_or(&[]);
            let mut card = div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .p(px(12.0))
                .rounded(px(10.0))
                .bg(theme.colors.secondary.opacity(0.55))
                .border_1()
                .border_color(theme.colors.border)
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
                                    Icon::new(LapisIcon::EmulatorShield)
                                        .with_size(px(15.0))
                                        .text_color(theme.colors.primary),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(theme.colors.foreground)
                                        .child("Steam Emulator Setup"),
                                ),
                        )
                        .when_some(bound_id.clone(), |r, _| {
                            r.child(status_pill("Bound", theme.colors.success))
                        }),
                );
            if candidates.is_empty() {
                card = card.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("No Steam emulator extensions detected for this title."),
                );
            } else {
                for (idx, c) in candidates.iter().enumerate() {
                    let is_bound = bound_id.as_deref() == Some(c.id.as_str());
                    let ext_id = c.id.clone();
                    card = card.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(10.0))
                            .p(px(8.0))
                            .rounded(px(7.0))
                            .bg(theme.colors.background)
                            .border_1()
                            .border_color(if is_bound {
                                theme.colors.success.opacity(0.55)
                            } else {
                                theme.colors.border
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.colors.foreground)
                                            .child(c.display_name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.colors.muted_foreground)
                                            .child(c.id.clone()),
                                    ),
                            )
                            .child(
                                Button::new(("add-bind-emu", idx))
                                    .with_size(Size::XSmall)
                                    .when(is_bound, |b| b.outline().disabled(true).label("Bound"))
                                    .when(!is_bound, |b| {
                                        b.primary()
                                            .disabled(self.binding_emu)
                                            .label("Bind")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.bind_emu_candidate(ext_id.clone(), cx);
                                            }))
                                    }),
                            ),
                    );
                }
            }
            Some(card)
        } else {
            None
        };

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .when(self.submitting, |r| {
                        r.child(Spinner::new().with_size(Size::Small))
                    })
                    .child(div().text_sm().text_color(theme.colors.foreground).child(
                        if self.submitting {
                            "Importing & pulling assets…"
                        } else if self.import_done {
                            "Import complete — review log & optional emulator setup"
                        } else {
                            "Import finished with errors"
                        },
                    )),
            )
            .child(
                gpui_kit::component::progress::Progress::new("add-game-progress")
                    .value(self.import_progress)
                    .color(theme.colors.primary),
            )
            .child(terminal)
            .when_some(emu_card, |d, c| d.child(c))
            .into_any_element()
    }

    fn render_footer(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let on_cancel = self.on_close.clone();
        let left = match self.step {
            WizardStep::Folder => Button::new("add-cancel")
                .ghost()
                .label("Cancel")
                .on_click(move |_, w, cx| (on_cancel)(w, cx)),
            WizardStep::Match => {
                Button::new("add-back-1")
                    .ghost()
                    .label("Back")
                    .on_click(cx.listener(|t, _, _, cx| {
                        t.step = WizardStep::Folder;
                        cx.notify();
                    }))
            }
            WizardStep::Assets => Button::new("add-close-done")
                .ghost()
                .label(if self.import_done { "Close" } else { "Back" })
                .disabled(self.submitting)
                .on_click(cx.listener(|t, _, w, cx| {
                    if t.import_done {
                        (t.on_close)(w, cx);
                    } else {
                        t.step = WizardStep::Match;
                        cx.notify();
                    }
                })),
        };
        let right = match self.step {
            WizardStep::Folder => Button::new("add-scan")
                .primary()
                .label(if self.probing {
                    "Scanning…"
                } else {
                    "Scan Folder"
                })
                .disabled(self.probing)
                .on_click(cx.listener(|t, _, _, cx| t.scan_folder(cx))),
            WizardStep::Match => Button::new("add-next")
                .primary()
                .label("Add & Pull Assets")
                .on_click(cx.listener(|t, _, _, cx| t.start_import_and_pull(cx))),
            WizardStep::Assets => Button::new("add-open-game")
                .primary()
                .label(if self.submitting {
                    "Pulling Assets…"
                } else {
                    "Open Game"
                })
                .disabled(!self.import_done || self.submitting)
                .on_click(cx.listener(|t, _, w, cx| t.open_added_game(w, cx))),
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(20.0))
            .py(px(14.0))
            .border_t_1()
            .border_color(theme.colors.border)
            .child(left)
            .child(right)
    }
}

fn make_input(
    placeholder: &'static str,
    window: &mut Window,
    cx: &mut Context<AddGameView>,
) -> Entity<InputState> {
    cx.new(|cx| {
        let mut input = InputState::new(window, cx);
        input.set_placeholder(placeholder, window, cx);
        input
    })
}
fn field_label(text: &'static str, theme: &Theme) -> impl IntoElement {
    div()
        .text_xs()
        .text_color(theme.colors.muted_foreground)
        .child(text)
}
