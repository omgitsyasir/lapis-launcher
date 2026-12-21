//! Unified Settings Workspace with left category rail and scrollable section body.

mod add_remote;
mod appearance;
mod appearance_polish;
mod discord_activity_ui;
pub mod discord_art;
mod discord_art_ui;
mod discord_buttons;
pub(crate) mod discord_config;
mod discord_diag_ui;
mod discord_presence;
mod discord_preview;
mod discord_preview_model;
pub mod discord_profiles;
mod discord_profiles_ui;
mod discord_rules;
mod discord_template;
mod discord_templates;
mod discord_templates_ui;
mod discord_ui;
mod power_cards;
mod power_ui;
mod processors;
mod profile_discord;
mod scripts;
mod sync;
mod system;
mod theme_editor;

use std::collections::HashMap;

use gpui::{
    AppContext, Context, Div, ElementId, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, IconName, IndexPath, Sizable, StyledExt,
    color_picker::ColorPickerEvent,
    input::{InputEvent, InputState},
    scroll::ScrollableElement,
    select::{SearchableVec, SelectState},
    theme::Theme,
};
use lapis_domain::{EmulatorSaves, ProcessorSettings, ScriptHookKind, ScriptsSettings};
use lapis_engine::{DeviceDto, ScriptReport, StorageUsage};
use lapis_launcher_core::{AppInfo, UpdateInfo, steam_language::STEAM_LANGUAGES};
use serde_json::{Map, Value};

use crate::anim;
use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, Route, SettingsSection};
use crate::widgets::{LapisIcon, count_pill};
use profile_discord::SteamLanguageItem;

/// Full-page Settings workspace synced with `Route::Settings(section)`.
pub struct SettingsView {
    pub state: Entity<LauncherState>,
    pub(super) devices: Vec<DeviceDto>,
    pub(super) storage: Option<StorageUsage>,
    pub(super) emulator_saves: EmulatorSaves,
    pub(super) scripts_settings: Option<ScriptsSettings>,
    pub(super) processor_settings: Option<ProcessorSettings>,
    pub(super) app_info: Option<AppInfo>,
    pub(super) update_info: Option<UpdateInfo>,
    pub(super) update_checked: bool,
    pub(super) update_error: Option<String>,
    pub(super) checking_update: bool,
    pub(super) busy_storage: bool,
    pub(super) busy_conflict: Option<String>,
    pub(super) busy_remote: Option<String>,
    pub(super) remote_feedback: HashMap<String, (bool, String)>,
    pub(super) unlock_remote: Option<(String, String, bool)>,
    pub(super) remote_passphrase_input: Entity<InputState>,
    pub(super) busy_identity: bool,
    pub(super) busy_discord: bool,
    pub(super) discord_save_queued: bool,
    pub(super) busy_processor: bool,
    pub(super) proc_id_input: Entity<InputState>,
    pub(super) proc_name_input: Entity<InputState>,
    pub(super) proc_path_input: Entity<InputState>,
    pub(super) proc_args_input: Entity<InputState>,
    pub(super) proc_output_input: Entity<InputState>,
    pub(super) proc_timeout_input: Entity<InputState>,
    pub(super) preset_name_input: Entity<InputState>,
    pub(super) profile_name_input: Entity<InputState>,
    pub(super) script_dialog: Option<(
        ScriptHookKind,
        Entity<crate::views::scripts::ScriptHookDialog>,
    )>,
    pub(super) script_reports: HashMap<ScriptHookKind, Result<ScriptReport, String>>,
    pub(super) script_testing: Option<ScriptHookKind>,
    pub(super) device_name_input: Entity<InputState>,
    pub(super) account_name_input: Entity<InputState>,
    pub(super) steam_id_input: Entity<InputState>,
    pub(self) lang_select: Entity<SelectState<SearchableVec<SteamLanguageItem>>>,
    pub(super) discord_app_id_input: Entity<InputState>,
    pub(super) discord_form: Option<discord_config::DiscordForm>,
    pub(super) discord_original: Map<String, Value>,
    pub(super) discord_line1_template_input: Entity<InputState>,
    pub(super) discord_line2_template_input: Entity<InputState>,
    pub(super) discord_large_text_input: Entity<InputState>,
    pub(super) discord_small_text_input: Entity<InputState>,
    pub(super) discord_ui: discord_ui::DiscordUi,
    pub(super) pending_sync_identity: bool,
    pub(super) pending_sync_discord: Option<Option<String>>,
    pub(super) pending_sync_discord_form: bool,
    pub(super) pending_sync_device_name: Option<String>,
    add_remote_dialog: Option<Entity<add_remote::AddRemoteDialog>>,
    pub(super) power: power_ui::PowerUi,
    _subscriptions: Vec<Subscription>,
}

