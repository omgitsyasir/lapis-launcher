//! Each game's logo position and store tags, read from the Steam client's own app cache.
//!
//! `appcache/appinfo/*.vdf` holds binary key-value records. Keys are indices into a table of
//! names at the end of each file.

use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub enum Pin {
    BottomLeft,
    BottomCenter,
    CenterCenter,
    UpperCenter,
    UpperLeft,
}

#[derive(Clone, Copy)]
pub struct LogoSpot {
    pub pin: Pin,
    /// Shares of the logo area, `0.0..=1.0`.
    pub width: f32,
    pub height: f32,
}

impl Default for LogoSpot {
    /// What the launcher uses for a game without a saved position.
    fn default() -> LogoSpot {
        LogoSpot {
            pin: Pin::BottomLeft,
            width: 0.4,
            height: 0.5,
        }
    }
}

enum Value {
    Map(HashMap<String, Value>),
    Text(String),
    Number(i32),
    Skipped,
}

impl Value {
    fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Map(map) => map.get(key),
            _ => None,
        }
    }

    fn percent(&self) -> Option<f32> {
        let value = match self {
            Value::Text(text) => text.parse().ok()?,
            Value::Number(number) => *number as f32,
            _ => return None,
        };
        Some((value / 100.0_f32).clamp(0.05, 1.0))
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    keys: &'a [&'a [u8]],
}

impl Reader<'_> {
    fn take(&mut self, count: usize) -> Option<&[u8]> {
        let slice = self.bytes.get(self.at..self.at.checked_add(count)?)?;
        self.at += count;
        Some(slice)
    }

    fn word(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn text(&mut self) -> Option<String> {
        let rest = self.bytes.get(self.at..)?;
        let end = rest.iter().position(|&b| b == 0)?;
        self.at += end + 1;
        Some(String::from_utf8_lossy(&rest[..end]).into_owned())
    }

    fn map(&mut self, depth: u8) -> Option<Value> {
        let mut map = HashMap::new();
        loop {
            let kind = *self.take(1)?.first()?;
            if kind == 8 {
                return Some(Value::Map(map));
            }
            let index = self.word()? as usize;
            let key = String::from_utf8_lossy(self.keys.get(index)?).into_owned();
            let value = match kind {
                0 if depth < 16 => self.map(depth + 1)?,
                1 => Value::Text(self.text()?),
                2 | 3 | 4 | 6 => Value::Number(self.word()? as i32),
                7 | 10 => {
                    self.take(8)?;
                    Value::Skipped
                }
                _ => return None,
            };
            map.insert(key, value);
        }
    }
}

fn folder() -> Option<PathBuf> {
    let programs = std::env::var_os("ProgramFiles(x86)")?;
    Some(PathBuf::from(programs).join("Steam/appcache/appinfo"))
}

fn spot(common: &Value) -> Option<LogoSpot> {
    let position = common
        .get("library_assets")
        .and_then(|a| a.get("logo_position"))
        .or_else(|| {
            let full = common.get("library_assets_full")?;
            full.get("library_logo")?.get("logo_position")
        })?;
    let Value::Text(pinned) = position.get("pinned_position")? else {
        return None;
    };
    let pin = match pinned.as_str() {
        "BottomCenter" => Pin::BottomCenter,
        "CenterCenter" => Pin::CenterCenter,
        "UpperCenter" => Pin::UpperCenter,
        "UpperLeft" => Pin::UpperLeft,
        _ => Pin::BottomLeft,
    };
    Some(LogoSpot {
        pin,
        width: position.get("width_pct")?.percent()?,
        height: position.get("height_pct")?.percent()?,
    })
}

/// What the client caches about one app.
pub struct Record {
    pub logo: Option<LogoSpot>,
    /// Store tag numbers, the most voted first.
    pub tags: Vec<u32>,
}

fn tags(common: &Value) -> Vec<u32> {
    let Some(Value::Map(map)) = common.get("store_tags") else {
        return Vec::new();
    };
    let mut ranked: Vec<(u32, u32)> = map
        .iter()
        .filter_map(|(rank, tag)| match tag {
            Value::Number(tag) => Some((rank.parse().ok()?, u32::try_from(*tag).ok()?)),
            _ => None,
        })
        .collect();
    ranked.sort_unstable();
    ranked.into_iter().map(|(_, tag)| tag).collect()
}

fn record(entry: &Value) -> Option<Record> {
    let common = entry
        .get("common")
        .or_else(|| entry.get("appinfo")?.get("common"))?;
    Some(Record {
        logo: spot(common),
        tags: tags(common),
    })
}

fn search(file: &[u8], app: u32) -> Option<Record> {
    let marker = b"\0appinfo\0";
    let table = file.windows(marker.len()).position(|w| w == marker)?;
    let keys: Vec<&[u8]> = file[table + 1..].split(|&b| b == 0).collect();
    let [a, b, c, d] = app.to_le_bytes();
    let start = [a, b, c, d, 0];
    file.windows(5)
        .enumerate()
        .filter(|(_, w)| *w == start)
        .find_map(|(at, _)| {
            let mut reader = Reader {
                bytes: file,
                at: at + 4,
                keys: &keys,
            };
            record(&reader.map(0)?)
        })
}

/// The cached record of each app that has one.
pub fn records(apps: &[u32]) -> HashMap<u32, Record> {
    let mut found = HashMap::new();
    let Some(entries) = folder().and_then(|f| std::fs::read_dir(f).ok()) else {
        return found;
    };
    for entry in entries.flatten() {
        let Ok(file) = std::fs::read(entry.path()) else {
            continue;
        };
        for &app in apps {
            if !found.contains_key(&app)
                && let Some(record) = search(&file, app)
            {
                found.insert(app, record);
            }
        }
    }
    found
}
