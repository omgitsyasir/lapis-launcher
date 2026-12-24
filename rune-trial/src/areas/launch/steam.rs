//! What the Steam store says about a game: its launch options, builds and cloud saves.

use lapis_domain::LaunchAction;
use lapis_engine::{EngineError, GameEntity};
use lapis_launcher_core::steam_snapshot::{self, BranchInfo, DepotInfo, LaunchInfo};
use lapis_launcher_core::{Backend, host_scan};
use rune::{El, col, row};
use uuid::Uuid;

use super::action_list::{self, Change};
use super::{args, load as from_engine, shared::*, tree};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, fact, folding, note};

const DEPOTS: usize = 20;
const BRANCHES: usize = 20;

/// Precomputed when the answer arrives.
#[derive(Debug)]
pub struct Facts {
    pub options: Vec<StoreOption>,
    pub branches: Vec<BranchInfo>,
    pub depots: Vec<DepotInfo>,
    pub host: host_scan::HostScanReport,
    /// Where Steam's cloud rules point: the rule, and the folder on this PC.
    pub rules: Vec<(String, Option<std::path::PathBuf>)>,
}

/// One of the store's launch options for this system.
#[derive(Debug, Clone, PartialEq)]
pub struct StoreOption {
    pub name: String,
    pub action: LaunchAction,
}

fn system() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macos",
        "windows" => "windows",
        _ => "linux",
    }
}

/// The store writes one line of arguments; one with an open quote is split at spaces.
fn options(launch: Vec<LaunchInfo>) -> Vec<StoreOption> {
    let here = system();
    let fits = |l: &LaunchInfo| {
        let list = l.os_list.as_deref().unwrap_or_default();
        list.trim().is_empty() || list.contains(here)
    };
    let mut list: Vec<StoreOption> = Vec::new();
    for info in launch.into_iter().filter(fits) {
        let line = info.arguments.unwrap_or_default();
        let arguments = args::split(&line)
            .unwrap_or_else(|_| line.split_whitespace().map(str::to_owned).collect());
        let named = info.description.filter(|d| !d.trim().is_empty());
        let option = StoreOption {
            name: named.or(info.kind).unwrap_or_else(|| "Play".into()),
            action: LaunchAction {
                executable: info.executable.replace('\\', "/"),
                arguments,
                ..LaunchAction::default()
            },
        };
        if !list.iter().any(|seen| same(&seen.action, &option.action)) {
            list.push(option);
        }
    }
    list
}

/// Whether two options start the same thing. Several often share one executable, so the
/// arguments count too.
pub fn same(a: &LaunchAction, b: &LaunchAction) -> bool {
    let exe = |a: &LaunchAction| {
        let exe = a.executable.replace('\\', "/").to_lowercase();
        exe.trim_start_matches("./").to_string()
    };
    exe(a) == exe(b) && a.arguments == b.arguments
}

pub async fn load(backend: Backend, id: Uuid) -> Result<Option<Facts>, EngineError> {
    let game = from_engine::game(&backend, id).await?;
    let app = game.canonical_id.to_string();
    let Some(app) = app.strip_prefix("steam:").map(str::to_owned) else {
        return Ok(None);
    };
    if backend.is_mock() {
        return Ok(None);
    }
    let data = backend.data_dir();
    from_engine::off(move || {
        let found = steam_snapshot::load_or_fetch(data.as_deref(), &app, false)?;
        let install = game.install_dir.as_deref();
        let host = host_scan::scan_host(&found.save_rules, install);
        let rules = found.save_rules.iter().map(|rule| {
            let name = format!("{}/{}/{}", rule.root, rule.path, rule.pattern);
            let folder = host_scan::resolve_ufs_path(&rule.root, &rule.path, install);
            let folder = folder.filter(|f| f.is_dir());
            (name.replace("//", "/"), folder)
        });
        Some(Facts {
            rules: rules.collect(),
            host,
            options: options(found.launch),
            branches: found.branches,
            depots: found.depots,
        })
    })
    .await
}

fn facts(s: &State) -> Option<&Facts> {
    s.areas.launch.game.steam.ready()?.as_ref()
}

/// Takes a store option in, or marks it when the game has it already.
fn make_usual(s: &mut State, game: &GameEntity, option: StoreOption) {
    let have = game.actions.iter().find(|a| same(a, &option.action));
    let action = match have {
        Some(have) => LaunchAction {
            is_primary: true,
            ..have.clone()
        },
        None => LaunchAction {
            name: option.name,
            is_primary: true,
            ..option.action
        },
    };
    let wanted = Change::Put(Box::new(action));
    action_list::save(s, wanted, |s| {
        s.toast(
            "This is the usual option now",
            "Play starts it from here on.",
        );
    });
}

