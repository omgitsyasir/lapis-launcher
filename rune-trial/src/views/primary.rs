//! The main button of a game: play, stop or install, whichever fits now.

use rune::El;

use super::widgets::action;
use crate::icons;
use crate::live::Run;
use crate::state::State;

/// Whether its files are there but it has no way to start yet.
pub fn unready(s: &State, game: &crate::data::Game) -> bool {
    let state = s.entities.get(game.record()).map(|e| e.state);
    state == Some(lapis_domain::GameState::Staged)
}

/// Opens the page where a way to start the game is chosen.
pub fn set_up(s: &mut State, index: usize) {
    s.open(index, "none");
    s.show_tab(index, crate::state::Tab::Launch);
}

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
    } else if unready(s, game) {
        action(key, &icons::SETTINGS, "Set up", p).on_press(move |s: &mut State| set_up(s, index))
    } else {
        action(key, &icons::DOWNLOAD, "Install", p)
            .on_press(move |s: &mut State| s.ask_install(index))
    }
}

/// The same choice as a small quiet button, for rows.
pub fn small(s: &State, index: usize, key: &str) -> El {
    let Some(game) = s.games.get(index) else {
        return rune::el();
    };
    let quiet = |glyph, label| super::widgets::outline(key, glyph, label, crate::theme::ink());
    match s.run(game) {
        Some(Run::Running | Run::Paused) => {
            return quiet(&icons::STOP, "Stop").on_press(move |s: &mut State| s.stop(index));
        }
        Some(_) => return quiet(&icons::CLOCK, "Wait…").opacity(0.6),
        None => {}
    }
    if s.job(game).is_some() {
        quiet(&icons::DOWNLOAD, "Installing…").opacity(0.6)
    } else if game.installed {
        quiet(&icons::PLAY, "Play").on_press(move |s: &mut State| s.play(index))
    } else if unready(s, game) {
        quiet(&icons::SETTINGS, "Set up").on_press(move |s: &mut State| set_up(s, index))
    } else {
        quiet(&icons::DOWNLOAD, "Install").on_press(move |s: &mut State| s.ask_install(index))
    }
}
