//! Backend operations behind library context menus and bulk actions.

use gpui::{App, ClipboardItem, Entity};
use lapis_domain::{EffectiveDetails, GameEntity, GameSourceKind, TransferKind};
use lapis_engine::{MediaOverrideInput, TransferRequestDto, UserDetailsInput};
use lapis_launcher_core::uninstall_options::UninstallChoice;
use uuid::Uuid;

use super::filter::is_installed_state;
use super::launch_or_stop_game;
use crate::routes::{Route, ToastTone};
use crate::runtime::spawn_with_result;
use crate::state::LauncherState;

/// Partial user-detail update applied to one or many games while preserving all other fields.
#[derive(Debug, Clone, Default)]
pub(super) struct UserPatch {
    pub favorite: Option<bool>,
    pub hidden: Option<bool>,
    pub add_tags: Vec<String>,
}

fn patched_input(game: &GameEntity, patch: &UserPatch) -> UserDetailsInput {
    let u = &game.user;
    let mut tags = u.tags.clone();
    if !patch.add_tags.is_empty() {
        let base = EffectiveDetails::of(game).tags;
        let list = tags.get_or_insert(base);
        for tag in &patch.add_tags {
            let trimmed = tag.trim();
            if !trimmed.is_empty() && !list.iter().any(|c| c.eq_ignore_ascii_case(trimmed)) {
                list.push(trimmed.to_string());
            }
        }
    }
    UserDetailsInput {
        sort_title: u.sort_title.clone(),
        released_on: u.released_on,
        developers: u.developers.clone(),
        publishers: u.publishers.clone(),
        genres: u.genres.clone(),
        tags,
        completion_status: u.completion_status,
        description: u.description.clone(),
        links: u.links.clone(),
        hidden: patch.hidden.unwrap_or(u.hidden),
        favorite: patch.favorite.unwrap_or(u.favorite),
        playtime_seconds_override: u.playtime_seconds_override,
        play_count_override: u.play_count_override,
        last_played_override: u.last_played_override,
        icon: Some(MediaOverrideInput::Keep),
        cover: Some(MediaOverrideInput::Keep),
        background: Some(MediaOverrideInput::Keep),
        logo: Some(MediaOverrideInput::Keep),
        header: Some(MediaOverrideInput::Keep),
        screenshots: None,
        trailers: None,
    }
}

fn apply_patch_many(
    state: &Entity<LauncherState>,
    ids: Vec<Uuid>,
    patch: UserPatch,
    verb: &'static str,
    cx: &mut App,
) {
    let state_read = state.read(cx);
    let backend = state_read.backend.clone();
    let inputs: Vec<(Uuid, UserDetailsInput)> = state_read
        .games
        .iter()
        .filter(|game| ids.contains(&game.id))
        .map(|game| (game.id, patched_input(game, &patch)))
        .collect();
    if inputs.is_empty() {
        return;
    }
    let state = state.clone();
    spawn_with_result(
        cx,
        async move {
            let mut updated = Vec::new();
            let mut failed = 0usize;
            for (id, input) in inputs {
                match backend.set_user_details(id, input).await {
                    Ok(game) => updated.push(game),
                    Err(_) => failed += 1,
                }
            }
            (updated, failed)
        },
        move |(updated, failed), cx| {
            state.update(cx, |s, cx| {
                for game in &updated {
                    if let Some(existing) = s.games.iter_mut().find(|g| g.id == game.id) {
                        *existing = game.clone();
                    }
                }
                let succeeded = updated.len();
                let message = if failed > 0 {
                    format!("{verb}: {succeeded} updated, {failed} failed")
                } else {
                    format!("{verb}: {succeeded} game(s)")
                };
                let tone = if failed > 0 && succeeded == 0 {
                    ToastTone::Error
                } else {
                    ToastTone::Success
                };
                s.push_toast(message, tone, cx);
                cx.notify();
            });
        },
    );
}

/// Sets the favorite flag on many games.
pub(super) fn set_favorite_many(
    state: &Entity<LauncherState>,
    ids: Vec<Uuid>,
    favorite: bool,
    cx: &mut App,
) {
    apply_patch_many(
        state,
        ids,
        UserPatch {
            favorite: Some(favorite),
            ..Default::default()
        },
        if favorite { "Favorited" } else { "Unfavorited" },
        cx,
    );
}

