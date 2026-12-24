//! One installed extension on the page.

use lapis_domain::ExtensionSource;
use lapis_engine::{DaemonState, ExtensionProcessDto};
use rune::{Color, El, Icon, col, el, icon, row, spacer, text};

use super::{Item, actions, config, dev};
use crate::areas::get::act;
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::badges::pill;
use crate::views::controls::note;
use crate::views::settings::switch;
use crate::views::widgets::{outline, panel};

/// What a kind of extension is called, its icon and its colour.
pub fn kind(name: &str) -> (&'static str, &'static Icon, Color) {
    match name {
        "Acquisition" => ("Downloads", &icons::DOWNLOAD, blue()),
        "Overlay" => ("Emulator overlay", &icons::LIBRARY, rgb(167, 139, 250)),
        "Companion" => ("In-game companion", &icons::CONTROLLER, rgb(244, 114, 182)),
        "MetadataProvider" => ("Metadata", &icons::NEWS, rgb(251, 191, 36)),
        "Remote" => ("Cloud sync", &icons::CLOUD, green()),
        _ => ("Service", &icons::EXTENSIONS, rgb(34, 211, 238)),
    }
}

/// What a permission lets an extension do.
pub fn permission(name: &str) -> (&'static Icon, String) {
    match name {
        "network" => (&icons::LINK, "Uses the network".into()),
        "server" => (&icons::SERVER, "Talks to your Lapis servers".into()),
        "gameFiles" => (&icons::FOLDER, "Changes game files".into()),
        "library" => (&icons::LIBRARY, "Reads your library".into()),
        "friends" => (&icons::USER, "Carries messages to friends".into()),
        other => (&icons::SHIELD, format!("Asks for “{other}”")),
    }
}

pub fn source(source: ExtensionSource) -> &'static str {
    match source {
        ExtensionSource::Bundled => "Comes with Lapis",
        ExtensionSource::Github => "From GitHub",
        ExtensionSource::File => "From a file",
        ExtensionSource::Folder => "From a folder",
    }
}

pub fn process(found: &ExtensionProcessDto) -> El {
    match found.state {
        DaemonState::Running => pill(&icons::CHECK, "Running", green()),
        DaemonState::Starting => pill(&icons::CLOCK, "Starting", blue()),
        DaemonState::Backoff => pill(&icons::CLOCK, "Waiting to restart", amber()),
        DaemonState::Failed => pill(&icons::WARNING, "Stopped working", red()),
        DaemonState::Stopped => pill(&icons::PAUSE, "Not running", muted()),
    }
}

fn state(item: &Item) -> El {
    if item.problem.is_some() {
        pill(&icons::WARNING, "Needs attention", red())
    } else if item.enabled {
        pill(&icons::CHECK, "On", green())
    } else {
        pill(&icons::PAUSE, "Off", muted())
    }
}

fn head(item: &Item, live: bool, busy: bool) -> El {
    let (label, glyph, tint) = kind(&item.kind);
    let (id, on) = (item.id.clone(), item.enabled);
    let mut line = format!("{label}  ·  {}", item.version);
    if let Some(full) = &item.full {
        line += &format!("  ·  {}", source(full.source));
    }
    let flip = switch(on)
        .key(format!("flip-{id}"))
        .role("switch")
        .label(format!("Use {}", item.name));
    row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(
            el().size(44.0, 44.0)
                .radius(11.0)
                .center()
                .fill(tint.alpha(0.14))
                .child(icon(glyph, 20.0).color(tint)),
        )
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(5.0)
                .child(
                    text(item.name.clone())
                        .font(HEADING)
                        .color(ink())
                        .truncate(),
                )
                .child(text(line).font(LABEL).color(muted()).truncate()),
        )
        .child(act(
            flip.focusable(live && !busy),
            live && !busy,
            move |s| actions::flip(s, &id, !on),
        ))
}

fn touches(item: &Item) -> El {
    let mut line = row().w_full().flex_wrap().gap(8.0);
    for name in &item.permissions {
        line = line.child(
            el().px(9.0)
                .py(4.0)
                .radius(7.0)
                .fill(veil(0.03))
                .child(text(permission(name).1).font(LABEL).color(muted())),
        );
    }
    if item.permissions.is_empty() {
        line = line.child(text("No special access").font(LABEL).color(muted()));
    }
    line
}

pub fn view(s: &State, item: &Item, width: f32, live: bool) -> El {
    let store = &s.areas.get.ext;
    let busy = store.busy.contains(&item.id);
    let mut states = row().w_full().flex_wrap().gap(8.0).child(state(item));
    let running = store.processes.get(&item.id);
    if let Some(found) = running.filter(|_| item.enabled) {
        states = states.child(process(found));
    }
    let update = store.updates.get(&item.id);
    if let Some(tag) = update
        .filter(|u| u.available)
        .and_then(|u| u.latest_tag.as_ref())
    {
        states = states.child(pill(&icons::UP, format!("New: {tag}"), blue()));
    }
    let mut card = panel()
        .key(format!("extension-{}", item.id))
        .w(width)
        .padding(18.0)
        .gap(14.0)
        .child(head(item, live, busy))
        .child(touches(item))
        .child(states);
    if let Some(problem) = &item.problem {
        card = card.child(note(problem.clone()));
    }
    if let Some(process) = running.filter(|p| p.state != DaemonState::Running)
        && let Some(message) = &process.message
    {
        card = card.child(note(message.clone()));
    }
    if let Some(error) = update.and_then(|u| u.error.as_ref()) {
        card = card.child(note(format!("Not checked for updates: {}", error.message)));
    }
    if !live {
        return card;
    }
    card.child(spacer())
        .child(buttons(item, busy, update.is_some_and(|u| u.available)))
}

fn buttons(item: &Item, busy: bool, newer: bool) -> El {
    let button = |name: &str, glyph, label: &str| {
        outline(&format!("{name}-{}", item.id), glyph, label, muted()).h(32.0)
    };
    let id = || item.id.clone();
    let mut line = row().w_full().gap(8.0).center_y();
    if newer {
        let (id, label) = (id(), if busy { "Updating…" } else { "Update" });
        line = line.child(act(button("update", &icons::UP, label), !busy, move |s| {
            actions::update(s, &id)
        }));
    }
    let (configure, inspect, remove) = (id(), id(), id());
    line = line
        .child(
            button("configure", &icons::SETTINGS, "Settings")
                .on_press(move |s: &mut State| config::open(s, &configure)),
        )
        .child(
            button("inspect", &icons::TERMINAL, "Inspect")
                .on_press(move |s: &mut State| dev::inspect(s, &inspect)),
        )
        .child(spacer());
    if item.full.is_some() && !item.bundled() {
        let remove_it = button("uninstall", &icons::TRASH, "")
            .label(format!("Uninstall {}", item.name))
            .help("Uninstall");
        line = line.child(act(remove_it, !busy, move |s| {
            actions::uninstall(s, &remove)
        }));
    }
    line
}