impl SettingsView {
    /// Creates the unified Settings Workspace and loads initial backend settings.
    pub fn new(state: Entity<LauncherState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_id = state.read(cx).identity.clone();
        let initial_name = initial_id
            .as_ref()
            .map(|i| i.account_name.as_str())
            .unwrap_or("");
        let initial_sid = initial_id
            .as_ref()
            .map(|i| i.steam_id64.as_str())
            .unwrap_or("");
        let initial_lang = initial_id
            .as_ref()
            .map(|i| i.language.as_str())
            .unwrap_or("english");

        let device_name_input = make_input("This device name…", "", window, cx);
        let account_name_input = make_input("Player", initial_name, window, cx);
        let steam_id_input = make_input("76561198000000000", initial_sid, window, cx);
        let discord_app_id_input =
            make_input("17-20 digit Discord Application ID.", "", window, cx);
        let proc_id_input = make_input("e.g. steamless", "", window, cx);
        let proc_name_input = make_input("e.g. Steamless CLI", "", window, cx);
        let proc_path_input = make_input(
            "e.g. C:\\\\Tools\\\\Steamless\\\\Steamless.CLI.exe",
            "",
            window,
            cx,
        );
        let proc_args_input = make_input(
            "Arguments, e.g. {input} {output}",
            "{input} {output}",
            window,
            cx,
        );
        let proc_output_input =
            make_input("Output pattern, e.g. {exeName}", "{exeName}", window, cx);
        let proc_timeout_input = make_input("Timeout seconds (1-3600)", "120", window, cx);
        let preset_name_input = make_input("Custom preset name…", "", window, cx);
        let profile_name_input =
            make_input("Profile name, e.g. Deck / Main / Alt…", "", window, cx);
        let discord_line1_template_input =
            make_input("Custom line 1 template, e.g. {status}", "", window, cx);
        let discord_line2_template_input = make_input(
            "Custom line 2 template, e.g. {playtime} played",
            "",
            window,
            cx,
        );
        let discord_large_text_input =
            make_input("Large image hover text, e.g. {title}", "", window, cx);
        let discord_small_text_input =
            make_input("Small image hover text, e.g. Lapis", "", window, cx);
        let remote_passphrase_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).masked(true);
            s.set_placeholder("Enter encryption passphrase…", window, cx);
            s
        });

        let lang_items: Vec<SteamLanguageItem> = STEAM_LANGUAGES
            .iter()
            .map(|(steam, bcp47)| SteamLanguageItem {
                value: (*steam).to_string(),
                label: format!("{steam} ({bcp47})").into(),
            })
            .collect();
        let selected_lang_ix = lang_items
            .iter()
            .position(|i| i.value == initial_lang)
            .map(IndexPath::new);
        let lang_select = cx.new(|cx| {
            SelectState::new(SearchableVec::new(lang_items), selected_lang_ix, window, cx)
                .searchable(true)
        });

        let state_sub = cx.observe(&state, |_, _, cx| cx.notify());
        let power = power_ui::PowerUi::new(&state, window, cx);
        let discord_ui = discord_ui::DiscordUi::new(window, cx);
        let mut subs = vec![state_sub];
        for (picker, input) in [
            (&power.theme_bg_picker, &power.theme_bg_input),
            (&power.theme_surface_picker, &power.theme_surface_input),
            (&power.theme_fg_picker, &power.theme_fg_input),
        ] {
            let input = input.clone();
            subs.push(cx.subscribe_in(
                picker,
                window,
                move |_this, _picker, event: &ColorPickerEvent, window, cx| {
                    if let ColorPickerEvent::Change(Some(color)) = event {
                        let hex = crate::theme_profile::hex_from_hsla(*color);
                        input.update(cx, |state, cx| state.set_value(hex, window, cx));
                    }
                },
            ));
        }
        for input in [
            &discord_line1_template_input,
            &discord_line2_template_input,
            &discord_large_text_input,
            &discord_small_text_input,
        ] {
            subs.push(cx.subscribe(input, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }));
        }
        let mut view = Self {
            state,
            devices: Vec::new(),
            storage: None,
            emulator_saves: EmulatorSaves::PerGame,
            scripts_settings: None,
            processor_settings: None,
            app_info: None,
            update_info: None,
            update_checked: false,
            update_error: None,
            checking_update: false,
            busy_storage: false,
            busy_conflict: None,
            busy_remote: None,
            remote_feedback: HashMap::new(),
            unlock_remote: None,
            remote_passphrase_input,
            busy_identity: false,
            busy_discord: false,
            discord_save_queued: false,
            busy_processor: false,
            proc_id_input,
            proc_name_input,
            proc_path_input,
            proc_args_input,
            proc_output_input,
            proc_timeout_input,
            preset_name_input,
            profile_name_input,
            script_dialog: None,
            script_reports: HashMap::new(),
            script_testing: None,
            device_name_input,
            account_name_input,
            steam_id_input,
            lang_select,
            discord_app_id_input,
            discord_form: None,
            discord_original: Map::new(),
            discord_line1_template_input,
            discord_line2_template_input,
            discord_large_text_input,
            discord_small_text_input,
            discord_ui,
            pending_sync_identity: false,
            pending_sync_discord: None,
            pending_sync_discord_form: false,
            pending_sync_device_name: None,
            add_remote_dialog: None,
            power,
            _subscriptions: subs,
        };
        view.reload_all(cx);
        view
    }

    /// Loads devices, storage, emulator mode, scripts/processor, identity, and Discord App ID.
    pub fn reload_all(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let app_storage = backend
            .data_dir()
            .map(|dir| crate::maintenance::app_storage_stats(&dir));
        spawn_with_result(
            cx,
            async move {
                (
                    backend.devices().await.ok(),
                    backend.storage_usage(false).await.ok(),
                    backend.emulator_saves_mode().await.ok(),
                    backend.scripts_settings().await.ok(),
                    backend.processor_settings().await.ok(),
                    backend.app_info().await.ok(),
                    backend.get_identity().await.ok(),
                    backend.get_discord_app_id().await.ok(),
                    backend
                        .extension_config("lapis-discord".to_owned())
                        .await
                        .ok(),
                )
            },
            move |(devices, storage, emu, scripts, proc_cfg, app_info, id, app_id, discord_cfg),
                  cx| {
                if let Some(identity) = id.clone() {
                    state.update(cx, |s, cx| {
                        s.identity = Some(identity);
                        cx.notify();
                    });
                }
                let _ = weak.update(cx, |this, cx| {
                    if app_storage.is_some() {
                        this.power.app_storage = app_storage;
                    }
                    if let Some(devs) = devices {
                        this.pending_sync_device_name = devs
                            .iter()
                            .find(|d| d.is_this_device)
                            .map(|d| d.name.clone());
                        this.devices = devs;
                    }
                    if storage.is_some() {
                        this.storage = storage;
                    }
                    if let Some(mode) = emu {
                        this.emulator_saves = mode;
                    }
                    if scripts.is_some() {
                        this.scripts_settings = scripts;
                    }
                    if proc_cfg.is_some() {
                        this.processor_settings = proc_cfg;
                    }
                    if app_info.is_some() {
                        this.app_info = app_info;
                    }
                    if id.is_some() {
                        this.pending_sync_identity = true;
                    }
                    if let Some(maybe_id) = app_id {
                        this.pending_sync_discord = Some(maybe_id);
                    }
                    if let Some(dto) = discord_cfg {
                        let mut loaded = discord_config::load(&dto.value);
                        // Keep the form in step with the local preference when the stored config
                        // still has the schema default rather than our explicit `true`.
                        if dto.value.get("browsing") != Some(&Value::Bool(true))
                            && state.read(cx).discord_browse_rpc
                        {
                            loaded.form.browsing = true;
                        }
                        let browsing = loaded.form.browsing;
                        this.discord_form = Some(loaded.form);
                        this.discord_original = loaded.original;
                        this.pending_sync_discord_form = true;
                        this.discord_save_queued = false;
                        state.update(cx, |s, cx| {
                            if s.discord_browse_rpc != browsing {
                                s.discord_browse_rpc = browsing;
                                s.persist_prefs();
                                cx.notify();
                            }
                        });
                    }
                    cx.notify();
                });
            },
        );
    }

    fn flush_pending_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sync_id = self.pending_sync_identity;
        let sync_discord = self.pending_sync_discord.take();
        let sync_form = self.pending_sync_discord_form;
        let sync_device = self.pending_sync_device_name.take();
        if !sync_id && sync_discord.is_none() && !sync_form && sync_device.is_none() {
            return;
        }
        self.pending_sync_identity = false;
        self.pending_sync_discord_form = false;
        let identity = if sync_id {
            self.state.read(cx).identity.clone()
        } else {
            None
        };
        let form_text = if sync_form {
            self.discord_form.as_ref().map(|f| {
                (
                    f.line1_template.clone(),
                    f.line2_template.clone(),
                    f.large_image_text.clone(),
                    f.small_image_text.clone(),
                )
            })
        } else {
            None
        };
        let (acc_in, sid_in, lang_sel, disc_in, dev_in) = (
            self.account_name_input.clone(),
            self.steam_id_input.clone(),
            self.lang_select.clone(),
            self.discord_app_id_input.clone(),
            self.device_name_input.clone(),
        );
        let (l1_in, l2_in, large_in, small_in) = (
            self.discord_line1_template_input.clone(),
            self.discord_line2_template_input.clone(),
            self.discord_large_text_input.clone(),
            self.discord_small_text_input.clone(),
        );
        window.defer(cx, move |window, cx| {
            if let Some(id) = identity {
                acc_in.update(cx, |i, cx| i.set_value(id.account_name, window, cx));
                sid_in.update(cx, |i, cx| i.set_value(id.steam_id64, window, cx));
                lang_sel.update(cx, |s, cx| s.set_selected_value(&id.language, window, cx));
            }
            if let Some(maybe_app_id) = sync_discord {
                disc_in.update(cx, |i, cx| {
                    i.set_value(maybe_app_id.unwrap_or_default(), window, cx)
                });
            }
            if let Some((l1, l2, large, small)) = form_text {
                l1_in.update(cx, |i, cx| i.set_value(l1, window, cx));
                l2_in.update(cx, |i, cx| i.set_value(l2, window, cx));
                large_in.update(cx, |i, cx| i.set_value(large, window, cx));
                small_in.update(cx, |i, cx| i.set_value(small, window, cx));
            }
            if let Some(dev_name) = sync_device {
                dev_in.update(cx, |i, cx| i.set_value(dev_name, window, cx));
            }
        });
    }

    pub(super) fn open_add_remote(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let dlg = cx.new(|cx| {
            add_remote::AddRemoteDialog::new(
                state,
                std::rc::Rc::new(move |_, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.add_remote_dialog = None;
                        cx.notify();
                    });
                }),
                window,
                cx,
            )
        });
        self.add_remote_dialog = Some(dlg);
        cx.notify();
    }

    fn active_section(&self, cx: &gpui::App) -> SettingsSection {
        match self.state.read(cx).route {
            Route::Settings(section) => section,
            _ => SettingsSection::Appearance,
        }
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.flush_pending_inputs(window, cx);
        let theme = cx.theme().clone();
        let active = self.active_section(cx);
        let scale = self.state.read(cx).ui_scale;
        let conflicts = self.state.read(cx).conflict_count();
        const NAV_ROW_H: f32 = 36.0;
        const NAV_GAP: f32 = 4.0;
        let active_idx = SettingsSection::ALL
            .iter()
            .position(|s| *s == active)
            .unwrap_or(0) as f32;
        let indicator_y = anim::slide_to(
            "settings-nav-indicator",
            active_idx * (NAV_ROW_H + NAV_GAP),
            220,
            window,
            cx,
        );
        let discord_detected = self
            .state
            .read(cx)
            .discord_status
            .as_ref()
            .is_some_and(|d| d.detected);

        let mut nav_list = div().relative().flex().flex_col().gap(px(NAV_GAP));
        nav_list = nav_list
            .child(
                div()
                    .absolute()
                    .top(px(indicator_y))
                    .left_0()
                    .right_0()
                    .h(px(NAV_ROW_H))
                    .rounded(px(8.0))
                    .bg(theme.colors.sidebar_accent),
            )
            .child(
                div()
                    .absolute()
                    .top(px(indicator_y))
                    .left(px(-16.0))
                    .h(px(NAV_ROW_H))
                    .w(px(3.0))
                    .rounded_full()
                    .bg(theme.colors.primary),
            );
        for section in SettingsSection::ALL {
            let s = *section;
            let selected = active == s;
            let state_e = self.state.clone();
            let fg = if selected {
                theme.colors.foreground
            } else {
                theme.colors.muted_foreground
            };
            let icon_col = if selected {
                theme.colors.primary
            } else {
                theme.colors.muted_foreground
            };
            let (label, icon) = section_meta(s, icon_col);
            let mut row = div()
                .id(("settings-cat", s as usize))
                .relative()
                .flex()
                .items_center()
                .gap(px(10.0))
                .h(px(NAV_ROW_H))
                .px(px(10.0))
                .rounded(px(8.0))
                .cursor_pointer()
                .hover(|st| st.bg(theme.colors.sidebar_accent.opacity(0.45)))
                .active(|st| st.opacity(0.84))
                .child(icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(fg)
                        .child(label),
                );
            if s == SettingsSection::ServerSync && conflicts > 0 {
                row = row.child(count_pill(conflicts, theme.colors.warning, selected));
            } else if s == SettingsSection::Discord {
                let dot = if discord_detected {
                    theme.colors.success
                } else {
                    theme.colors.muted_foreground.opacity(0.45)
                };
                row = row.child(div().w(px(7.0)).h(px(7.0)).rounded_full().bg(dot));
            }
            nav_list = nav_list.child(row.on_click(move |_, _, cx| {
                state_e.update(cx, |st, cx| st.navigate(Route::Settings(s), cx))
            }));
        }

        let body = match active {
            SettingsSection::Appearance => appearance::render_appearance(self, cx),
            SettingsSection::General => system::render_general(self, cx),
            SettingsSection::LibrarySaves => system::render_library_saves(self, cx),
            SettingsSection::Processors => processors::render_processors(self, cx),
            SettingsSection::ServerSync => sync::render_sync(self, cx),
            SettingsSection::SteamProfile => profile_discord::render_steam_profile(self, cx),
            SettingsSection::Discord => discord_presence::render_discord(self, cx),
            SettingsSection::Storage => system::render_storage(self, cx),
            SettingsSection::About => system::render_about(self, cx),
        };

        let section_key = ((active as u64) << 8) | (self.state.read(cx).theme_preset as u64);
        let mut root = div()
            .relative()
            .w_full()
            .h_full()
            .flex()
            .overflow_hidden()
            .child(
                div()
                    .w(px(220.0 * scale))
                    .h_full()
                    .flex_shrink_0()
                    .border_r_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.sidebar.opacity(0.7))
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(
                        div()
                            .px(px(6.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_base()
                                    .font_bold()
                                    .text_color(theme.colors.foreground)
                                    .child(crate::i18n::tr("settings.title")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.colors.muted_foreground)
                                    .child(crate::i18n::tr("settings.subtitle")),
                            ),
                    )
                    .child(nav_list),
            )
            .child(
                div()
                    .id("settings-body-scroll")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scrollbar()
                    .p(px(28.0))
                    .child(
                        div()
                            .w_full()
                            .max_w(px(860.0))
                            .flex()
                            .flex_col()
                            .gap(px(18.0))
                            .child(anim::fade_in(("settings-section", section_key), body)),
                    ),
            );
        if let Some(dlg) = self.add_remote_dialog.clone() {
            root = root.child(dlg);
        }
        if let Some((_, dlg)) = self.script_dialog.clone() {
            root = root.child(dlg);
        }
        root
    }
}

