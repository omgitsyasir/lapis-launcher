//! Pure launch-option model shared by the "Ask each time" picker and its tests.

use std::collections::HashSet;

use lapis_domain::GameEntity;
use uuid::Uuid;

/// One selectable launch action shown in the "Ask each time" picker.
#[derive(Debug, Clone)]
pub(crate) struct LaunchOption {
    pub label: String,
    pub detail: String,
    pub action: Option<String>,
    pub is_primary: bool,
    pub pending: bool,
}

fn default_launch_option() -> LaunchOption {
    LaunchOption {
        label: "Default launch".to_owned(),
        detail: "Let Lapis choose the launch action automatically".to_owned(),
        action: None,
        is_primary: true,
        pending: false,
    }
}

/// Builds the list of explicit launch actions available for `game`.
pub(crate) fn launch_options(game: &GameEntity) -> Vec<LaunchOption> {
    let mut options: Vec<LaunchOption> = game
        .actions
        .iter()
        .map(|action| {
            let mut detail = action.executable.clone();
            if !action.arguments.is_empty() {
                detail.push(' ');
                detail.push_str(&action.arguments.join(" "));
            }
            LaunchOption {
                label: action.name.clone(),
                detail,
                action: Some(if action.id.is_empty() {
                    action.name.clone()
                } else {
                    action.id.clone()
                }),
                is_primary: action.is_primary,
                pending: action.pending,
            }
        })
        .collect();
    if options.is_empty() {
        options.push(default_launch_option());
    } else {
        // Primary first, keep the rest in list order.
        options.sort_by_key(|option| !option.is_primary);
    }
    options
}

/// Resolves the launch options for `game_id` from the current library, falling back to a
/// single "Default launch" option when the game or its actions are missing.
pub(crate) fn launch_options_for(games: &[GameEntity], game_id: Uuid) -> Vec<LaunchOption> {
    games
        .iter()
        .find(|game| game.id == game_id)
        .map(launch_options)
        .unwrap_or_else(|| vec![default_launch_option()])
}

/// Whether `game_id` is configured to prompt for a launch action on every launch.
pub(crate) fn asks_each_time(ask_launch_games: &HashSet<String>, game_id: Uuid) -> bool {
    ask_launch_games.contains(&game_id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapis_domain::{CanonicalId, LaunchAction};

    fn sample_game(id: u128, actions: Vec<LaunchAction>) -> GameEntity {
        let mut game = GameEntity::new(CanonicalId::steam(id as u64), "Sample");
        game.id = Uuid::from_u128(id);
        game.actions = actions;
        game
    }

    fn action(name: &str, executable: &str, id: &str, is_primary: bool) -> LaunchAction {
        LaunchAction {
            name: name.to_owned(),
            executable: executable.to_owned(),
            id: id.to_owned(),
            is_primary,
            ..Default::default()
        }
    }

    #[test]
    fn empty_actions_yield_default_launch_option() {
        let game = sample_game(1, Vec::new());
        let options = launch_options(&game);
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].label, "Default launch");
        assert!(options[0].action.is_none());
        assert!(options[0].is_primary);
        assert!(!options[0].pending);
    }

    #[test]
    fn primary_action_sorts_first_and_preserves_rest_order() {
        let mut modded = action("Modded", "game.exe", "modded", false);
        modded.arguments = vec!["--safe".into(), "--windowed".into()];
        let play = action("Play", "game.exe", "play", true);
        let config = action("Config", "setup.exe", "", false);
        let game = sample_game(2, vec![modded, play, config]);
        let options = launch_options(&game);
        let labels: Vec<&str> = options.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(labels, ["Play", "Modded", "Config"]);
        let actions: Vec<Option<&str>> = options.iter().map(|o| o.action.as_deref()).collect();
        assert_eq!(actions, [Some("play"), Some("modded"), Some("Config")]);
        assert_eq!(options[0].detail, "game.exe");
        assert_eq!(options[1].detail, "game.exe --safe --windowed");
        assert!(options[0].is_primary);
        assert!(!options[1].is_primary);
        assert!(!options[2].is_primary);
    }

    #[test]
    fn pending_flag_is_preserved() {
        let mut pending = action("Remote", "game.exe", "remote", false);
        pending.pending = true;
        let game = sample_game(3, vec![pending]);
        let options = launch_options(&game);
        assert!(options[0].pending);
        assert!(!options[0].is_primary);
    }

    #[test]
    fn resolves_options_by_game_id_with_default_fallback() {
        let games = vec![
            sample_game(4, vec![action("Play", "a.exe", "play", true)]),
            sample_game(5, Vec::new()),
        ];
        let found = launch_options_for(&games, Uuid::from_u128(4));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].label, "Play");
        let missing = launch_options_for(&games, Uuid::from_u128(99));
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].label, "Default launch");
        let no_actions = launch_options_for(&games, Uuid::from_u128(5));
        assert_eq!(no_actions[0].label, "Default launch");
    }

    #[test]
    fn asks_each_time_matches_only_listed_games() {
        let listed = Uuid::from_u128(7);
        let other = Uuid::from_u128(8);
        let ask: HashSet<String> = [listed.to_string()].into_iter().collect();
        assert!(asks_each_time(&ask, listed));
        assert!(!asks_each_time(&ask, other));
        assert!(!asks_each_time(&HashSet::new(), listed));
    }
}
