//! Shared UI widgets, custom gaming icons, status pills, and formatting helpers.

pub mod activity_feed;
pub mod format;
pub mod icons;
pub mod progress;
pub mod status;
pub mod tags;

pub use format::{format_bytes, format_playtime, format_relative, format_speed};
pub use icons::{LapisIcon, brand_gem, lucide};
pub use status::{SyncBadgeTone, count_pill, status_pill, sync_indicator};
pub use tags::{fitting_tags, tag_pills};
