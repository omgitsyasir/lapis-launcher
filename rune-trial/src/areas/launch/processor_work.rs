//! What the executable processor card of a game sets off.

use lapis_domain::{ProcessorSettings, ProcessorStatus};
use lapis_engine::{EngineError, GameEntity, GameProcessorConfig};
use lapis_launcher_core::{Backend, engine_error};
use rune::{FileDialogOptions, Tx};
use uuid::Uuid;

use super::processor::status;
use super::{load, shared::*};
use crate::logic::processor_presets::*;
use crate::state::State;

/// Keeps what the player chose besides the tool, such as an executable of their own.
fn config(game: &GameEntity, tool: Option<String>) -> GameProcessorConfig {
    GameProcessorConfig {
        enabled: tool.is_some(),
        tool_id: tool.or_else(|| game.processor.tool_id.clone()),
        exe: game.processor.exe.clone(),
    }
}

fn configure<F>(s: &mut State, work: impl FnOnce(Backend, Uuid, GameEntity) -> F + Send + 'static)
where
    F: Future<Output = Result<GameEntity, EngineError>> + Send,
{
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    act(
        s,
        "processor",
        "The processor was not changed",
        move |b| async move {
            let game = load::game(&b, id).await?;
            work(b, id, game).await
        },
        |s, game| {
            keep(s, game);
            // Choosing flags may have made a new tool.
            load::enter(s);
        },
    );
}

pub fn choose(s: &mut State, tool: Option<String>) {
    configure(s, |b, id, game| async move {
        b.set_game_processor(id, config(&game, tool)).await
    });
}

pub fn set_exe(s: &mut State, exe: Option<String>) {
    configure(s, |b, id, game| async move {
        let config = GameProcessorConfig {
            exe,
            ..config(
                &game,
                game.processor
                    .tool_id
                    .clone()
                    .filter(|_| game.processor.enabled),
            )
        };
        b.set_game_processor(id, config).await
    });
}

/// Points the game at the variant of Steamless with one flag flipped, made when missing.
async fn with_flag(
    backend: Backend,
    id: Uuid,
    game: GameEntity,
    flag: SteamlessFlag,
) -> Result<GameEntity, EngineError> {
    let mut settings: ProcessorSettings = backend.processor_settings().await?;
    let now = game.processor.tool_id.as_deref();
    let now = settings.tools.iter().find(|t| Some(t.id.as_str()) == now);
    let mut flags = now.map(flags_of_tool).unwrap_or_default();
    flags.toggle(flag);
    let before = settings.clone();
    let tool = match apply_flag_preset(&mut settings, flags) {
        FlagPresetResult::ToolId(tool) => tool,
        FlagPresetResult::NoBaseTool => {
            return Err(engine_error(
                "processor.noSteamless",
                "Add Steamless under Settings, Launching first.",
            ));
        }
        FlagPresetResult::Failed(why) => return Err(engine_error("processor.full", why)),
    };
    if settings != before {
        backend.set_processor_settings(settings).await?;
    }
    backend
        .set_game_processor(id, config(&game, Some(tool)))
        .await
}

pub fn toggle_flag(s: &mut State, flag: SteamlessFlag) {
    configure(s, move |b, id, game| with_flag(b, id, game, flag));
}

pub fn run_now(s: &mut State) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    act(
        s,
        "processor-run",
        "The processor did not run",
        move |b| async move {
            let record = b.rerun_processor(id).await?;
            Ok((record, load::game(&b, id).await?))
        },
        |s, (record, game)| {
            keep(s, game);
            let (name, _) = status(record.status);
            let detail = record
                .message
                .unwrap_or_else(|| "The copy is ready.".into());
            if record.status == ProcessorStatus::Failed {
                s.toast_bad("The processor failed", detail);
            } else {
                s.toast(format!("Processor: {name}"), detail);
            }
        },
    );
}

pub fn clear(s: &mut State) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    act(
        s,
        "processor-clear",
        "The cache was not cleared",
        move |b| async move { b.clear_processor_cache(id).await },
        |s, game| {
            keep(s, game);
            s.toast(
                "Processed copy removed",
                "It is made again at the next start. The game's own file was never changed.",
            );
        },
    );
}

pub fn browse(s: &mut State, tx: &mut Tx) {
    let id = s.areas.launch.game.id.map(|id| id.to_string());
    let install = id.and_then(|id| s.entities.get(&id)?.install_dir.clone());
    let options = FileDialogOptions {
        title: "Choose the executable to process".into(),
        directory: install.clone(),
        add_to_recent: false,
        ..FileDialogOptions::default()
    };
    tx.open_file(options, move |s: &mut State, picked, _| {
        let Ok(Some(path)) = picked else { return };
        let inside = install.as_deref().and_then(|d| path.strip_prefix(d).ok());
        match inside {
            Some(exe) => {
                let exe = exe.to_string_lossy().replace('\\', "/");
                set_exe(s, Some(exe));
            }
            None => s.toast_bad(
                "That file is outside the game",
                "Only an executable inside the game's folder can be processed.",
            ),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_tool_keeps_the_chosen_executable() {
        let id = "steam:1".parse().unwrap();
        let mut game = GameEntity::new(id, "One");
        game.processor.exe = Some("bin/real.exe".into());
        game.processor.tool_id = Some("old".into());
        let next = config(&game, Some("new".into()));
        assert_eq!(next.exe.as_deref(), Some("bin/real.exe"));
        assert_eq!((next.enabled, next.tool_id.as_deref()), (true, Some("new")));
        let off = config(&game, None);
        assert_eq!((off.enabled, off.tool_id.as_deref()), (false, Some("old")));
    }
}
