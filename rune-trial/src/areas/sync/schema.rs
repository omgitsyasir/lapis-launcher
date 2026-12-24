//! The form a sync extension's own schema asks for, and the config it makes.

use serde_json::{Map, Value};

/// The extension that serves the clouds and folders below.
pub const STORE: &str = "lapis-remote-store";

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Text,
    /// Hidden while typed, and kept in the system's keychain by the engine.
    Secret,
    Flag,
    Number,
    Choice(Vec<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// Its name in the config, and the end of its key in the form.
    pub name: String,
    pub title: String,
    pub help: String,
    pub kind: Kind,
    pub required: bool,
    pub default: String,
    /// Shown only under "More options".
    pub rare: bool,
}

/// Somewhere a remote can keep things: one kind of storage of one extension.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub extension: String,
    /// `backend` in the config, for an extension that serves several.
    pub backend: Option<String>,
    pub name: String,
    pub fields: Vec<Field>,
    /// Signing in happens in the browser.
    pub signs_in: bool,
    /// This build has an id for that sign-in; without one the player brings their own.
    pub built_in: bool,
}

/// `(backend, name, fields a person fills in, fields few need)`; `*` marks a required one.
type Known = (
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);
#[rustfmt::skip]
const KNOWN: [Known; 6] = [
    ("gdrive", "Google Drive", &["encryption"], &["clientId", "clientSecret", "root"]),
    ("onedrive", "OneDrive", &["encryption"], &["clientId", "clientSecret", "root"]),
    ("dropbox", "Dropbox", &["encryption"], &["clientId", "clientSecret", "root"]),
    ("webdav", "WebDAV", &["endpoint*", "username*", "password*", "encryption"], &["root"]),
    ("s3", "S3 storage", &["endpoint", "bucket*", "region*", "accessKeyId*", "secretAccessKey*", "encryption"], &["root", "virtualHostStyle"]),
    ("fs", "Folder", &["root*", "encryption"], &[]),
];
const SIGN_IN: [&str; 3] = ["gdrive", "onedrive", "dropbox"];

/// Plainer words than the schema's for the fields the store is known to have.
fn plain(backend: &str, name: &str) -> Option<(&'static str, &'static str)> {
    Some(match (backend, name) {
        ("fs", "root") => (
            "Folder",
            "On this computer, another drive or the network, such as \\\\NAS\\Saves.",
        ),
        (_, "root") => ("Folder in the storage", "Leave empty for the usual place."),
        ("webdav", "endpoint") => ("Address", "Such as https://dav.example.com/lapis."),
        (_, "endpoint") => ("Address", "Leave empty for Amazon S3."),
        (_, "username") => ("User name", ""),
        (_, "password") => ("Password", ""),
        (_, "bucket") => ("Bucket", ""),
        (_, "region") => ("Region", "Such as us-east-1, or auto for Cloudflare R2."),
        (_, "accessKeyId") => ("Access key ID", ""),
        (_, "secretAccessKey") => ("Secret access key", ""),
        (_, "virtualHostStyle") => (
            "Bucket name in the address",
            "Only for a service that asks for virtual-host style.",
        ),
        (_, "encryption") => (
            "Encryption",
            "With a passphrase only your devices can read what is stored. Without one, anyone who can open the storage can.",
        ),
        (_, "clientId") => (
            "Your own client ID",
            "From an app you registered with the storage, of the type for desktop apps.",
        ),
        (_, "clientSecret") => (
            "Your own client secret",
            "Goes with your client ID. Google needs it.",
        ),
        _ => return None,
    })
}

fn text(schema: &Value, key: &str) -> String {
    schema[key].as_str().unwrap_or_default().to_string()
}

fn field(name: &str, schema: &Value, required: bool, rare: bool) -> Field {
    let kind = match (schema["type"].as_str(), schema["enum"].as_array()) {
        (_, Some(all)) => {
            let names = all.iter().filter_map(Value::as_str);
            Kind::Choice(names.map(str::to_string).collect())
        }
        (Some("boolean"), _) => Kind::Flag,
        (Some("integer" | "number"), _) => Kind::Number,
        _ if schema["format"] == "secret" => Kind::Secret,
        _ => Kind::Text,
    };
    let title = text(schema, "title");
    Field {
        name: name.into(),
        title: if title.is_empty() { name.into() } else { title },
        help: text(schema, "description"),
        kind,
        required,
        default: match &schema["default"] {
            Value::String(text) => text.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        },
        rare,
    }
}

