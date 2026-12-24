//! What the launcher's Steam caches say about a game: news, requirements, saves and tags.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use lapis_launcher_core::host_scan::resolve_ufs_path;

use serde_json::Value;

use crate::data::Entry;

/// Articles kept for a game page.
const NEWS: usize = 12;
/// Tags kept per game.
const TAGS: usize = 14;

pub struct News {
    pub title: String,
    pub feed: String,
    pub date: String,
    pub summary: String,
    pub url: String,
}

/// Where a game keeps its saves: a Steam root name, the folder under it and a file pattern.
pub struct SaveRule {
    pub root: String,
    pub path: String,
    pub pattern: String,
    /// The folder on this computer, when the root is one of its own.
    pub folder: Option<PathBuf>,
}

pub struct Dlc {
    /// The store's number of it.
    pub id: String,
    pub name: String,
    pub kind: String,
    pub about: Option<String>,
    pub header: Option<String>,
    pub released: String,
}

#[derive(Default)]
pub struct Details {
    pub news: Vec<News>,
    pub minimum: Vec<String>,
    pub recommended: Vec<String>,
    pub saves: Vec<SaveRule>,
    pub dlc: Vec<Dlc>,
}

/// A Unix time as `YYYY-MM-DD` (Howard Hinnant's civil-from-days).
fn day(seconds: i64) -> String {
    let z = seconds.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// An article's opening lines without the feed's own "read more" leftovers.
fn summary(raw: &str) -> String {
    raw.lines()
        .map(str::trim)
        .filter(|l| !matches!(*l, "" | "." | ".." | "..." | "Read more" | "Read more."))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Requirement text without its own "Minimum:" heading, one line per item.
fn lines(value: &Value) -> Vec<String> {
    value
        .as_str()
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !matches!(*l, "Minimum:" | "Recommended:"))
        .map(String::from)
        .collect()
}

impl Details {
    fn read(cache: &Value, install: Option<&Path>) -> Details {
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let list = |key: &str| cache[key].as_array().into_iter().flatten();
        Details {
            news: list("news")
                .take(NEWS)
                .map(|n| News {
                    title: text(&n["title"]),
                    feed: text(&n["feedLabel"]),
                    date: n["date"].as_i64().map(day).unwrap_or_default(),
                    summary: summary(&text(&n["summary"])),
                    url: text(&n["url"]),
                })
                .collect(),
            minimum: lines(&cache["pcMin"]),
            recommended: lines(&cache["pcRec"]),
            saves: list("saveRules")
                .map(|r| SaveRule {
                    root: text(&r["root"]),
                    path: text(&r["path"]),
                    pattern: text(&r["pattern"]),
                    folder: resolve_ufs_path(&text(&r["root"]), &text(&r["path"]), install),
                })
                .collect(),
            dlc: list("dlc")
                .map(|d| Dlc {
                    id: text(&d["id"]),
                    name: text(&d["name"]),
                    kind: text(&d["kind"]),
                    about: d["shortDescription"].as_str().map(String::from),
                    header: d["headerImage"].as_str().map(String::from),
                    released: text(&d["releaseDate"]),
                })
                .collect(),
        }
    }
}

fn json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// The store's tag names, from the metadata extension's cache of its tag list.
fn tag_names(data: &Path) -> HashMap<u32, String> {
    let folder = data.join("extension-data/lapis-meta-steam/cache");
    let body = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| json(&f.path()))
        .find(|v| {
            let url = v["url"].as_str().unwrap_or_default();
            url.contains("tagdata/populartags")
        });
    let tags: Vec<Value> = body
        .and_then(|v| serde_json::from_str(v["body"].as_str()?).ok())
        .unwrap_or_default();
    tags.iter()
        .filter_map(|t| {
            let id = u32::try_from(t["tagid"].as_u64()?).ok()?;
            Some((id, t["name"].as_str()?.to_string()))
        })
        .collect()
}

/// Adds logo positions, tags and store details to the library.
pub fn enrich(entries: &mut [Entry], data: &Path) {
    let apps: Vec<u32> = entries.iter().filter_map(|e| e.meta.app).collect();
    let records = crate::steam::records(&apps);
    let names = tag_names(data);
    for entry in entries {
        let Some(meta) = std::sync::Arc::get_mut(&mut entry.meta) else {
            continue;
        };
        let Some(app) = meta.app else { continue };
        if let Some(record) = records.get(&app) {
            meta.logo = record.logo.unwrap_or_default();
            if !meta.own_tags {
                let tags = record.tags.iter();
                meta.tags = tags
                    .filter_map(|id| names.get(id).cloned())
                    .take(TAGS)
                    .collect();
            }
        }
        if let Some(cache) = json(&data.join(format!("steam-cache/{app}.json"))) {
            meta.details = Details::read(&cache, meta.install_dir.as_deref());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_times_become_dates() {
        assert_eq!(day(0), "1970-01-01");
        assert_eq!(day(1_798_052_169), "2026-12-23");
    }
}