/// Sets the hidden flag on many games.
pub(super) fn set_hidden_many(
    state: &Entity<LauncherState>,
    ids: Vec<Uuid>,
    hidden: bool,
    cx: &mut App,
) {
    apply_patch_many(
        state,
        ids,
        UserPatch {
            hidden: Some(hidden),
            ..Default::default()
        },
        if hidden { "Hidden" } else { "Unhidden" },
        cx,
    );
}

/// Adds one tag to each of `ids` (creating the user tag list from effective tags if needed).
pub(super) fn add_tag_many(state: &Entity<LauncherState>, ids: Vec<Uuid>, tag: &str, cx: &mut App) {
    let trimmed = tag.trim();
    if trimmed.is_empty() {
        return;
    }
    apply_patch_many(
        state,
        ids,
        UserPatch {
            add_tags: vec![trimmed.to_string()],
            ..Default::default()
        },
        "Tagged",
        cx,
    );
}

/// Re-fetches metadata for each selected game.
pub(super) fn refresh_metadata_many(state: &Entity<LauncherState>, ids: Vec<Uuid>, cx: &mut App) {
    if ids.is_empty() {
        return;
    }
    let backend = state.read(cx).backend.clone();
    let state = state.clone();
    let done_ids = ids.clone();
    spawn_with_result(
        cx,
        async move {
            let mut ok = 0usize;
            let mut failed = 0usize;
            for id in ids {
                match backend.refresh_metadata(id, false).await {
                    Ok(_) => ok += 1,
                    Err(_) => failed += 1,
                }
            }
            (ok, failed)
        },
        move |(ok, failed), cx| {
            state.update(cx, |s, cx| {
                s.refresh_games(cx);
                for id in done_ids {
                    s.import_existing_saves(id, false, cx);
                }
                let tone = if ok == 0 && failed > 0 {
                    ToastTone::Error
                } else {
                    ToastTone::Success
                };
                s.push_toast(
                    if failed > 0 {
                        format!("Refreshed {ok} game(s), {failed} failed")
                    } else {
                        format!("Refreshed {ok} game(s)")
                    },
                    tone,
                    cx,
                );
            });
        },
    );
}

/// Opens the Smart Install wizard for one game (from card actions / context menu).
pub(super) fn open_install_wizard(state: &Entity<LauncherState>, id: Uuid, cx: &mut App) {
    state.update(cx, |s, cx| s.open_install_wizard(id, false, cx));
}

/// Queues download transfers for every installable game in `ids`.
pub(super) fn install_many(state: &Entity<LauncherState>, ids: Vec<Uuid>, cx: &mut App) {
    let state_read = state.read(cx);
    let backend = state_read.backend.clone();
    let Some(data_dir) = backend.data_dir() else {
        state.update(cx, |s, cx| {
            s.push_toast(
                "No data folder available to install into.",
                ToastTone::Error,
                cx,
            )
        });
        return;
    };
    let mut requests: Vec<TransferRequestDto> = Vec::new();
    let mut skipped = 0usize;
    for game in state_read.games.iter().filter(|g| ids.contains(&g.id)) {
        if is_installed_state(game.state) {
            skipped += 1;
            continue;
        }
        let Some(source) = game
            .sources
            .iter()
            .find(|s| matches!(s.kind, GameSourceKind::Depot | GameSourceKind::Server))
            .cloned()
        else {
            skipped += 1;
            continue;
        };
        let kind = match source.kind {
            GameSourceKind::Depot => TransferKind::Depot,
            _ => TransferKind::ServerDownload,
        };
        let driver_key = source.driver_key.clone();
        requests.push(TransferRequestDto {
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
        });
    }
    if requests.is_empty() {
        state.update(cx, |s, cx| {
            s.push_toast(
                "No download source for the selected game(s) yet.",
                ToastTone::Warning,
                cx,
            )
        });
        return;
    }
    let state = state.clone();
    spawn_with_result(
        cx,
        async move {
            let mut jobs = Vec::new();
            let mut failed = 0usize;
            for req in requests {
                match backend.enqueue_transfer(req).await {
                    Ok(enqueued) => jobs.push(enqueued.job),
                    Err(_) => failed += 1,
                }
            }
            (jobs, failed, skipped)
        },
        move |(jobs, failed, skipped), cx| {
            state.update(cx, |s, cx| {
                let queued = jobs.len();
                for job in jobs {
                    s.apply_transfer_job(job, cx);
                }
                s.refresh_games(cx);
                let mut message = format!("Queued {queued} download(s)");
                if skipped > 0 {
                    message.push_str(&format!(", {skipped} skipped"));
                }
                if failed > 0 {
                    message.push_str(&format!(", {failed} failed"));
                }
                let tone = if queued == 0 {
                    ToastTone::Warning
                } else {
                    ToastTone::Success
                };
                s.push_toast(message, tone, cx);
                if queued > 0 {
                    s.set_drawer_tab(crate::state::DrawerTab::Transfers, cx);
                }
            });
        },
    );
}

