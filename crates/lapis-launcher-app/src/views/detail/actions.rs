//! Async backend actions for `GameDetailView`.

use std::collections::BTreeMap;

use gpui::Context;
use lapis_engine::LaunchRequestDto;

use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::views::detail::GameDetailView;

impl GameDetailView {
    /// Loads details, play info, save history, save nodes, and emulator status asynchronously.
    pub fn reload_all(&mut self, cx: &mut Context<Self>) {
        let backend = self.state.read(cx).backend.clone();
        let canonical_id = self.game(cx).map(|g| g.canonical_id.to_string());
        let game_id = self.game_id;
        let entity = cx.entity();
        self.loading = true;
        cx.notify();

        spawn_with_result(
            cx,
            async move {
                let details = match canonical_id {
                    Some(cid) => backend.game_details(cid).await.ok().flatten(),
                    None => None,
                };
                let play_info = backend.play_info(game_id).await.ok();
                let save_history = backend.save_history(game_id, 25).await.unwrap_or_default();
                let save_nodes = backend.save_nodes(game_id).await.unwrap_or_default();
                let emulator_status = backend.emulator_status(game_id).await.ok();
                (
                    details,
                    play_info,
                    save_history,
                    save_nodes,
                    emulator_status,
                )
            },
            move |(details, play_info, save_history, save_nodes, emulator_status), cx| {
                entity.update(cx, |this, cx| {
                    this.details = details;
                    this.play_info = play_info;
                    this.save_history = save_history;
                    this.save_nodes = save_nodes;
                    this.emulator_status = emulator_status;
                    this.loading = false;
                    cx.notify();
                });
            },
        );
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
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        self.loading = true;
        cx.notify();
        spawn_with_result(
            cx,
            async move { backend.refresh_metadata(game_id, false).await },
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
}
