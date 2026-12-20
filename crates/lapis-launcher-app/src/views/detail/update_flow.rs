//! Game update flow: snapshot current saves (`preUpdate`), then enqueue an update transfer
//! using the available source/build. The engine has no rollback API, so the flow records the
//! snapshot id and explains the manual rollback path instead of pretending to roll back.

use gpui::{Context, Div, ParentElement, Styled, div, px};
use gpui_kit::component::theme::Theme;
use lapis_domain::{GameSourceKind, TransferKind};
use lapis_engine::{EngineError, TransferRequestDto};

use super::GameDetailView;
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;

/// Visible state of the last update attempt for a detail view.
#[derive(Debug, Clone, Default)]
pub struct UpdateFlowState {
    pub running: bool,
    pub lines: Vec<String>,
    pub save_id: Option<String>,
    pub rollback_note: Option<String>,
    pub error: Option<String>,
}

impl GameDetailView {
    /// Runs the update flow for this game. Requires a deliverable source; aborts when the
    /// pre-update snapshot fails so saves are never left unpinned before replacing files.
    pub(super) fn start_update_flow(&mut self, cx: &mut Context<Self>) {
        if self.action_busy || self.update_flow.as_ref().is_some_and(|f| f.running) {
            return;
        }
        let Some(game) = self.game(cx) else {
            return;
        };
        let backend = self.state.read(cx).backend.clone();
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
        let Some(data_dir) = backend.data_dir() else {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "No data folder available to update into.",
                    ToastTone::Error,
                    cx,
                )
            });
            return;
        };
        let kind = match source.kind {
            GameSourceKind::Depot => TransferKind::Depot,
            _ => TransferKind::ServerDownload,
        };
        let destination = game.install_dir.clone().unwrap_or_else(|| {
            data_dir
                .join("games")
                .join(game.canonical_id.to_string().replace(':', "-"))
        });
        let installed_build = game.version.as_ref().and_then(|v| v.build_id.clone());
        let latest_build = game
            .version_check
            .as_ref()
            .map(|c| c.latest_build_id.clone())
            .or_else(|| {
                game.available_version
                    .as_ref()
                    .and_then(|v| v.build_id.clone())
            });
        let branch = game
            .version_check
            .as_ref()
            .and_then(|c| c.branch.clone())
            .or_else(|| game.version.as_ref().and_then(|v| v.branch.clone()));
        let driver_state = serde_json::json!({
            "wizard": "update",
            "installedBuild": installed_build,
            "targetBuild": latest_build,
            "branch": branch,
            "source": {
                "kind": format!("{:?}", source.kind),
                "driverKey": source.driver_key,
                "scope": source.scope,
                "externalKey": source.external_key,
            },
        })
        .to_string();
        let req = TransferRequestDto {
            canonical_id: game.canonical_id.clone(),
            title: game.title.clone(),
            source,
            driver_key: game
                .sources
                .iter()
                .find(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server))
                .map(|s| s.driver_key.clone())
                .unwrap_or_default(),
            kind,
            destination,
            expected_tree_hash: None,
            driver_state: Some(driver_state),
            metadata: game.metadata.clone(),
        };
        let title = game.title.clone();
        let game_id = self.game_id;
        let state = self.state.clone();
        let entity = cx.entity();
        self.update_flow = Some(UpdateFlowState {
            running: true,
            lines: vec![
                format!(
                    "1. Compared builds: installed {} · latest known {}",
                    installed_build.as_deref().unwrap_or("unknown"),
                    latest_build.as_deref().unwrap_or("not checked")
                ),
                "2. Pinning current saves as a preUpdate snapshot…".to_owned(),
                "3. Queueing the update download after the snapshot succeeds…".to_owned(),
            ],
            save_id: None,
            rollback_note: None,
            error: None,
        });
        cx.notify();
        spawn_with_result(
            cx,
            async move {
                let snapshot = backend
                    .snapshot_before_update(game_id, "preUpdate".to_owned())
                    .await?;
                let enqueued = backend.enqueue_transfer(req).await?;
                Ok::<_, EngineError>((snapshot, enqueued))
            },
            move |res, cx| match res {
                Ok((snapshot, enqueued)) => {
                    let save_id = snapshot.save_id;
                    let already = enqueued.already_active;
                    let title_for_state = title.clone();
                    state.update(cx, |s, cx| {
                        s.apply_transfer_job(enqueued.job, cx);
                        s.set_drawer_tab(crate::state::DrawerTab::Transfers, cx);
                        s.refresh_games(cx);
                        s.refresh_saves(cx);
                        let snap = save_id
                            .as_deref()
                            .map(|id| format!(" · pre-update snapshot {id}"))
                            .unwrap_or_else(|| " · no save files found to snapshot".to_owned());
                        let msg = if already {
                            format!("Update already queued for {title_for_state}{snap}")
                        } else {
                            format!("Update queued: {title_for_state}{snap}")
                        };
                        s.log_event(msg.clone());
                        s.push_toast(msg, ToastTone::Success, cx);
                    });
                    entity.update(cx, |this, cx| {
                        if let Some(flow) = this.update_flow.as_mut() {
                            flow.running = false;
                            flow.error = None;
                            flow.save_id = save_id.clone();
                            flow.lines.push(match save_id.as_deref() {
                                Some(id) => format!(
                                    "   Snapshot recorded with reason preUpdate (save id {id})."
                                ),
                                None => "   No local save files were found; update continues without a save snapshot.".to_owned(),
                            });
                            flow.lines.push(
                                "   Update transfer queued; follow progress in the Downloads drawer."
                                    .to_owned(),
                            );
                            flow.rollback_note = Some(
                                "Rollback: the engine has no rollback API. The pre-update save snapshot can be restored from Saves & Launch (Restore); rolling back the game build requires reinstalling the previous build from your depot/server source.".to_owned(),
                            );
                        }
                        this.reload_all(cx);
                    });
                }
                Err(err) => {
                    let msg = err.message;
                    state.update(cx, |s, cx| {
                        s.push_toast(
                            format!("Update failed before queueing: {msg}"),
                            ToastTone::Error,
                            cx,
                        )
                    });
                    entity.update(cx, |this, cx| {
                        if let Some(flow) = this.update_flow.as_mut() {
                            flow.running = false;
                            flow.error = Some(msg.clone());
                            flow.lines.push(format!(
                                "   Update aborted: {msg}. Nothing was replaced; saves are unchanged."
                            ));
                        }
                        cx.notify();
                    });
                }
            },
        );
    }

    /// Renders the update flow status/log inside the Version & Updates panel.
    pub(super) fn render_update_flow(&self, theme: &Theme) -> Option<Div> {
        let flow = self.update_flow.as_ref()?;
        let mut col =
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .p(px(10.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(if flow.error.is_some() {
                    theme.colors.danger.opacity(0.45)
                } else if flow.running {
                    theme.colors.primary.opacity(0.45)
                } else {
                    theme.colors.success.opacity(0.45)
                })
                .bg(theme.colors.background)
                .child(div().text_xs().text_color(theme.colors.foreground).child(
                    if flow.running {
                        "Update in progress…"
                    } else if flow.error.is_some() {
                        "Update did not start"
                    } else {
                        "Update flow log"
                    },
                ));
        for line in &flow.lines {
            col = col.child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child(line.clone()),
            );
        }
        if let Some(note) = flow.rollback_note.as_ref() {
            col = col.child(
                div()
                    .pt(px(4.0))
                    .text_xs()
                    .text_color(theme.colors.warning)
                    .child(note.clone()),
            );
        }
        Some(col)
    }
}