/// Uninstalls game files for installed games in `ids`, keeping saves and library records.
pub(super) fn uninstall_many(state: &Entity<LauncherState>, ids: Vec<Uuid>, cx: &mut App) {
    let choice = UninstallChoice {
        files: true,
        saves: false,
        snapshots: false,
        media: false,
        remove_record: false,
        allow_adopted: true,
    };
    let state_read = state.read(cx);
    let backend = state_read.backend.clone();
    let targets: Vec<Uuid> = state_read
        .games
        .iter()
        .filter(|g| ids.contains(&g.id) && is_installed_state(g.state))
        .map(|g| g.id)
        .collect();
    if targets.is_empty() {
        state.update(cx, |s, cx| {
            s.push_toast("Selected games are not installed.", ToastTone::Info, cx)
        });
        return;
    }
    let state = state.clone();
    spawn_with_result(
        cx,
        async move {
            let mut ok = 0usize;
            let mut failed = 0usize;
            for id in targets {
                match backend.uninstall_game(id, choice.clone()).await {
                    Ok(_) => ok += 1,
                    Err(_) => failed += 1,
                }
            }
            (ok, failed)
        },
        move |(ok, failed), cx| {
            state.update(cx, |s, cx| {
                s.refresh_games(cx);
                let tone = if failed > 0 {
                    ToastTone::Warning
                } else {
                    ToastTone::Success
                };
                s.push_toast(
                    if failed > 0 {
                        format!("Uninstalled {ok} game(s), {failed} failed")
                    } else {
                        format!("Uninstalled {ok} game(s)")
                    },
                    tone,
                    cx,
                );
            });
        },
    );
}

/// Opens a game's install directory in the system file manager.
pub(super) fn open_install_folder(state: &Entity<LauncherState>, game_id: Uuid, cx: &mut App) {
    let state_read = state.read(cx);
    let backend = state_read.backend.clone();
    let dir = state_read
        .games
        .iter()
        .find(|g| g.id == game_id)
        .and_then(|g| g.install_dir.clone());
    let Some(dir) = dir else {
        state.update(cx, |s, cx| {
            s.push_toast("No install folder for this game.", ToastTone::Warning, cx)
        });
        return;
    };
    let state = state.clone();
    spawn_with_result(
        cx,
        async move { backend.open_dir(dir).await },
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

/// Copies a game's UUID to the system clipboard.
pub(super) fn copy_game_id(state: &Entity<LauncherState>, game_id: Uuid, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(game_id.to_string()));
    state.update(cx, |s, cx| {
        s.push_toast("Copied game ID", ToastTone::Info, cx);
    });
}

/// Context-menu action dispatch for one game (play/stop or open details).
pub(super) fn primary_action(
    state: &Entity<LauncherState>,
    game_id: Uuid,
    title: &str,
    is_installed: bool,
    is_running: bool,
    window: &mut gpui::Window,
    cx: &mut App,
) {
    if is_installed {
        launch_or_stop_game(
            state.clone(),
            game_id,
            title.to_string(),
            is_running,
            window,
            cx,
        );
    } else {
        state.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
    }
}
