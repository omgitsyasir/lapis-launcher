//! Async backend actions for `GameDetailView`.

use std::collections::BTreeMap;

use gpui::{Context, PathPromptOptions};
use lapis_domain::{GameSourceKind, TransferKind};
use lapis_engine::{LaunchRequestDto, TransferRequestDto};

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
        let entity = cx.entity();
        self.reload_gen = self.reload_gen.wrapping_add(1);
        let generation = self.reload_gen;
        self.loading = true;
        cx.notify();

        spawn_with_result(
            cx,
            async move {
                let processor_settings = backend.processor_settings().await.ok();
                let details = match canonical_id {
                    Some(cid) => backend.game_details(cid).await.ok().flatten(),
                    None => None,
                };
                let play_info = backend.play_info(game_id).await.ok();
                let save_history = backend.save_history(game_id, 25).await.unwrap_or_default();
                let save_nodes = backend.save_nodes(game_id).await.unwrap_or_default();
                let emulator_status = backend.emulator_status(game_id).await.ok();
                let emulator_save_dir = backend.emulator_save_dir(game_id).await.ok();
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
                    this.emulator_status = emulator_status;
                    this.emulator_save_dir = emulator_save_dir;
                    if processor_settings.is_some() {
                        this.processor_settings = processor_settings;
                    }
                    this.loading = false;
                    this.load_discord_settings(cx);
                    cx.notify();
                });
            },
        );
    }

    /// Queue that thumbnail-sized image into the disk-backed cache, decoding lazily.
    pub fn ensure_image(&mut self, src: &str, cx: &mut Context<Self>) {
        if src.is_empty() || self.image_cache.contains_key(src) {
            return;
        }
        if self.image_cache.len() >= 260 {
            self.image_cache
                .retain(|_, v| matches!(v, crate::image_cache::CachedImage::Loading));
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
                    this.image_cache.insert(cache_key, next);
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

    pub fn launch_with_action(&mut self, action: Option<String>, cx: &mut Context<Self>) {
        if self.action_busy {
            return;
        }
        self.action_busy = true;
        let mut attributes = BTreeMap::new();
        if self.play_privately {
            attributes.insert("private".to_string(), "true".to_string());
        }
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

    /// Starts a real acquisition/download for a game that is not installed yet.
    /// Uses the first deliverable source (Depot tool, else Lapis server).
    pub fn install_game(&mut self, cx: &mut Context<Self>) {
        if self.action_busy {
            return;
        }
        let Some(game) = self.game(cx) else {
            return;
        };
        let backend = self.state.read(cx).backend.clone();
        let Some(data_dir) = backend.data_dir() else {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "No data folder available to install into.",
                    ToastTone::Error,
                    cx,
                )
            });
            return;
        };
        let Some(source) = game
            .sources
            .iter()
            .find(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server))
            .cloned()
        else {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "No download source for this game yet. Add a Lapis server or a depot extension source first.",
                    ToastTone::Warning,
                    cx,
                )
            });
            return;
        };
        let kind = match source.kind {
            GameSourceKind::Depot => TransferKind::Depot,
            _ => TransferKind::ServerDownload,
        };
        let driver_key = source.driver_key.clone();
        let req = TransferRequestDto {
            canonical_id: game.canonical_id.clone(),
            title: game.title.clone(),
            source,
            driver_key,
            kind,
            destination: data_dir
                .join("games")
                .join(game.canonical_id.to_string().replace(':', "-")),
            expected_tree_hash: None,
            driver_state: None,
            metadata: game.metadata.clone(),
        };
        self.action_busy = true;
        cx.notify();
        let state = self.state.clone();
        let entity = cx.entity();
        spawn_with_result(
            cx,
            async move { backend.enqueue_transfer(req).await },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    this.action_busy = false;
                    cx.notify();
                });
                state.update(cx, |s, cx| match res {
                    Ok(enqueued) => {
                        let title = enqueued.job.title.clone();
                        let already = enqueued.already_active;
                        s.apply_transfer_job(enqueued.job, cx);
                        s.set_drawer_tab(crate::state::DrawerTab::Transfers, cx);
                        s.refresh_games(cx);
                        if already {
                            s.push_toast(
                                format!("{title} is already downloading"),
                                ToastTone::Info,
                                cx,
                            );
                        } else {
                            s.push_toast(
                                format!("Download queued: {title}"),
                                ToastTone::Success,
                                cx,
                            );
                        }
                    }
                    Err(err) => s.push_toast(
                        format!("Install failed: {}", err.message),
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
        let req = LaunchRequestDto {
            game_id: self.game_id,
            ..Default::default()
        };
        spawn_with_result(
            cx,
            async move { backend.snapshot_saves(req).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast("Save snapshot created", ToastTone::Success, cx);
                        s.refresh_saves(cx);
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
        self.confirm_restore = None;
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
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        let mut action = lapis_domain::LaunchAction::primary(label, executable);
        if let Some(a) = args.filter(|s| !s.trim().is_empty()) {
            action.arguments = a.split_whitespace().map(str::to_owned).collect();
        }
        spawn_with_result(
            cx,
            async move { backend.set_game_actions(game_id, vec![action]).await },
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
