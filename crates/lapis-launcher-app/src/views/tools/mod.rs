//! Utility & management views: cross-game Saves, Playtime Stats, and Extensions.

pub mod ext_config;
pub mod extensions;
pub mod saves;
pub mod stats;

pub use extensions::ExtensionsView;
pub use saves::SavesView;
pub use stats::StatsView;
