//! Extensions: what is installed, installing more, updates, settings and developer tools.

pub(super) mod actions;
mod card;
mod config;
mod config_view;
mod dev;
mod dev_view;
mod install;
mod package;
mod registry_view;
mod schema;
mod view;

use std::collections::{HashMap, HashSet};

use lapis_domain::{ExtensionSource, InstalledExtension};
use lapis_engine::{EngineEvent, ExtensionProcessDto, ExtensionUpdate, RegistryDto};

pub use install::review_path;
pub use view::view;

/// For areas that need one of the extensions Lapis comes with.
pub fn turn_on(s: &mut crate::state::State, id: &str) {
    actions::flip(s, id, true);
}

use crate::state::State;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Part {
    #[default]
    Installed,
    Capabilities,
    Developer,
}

/// One installed extension, as its card shows it.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: String,
    pub enabled: bool,
    pub permissions: Vec<String>,
    pub problem: Option<String>,
    /// What only the engine knows; absent while it is not open.
    pub full: Option<InstalledExtension>,
}

impl Item {
    pub fn bundled(&self) -> bool {
        let source = self.full.as_ref().map(|f| f.source);
        source == Some(ExtensionSource::Bundled)
    }
}

impl From<InstalledExtension> for Item {
    fn from(found: InstalledExtension) -> Item {
        Item {
            id: found.id.clone(),
            name: found.display_name.clone(),
            version: found.version.clone(),
            kind: format!("{:?}", found.kind),
            enabled: found.enabled,
            permissions: found.permissions.iter().map(|p| p.name().into()).collect(),
            problem: found.problem.clone(),
            full: Some(found),
        }
    }
}

impl From<&crate::extensions::Extension> for Item {
    fn from(found: &crate::extensions::Extension) -> Item {
        Item {
            id: found.id.clone(),
            name: found.name.clone(),
            version: found.version.clone(),
            kind: found.kind.clone(),
            enabled: found.enabled,
            permissions: found.permissions.clone(),
            problem: found.problem.clone(),
            full: None,
        }
    }
}

#[derive(Default)]
pub struct Store {
    pub part: Part,
    pub items: Vec<Item>,
    /// Packages that could not be loaded: (folder, why).
    pub broken: Vec<(String, String)>,
    pub registry: Option<RegistryDto>,
    pub processes: HashMap<String, ExtensionProcessDto>,
    pub updates: HashMap<String, ExtensionUpdate>,
    pub loaded: bool,
    pub error: Option<String>,
    /// Extensions something is being done to.
    pub busy: HashSet<String>,
    pub checking: bool,
    pub reloading: bool,
    pub install: install::Install,
    pub config: Option<config::Config>,
    pub dev: dev::Dev,
}

impl Store {
    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn name(&self, id: &str) -> String {
        self.item(id).map_or(id, |i| &i.name).to_string()
    }

    /// The extensions a newer version was found for.
    pub fn outdated(&self) -> Vec<String> {
        let newer = self.updates.values().filter(|u| u.available);
        let mut ids: Vec<String> = newer.map(|u| u.extension_id.clone()).collect();
        ids.sort();
        ids
    }
}

pub fn enter(s: &mut State) {
    if s.areas.get.ext.items.is_empty() {
        // Shown until the engine answers, and when it cannot be opened.
        s.areas.get.ext.items = s.extensions.iter().map(Item::from).collect();
    }
    load(s);
}

/// Reads everything the page shows again.
pub fn load(s: &mut State) {
    s.ask(
        |backend| async move {
            let overview = backend.list_extensions().await?;
            // The page works without these two.
            let registry = backend.extension_registry().await.ok();
            let processes = backend.extension_processes().await.unwrap_or_default();
            Ok((overview, registry, processes))
        },
        |s, answer| {
            let store = &mut s.areas.get.ext;
            store.loaded = true;
            match answer {
                Ok((overview, registry, processes)) => {
                    store.error = None;
                    store.items = overview.extensions.into_iter().map(Item::from).collect();
                    store.items.sort_by_key(|i| i.name.to_lowercase());
                    let broken = overview.errors.into_iter();
                    store.broken = broken.map(|e| (e.folder, e.message)).collect();
                    store.registry = registry;
                    let processes = processes.into_iter().map(|p| (p.id.clone(), p));
                    store.processes = processes.collect();
                }
                Err(error) => store.error = Some(error),
            }
        },
    );
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    match event {
        EngineEvent::ExtensionsChanged => {
            dev::log(s, "The list of extensions changed");
            if s.areas.get.ext.loaded {
                load(s);
            }
            actions::reread(s);
        }
        EngineEvent::ExtensionProcessChanged {
            id,
            state,
            restarts,
            message,
        } => {
            let words = message.as_deref().unwrap_or_default();
            dev::log(s, format!("{id}: process {state:?} {words}"));
            match s.areas.get.ext.processes.get_mut(id) {
                Some(process) => {
                    process.state = *state;
                    process.restarts = *restarts;
                    process.message = message.clone();
                }
                None if s.areas.get.ext.loaded => load(s),
                None => {}
            }
        }
        EngineEvent::ExtensionConfigChanged { id } => {
            dev::log(s, format!("{id}: settings changed"));
            dev::config_changed(s, id);
        }
        EngineEvent::ExtensionNotification { id, method, .. } => {
            // Only its name: what it carries may be private.
            dev::log(s, format!("{id}: sent {method}"));
        }
        _ => {}
    }
}

/// The parts of the page a headless render can pick.
pub fn pose(s: &mut State, tab: &str) {
    match tab {
        "registry" => s.areas.get.ext.part = Part::Capabilities,
        "repo" => install::ask_repo(s),
        _ => {
            // `inspect:lapis-discord` and `config:lapis-discord` name an extension.
            if let Some(id) = tab.strip_prefix("inspect:") {
                dev::inspect(s, id);
            } else if let Some(id) = tab.strip_prefix("config:") {
                config::open(s, id);
            }
        }
    }
}