/// Every place an extension offers. `built_in` says which sign-ins this build has an id for.
pub fn places(
    extension: &str,
    title: &str,
    schema: &Value,
    built_in: impl Fn(&str) -> bool,
) -> Vec<Place> {
    let none = Map::new();
    let all = schema["properties"].as_object().unwrap_or(&none);
    let backends = all.get("backend").and_then(|b| b["enum"].as_array());
    let backends: Vec<&str> = backends
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let needed = |name: &str| {
        let list = schema["required"].as_array();
        list.is_some_and(|l| l.iter().any(|n| n == name))
    };
    let general = |without: &str| {
        let mut fields: Vec<Field> = all
            .iter()
            .filter(|(name, _)| *name != without)
            .map(|(name, schema)| field(name, schema, needed(name), false))
            .collect();
        fields.sort_by_key(|f| !f.required);
        fields
    };
    if backends.is_empty() || extension != STORE {
        return vec![Place {
            extension: extension.into(),
            backend: None,
            name: title.into(),
            fields: general(""),
            signs_in: false,
            built_in: true,
        }];
    }
    let mut found = Vec::new();
    for (backend, name, usual, rare) in KNOWN.iter().filter(|k| backends.contains(&k.0)) {
        let signs_in = SIGN_IN.contains(backend);
        let ready = !signs_in || built_in(backend);
        let own = |name: &str| !ready && name.starts_with("client");
        let mut fields: Vec<Field> = Vec::new();
        for (written, rare) in usual
            .iter()
            .map(|n| (n, false))
            .chain(rare.iter().map(|n| (n, true)))
        {
            let name = written.trim_end_matches('*');
            let Some(schema) = all.get(name) else {
                continue;
            };
            let required = written.ends_with('*') || (!ready && name == "clientId");
            let mut made = field(name, schema, required, rare && !own(name));
            if let Some((title, help)) = plain(backend, name) {
                (made.title, made.help) = (title.into(), help.into());
            }
            fields.push(made);
        }
        fields.sort_by_key(|f| (f.rare, !own(&f.name)));
        found.push(Place {
            extension: extension.into(),
            backend: Some((*backend).into()),
            name: (*name).into(),
            fields,
            signs_in,
            built_in: ready,
        });
    }
    // A storage this launcher has not heard of still gets a form.
    for backend in backends {
        if !KNOWN.iter().any(|k| k.0 == backend) {
            found.push(Place {
                extension: extension.into(),
                backend: Some(backend.into()),
                name: backend.into(),
                fields: general("backend"),
                signs_in: false,
                built_in: true,
            });
        }
    }
    found
}

/// What a remote that is being changed already has.
#[derive(Clone, Copy)]
pub struct Held<'a> {
    pub config: &'a Value,
    /// Pointers of the secrets in the keychain, such as `/password`.
    pub secrets: &'a [String],
}

impl Held<'_> {
    pub fn has_secret(&self, name: &str) -> bool {
        self.secrets
            .iter()
            .any(|p| p.trim_start_matches('/') == name)
    }
}

/// The config the form describes, or what is still missing. A secret left empty stays as it was:
/// the engine keeps those it is not told about.
pub fn config(
    place: &Place,
    typed: impl Fn(&str) -> String,
    held: Option<Held>,
) -> Result<Value, String> {
    // What the form does not know is carried along.
    let kept = held.and_then(|h| h.config.as_object().cloned());
    let mut made = kept.unwrap_or_default();
    if let Some(backend) = &place.backend {
        made.insert("backend".into(), Value::from(backend.as_str()));
    }
    for field in &place.fields {
        let raw = typed(&field.name);
        // Spaces may belong to a password.
        let text = match field.kind {
            Kind::Secret => raw.as_str(),
            _ => raw.trim(),
        };
        if text.is_empty() {
            let has = field.kind == Kind::Secret && held.is_some_and(|h| h.has_secret(&field.name));
            if field.required && !has {
                return Err(format!("Fill in \u{201c}{}\u{201d} first.", field.title));
            }
            made.remove(&field.name);
            continue;
        }
        let value = match field.kind {
            Kind::Flag => Value::from(text == "true"),
            Kind::Number => serde_json::from_str::<serde_json::Number>(text)
                .map(Value::Number)
                .map_err(|_| format!("\u{201c}{}\u{201d} is a number.", field.title))?,
            _ => Value::from(text),
        };
        made.insert(field.name.clone(), value);
    }
    Ok(Value::Object(made))
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
