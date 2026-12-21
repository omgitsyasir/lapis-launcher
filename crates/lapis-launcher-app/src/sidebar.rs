//! Pure model for customizable, reorderable sidebar navigation sections.

use crate::routes::Route;
use crate::widgets::LapisIcon;

/// Stable identifier for a customizable sidebar navigation item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SidebarKey {
    Home,
    Library,
    Installed,
    Discover,
    Saves,
    Stats,
    Extensions,
}

impl SidebarKey {
    /// Default top-to-bottom order.
    pub const DEFAULT_ORDER: &'static [SidebarKey] = &[
        Self::Home,
        Self::Library,
        Self::Installed,
        Self::Discover,
        Self::Saves,
        Self::Stats,
        Self::Extensions,
    ];

    /// Stable preference string.
    pub fn id(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Library => "library",
            Self::Installed => "installed",
            Self::Discover => "discover",
            Self::Saves => "saves",
            Self::Stats => "stats",
            Self::Extensions => "extensions",
        }
    }

    /// Parse a stored identifier.
    pub fn from_id(raw: &str) -> Option<Self> {
        Self::DEFAULT_ORDER.iter().copied().find(|k| k.id() == raw)
    }

    /// Localization catalog key for the item label.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Home => "nav.home",
            Self::Library => "nav.library",
            Self::Installed => "nav.installed",
            Self::Discover => "nav.discover",
            Self::Saves => "nav.saves",
            Self::Stats => "nav.stats",
            Self::Extensions => "nav.extensions",
        }
    }

    /// Target route for the item.
    pub fn route(self) -> Route {
        match self {
            Self::Home => Route::Home,
            Self::Library => Route::Library,
            Self::Installed => Route::Installed,
            Self::Discover => Route::Search,
            Self::Saves => Route::Saves,
            Self::Stats => Route::Stats,
            Self::Extensions => Route::Extensions,
        }
    }

    /// Icon used in the sidebar.
    pub fn icon(self) -> LapisIcon {
        match self {
            Self::Home => LapisIcon::Home,
            Self::Discover => LapisIcon::ArcadeCompass,
            Self::Library => LapisIcon::Cartridge,
            Self::Installed => LapisIcon::Gamepad,
            Self::Saves => LapisIcon::MemoryCard,
            Self::Stats => LapisIcon::Leaderboard,
            Self::Extensions => LapisIcon::ModChip,
        }
    }
}

/// One sidebar entry with its visibility flag, in effective order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarEntry {
    pub key: SidebarKey,
    pub visible: bool,
}

/// Resolves persisted order/visibility into a complete, deduplicated list.
pub fn effective_entries(order: &[String], hidden: &[String]) -> Vec<SidebarEntry> {
    let mut keys: Vec<SidebarKey> = Vec::with_capacity(SidebarKey::DEFAULT_ORDER.len());
    for raw in order {
        if let Some(key) = SidebarKey::from_id(raw)
            && !keys.contains(&key)
        {
            keys.push(key);
        }
    }
    for &key in SidebarKey::DEFAULT_ORDER {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys.into_iter()
        .map(|key| SidebarEntry {
            key,
            visible: !hidden.iter().any(|h| h == key.id()),
        })
        .collect()
}

/// Returns the next persisted order vector after moving `key` by `delta` steps.
pub fn move_entry(order: &[String], hidden: &[String], key: SidebarKey, delta: i32) -> Vec<String> {
    let mut entries = effective_entries(order, hidden);
    let Some(idx) = entries.iter().position(|e| e.key == key) else {
        return entries.iter().map(|e| e.key.id().to_owned()).collect();
    };
    let target = idx as i32 + delta;
    if target < 0 || target >= entries.len() as i32 {
        return entries.iter().map(|e| e.key.id().to_owned()).collect();
    }
    let entry = entries.remove(idx);
    entries.insert(target as usize, entry);
    entries.into_iter().map(|e| e.key.id().to_owned()).collect()
}

/// Resolves the per-key hidden list after toggling `key`.
pub fn toggle_hidden(order: &[String], hidden: &[String], key: SidebarKey) -> Vec<String> {
    let entries = effective_entries(order, hidden);
    let currently_visible = entries
        .iter()
        .find(|e| e.key == key)
        .map(|e| e.visible)
        .unwrap_or(true);
    let mut out: Vec<String> = entries
        .iter()
        .filter(|e| e.key != key && !e.visible)
        .map(|e| e.key.id().to_owned())
        .collect();
    if currently_visible {
        out.push(key.id().to_owned());
    }
    out
}

/// Default sidebar order as preference strings.
#[cfg(test)]
pub fn default_order() -> Vec<String> {
    SidebarKey::DEFAULT_ORDER
        .iter()
        .map(|k| k.id().to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_entries_fills_missing_and_dedupes() {
        let order = vec![
            "discover".to_owned(),
            "home".to_owned(),
            "discover".to_owned(),
        ];
        let entries = effective_entries(&order, &["stats".to_owned()]);
        assert_eq!(entries.len(), SidebarKey::DEFAULT_ORDER.len());
        assert_eq!(entries[0].key, SidebarKey::Discover);
        assert_eq!(entries[1].key, SidebarKey::Home);
        assert!(
            !entries
                .iter()
                .find(|e| e.key == SidebarKey::Stats)
                .map(|e| e.visible)
                .unwrap_or(true)
        );
        assert!(
            entries
                .iter()
                .find(|e| e.key == SidebarKey::Library)
                .map(|e| e.visible)
                .unwrap_or(false)
        );
    }

    #[test]
    fn move_and_toggle_are_stable() {
        let order = default_order();
        let moved = move_entry(&order, &[], SidebarKey::Home, 2);
        assert_eq!(moved[0], "library");
        assert_eq!(moved[1], "installed");
        assert_eq!(moved[2], "home");
        let hidden = toggle_hidden(&order, &[], SidebarKey::Library);
        assert!(hidden.contains(&"library".to_owned()));
        let shown = toggle_hidden(&order, &hidden, SidebarKey::Library);
        assert!(!shown.contains(&"library".to_owned()));
    }
}