fn make_input(
    placeholder: &str,
    value: &str,
    window: &mut Window,
    cx: &mut Context<SettingsView>,
) -> Entity<InputState> {
    let (ph, val) = (placeholder.to_string(), value.to_string());
    cx.new(|cx| {
        let mut input = InputState::new(window, cx);
        input.set_placeholder(ph, window, cx);
        if !val.is_empty() {
            input.set_value(val, window, cx);
        }
        input
    })
}

fn section_meta(section: SettingsSection, color: gpui::Hsla) -> (&'static str, gpui::AnyElement) {
    let icon = |el: Icon| el.with_size(px(15.0)).text_color(color).into_any_element();
    let tr = crate::i18n::tr;
    match section {
        SettingsSection::Appearance => (
            tr("settings.appearance"),
            icon(Icon::new(IconName::Palette)),
        ),
        SettingsSection::General => (tr("settings.general"), icon(Icon::new(IconName::Settings2))),
        SettingsSection::LibrarySaves => (
            tr("settings.library_saves"),
            icon(Icon::new(LapisIcon::MemoryCard)),
        ),
        SettingsSection::Processors => (
            tr("settings.processors"),
            icon(Icon::new(LapisIcon::ModChip)),
        ),
        SettingsSection::ServerSync => (
            tr("settings.server_sync"),
            icon(Icon::new(LapisIcon::ServerNode)),
        ),
        SettingsSection::SteamProfile => (
            tr("settings.steam_profile"),
            icon(Icon::new(IconName::User)),
        ),
        SettingsSection::Discord => (tr("settings.discord"), icon(Icon::new(LapisIcon::Discord))),
        SettingsSection::Storage => (tr("settings.storage"), icon(Icon::new(IconName::HardDrive))),
        SettingsSection::About => (tr("settings.about"), icon(Icon::new(IconName::Info))),
    }
}

