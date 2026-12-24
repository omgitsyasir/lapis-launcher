//! Starting, suspending and stopping a game.

use lapis_engine::LaunchRequestDto;

use super::Run;
use crate::state::State;

/// How one run differs from the usual start.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct PlayAs {
    /// The launch option, by id or name; the primary one when `None`.
    pub action: Option<String>,
    pub extra_args: Vec<String>,
    /// Keeps the run out of what others see.
    pub private: bool,
}

impl PlayAs {
    /// The request for the engine, still without the game.
    pub fn request(self) -> LaunchRequestDto {
        let private = self.private.then(|| ("private".into(), "true".into()));
        LaunchRequestDto {
            action: self.action,
            extra_args: self.extra_args,
            attributes: private.into_iter().collect(),
            ..LaunchRequestDto::default()
        }
    }
}

impl State {
    /// Whether a press on Play could start the game now.
    fn startable(&self, game: usize) -> Option<String> {
        let played = self.games.get(game)?;
        let record = played.record();
        let idle = played.installed && !self.live.runs.contains_key(record);
        idle.then(|| record.to_string())
    }

    /// Starts the game, or asks how when the player wants to be asked for this one.
    pub fn play(&mut self, game: usize) {
        let Some(record) = self.startable(game) else {
            return;
        };
        if self.ui.ask_launch_games.contains(&record) {
            crate::areas::launch::ask_how(self, game);
        } else {
            self.play_as(game, PlayAs::default());
        }
    }

    pub fn play_as(&mut self, game: usize, how: PlayAs) {
        let Some(record) = self.startable(game) else {
            return;
        };
        if let Some(engine) = self.engine() {
            engine.play(&record, how);
            self.live.runs.insert(record, Run::Starting);
            let title = self.titled("Starting", Some(game));
            self.say(Some(game), title, "Preparing saves and overlays", false);
        }
    }

    pub fn stop(&mut self, game: usize) {
        let Some(record) = self.games.get(game).map(|g| g.record().to_string()) else {
            return;
        };
        let run = self.live.runs.get(&record);
        if matches!(run, Some(Run::Running | Run::Paused))
            && let Some(engine) = self.engine()
        {
            engine.stop(&record);
            self.live.runs.insert(record, Run::Stopping);
        }
    }

    /// Freezes a running game, or lets a frozen one go on.
    pub fn suspend_or_resume(&mut self, game: usize) {
        let Some(record) = self.games.get(game).map(|g| g.record().to_string()) else {
            return;
        };
        let run = self.live.runs.get(&record).copied();
        let Some(engine) = self.engine() else { return };
        match run {
            Some(Run::Running) => engine.suspend(&record),
            Some(Run::Paused) => engine.resume(&record),
            _ => {}
        }
    }
}
