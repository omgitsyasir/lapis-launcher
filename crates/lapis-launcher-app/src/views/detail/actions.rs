//! Async backend actions for `GameDetailView`.

use std::collections::BTreeMap;

use gpui::{Context, PathPromptOptions, Window};
use lapis_engine::LaunchRequestDto;

use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::views::detail::GameDetailView;

impl GameDetailView {
    /// Loads details, play info, save history, save nodes, and emulator status asynchronously.
    pub fn reload_all(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let data_dir = backend.data_dir();
        let is_mock = backend.is_mock();
        let install_dir = self.game(cx).and_then(|g| g.install_dir);
        let canonical_id = self.game(cx).map(|g| g.canonical_id.to_string());
        let steam_app_id = canonical_id
            .as_deref()
            .and_then(|cid| cid.strip_prefix("steam:"))
            .map(str::to_owned);
        let game_id = self.game_id;
        let is_preview = self.is_preview;
        let entity = cx.entity();
        self.reload_gen = self.reload_gen.wrapping_add(1);
        let generation = self.reload_gen;
        self.loading = true;
        cx.notify();

        spawn_with_result(
            cx,
            async move {
                let mut load_error: Option<String> = None;
                if is_preview {
                    let details = match canonical_id {
                        Some(cid) => match backend.game_details(cid).await {
                            Ok(value) => value,
                            Err(err) => {
                                note_load_error(&mut load_error, err);
                                None
                            }
                        },
                        None => None,
                    };
                    return (
                        details,
                        None,
                        None,
                        None,
                        Vec::new(),
                        Vec::new(),
                        None,
                        None,
                        None,
                        None,
                        load_error,
                    );
                }
                let processor_settings = match backend.processor_settings().await {
                    Ok(value) => Some(value),
                    Err(err) => {
                        note_load_error(&mut load_error, err);
                        None
                    }
                };
                let scripts_settings = match backend.scripts_settings().await {
                    Ok(value) => Some(value),
                    Err(err) => {
                        note_load_error(&mut load_error, err);
                        None
                    }
                };
                let details = match canonical_id {
                    Some(cid) => match backend.game_details(cid).await {
                        Ok(value) => value,
                        Err(err) => {
                            note_load_error(&mut load_error, err);
                            None
                        }
                    },
                    None => None,
                };
                let play_info = match backend.play_info(game_id).await {
                    Ok(value) => Some(value),
                    Err(err) => {
                        note_load_error(&mut load_error, err);
                        None
                    }
                };
                let save_history = match backend.save_history(game_id, 25).await {
                    Ok(value) => value,
                    Err(err) => {
                        note_load_error(&mut load_error, err);
                        Vec::new()
                    }
                };
                let save_nodes = match backend.save_nodes(game_id).await {
                    Ok(value) => value,
                    Err(err) => {
                        note_load_error(&mut load_error, err);
                        Vec::new()
                    }
                };
                let emulator_status = match backend.emulator_status(game_id).await {
                    Ok(value) => Some(value),
                    Err(err) => {
                        note_load_error(&mut load_error, err);
                        None
                    }
                };
                let emulator_save_dir = match backend.emulator_save_dir(game_id).await {
                    Ok(value) => Some(value),
                    Err(err) => {
                        note_load_error(&mut load_error, err);
                        None
                    }
                };
                let snapshot = match (is_mock, steam_app_id) {
                    (false, Some(app_id)) => tokio::task::spawn_blocking(move || {
                        lapis_launcher_core::steam_snapshot::load_or_fetch(
                            data_dir.as_deref(),
                            &app_id,
                            false,
                        )
                    })
                    .await
                    .ok()
                    .flatten(),
                    _ => None,
                };
                let host_scan = match (is_mock, snapshot.as_ref()) {
                    (false, Some(snap)) => {
                        let rules = snap.save_rules.clone();
                        let dir = install_dir.clone();
                        tokio::task::spawn_blocking(move || {
                            lapis_launcher_core::host_scan::scan_host(&rules, dir.as_deref())
                        })
                        .await
                        .ok()
                    }
                    _ => None,
                };
                (
                    details,
                    snapshot,
                    host_scan,
                    play_info,
                    save_history,
                    save_nodes,
                    emulator_status,
                    emulator_save_dir,
                    processor_settings,
                    scripts_settings,
                    load_error,
                )
            },
            move |(
                details,
                snapshot,
                host_scan,
                play_info,
                save_history,
                save_nodes,
                emulator_status,
                emulator_save_dir,
                processor_settings,
                scripts_settings,
                load_error,
            ),
                  cx| {
                entity.update(cx, |this, cx| {
                    if this.reload_gen != generation {
                        return;
                    }
                    if let Some(d) = &details {
                        this.queue_detail_images(d, snapshot.as_ref(), cx);
                    }
                    this.ensure_artwork_previews(cx);
                    this.details = details;
                    this.snapshot = snapshot;
                    this.host_scan = host_scan;
                    this.play_info = play_info;
                    this.save_history = save_history;
                    this.save_nodes = save_nodes;
                    this.rebuild_save_tree(cx);
                    this.emulator_status = emulator_status;
                    this.emulator_save_dir = emulator_save_dir;
                    if processor_settings.is_some() {
                        this.processor_settings = processor_settings;
                    }
                    if scripts_settings.is_some() {
                        this.scripts_settings = scripts_settings;
                    }
                    this.load_error = load_error;
                    this.loading = false;
                    if !this.is_preview {
                        this.load_discord_settings(cx);
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Stores a decoded image in the detail view cache and evicts oldest entries when the
    /// decoded-byte budget is exceeded. Prevents full-size screenshots from ballooning RAM.
    fn store_cached_image(&mut self, key: String, entry: crate::image_cache::CachedImage) {
        const IMAGE_CACHE_BUDGET_BYTES: usize = 64 * 1024 * 1024;
        fn ready_bytes(entry: &crate::image_cache::CachedImage) -> usize {
            match entry {
                crate::image_cache::CachedImage::Ready(image) => {
                    image.as_bytes(0).map(<[u8]>::len).unwrap_or(0)
                }
                _ => 0,
            }
        }
        let new_bytes = ready_bytes(&entry);
        if let Some(previous) = self.image_cache.insert(key.clone(), entry) {
            self.image_cache_bytes = self
                .image_cache_bytes
                .saturating_sub(ready_bytes(&previous));
        }
        if new_bytes > 0 {
            self.image_cache_bytes = self.image_cache_bytes.saturating_add(new_bytes);
            self.image_cache_order.push_back(key);
        }
        while self.image_cache_bytes > IMAGE_CACHE_BUDGET_BYTES {
            let Some(oldest) = self.image_cache_order.pop_front() else {
                break;
            };
            if let Some(removed) = self.image_cache.remove(&oldest) {
                self.image_cache_bytes =
                    self.image_cache_bytes.saturating_sub(ready_bytes(&removed));
            }
        }
    }

    /// Queue that thumbnail-sized image into the disk-backed cache, decoding lazily.
    pub fn ensure_image(&mut self, src: &str, cx: &mut Context<Self>) {
        if src.is_empty() || self.image_cache.contains_key(src) {
            return;
        }
        if self.is_preview && (src.starts_with("http://") || src.starts_with("https://")) {
            let src_owned = src.to_owned();
            self.state
                .update(cx, |s, _| s.record_preview_cache_url(&src_owned));
        }
        let cache_dir = self.state.read(cx).backend.data_dir();
        self.image_cache
            .insert(src.to_owned(), crate::image_cache::CachedImage::Loading);
        let fetch_src = src.to_owned();
        let cache_key = src.to_owned();
        let weak = cx.entity().downgrade();
        spawn_with_result(
            cx,
            async move {
                tokio::task::spawn_blocking(move || {
                    crate::image_cache::load_render_image_cached(&fetch_src, cache_dir.as_deref())
                })
                .await
                .ok()
                .flatten()
            },
            move |maybe_img, cx| {
                let _ = weak.update(cx, |this, cx| {
                    let next = maybe_img.map_or(
                        crate::image_cache::CachedImage::Failed,
                        crate::image_cache::CachedImage::Ready,
                    );
                    this.store_cached_image(cache_key, next);
                    cx.notify();
                });
            },
        );
    }

    /// Loads only lightweight thumbnails eagerly (trailer posters, screenshot thumbs, DLC
    /// headers, achievement icons). Full-size screenshots are decoded when the lightbox opens.
    pub fn queue_detail_images(
        &mut self,
        details: &lapis_launcher_core::GameDetails,
        snapshot: Option<&lapis_launcher_core::SteamSnapshot>,
        cx: &mut Context<Self>,
    ) {
        let mut sources = Vec::new();
        for tr in &details.trailers {
            if let Some(poster) = &tr.poster {
                sources.push(poster.clone());
            }
        }
        for shot in &details.screenshots {
            sources.push(shot.thumb.clone());
        }
        if let Some(snap) = snapshot {
            for dlc in &snap.dlc {
                if let Some(hdr) = &dlc.header_image {
                    sources.push(hdr.clone());
                }
            }
        }
        for ach in &details.achievements {
            let chosen = if ach.unlocked {
                ach.icon.as_deref().or(ach.icon_gray.as_deref())
            } else {
                ach.icon_gray.as_deref().or(ach.icon.as_deref())
            };
            if let Some(src) = chosen {
                sources.push(src.to_string());
            }
        }
        for src in sources {
            self.ensure_image(&src, cx);
        }
    }

    /// Queues the game's current effective artwork (cover, hero, logo, icon) so the artwork
    /// picker can preview it.
    pub fn ensure_artwork_previews(&mut self, cx: &mut Context<Self>) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let mut sources: Vec<String> = Vec::new();
        for art in [
            &game.effective.cover,
            &game.effective.background,
            &game.effective.logo,
            &game.effective.icon,
            &game.effective.header,
        ]
        .into_iter()
        .flatten()
        {
            if let Some(local) = art.local_path.as_ref().filter(|p| !p.is_empty()) {
                sources.push(local.clone());
            } else if let Some(remote) = art.remote_url.as_ref().filter(|u| !u.is_empty()) {
                sources.push(remote.clone());
            }
        }
        for dlc in &game.dlc {
            if let Some(header) = dlc.header.as_ref() {
                if let Some(local) = header.local_path.as_ref().filter(|p| !p.is_empty()) {
                    sources.push(local.clone());
                } else if let Some(remote) = header.remote_url.as_ref().filter(|u| !u.is_empty()) {
                    sources.push(remote.clone());
                }
            }
        }
        for src in sources {
            self.ensure_image(&src, cx);
        }
    }

    pub fn launch_with_action(
        &mut self,
        action: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.action_busy {
            return;
        }
        let mut attributes = BTreeMap::new();
        if self.play_privately {
            attributes.insert("private".to_string(), "true".to_string());
        }
        if action.is_none()
            && crate::views::launch_options::asks_each_time(
                &self.state.read(cx).ask_launch_games,
                self.game_id,
            )
        {
            let title = self
                .game(cx)
                .map(|game| game.title)
                .unwrap_or_else(|| "Game".to_owned());
            crate::views::launch_picker::open_launch_picker(
                self.state.clone(),
                self.game_id,
                title,
                attributes,
                window,
                cx,
            );
            return;
        }
        self.action_busy = true;
        let req = LaunchRequestDto {
            game_id: self.game_id,
            action,
            attributes,
            ..Default::default()
        };
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        cx.notify();
        spawn_with_result(
            cx,
            async move { backend.launch_game(req).await },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    this.action_busy = false;
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast("Game launched", ToastTone::Success, cx);
                        s.refresh_games(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Launch failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    /// Enables a processor tool for this game (`None` turns it off). Uses the game's primary
    /// executable by default.
    pub fn set_game_processor(&mut self, tool_id: Option<String>, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        let config = lapis_engine::GameProcessorConfig {
            enabled: tool_id.is_some(),
            tool_id,
            exe: None,
        };
        spawn_with_result(
            cx,
            async move { backend.set_game_processor(game_id, config).await },
            move |res, cx| match res {
                Ok(_) => {
                    state.update(cx, |s, cx| {
                        s.push_toast("Executable processor updated", ToastTone::Success, cx);
                        s.refresh_games(cx);
                    });
                    entity.update(cx, |this, cx| this.reload_all(cx));
                }
                Err(err) => state.update(cx, |s, cx| {
                    s.push_toast(
                        format!("Processor failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    )
                }),
            },
        );
    }

    /// Applies Steamless flags to this game by ensuring the matching derived processor tool
    /// exists in global settings, then pointing the game's processor at it.
    pub fn set_game_processor_flags(
        &mut self,
        flags: crate::processor_presets::SteamlessFlags,
        cx: &mut Context<Self>,
    ) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let Some(base) = self
            .processor_settings
            .as_ref()
            .and_then(crate::processor_presets::base_steamless_tool)
            .cloned()
        else {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "Configure a Steamless tool in Settings → Executable Processors first.",
                    ToastTone::Warning,
                    cx,
                )
            });
            return;
        };
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        let exe = game.processor.exe.clone();
        spawn_with_result(
            cx,
            async move {
                let mut settings = backend.processor_settings().await?;
                let base_tool = crate::processor_presets::base_steamless_tool(&settings)
                    .cloned()
                    .unwrap_or(base);
                let tool_id =
                    crate::processor_presets::ensure_flag_tool(&mut settings, &base_tool, flags)
                        .map_err(|msg| {
                            lapis_launcher_core::engine_error("processor.invalid", msg)
                        })?;
                backend.set_processor_settings(settings).await?;
                let config = lapis_engine::GameProcessorConfig {
                    enabled: true,
                    tool_id: Some(tool_id),
                    exe,
                };
                backend.set_game_processor(game_id, config).await
            },
            move |res, cx| match res {
                Ok(_) => {
                    state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Steamless flags set: {}", flags.label()),
                            ToastTone::Success,
                            cx,
                        );
                        s.refresh_games(cx);
                    });
                    entity.update(cx, |this, cx| this.reload_all(cx));
                }
                Err(err) => state.update(cx, |s, cx| {
                    s.push_toast(
                        format!("Processor flags failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    )
                }),
            },
        );
    }

    pub fn rerun_processor(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.rerun_processor(game_id).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(record) => {
                        let label = match record.status {
                            lapis_domain::ProcessorStatus::Applied => "Processor applied",
                            lapis_domain::ProcessorStatus::NotNeeded => "No changes needed",
                            lapis_domain::ProcessorStatus::Failed => "Processor failed",
                            _ => "Processor ran",
                        };
                        let msg = record
                            .message
                            .clone()
                            .map(|m| format!("{label}: {m}"))
                            .unwrap_or_else(|| label.to_string());
                        s.push_toast(
                            msg,
                            if record.status == lapis_domain::ProcessorStatus::Failed {
                                ToastTone::Error
                            } else {
                                ToastTone::Success
                            },
                            cx,
                        );
                        s.refresh_games(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Processor failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }

    pub fn clear_processor_cache(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.clear_processor_cache(game_id).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast("Processor cache cleared", ToastTone::Info, cx);
                        s.refresh_games(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Clear cache failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }

    pub fn stop_game(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.stop_game(game_id).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(()) => {
                        s.push_toast("Stop signal sent", ToastTone::Info, cx);
                        s.refresh_games(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Stop failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    pub fn refresh_metadata(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let data_dir = backend.data_dir();
        let is_mock = backend.is_mock();
        let steam_app_id = self
            .game(cx)
            .map(|g| g.canonical_id.to_string())
            .and_then(|cid| cid.strip_prefix("steam:").map(str::to_owned));
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        self.loading = true;
        cx.notify();
        spawn_with_result(
            cx,
            async move {
                let res = backend.refresh_metadata(game_id, false).await;
                if !is_mock && let Some(app_id) = steam_app_id {
                    let _ = tokio::task::spawn_blocking(move || {
                        lapis_launcher_core::steam_snapshot::load_or_fetch(
                            data_dir.as_deref(),
                            &app_id,
                            true,
                        )
                    })
                    .await;
                }
                res
            },
            move |res, cx| {
                state.update(cx, |s, cx| match &res {
                    Ok(_) => {
                        s.push_toast("Metadata refreshed", ToastTone::Success, cx);
                        s.refresh_games(cx);
                        s.import_existing_saves(game_id, false, cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Refresh failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }

    pub fn take_snapshot(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let is_mock = backend.is_mock();
        let data_dir = backend.data_dir();
        let game = self.game(cx);
        let install_dir = game.as_ref().and_then(|g| g.install_dir.clone());
        let steam_app_id = game
            .as_ref()
            .map(|g| g.canonical_id.to_string())
            .and_then(|cid| cid.strip_prefix("steam:").map(str::to_owned));
        let rules = self
            .snapshot
            .as_ref()
            .map(|s| s.save_rules.clone())
            .unwrap_or_default();
        let req = LaunchRequestDto {
            game_id: self.game_id,
            ..Default::default()
        };
        spawn_with_result(
            cx,
            async move {
                // Steam Auto-Cloud keeps a local cache of saves under userdata/<id>/<app>/ac;
                // copy any missing matching files into the real save folder before snapshotting.
                if !is_mock && let Some(app_id) = steam_app_id {
                    let rules_for_recover = rules.clone();
                    let data_dir = data_dir.clone();
                    let install_dir = install_dir.clone();
                    let app_for_recover = app_id.clone();
                    let _ = tokio::task::spawn_blocking(move || {
                        let rules = if rules_for_recover.is_empty() {
                            lapis_launcher_core::steam_snapshot::load_or_fetch(
                                data_dir.as_deref(),
                                &app_for_recover,
                                false,
                            )
                            .map(|s| s.save_rules)
                            .unwrap_or_default()
                        } else {
                            rules_for_recover
                        };
                        if !rules.is_empty() {
                            let _ = lapis_launcher_core::steam_autocloud::recover_missing_saves(
                                &app_for_recover,
                                &rules,
                                install_dir.as_deref(),
                            );
                        }
                    })
                    .await;
                }
                backend.snapshot_saves(req).await
            },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(snap) => {
                        s.refresh_saves(cx);
                        s.refresh_games(cx);
                        match snap.change {
                            lapis_engine::SaveChange::NoSaves => {
                                s.log_event(
                                    "Snapshot skipped: no save files matched this game's save rules",
                                );
                                s.push_toast(
                                    "No save files matched this game's save rules. Check the save path or add save files first.",
                                    ToastTone::Warning,
                                    cx,
                                );
                            }
                            lapis_engine::SaveChange::Unchanged => {
                                s.push_toast(
                                    "Saves unchanged - your snapshot is already up to date",
                                    ToastTone::Info,
                                    cx,
                                );
                            }
                            lapis_engine::SaveChange::FirstSeen
                            | lapis_engine::SaveChange::ChangedOutside => {
                                s.push_toast("Save snapshot created", ToastTone::Success, cx);
                            }
                        }
                        if snap.fingerprint.is_some() && !s.remotes.is_empty() {
                            s.trigger_sync_now(cx);
                        }
                    }
                    Err(err) => s.push_toast(
                        format!("Snapshot failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }

    pub fn restore_save(&mut self, save_id: String, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let req = LaunchRequestDto {
            game_id: self.game_id,
            ..Default::default()
        };
        spawn_with_result(
            cx,
            async move { backend.restore_saves(req, save_id).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast("Save restored", ToastTone::Success, cx);
                        s.refresh_saves(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Restore failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }

    pub fn fetch_save_node(&mut self, save_id: String, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.fetch_save(game_id, save_id).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(()) => s.push_toast("Save downloaded", ToastTone::Success, cx),
                    Err(err) => s.push_toast(
                        format!("Download failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }

    pub fn open_media_folder(&self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.open_media_folder(game_id).await },
            move |res, cx| {
                if let Err(err) = res {
                    state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Open folder failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        );
                    });
                }
            },
        );
    }

    pub fn open_emulator_save_dir(&self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.open_emulator_save_dir(game_id).await },
            move |res, cx| {
                if let Err(err) = res {
                    state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Open save dir failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        );
                    });
                }
            },
        );
    }

    pub fn open_external_url(&self, url: String, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        spawn_with_result(
            cx,
            async move { backend.open_external_url(url).await },
            move |res, cx| {
                if let Err(err) = res {
                    state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Open link failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        );
                    });
                }
            },
        );
    }

    pub fn toggle_dlc_active(&mut self, dlc_id: String, next_active: bool, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move {
                backend
                    .set_dlc_active(game_id, dlc_id, Some(next_active))
                    .await
            },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast("DLC state updated", ToastTone::Success, cx);
                        s.refresh_games(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("DLC update failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
            },
        );
    }

    pub fn set_primary_launch(
        &mut self,
        label: String,
        executable: String,
        args: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let parsed_args = match args.filter(|s| !s.trim().is_empty()) {
            Some(raw) => match lapis_domain::split_args(&raw) {
                Ok(values) => values,
                Err(err) => {
                    self.state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Invalid launch arguments: {err}"),
                            ToastTone::Error,
                            cx,
                        )
                    });
                    return;
                }
            },
            None => Vec::new(),
        };
        let mut action = lapis_domain::LaunchAction::primary(label, executable);
        action.arguments = parsed_args;
        // "Set Primary" promotes/updates one action and preserves every other configured action.
        let existing = self.game(cx).map(|game| game.actions).unwrap_or_default();
        let mut next_actions = existing;
        for item in &mut next_actions {
            item.is_primary = false;
        }
        let matched = next_actions.iter_mut().find(|item| {
            item.executable.eq_ignore_ascii_case(&action.executable)
                && item.arguments == action.arguments
        });
        if let Some(found) = matched {
            found.is_primary = true;
        } else {
            action.is_primary = true;
            next_actions.push(action);
        }
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.set_game_actions(game_id, next_actions).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast("Primary launch command updated", ToastTone::Success, cx);
                        s.refresh_games(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Update launch failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }

    pub fn clear_emulator(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.clear_emulator(game_id).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(_) => s.push_toast("Emulator binding cleared", ToastTone::Info, cx),
                    Err(err) => s.push_toast(
                        format!("Clear failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }

    /// Asks the backend's metadata provider for the newest build of this game.
    pub fn check_latest_version(&mut self, cx: &mut Context<Self>) {
        if self.version_busy {
            return;
        }
        self.version_busy = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.check_latest_version(game_id).await },
            move |res, cx| {
                match &res {
                    Ok(check) => {
                        let (msg, tone) = if check.update_available {
                            (
                                format!("Update available: latest build {}", check.latest_build_id),
                                ToastTone::Warning,
                            )
                        } else {
                            (
                                format!("Up to date: latest build {}", check.latest_build_id),
                                ToastTone::Success,
                            )
                        };
                        state.update(cx, |s, cx| {
                            s.refresh_games(cx);
                            s.push_toast(msg, tone, cx);
                        });
                    }
                    Err(err) => state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Version check failed: {}", err.message),
                            ToastTone::Error,
                            cx,
                        );
                    }),
                }
                entity.update(cx, |this, cx| {
                    this.version_busy = false;
                    this.reload_all(cx);
                    cx.notify();
                });
            },
        );
    }

    /// Pins the current saves as a `preUpdate` snapshot before installing an update.
    pub fn snapshot_before_update(&mut self, cx: &mut Context<Self>) {
        if self.version_busy {
            return;
        }
        self.version_busy = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move {
                backend
                    .snapshot_before_update(game_id, "preUpdate".into())
                    .await
            },
            move |res, cx| {
                state.update(cx, |s, cx| match &res {
                    Ok(snap) => {
                        s.refresh_saves(cx);
                        let detail = snap
                            .save_id
                            .as_deref()
                            .map(|id| format!(" (save id {id})"))
                            .unwrap_or_else(|| " (no save files found)".to_owned());
                        s.push_toast(
                            format!("Pre-update snapshot recorded{detail}"),
                            ToastTone::Success,
                            cx,
                        );
                    }
                    Err(err) => s.push_toast(
                        format!("Pre-update snapshot failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| {
                    this.version_busy = false;
                    this.reload_all(cx);
                    cx.notify();
                });
            },
        );
    }

    /// Saves the lightbox image to a folder chosen by the user: copies local files and
    /// downloads remote screenshots as-is (no re-encoding).
    pub fn save_lightbox_screenshot(
        &mut self,
        source: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose a folder to save the screenshot".into()),
        });
        let state = self.state.clone();
        cx.spawn(async move |_, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(dir) = paths.into_iter().next() else {
                return;
            };
            let result = cx
                .background_executor()
                .spawn(async move {
                    let bytes = if crate::user_details::is_web_url(&source) {
                        let cfg = ureq::Agent::config_builder()
                            .timeout_global(Some(std::time::Duration::from_secs(30)))
                            .build();
                        let agent = ureq::Agent::new_with_config(cfg);
                        let resp = agent
                            .get(&source)
                            .call()
                            .map_err(|e| format!("download failed: {e}"))?;
                        resp.into_body()
                            .with_config()
                            .limit(32 * 1024 * 1024)
                            .read_to_vec()
                            .map_err(|e| format!("download failed: {e}"))?
                    } else {
                        std::fs::read(&source).map_err(|e| format!("read failed: {e}"))?
                    };
                    let ext = source
                        .split(['?', '#'])
                        .next()
                        .and_then(|s| s.rsplit_once('.'))
                        .map(|(_, ext)| ext.to_ascii_lowercase())
                        .filter(|ext| {
                            matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif")
                        })
                        .unwrap_or_else(|| "png".to_owned());
                    let target = dir.join(format!("{name}.{ext}"));
                    std::fs::write(&target, &bytes).map_err(|e| format!("write failed: {e}"))?;
                    Ok::<String, String>(target.to_string_lossy().into_owned())
                })
                .await;
            cx.update(|cx| {
                state.update(cx, |s, cx| match result {
                    Ok(path) => {
                        s.push_toast(format!("Screenshot saved: {path}"), ToastTone::Success, cx)
                    }
                    Err(err) => s.push_toast(
                        format!("Save screenshot failed: {err}"),
                        ToastTone::Error,
                        cx,
                    ),
                });
            });
        })
        .detach();
    }
}

fn note_load_error(slot: &mut Option<String>, err: lapis_engine::EngineError) {
    if slot.is_none() {
        *slot = Some(err.message);
    }
}
