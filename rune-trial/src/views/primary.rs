//! The main button of a game: play, stop or install, whichever fits now.

use rune::El;

use super::widgets::action;
use crate::icons;
use crate::live::Run;
use crate::state::State;

pub fn button(s: &State, index: usize, key: &str) -> El {
    let Some(game) = s.games.get(index) else {
        return rune::el();
    };
    let p = game.art.palette;
    if let Some(run) = s.run(game) {
        return match run {
            Run::Starting => action(key, &icons::CLOCK, "Starting…", p).opacity(0.6),
            Run::Stopping => action(key, &icons::CLOCK, "Stopping…", p).opacity(0.6),
            Run::Running | Run::Paused => {
                action(key, &icons::STOP, "Stop", p).on_press(move |s: &mut State| s.stop(index))
            }
        };
    }
    if let Some(job) = s.job(game) {
        let label = match job.total.filter(|&t| t > 0) {
            Some(total) => format!("Installing {}%", (job.done * 100 / total).min(100)),
            None => "Installing…".into(),
        };
        return action(key, &icons::DOWNLOAD, &label, p).opacity(0.6);
    }
    if game.installed {
        action(key, &icons::PLAY, "Play", p).on_press(move |s: &mut State| s.play(index))
    } else {
        action(key, &icons::DOWNLOAD, "Install", p)
            .on_press(move |s: &mut State| s.ask_install(index))
    }
}
