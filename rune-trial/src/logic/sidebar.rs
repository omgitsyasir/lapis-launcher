//! Which pages the rail lists, in which order. Shares its ids with the older launcher.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Home,
    Library,
    Installed,
    Discover,
    Saves,
    Stats,
    Extensions,
}

impl Item {
    pub const ALL: [Item; 7] = [
        Item::Home,
        Item::Library,
        Item::Installed,
        Item::Discover,
        Item::Saves,
        Item::Stats,
        Item::Extensions,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Item::Home => "home",
            Item::Library => "library",
            Item::Installed => "installed",
            Item::Discover => "discover",
            Item::Saves => "saves",
            Item::Stats => "stats",
            Item::Extensions => "extensions",
        }
    }

    /// The name's key in the catalogue of translations.
    pub fn name_key(self) -> &'static str {
        match self {
            Item::Home => "nav.home",
            Item::Library => "nav.library",
            Item::Installed => "nav.installed",
            Item::Discover => "nav.discover",
            Item::Saves => "nav.saves",
            Item::Stats => "nav.stats",
            Item::Extensions => "nav.extensions",
        }
    }
}

/// Every item once: the saved order first, then what it does not mention.
pub fn ordered(order: &[String]) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    let saved = order
        .iter()
        .filter_map(|id| Item::ALL.into_iter().find(|i| i.id() == id));
    for item in saved.chain(Item::ALL) {
        if !items.contains(&item) {
            items.push(item);
        }
    }
    items
}

pub fn hidden(hidden: &[String], item: Item) -> bool {
    hidden.iter().any(|id| id == item.id())
}

/// The order to save after `item` went up or down by one.
pub fn moved(order: &[String], item: Item, up: bool) -> Vec<String> {
    let mut items = ordered(order);
    if let Some(at) = items.iter().position(|i| *i == item) {
        let to = if up { at.checked_sub(1) } else { Some(at + 1) };
        if let Some(to) = to.filter(|to| *to < items.len()) {
            items.swap(at, to);
        }
    }
    items.iter().map(|i| i.id().to_string()).collect()
}

/// Shows a hidden item or hides a shown one.
pub fn flip(hidden: &mut Vec<String>, item: Item) {
    let before = hidden.len();
    hidden.retain(|id| id != item.id());
    if hidden.len() == before {
        hidden.push(item.id().to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_order_is_completed() {
        let order = ["stats", "nonsense", "home", "stats"].map(String::from);
        let items = ordered(&order);
        assert_eq!(items[..3], [Item::Stats, Item::Home, Item::Library]);
        assert_eq!(items.len(), Item::ALL.len());
    }

    #[test]
    fn items_move_within_the_list() {
        assert_eq!(moved(&[], Item::Library, true)[..2], ["library", "home"]);
        assert_eq!(moved(&[], Item::Home, true)[0], "home");
        assert_eq!(moved(&[], Item::Extensions, false)[6], "extensions");
    }

    #[test]
    fn hiding_twice_shows_again() {
        let mut list = Vec::new();
        flip(&mut list, Item::Stats);
        assert!(hidden(&list, Item::Stats));
        flip(&mut list, Item::Stats);
        assert!(list.is_empty());
    }
}
