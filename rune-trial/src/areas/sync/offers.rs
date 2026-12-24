//! Which kinds of storage the installed extensions serve.

use std::collections::HashMap;

use lapis_domain::{Dataset, ExtensionKind};

use super::schema::{Place, places};
use crate::state::State;

#[derive(Default)]
pub struct Offers {
    pub places: Vec<Place>,
    /// What each extension can carry; one that is missing carries everything.
    pub datasets: HashMap<String, Vec<Dataset>>,
    /// The most remotes an extension takes.
    pub limits: HashMap<String, u32>,
    /// Installed extensions that are turned off, by id and name.
    pub off: Vec<(String, String)>,
}

/// Asks which kinds of storage the installed extensions serve.
pub fn reload(s: &mut State) {
    s.ask(
        |backend| async move {
            let keys = backend.oauth_providers().await;
            let mut offers = Offers::default();
            for found in backend.list_extensions().await?.extensions {
                if found.kind != ExtensionKind::Remote {
                    continue;
                }
                if !found.enabled {
                    offers.off.push((found.id, found.display_name));
                    continue;
                }
                // One broken extension must not hide the others.
                let Ok(schema) = backend.remote_schema(found.id.clone()).await else {
                    continue;
                };
                let built_in = |place: &str| match place {
                    "gdrive" => keys.gdrive,
                    "onedrive" => keys.onedrive,
                    "dropbox" => keys.dropbox,
                    _ => true,
                };
                let title = &found.display_name;
                let more = places(&found.id, title, &schema.instance_schema, built_in);
                offers.places.extend(more);
                if let Some(sets) = schema.datasets {
                    offers.datasets.insert(found.id.clone(), sets);
                }
                if let Some(most) = schema.max_instances {
                    offers.limits.insert(found.id, most);
                }
            }
            Ok(offers)
        },
        |s, answer| {
            let setup = &mut s.areas.sync.setup;
            setup.loaded = true;
            match answer {
                Ok(offers) => setup.offers = offers,
                Err(why) => setup.trouble = Some(why),
            }
        },
    );
}
