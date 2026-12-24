//! The order and visibility of the rail's pages, kept under the ids the GPUI app uses.

/// A page of the rail that can be moved or hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailItem {
    Home,
    Library,
    Installed,
    Discover,
    Saves,
    Stats,
    Extensions,
    /// New here; the GPUI app passes over the id.
    Downloads,
}

impl RailItem {
    pub const ALL: [(RailItem, &'static str, &'static str); 8] = [
        (RailItem::Home, "home", "Home"),
        (RailItem::Library, "library", "Library"),
        (RailItem::Installed, "installed", "Installed"),
        (RailItem::Discover, "discover", "Discover"),
        (RailItem::Stats, "stats", "Stats"),
        (RailItem::Extensions, "extensions", "Extensions"),
        (RailItem::Saves, "saves", "Saves"),
        (RailItem::Downloads, "downloads", "Downloads"),
    ];

    fn row(self) -> (RailItem, &'static str, &'static str) {
        let found = Self::ALL.into_iter().find(|(item, _, _)| *item == self);
        found.unwrap_or(Self::ALL[0])
    }

    pub fn id(self) -> &'static str {
        self.row().1
    }

    pub fn label(self) -> &'static str {
        let key = match self {
            RailItem::Home => "nav.home",
            RailItem::Library => "nav.library",
            RailItem::Installed => "nav.installed",
            RailItem::Discover => "nav.discover",
            RailItem::Stats => "nav.stats",
            RailItem::Extensions => "nav.extensions",
            RailItem::Saves => "nav.saves",
            // The older launcher's catalogue has no word for it.
            RailItem::Downloads => return self.row().2,
        };
        super::i18n::or(self.row().2, key)
    }
}

/// Every item in the stored order; unknown and repeated ids are passed over, and items the
/// order does not name come after it. `true` marks the visible ones.
pub fn entries(order: &[String], hidden: &[String]) -> Vec<(RailItem, bool)> {
    let mut items: Vec<RailItem> = Vec::with_capacity(RailItem::ALL.len());
    let stored = order
        .iter()
        .filter_map(|id| RailItem::ALL.iter().find(|(_, known, _)| known == id));
    for (item, _, _) in stored.chain(&RailItem::ALL) {
        if !items.contains(item) {
            items.push(*item);
        }
    }
    items
        .into_iter()
        .map(|item| (item, !hidden.iter().any(|h| h == item.id())))
        .collect()
}

/// The order after moving `item` by `steps`; past either end it stays where it is.
pub fn moved(order: &[String], item: RailItem, steps: isize) -> Vec<String> {
    let mut items: Vec<RailItem> = entries(order, &[]).into_iter().map(|(i, _)| i).collect();
    if let Some(at) = items.iter().position(|i| *i == item)
        && let Some(to) = at.checked_add_signed(steps)
        && to < items.len()
    {
        let item = items.remove(at);
        items.insert(to, item);
    }
    items.into_iter().map(|i| i.id().to_string()).collect()
}

/// The hidden ids after switching `item`. Ids this app does not know are kept.
pub fn switched(hidden: &[String], item: RailItem) -> Vec<String> {
    let mut hidden = hidden.to_vec();
    let before = hidden.len();
    hidden.retain(|h| h != item.id());
    if hidden.len() == before {
        hidden.push(item.id().into());
    }
    hidden
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_stored_order_is_completed_and_cleaned() {
        let shown = entries(
            &ids(&["discover", "home", "discover", "gone"]),
            &ids(&["stats"]),
        );
        assert_eq!(shown.len(), RailItem::ALL.len());
        assert_eq!(shown[0], (RailItem::Discover, true));
        assert_eq!(shown[1], (RailItem::Home, true));
        assert!(shown.contains(&(RailItem::Stats, false)));
    }

    #[test]
    fn items_move_and_switch() {
        let order = moved(&[], RailItem::Home, 2);
        assert_eq!(order[..3], ids(&["library", "installed", "home"]));
        assert_eq!(moved(&order, RailItem::Library, -1), order);
        let hidden = switched(&ids(&["other"]), RailItem::Stats);
        assert_eq!(hidden, ids(&["other", "stats"]));
        assert_eq!(switched(&hidden, RailItem::Stats), ids(&["other"]));
    }
}
