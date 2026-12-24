//! What the installed extensions provide, as the engine's registry lists it, and which of
//! them stand in each other's way.

use lapis_engine::{CapabilityDto, RegistryDto};
use rune::{El, col, el, row, spacer, text};

use super::card;
use crate::areas::get::{empty, trouble};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::badges::pill;
use crate::views::controls::*;
use crate::views::widgets::panel;

const FILTER: &str = "get.ext.filter";

fn groups(registry: &RegistryDto) -> [(&'static str, &[CapabilityDto]); 6] {
    [
        ("Acquisition", &registry.acquisition),
        ("Overlay", &registry.overlay),
        ("MetadataProvider", &registry.metadata),
        ("Companion", &registry.companion),
        ("Remote", &registry.remote),
        ("Service", &registry.service),
    ]
}

fn matches(capability: &CapabilityDto, words: &str) -> bool {
    let mut permissions = capability.permissions.iter().map(|p| p.name());
    capability.key.to_lowercase().contains(words)
        || capability.extension_id.to_lowercase().contains(words)
        || permissions.any(|p| p.to_lowercase().contains(words))
}

fn line(s: &State, found: &CapabilityDto) -> El {
    let store = &s.areas.get.ext;
    let mut facts = Vec::new();
    if let Some(role) = &found.role {
        facts.push(format!("Role {role:?}"));
    }
    if let Some(emulates) = &found.emulates {
        facts.push(format!("Emulates {emulates}"));
    }
    if !found.entry_points.is_empty() {
        facts.push(format!("Runs {}", found.entry_points.join(", ")));
    }
    let permissions = found
        .permissions
        .iter()
        .map(|p| card::permission(p.name()).1);
    facts.extend(permissions);
    let mut head = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(text(found.key.clone()).font(STRONG).color(ink()))
        .child(
            text(format!(
                "{} {}",
                store.name(&found.extension_id),
                found.version
            ))
            .font(LABEL)
            .color(muted())
            .truncate(),
        )
        .child(spacer());
    let newer = store.updates.get(&found.extension_id);
    if newer.is_some_and(|u| u.available) {
        head = head.child(pill(&icons::UP, "Update available", blue()));
    }
    col()
        .w_full()
        .py(10.0)
        .gap(6.0)
        .child(head)
        .child(note(facts.join("  ·  ")))
        .child(
            text(found.folder.display().to_string())
                .font(LABEL)
                .color(muted())
                .truncate_middle(),
        )
}

pub fn view(s: &State) -> El {
    let Some(registry) = &s.areas.get.ext.registry else {
        return empty(
            "Nothing to show yet",
            "This list comes from the engine and shows once it is open.",
        );
    };
    let words = s.form.get(FILTER).trim().to_lowercase();
    let mut body = col()
        .w_full()
        .gap(14.0)
        .child(note(
            "What the extensions that are on give to Lapis. To install more, use Installed.",
        ))
        .child(
            el().w(360.0)
                .child(field(s, FILTER, "Filter by name or access")),
        );
    for conflict in &registry.conflicts {
        body = body.child(trouble(format!(
            "More than one extension provides {}. {} is used, {} is not.",
            conflict.key, conflict.winner, conflict.ignored
        )));
    }
    let mut any = false;
    for (kind, list) in groups(registry) {
        let shown: Vec<_> = list.iter().filter(|c| matches(c, &words)).collect();
        if shown.is_empty() {
            continue;
        }
        any = true;
        let title = format!("{}  ·  {}", card::kind(kind).0, shown.len());
        let mut group = panel()
            .w_full()
            .padding(18.0)
            .gap(4.0)
            .child(text(title).font(HEADING).color(ink()));
        for found in shown {
            group = group.child(line(s, found));
        }
        body = body.child(group);
    }
    if !any {
        body = body.child(note(if words.is_empty() {
            "No extension is on."
        } else {
            "Nothing matches the filter."
        }));
    }
    body
}