pub(super) fn section_header(title: &str, subtitle: &str, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .pb(px(4.0))
        .child(
            div()
                .text_xl()
                .font_bold()
                .text_color(theme.colors.foreground)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child(subtitle.to_string()),
        )
}

pub(super) fn settings_card(theme: &Theme) -> Div {
    div()
        .p(px(18.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.secondary)
        .flex()
        .flex_col()
        .gap(px(14.0))
}

pub(super) fn card_title(title: &str, desc: Option<&str>, theme: &Theme) -> Div {
    let mut box_div = div().flex().flex_col().gap(px(3.0)).min_w_0().child(
        div()
            .min_w_0()
            .text_sm()
            .font_semibold()
            .text_color(theme.colors.foreground)
            .child(title.to_string()),
    );
    if let Some(d) = desc {
        box_div = box_div.child(
            div()
                .min_w_0()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(d.to_string()),
        );
    }
    box_div
}

/// A settings row with a flexible wrapping text column and a fixed trailing control.
pub(super) fn setting_row(
    title: &str,
    desc: Option<&str>,
    control: impl IntoElement,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(20.0))
        .w_full()
        .min_w_0()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(card_title(title, desc, theme)),
        )
        .child(div().flex_shrink_0().child(control))
}

/// Wraps a row with the hairline divider used between settings rows.
pub(super) fn divided_row(theme: &Theme, row: Div) -> Div {
    div()
        .w_full()
        .pt(px(12.0))
        .border_t_1()
        .border_color(theme.colors.border.opacity(0.6))
        .child(row)
}

/// A full-width labelled block (label and description above the control).
pub(super) fn setting_block(
    title: &str,
    desc: Option<&str>,
    control: impl IntoElement,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .w_full()
        .min_w_0()
        .child(card_title(title, desc, theme))
        .child(control)
}

/// A selectable pill used for compact single-choice settings.
pub(super) fn choice_chip(
    id: impl Into<ElementId>,
    label: &str,
    active: bool,
    theme: &Theme,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(7.0))
        .border_1()
        .border_color(if active {
            theme.colors.primary.opacity(0.65)
        } else {
            theme.colors.border
        })
        .bg(if active {
            theme.colors.primary.opacity(0.16)
        } else {
            theme.colors.muted
        })
        .text_xs()
        .font_medium()
        .text_color(if active {
            theme.colors.primary
        } else {
            theme.colors.muted_foreground
        })
        .cursor_pointer()
        .hover(|s| s.border_color(theme.colors.primary.opacity(0.6)))
        .child(label.to_string())
}
