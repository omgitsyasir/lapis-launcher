//! Compact persistent Steam snapshot (`api.steamcmd.net`, reviews, patch notes, PC reqs, DLC).
//! Keeps tiny JSON text cached under `<data_dir>/steam-cache/<appid>.json`. Never downloads videos.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

const CACHE_TTL_SECS: u64 = 24 * 60 * 60;
const MAX_DLC_ENRICH: usize = 10;

/// Compact supplementary Steam metadata for a game detail page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SteamSnapshot {
    pub app_id: String,
    pub fetched_at: u64,
    pub deck_category: Option<u8>,
    pub controller_support: Option<String>,
    pub metacritic: Option<u32>,
    pub windows: bool,
    pub linux: bool,
    pub mac: bool,
    pub review_score_desc: Option<String>,
    pub total_reviews: Option<u64>,
    pub installdir: Option<String>,
    pub pc_min: Option<String>,
    pub pc_rec: Option<String>,
    /// Raw HTML `about_the_game` / `detailed_description` from Steam Store API for `TextView::html`.
    pub about_html: Option<String>,
    pub save_rules: Vec<UfsSaveRule>,
    pub branches: Vec<BranchInfo>,
    pub launch: Vec<LaunchInfo>,
    pub depots: Vec<DepotInfo>,
    pub news: Vec<NewsEntry>,
    pub dlc: Vec<DlcDetail>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UfsSaveRule {
    pub root: String,
    pub path: String,
    pub pattern: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BranchInfo {
    pub name: String,
    pub build_id: Option<String>,
    pub time_updated: Option<u64>,
    pub pwd_required: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LaunchInfo {
    pub description: Option<String>,
    pub executable: String,
    pub arguments: Option<String>,
    pub os_list: Option<String>,
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DepotInfo {
    pub id: String,
    pub dlc_app_id: Option<String>,
    pub os_list: Option<String>,
    pub max_size: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NewsEntry {
    pub title: String,
    pub feed_label: Option<String>,
    pub date: Option<u64>,
    pub url: String,
    pub summary: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DlcDetail {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub short_description: Option<String>,
    pub header_image: Option<String>,
    pub release_date: Option<String>,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cache_path(data_dir: &Path, app_id: &str) -> PathBuf {
    data_dir.join("steam-cache").join(format!("{app_id}.json"))
}

fn read_cached(data_dir: &Path, app_id: &str) -> Option<SteamSnapshot> {
    let raw = std::fs::read_to_string(cache_path(data_dir, app_id)).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_cached(data_dir: &Path, snap: &SteamSnapshot) {
    let path = cache_path(data_dir, &snap.app_id);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(snap) {
        let _ = std::fs::write(path, json);
    }
}

fn get_json(agent: &ureq::Agent, url: &str) -> Option<Value> {
    let text = agent
        .get(url)
        .call()
        .ok()?
        .into_body()
        .with_config()
        .limit(4 * 1024 * 1024)
        .read_to_string()
        .ok()?;
    serde_json::from_str(&text).ok()
}

/// Loads a cached snapshot or fetches fresh data when missing/stale. Blocking HTTP call.
pub fn load_or_fetch(data_dir: Option<&Path>, app_id: &str, force: bool) -> Option<SteamSnapshot> {
    if !app_id.bytes().all(|b| b.is_ascii_digit()) || app_id.is_empty() {
        return None;
    }
    let now = now_secs();
    let previous = data_dir.and_then(|dir| read_cached(dir, app_id));
    if !force
        && let Some(cached) = previous.as_ref()
        && cached.about_html.is_some()
        && now.saturating_sub(cached.fetched_at) < CACHE_TTL_SECS
    {
        return Some(cached.clone());
    }

    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let cfg = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .build();
    let agent = ureq::Agent::new_with_config(cfg);

    let mut snap = SteamSnapshot {
        app_id: app_id.to_owned(),
        fetched_at: now,
        ..Default::default()
    };

    if let Some(val) = get_json(
        &agent,
        &format!("https://store.steampowered.com/api/appdetails?appids={app_id}&l=english&cc=US"),
    ) && let Some(data) = val.get(app_id).and_then(|e| e.get("data"))
    {
        parse_appdetails(&mut snap, data, &agent);
    }

    if let Some(val) = get_json(
        &agent,
        &format!(
            "https://store.steampowered.com/appreviews/{app_id}?json=1&language=all&purchase_type=all&num_per_page=0"
        ),
    ) && let Some(sum) = val.get("query_summary")
    {
        snap.review_score_desc = sum
            .get("review_score_desc")
            .and_then(Value::as_str)
            .map(str::to_owned);
        snap.total_reviews = sum.get("total_reviews").and_then(Value::as_u64);
    }

    if let Some(val) = get_json(
        &agent,
        &format!("https://api.steamcmd.net/v1/info/{app_id}"),
    ) && let Some(data) = val.get("data").and_then(|d| d.get(app_id))
    {
        parse_steamcmd(&mut snap, data);
    }

    if let Some(val) = get_json(
        &agent,
        &format!(
            "https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid={app_id}&count=5&maxlength=360"
        ),
    ) && let Some(items) = val
        .get("appnews")
        .and_then(|a| a.get("newsitems"))
        .and_then(Value::as_array)
    {
        snap.news = items
            .iter()
            .filter_map(|n| {
                Some(NewsEntry {
                    title: n.get("title")?.as_str()?.to_owned(),
                    feed_label: n
                        .get("feedlabel")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    date: n.get("date").and_then(Value::as_u64),
                    url: n.get("url")?.as_str()?.to_owned(),
                    summary: strip_markup(n.get("contents").and_then(Value::as_str).unwrap_or("")),
                })
            })
            .collect();
    }

    // Offline or rate-limited fetches return an empty snapshot: keep the last good cache
    // instead of overwriting it, and never replace good data with nothing.
    let fetched_anything = snap.about_html.is_some()
        || !snap.news.is_empty()
        || !snap.dlc.is_empty()
        || !snap.launch.is_empty()
        || snap.review_score_desc.is_some();
    if !fetched_anything {
        return previous;
    }
    if let Some(dir) = data_dir {
        write_cached(dir, &snap);
    }
    Some(snap)
}

fn parse_appdetails(snap: &mut SteamSnapshot, data: &Value, agent: &ureq::Agent) {
    snap.controller_support = data
        .get("controller_support")
        .and_then(Value::as_str)
        .map(str::to_owned);
    snap.metacritic = data
        .get("metacritic")
        .and_then(|m| m.get("score"))
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok());
    if let Some(p) = data.get("platforms") {
        snap.windows = p.get("windows").and_then(Value::as_bool).unwrap_or(false);
        snap.linux = p.get("linux").and_then(Value::as_bool).unwrap_or(false);
        snap.mac = p.get("mac").and_then(Value::as_bool).unwrap_or(false);
    }
    snap.about_html = data
        .get("about_the_game")
        .or_else(|| data.get("detailed_description"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if let Some(req) = data.get("pc_requirements") {
        snap.pc_min = req
            .get("minimum")
            .and_then(Value::as_str)
            .map(strip_markup)
            .filter(|s| !s.is_empty());
        snap.pc_rec = req
            .get("recommended")
            .and_then(Value::as_str)
            .map(strip_markup)
            .filter(|s| !s.is_empty());
    }
    if let Some(dlc_ids) = data.get("dlc").and_then(Value::as_array) {
        for raw_id in dlc_ids.iter().take(MAX_DLC_ENRICH) {
            let Some(id_num) = raw_id.as_u64() else {
                continue;
            };
            let id_str = id_num.to_string();
            let Some(dv) = get_json(
                agent,
                &format!(
                    "https://store.steampowered.com/api/appdetails?appids={id_str}&l=english&cc=US"
                ),
            )
            .and_then(|v| v.get(&id_str).and_then(|e| e.get("data")).cloned()) else {
                continue;
            };
            let Some(name) = dv.get("name").and_then(Value::as_str).map(str::to_owned) else {
                continue;
            };
            let kind = if dv.get("type").and_then(Value::as_str) == Some("music")
                || name.to_ascii_lowercase().contains("soundtrack")
            {
                "Soundtrack"
            } else if name.to_ascii_lowercase().contains("artbook")
                || name.to_ascii_lowercase().contains("artwork")
            {
                "Artbook"
            } else {
                "DLC"
            };
            snap.dlc.push(DlcDetail {
                id: id_str,
                name,
                kind: kind.to_owned(),
                short_description: dv
                    .get("short_description")
                    .and_then(Value::as_str)
                    .map(decode_html_entities)
                    .filter(|s| !s.is_empty()),
                header_image: dv
                    .get("header_image")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                release_date: dv
                    .get("release_date")
                    .and_then(|r| r.get("date"))
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            });
        }
    }
}

fn parse_steamcmd(snap: &mut SteamSnapshot, data: &Value) {
    snap.deck_category = data
        .get("common")
        .and_then(|c| c.get("steam_deck_compatibility"))
        .and_then(|d| d.get("category"))
        .and_then(Value::as_u64)
        .and_then(|n| u8::try_from(n).ok());
    snap.installdir = data
        .get("config")
        .and_then(|c| c.get("installdir"))
        .and_then(Value::as_str)
        .map(str::to_owned);

    if let Some(saves) = data
        .get("ufs")
        .and_then(|u| u.get("savefiles"))
        .and_then(Value::as_object)
    {
        for v in saves.values() {
            snap.save_rules.push(UfsSaveRule {
                root: v
                    .get("root")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                path: v
                    .get("path")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                pattern: v
                    .get("pattern")
                    .and_then(Value::as_str)
                    .unwrap_or("*")
                    .to_owned(),
            });
        }
    }

    if let Some(branches) = data
        .get("depots")
        .and_then(|d| d.get("branches"))
        .and_then(Value::as_object)
    {
        for (name, b) in branches {
            snap.branches.push(BranchInfo {
                name: name.clone(),
                build_id: b.get("buildid").and_then(Value::as_str).map(str::to_owned),
                time_updated: b
                    .get("timeupdated")
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse().ok()),
                pwd_required: b.get("pwdrequired").and_then(Value::as_str) == Some("1"),
            });
        }
    }

    if let Some(launches) = data
        .get("config")
        .and_then(|c| c.get("launch"))
        .and_then(Value::as_object)
    {
        for l in launches.values() {
            let Some(exe) = l.get("executable").and_then(Value::as_str) else {
                continue;
            };
            snap.launch.push(LaunchInfo {
                description: l
                    .get("description")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                executable: exe.to_owned(),
                arguments: l
                    .get("arguments")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                os_list: l
                    .get("config")
                    .and_then(|c| c.get("oslist"))
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                kind: l.get("type").and_then(Value::as_str).map(str::to_owned),
            });
        }
    }

    if let Some(depots) = data.get("depots").and_then(Value::as_object) {
        for (id, d) in depots {
            if !id.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            snap.depots.push(DepotInfo {
                id: id.clone(),
                dlc_app_id: d.get("dlcappid").and_then(Value::as_str).map(str::to_owned),
                os_list: d
                    .get("config")
                    .and_then(|c| c.get("oslist"))
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                max_size: d
                    .get("manifests")
                    .and_then(|m| m.get("public"))
                    .and_then(|p| p.get("size"))
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse().ok()),
            });
        }
    }
}

/// Strips HTML tags and BBCode brackets into clean readable plain text lines.
pub fn strip_markup(input: &str) -> String {
    let with_breaks = input
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("</li>", "\n")
        .replace("<li>", "• ")
        .replace("</p>", "\n");
    let mut out = String::with_capacity(with_breaks.len());
    let (mut in_html, mut in_bb) = (false, false);
    for ch in with_breaks.chars() {
        match ch {
            '<' => in_html = true,
            '>' if in_html => in_html = false,
            '[' if !in_html => in_bb = true,
            ']' if in_bb => in_bb = false,
            _ if !in_html && !in_bb => out.push(ch),
            _ => {}
        }
    }
    decode_html_entities(
        &out.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Decodes common HTML entities returned by Steam's Store API (`&amp;`, `&quot;`, etc.).
pub fn decode_html_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&reg;", "®")
        .replace("&trade;", "™")
}
