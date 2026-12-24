//! Rules of the launcher that have no window in them, carried over from the GPUI app.
//! Pages use what they need; what no page uses yet is allowed to wait here.
#![allow(dead_code)]

pub mod api_host;
pub mod cli;
pub mod diagnostics;
pub mod diagnostics_export;
pub mod discord_activity;
pub mod discord_art;
pub mod discord_checks;
pub mod discord_config;
pub mod discord_diag;
pub mod discord_facts;
pub mod discord_health;
pub mod discord_options;
pub mod discord_preview;
pub mod discord_preview_parts;
pub mod discord_profiles;
pub mod discord_template;
pub mod discord_templates;
pub mod discord_values;
pub mod discord_write;
pub mod facts;
pub mod filter;
pub mod i18n;
pub mod identity_profiles;
pub mod installers;
pub mod maintenance;
pub mod prefs;
pub mod processor_presets;
pub mod profile_transfer;
pub mod query;
pub mod release_notes;
pub mod routes;
pub mod search;
pub mod shelves;
pub mod sidebar;
pub mod startup;
pub mod theme;
pub mod theme_profile;
pub mod user_details;