pub fn launch_card(s: &State, index: usize) -> Option<El> {
    let facts = facts(s)?;
    let game = s.entity(index)?;
    if facts.options.is_empty() {
        return None;
    }
    let title = format!("Steam's own launch options ({})", facts.options.len());
    Some(folding(s, "launch.steam-options", &title, || {
        let mut list = col().w_full().gap(8.0);
        for (place, option) in facts.options.iter().enumerate() {
            let have = game.actions.iter().find(|a| same(a, &option.action));
            let key = format!("steam-{place}");
            let end = if have.is_some_and(|a| a.is_primary) {
                badge("Usual", blue())
            } else {
                let (game, option) = (game.id.to_string(), option.clone());
                work_button(
                    s,
                    &format!("{key}-use"),
                    &icons::STAR,
                    "Make usual",
                    move |s| {
                        if let Some(game) = s.entities.get(&game).cloned() {
                            make_usual(s, &game, option.clone());
                        }
                    },
                )
            };
            let line = &option.action;
            let detail = format!("{} {}", line.executable, args::join(&line.arguments));
            list = list.child(entry(key, heading(&option.name, []), detail, end));
        }
        list
    }))
}

pub fn builds_card(s: &State) -> Option<El> {
    let facts = facts(s)?;
    let runtimes = &facts.host.redistributables;
    if facts.branches.is_empty() && facts.depots.is_empty() && runtimes.is_empty() {
        return None;
    }
    let index = match s.page {
        crate::state::Page::Game(index) => index,
        _ => return None,
    };
    let version = s.entity(index).and_then(|g| g.version.as_ref());
    Some(folding(
        s,
        "launch.steam-builds",
        "Builds and runtimes",
        || {
            let mut body = col().w_full().gap(6.0);
            if !runtimes.is_empty() {
                let marks = runtimes.iter().map(|r| {
                    if r.present {
                        badge(&r.name, green())
                    } else {
                        badge(&format!("{} is missing", r.name), amber())
                    }
                });
                body = body
                    .child(note("Runtimes on this PC"))
                    .child(buttons(marks));
            }
            if !facts.branches.is_empty() {
                body = body.child(note(format!("Branches ({})", facts.branches.len())));
            }
            let mine = version
                .and_then(|v| v.branch.as_deref())
                .unwrap_or("public");
            for branch in facts.branches.iter().take(BRANCHES) {
                let at = branch.time_updated.and_then(|t| i64::try_from(t).ok());
                let at = at.and_then(|t| chrono::DateTime::from_timestamp(t, 0));
                let mut value = branch.build_id.clone().unwrap_or_else(|| "?".into());
                if let Some(at) = at {
                    value += &format!("  ·  {}", ago(at, chrono::Utc::now()));
                }
                if branch.pwd_required {
                    value += "  ·  needs a password";
                }
                if version.is_some() && branch.name == mine {
                    value += "  ·  installed here";
                }
                body = body.child(fact(&branch.name, value));
            }
            if !facts.depots.is_empty() {
                body = body.child(note(format!("Depots ({})", facts.depots.len())));
            }
            let have = version.map(|v| v.depots.as_slice()).unwrap_or_default();
            for depot in facts.depots.iter().take(DEPOTS) {
                let mut value = depot.max_size.map(size).unwrap_or_else(|| "?".into());
                if let Some(dlc) = &depot.dlc_app_id {
                    value += &format!("  ·  DLC {dlc}");
                }
                if let Some(os) = depot.os_list.as_ref().filter(|os| !os.is_empty()) {
                    value += &format!("  ·  {os}");
                }
                if have.iter().any(|d| d.depot_id == depot.id) {
                    value += "  ·  installed here";
                }
                body = body.child(fact(&depot.id, value));
            }
            body
        },
    ))
}

/// Where Steam's cloud keeps this game's saves, and what is there on this PC.
pub fn saves_card(s: &State, _: usize) -> Option<El> {
    let facts = facts(s)?;
    if facts.rules.is_empty() {
        return None;
    }
    Some(folding(
        s,
        "launch.steam-saves",
        "Steam Cloud's save places",
        || {
            let mut body = col().w_full().gap(8.0);
            for (place, (rule, folder)) in facts.rules.iter().enumerate() {
                let end = match folder.clone() {
                    Some(folder) => button(&format!("cloud-{place}"), &icons::EXTERNAL, "Open")
                        .on_press(move |_: &mut State| tree::open(&folder)),
                    None => note("Not on this PC"),
                };
                let shown = folder.as_ref().map(|f| f.display().to_string());
                body = body.child(entry(
                    format!("cloud-rule-{place}"),
                    heading(rule, []),
                    shown.unwrap_or_default(),
                    end,
                ));
            }
            for found in &facts.host.discovered_saves {
                let mut words = format!(
                    "{} holds {}, {}",
                    found.resolved_path,
                    count(found.file_count, "file"),
                    size(found.total_bytes)
                );
                if !found.steam_id_dirs.is_empty() {
                    let people = count(found.steam_id_dirs.len(), "Steam account");
                    words += &format!(", from {people}");
                }
                body = body.child(row().w_full().child(note(words)));
            }
            body
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(exe: &str, args: &str, os: &str) -> LaunchInfo {
        LaunchInfo {
            description: None,
            executable: exe.into(),
            arguments: Some(args.into()),
            os_list: Some(os.into()),
            kind: None,
        }
    }

    #[test]
    fn options_with_one_executable_stay_apart() {
        let here = system();
        let list = options(vec![
            info("bin\\game.exe", "-dx11", here),
            info("bin/game.exe", "-dx12", here),
            info("bin/game.exe", "-dx12", ""),
            info("game.other", "", "other-system"),
        ]);
        assert_eq!(list.len(), 2);
        assert!(!same(&list[0].action, &list[1].action));
    }
}
