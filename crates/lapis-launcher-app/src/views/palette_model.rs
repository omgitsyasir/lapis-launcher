//! Pure command palette model: filtering and grouping of routes, settings, games, and actions.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::routes::{DrawerTab, Route, SettingsSection};
use crate::theme::LapisThemePreset;
use crate::widgets::LapisIcon;

/// Lightweight game projection used by the palette.
#[derive(Debug, Clone)]
pub struct PaletteGame {
    pub id: Uuid,
    pub title: String,
    pub installed: bool,
    pub running: bool,
    pub last_played: Option<DateTime<Utc>>,
}

/// Executable palette command.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PaletteCommand {
    OpenGame(Uuid),
    LaunchGame(Uuid, bool),
    InstallGame(Uuid),
    Navigate(Route),
    OpenSettings(SettingsSection),
    SyncNow,
    OpenDrawer(DrawerTab),
    RefreshLibrary,
    RunSteamless(Uuid),
    ApplyTheme(LapisThemePreset),
    CycleTheme,
    ToggleHighContrast,
    ToggleReduceMotion,
    OpenOnboarding,
}

/// One rendered palette row.
#[derive(Debug, Clone)]
pub struct PaletteEntry {
    pub label: String,
    pub tag: &'static str,
    pub icon: LapisIcon,
    pub command: PaletteCommand,
}

/// Named group of palette entries.
#[derive(Debug, Clone)]
pub struct PaletteGroup {
    pub title: &'static str,
    pub entries: Vec<PaletteEntry>,
}

fn matches_query(query: &str, label: &str) -> bool {
    query.is_empty() || label.to_lowercase().contains(query)
}

fn push_if(group: &mut PaletteGroup, query: &str, entry: PaletteEntry) {
    if matches_query(query, &entry.label) {
        group.entries.push(entry);
    }
}

