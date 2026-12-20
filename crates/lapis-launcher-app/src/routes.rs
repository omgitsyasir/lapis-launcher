//! Navigation routes, drawer tabs, toast notifications, and activity log entries.

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Top-level application routes rendered inside the shell viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Home,
    Library,
    Installed,
    Search,
    GameDetail(Uuid),
    Saves,
    Stats,
    Extensions,
    Settings(SettingsSection),
}

impl Route {
    /// Display title used in the top header bar and command palette.
    pub fn title(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Library => "Library",
            Self::Installed => "Installed",
            Self::Search => "Discover",
            Self::GameDetail(_) => "Game Details",
            Self::Saves => "Cloud Saves",
            Self::Stats => "Stats & Playtime",
            Self::Extensions => "Extensions",
            Self::Settings(section) => section.label(),
        }
    }
}

/// Settings subsections available under [`Route::Settings`].
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsSection {
    #[default]
    Appearance,
    General,
    LibrarySaves,
    Processors,
    ServerSync,
    SteamProfile,
    Discord,
    Storage,
    About,
}

impl SettingsSection {
    /// All settings sections in navigation order.
    #[allow(dead_code)]
    pub const ALL: &'static [SettingsSection] = &[
        Self::Appearance,
        Self::General,
        Self::LibrarySaves,
        Self::Processors,
        Self::ServerSync,
        Self::SteamProfile,
        Self::Discord,
        Self::Storage,
        Self::About,
    ];

    /// Human-readable section label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::General => "General",
            Self::LibrarySaves => "Library & Saves",
            Self::Processors => "Executable Processors",
            Self::ServerSync => "Server & Sync",
            Self::SteamProfile => "Steam Profile",
            Self::Discord => "Discord",
            Self::Storage => "Storage",
            Self::About => "About",
        }
    }
}

/// Active tab inside the right contextual drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerTab {
    #[default]
    Transfers,
    Saves,
    Logs,
}

impl DrawerTab {
    /// Display label for tab buttons.
    pub fn label(self) -> &'static str {
        match self {
            Self::Transfers => "Downloads",
            Self::Saves => "Saves",
            Self::Logs => "Logs",
        }
    }
}

/// Semantic tone for transient toast notifications.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastTone {
    Info,
    Success,
    Warning,
    Error,
}

/// Transient toast message displayed over the viewport.
#[derive(Debug, Clone)]
pub struct ToastItem {
    pub id: u64,
    pub message: String,
    pub tone: ToastTone,
}

/// One line in the contextual drawer's live activity log.
#[derive(Debug, Clone)]
pub struct LogEntry {
    pub at: DateTime<Utc>,
    pub message: String,
}
