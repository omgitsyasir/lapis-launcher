//! Shared transfer enqueue flow used by the Smart Install wizard and Game Detail update flow.
//!
//! Pins an optional pre-update save snapshot, enqueues the transfer request, applies the job to
//! launcher state, switches to the Downloads drawer and reports the result as a toast/log entry.

use gpui::{App, Entity};
use lapis_engine::{EngineError, TransferRequestDto};
use uuid::Uuid;

use crate::runtime::spawn_with_result;
use crate::state::{LauncherState, ToastTone};

/// Result handed back to callers after the enqueue succeeds.
#[derive(Debug, Clone)]
pub(crate) struct EnqueueOutcome {
    /// Snapshot id pinned before an update, when local save files were found.
    pub save_id: Option<String>,
}

/// Runs the shared snapshot + enqueue flow. `on_done` fires after state has been updated.
pub(crate) fn enqueue_transfer(
    state: Entity<LauncherState>,
    update: bool,
    game_id: Uuid,
    req: TransferRequestDto,
    cx: &mut App,
    on_done: impl FnOnce(Result<EnqueueOutcome, String>, &mut App) + 'static,
) {
    let backend = state.read(cx).backend.clone();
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
                        s.refresh_saves(cx);
                        let snap = save_id
                            .as_deref()
                            .map(|id| format!(" \u{00b7} pre-update save snapshot {id}"))
                            .unwrap_or_else(|| {
                                " \u{00b7} no save files found for pre-update snapshot".into()
                            });
                        let msg = if already {
                            format!("Update already queued for {title}{snap}")
                        } else {
                            format!("Update queued: {title}{snap}")
                        };
                        s.log_event(msg.clone());
                        s.push_toast(msg, ToastTone::Success, cx);
                    } else if already {
                        s.push_toast(
                            format!("{title} is already downloading"),
                            ToastTone::Info,
                            cx,
                        );
                    } else {
                        s.log_event(format!("Download queued: {title}"));
                        s.push_toast(format!("Download queued: {title}"), ToastTone::Success, cx);
                    }
                });
                on_done(Ok(EnqueueOutcome { save_id }), cx);
            }
            Err(err) => on_done(Err(err.message), cx),
        },
    );
}