/// Builds grouped palette entries for `query`.
pub fn build_groups(
    query: &str,
    games: &[PaletteGame],
    current_theme: LapisThemePreset,
    steamless_target: Option<(Uuid, String)>,
) -> Vec<PaletteGroup> {
    let q = query.trim().to_lowercase();
    let mut groups: Vec<PaletteGroup> = Vec::new();

    // Recent games section (most recently played first), only when a game has a timestamp.
    let mut recent: Vec<&PaletteGame> = games.iter().filter(|g| g.last_played.is_some()).collect();
    recent.sort_by_key(|g| std::cmp::Reverse(g.last_played));
    let recent: Vec<&PaletteGame> = recent.into_iter().take(5).collect();
    if !recent.is_empty() {
        let mut grp = PaletteGroup {
            title: "RECENT GAMES",
            entries: Vec::new(),
        };
        for game in recent {
            push_if(
                &mut grp,
                &q,
                PaletteEntry {
                    label: game.title.clone(),
                    tag: "Recent",
                    icon: LapisIcon::Gamepad,
                    command: PaletteCommand::OpenGame(game.id),
                },
            );
        }
        if !grp.entries.is_empty() {
            groups.push(grp);
        }
    }

    // Games: open + launch/install actions.
    let mut grp = PaletteGroup {
        title: "GAMES",
        entries: Vec::new(),
    };
    for game in games {
        if !q.is_empty() && !game.title.to_lowercase().contains(&q) {
            continue;
        }
        grp.entries.push(PaletteEntry {
            label: game.title.clone(),
            tag: "Open",
            icon: LapisIcon::Gamepad,
            command: PaletteCommand::OpenGame(game.id),
        });
        if game.installed {
            grp.entries.push(PaletteEntry {
                label: if game.running {
                    format!("Stop {}", game.title)
                } else {
                    format!("Launch {}", game.title)
                },
                tag: "Play",
                icon: LapisIcon::Gamepad,
                command: PaletteCommand::LaunchGame(game.id, game.running),
            });
        } else {
            grp.entries.push(PaletteEntry {
                label: format!("Install {}…", game.title),
                tag: "Install",
                icon: LapisIcon::DownloadBolt,
                command: PaletteCommand::InstallGame(game.id),
            });
        }
        if grp.entries.len() >= 18 {
            break;
        }
    }
    if !grp.entries.is_empty() {
        groups.push(grp);
    }

    // Navigation routes + all settings deep-links.
    let mut nav = PaletteGroup {
        title: "NAVIGATION",
        entries: Vec::new(),
    };
    let routes: &[(&str, Route, LapisIcon)] = &[
        ("Go to Home", Route::Home, LapisIcon::ArcadeCompass),
        ("Go to Library", Route::Library, LapisIcon::Cartridge),
        ("Go to Installed", Route::Installed, LapisIcon::Gamepad),
        ("Go to Discover", Route::Search, LapisIcon::ArcadeCompass),
        ("Go to Cloud Saves", Route::Saves, LapisIcon::MemoryCard),
        (
            "Go to Stats & Playtime",
            Route::Stats,
            LapisIcon::Leaderboard,
        ),
        ("Go to Extensions", Route::Extensions, LapisIcon::ModChip),
    ];
    for (label, route, icon) in routes {
        push_if(
            &mut nav,
            &q,
            PaletteEntry {
                label: (*label).to_owned(),
                tag: "Route",
                icon: *icon,
                command: PaletteCommand::Navigate(*route),
            },
        );
    }
    let section_icons: &[(SettingsSection, LapisIcon)] = &[
        (SettingsSection::Appearance, LapisIcon::LapisMono),
        (SettingsSection::General, LapisIcon::LapisMono),
        (SettingsSection::LibrarySaves, LapisIcon::MemoryCard),
        (SettingsSection::Processors, LapisIcon::ModChip),
        (SettingsSection::ServerSync, LapisIcon::ServerNode),
        (SettingsSection::SteamProfile, LapisIcon::Gamepad),
        (SettingsSection::Discord, LapisIcon::Discord),
        (SettingsSection::Storage, LapisIcon::ServerNode),
        (SettingsSection::About, LapisIcon::LapisMono),
    ];
    for (section, icon) in section_icons {
        push_if(
            &mut nav,
            &q,
            PaletteEntry {
                label: format!("Settings: {}", section.label()),
                tag: "Settings",
                icon: *icon,
                command: PaletteCommand::OpenSettings(*section),
            },
        );
    }
    if !nav.entries.is_empty() {
        groups.push(nav);
    }

    // Quick actions.
    let mut actions = PaletteGroup {
        title: "QUICK ACTIONS",
        entries: Vec::new(),
    };
    let mut action = |label: &str, icon: LapisIcon, command: PaletteCommand| {
        if matches_query(&q, label) {
            actions.entries.push(PaletteEntry {
                label: label.to_owned(),
                tag: "Action",
                icon,
                command,
            });
        }
    };
    action("Sync Now", LapisIcon::CloudSync, PaletteCommand::SyncNow);
    action(
        "Open Downloads Drawer",
        LapisIcon::DownloadBolt,
        PaletteCommand::OpenDrawer(DrawerTab::Transfers),
    );
    action(
        "Open Activity Logs",
        LapisIcon::ServerNode,
        PaletteCommand::OpenDrawer(DrawerTab::Logs),
    );
    action(
        "Refresh Library",
        LapisIcon::CloudSync,
        PaletteCommand::RefreshLibrary,
    );
    action(
        "Toggle High Contrast",
        LapisIcon::LapisMono,
        PaletteCommand::ToggleHighContrast,
    );
    action(
        "Toggle Reduce Motion",
        LapisIcon::LapisMono,
        PaletteCommand::ToggleReduceMotion,
    );
    action(
        "Cycle Theme",
        LapisIcon::LapisMono,
        PaletteCommand::CycleTheme,
    );
    action(
        "Replay Onboarding Tour",
        LapisIcon::LapisMono,
        PaletteCommand::OpenOnboarding,
    );
    if let Some((id, title)) = steamless_target {
        action(
            &format!("Run Steamless: {title}"),
            LapisIcon::ModChip,
            PaletteCommand::RunSteamless(id),
        );
    }
    if !actions.entries.is_empty() {
        groups.push(actions);
    }

    // Theme presets.
    let mut themes = PaletteGroup {
        title: "THEMES",
        entries: Vec::new(),
    };
    for preset in LapisThemePreset::ALL.iter().copied() {
        let label = format!("Theme: {}", preset.label());
        if !matches_query(&q, &label) {
            continue;
        }
        let tag = if preset == current_theme {
            "Active"
        } else {
            "Theme"
        };
        themes.entries.push(PaletteEntry {
            label,
            tag,
            icon: LapisIcon::LapisMono,
            command: PaletteCommand::ApplyTheme(preset),
        });
    }
    if !themes.entries.is_empty() {
        groups.push(themes);
    }

    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_games() -> Vec<PaletteGame> {
        let now = Utc::now();
        vec![
            PaletteGame {
                id: Uuid::from_u128(1),
                title: "Celeste".to_owned(),
                installed: true,
                running: false,
                last_played: Some(now),
            },
            PaletteGame {
                id: Uuid::from_u128(2),
                title: "Hollow Knight".to_owned(),
                installed: false,
                running: false,
                last_played: None,
            },
        ]
    }

    #[test]
    fn groups_include_recents_actions_and_all_settings() {
        let groups = build_groups(
            "",
            &sample_games(),
            LapisThemePreset::LapisOled,
            Some((Uuid::from_u128(1), "Celeste".to_owned())),
        );
        let nav = groups.iter().find(|g| g.title == "NAVIGATION");
        assert!(nav.is_some());
        if let Some(nav) = nav {
            let settings = nav
                .entries
                .iter()
                .filter(|e| matches!(e.command, PaletteCommand::OpenSettings(_)))
                .count();
            assert_eq!(settings, SettingsSection::ALL.len());
        }
        let actions = groups.iter().find(|g| g.title == "QUICK ACTIONS");
        assert!(
            actions
                .map(|g| g.entries.iter().any(|e| e.label.contains("Steamless")))
                .unwrap_or(false)
        );
        let games = groups.iter().find(|g| g.title == "GAMES");
        assert!(
            games
                .map(|g| g
                    .entries
                    .iter()
                    .any(|e| matches!(e.command, PaletteCommand::InstallGame(_))))
                .unwrap_or(false)
        );
    }

    #[test]
    fn query_filters_entries() {
        let groups = build_groups(
            "steamless",
            &sample_games(),
            LapisThemePreset::LapisOled,
            None,
        );
        assert!(groups.iter().all(|g| g.title == "QUICK ACTIONS"));
        let groups = build_groups(
            "processors",
            &sample_games(),
            LapisThemePreset::LapisOled,
            None,
        );
        assert!(groups.iter().any(|g| g.entries.iter().any(|e| matches!(
            e.command,
            PaletteCommand::OpenSettings(SettingsSection::Processors)
        ))));
    }
}
