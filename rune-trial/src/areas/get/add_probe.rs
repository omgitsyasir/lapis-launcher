//! What a folder on this computer says about the game in it.

use std::path::{Path, PathBuf};

use lapis_domain::GameEntity;
use lapis_engine::GameProbe;

/// A folder, and the program in it when the player named one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub folder: PathBuf,
    pub program: Option<String>,
}

/// Where `path` points: a folder as it is, a program as the folder it is in. Touches the
/// disk.
pub fn place(path: &Path) -> Result<Place, String> {
    if path.is_dir() {
        return Ok(Place {
            folder: path.to_path_buf(),
            program: None,
        });
    }
    let program = path.extension().is_some_and(|e| {
        ["exe", "bat", "cmd"]
            .iter()
            .any(|x| e.eq_ignore_ascii_case(x))
    });
    match (path.parent(), path.file_name()) {
        (Some(folder), Some(name)) if program && path.is_file() => Ok(Place {
            folder: folder.to_path_buf(),
            program: Some(name.to_string_lossy().into_owned()),
        }),
        _ => Err("Choose the game's folder, or the program that starts it.".into()),
    }
}

/// `program` as the engine wants it: from `folder` on, with `/` between the parts.
pub fn inside(folder: &Path, program: &Path) -> Option<String> {
    let rest = program.strip_prefix(folder).ok()?;
    let parts: Vec<_> = rest.iter().map(|p| p.to_string_lossy()).collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Folders that hold a game's program without being named after the game.
const PLAIN: [&str; 10] = [
    "bin", "binaries", "win64", "win32", "x64", "x86", "game", "build", "windows", "release",
];

/// A title from the folder's name: `Hollow_Knight` is `Hollow Knight`.
pub fn title(folder: &Path) -> String {
    let named = folder.ancestors().filter_map(|p| p.file_name()).find(|n| {
        let name = n.to_string_lossy().to_lowercase();
        !PLAIN.contains(&name.as_str())
    });
    let name = named.or(folder.file_name()).unwrap_or_default();
    let words = name.to_string_lossy().replace('_', " ");
    // `Some.Game.v1.2` has dots for spaces; `Mr. Game` does not.
    let words = if words.contains(' ') {
        words
    } else {
        words.replace('.', " ")
    };
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The game of the library that already lives in this folder.
pub fn owner<'a>(
    games: impl Iterator<Item = &'a GameEntity>,
    folder: &Path,
) -> Option<&'a GameEntity> {
    let same = |a: &Path, b: &Path| {
        let plain = |p: &Path| p.to_string_lossy().replace('/', "\\").to_lowercase();
        plain(a).trim_end_matches('\\') == plain(b).trim_end_matches('\\')
    };
    let mut games = games;
    games.find(|g| g.install_dir.as_deref().is_some_and(|d| same(d, folder)))
}

/// What to show of a probe, as (name, value).
pub fn facts(probe: &GameProbe) -> Vec<(&'static str, String)> {
    let mut facts = Vec::new();
    if let Some(app) = &probe.detected_app_id {
        let from = probe.app_id_source.as_deref();
        let from = from.map(|f| format!(" (from {f})")).unwrap_or_default();
        facts.push(("Steam App ID", format!("{app}{from}")));
    }
    let simple = [
        ("Engine", &probe.engine),
        ("Architecture", &probe.architecture),
        ("Build", &probe.build_id),
    ];
    for (name, value) in simple {
        if let Some(value) = value {
            facts.push((name, value.clone()));
        }
    }
    if let Some(variant) = &probe.variant {
        let kind = match variant.kind.as_str() {
            "clean" => "Unchanged Steam files",
            "dlc-unlocker" => "Changed DLC files",
            "emulated" => "Uses a Steam emulator",
            _ => "",
        };
        if !kind.is_empty() {
            facts.push(("Steam files", kind.into()));
        }
    }
    if !probe.detected_dlc_ids.is_empty() {
        facts.push(("DLC found", probe.detected_dlc_ids.len().to_string()));
    }
    if !probe.anti_cheat.is_empty() {
        facts.push(("Anti-cheat", probe.anti_cheat.join(", ")));
    }
    if !probe.launchers.is_empty() {
        facts.push(("Launchers", probe.launchers.join(", ")));
    }
    facts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_stands_for_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("Game.EXE");
        std::fs::write(&program, "").unwrap();
        std::fs::write(dir.path().join("notes.txt"), "").unwrap();
        let found = place(&program).unwrap();
        assert_eq!(found.folder, dir.path());
        assert_eq!(found.program.as_deref(), Some("Game.EXE"));
        assert_eq!(place(dir.path()).unwrap().program, None);
        assert!(place(&dir.path().join("notes.txt")).is_err());
        assert!(place(&dir.path().join("gone.exe")).is_err());
    }

    #[test]
    fn programs_are_named_from_their_folder() {
        let folder = Path::new("games").join("Celeste");
        let program = folder.join("bin").join("Celeste.exe");
        assert_eq!(
            inside(&folder, &program).as_deref(),
            Some("bin/Celeste.exe")
        );
        assert_eq!(inside(&folder, Path::new("other.exe")), None);
        assert_eq!(inside(&folder, &folder), None);
    }

    #[test]
    fn titles_come_from_folder_names() {
        for (folder, name) in [
            ("games/Hollow_Knight", "Hollow Knight"),
            ("games/Cave.Story", "Cave Story"),
            ("games/Mr. Shifty", "Mr. Shifty"),
            ("games/Celeste/bin/Win64", "Celeste"),
        ] {
            assert_eq!(title(Path::new(folder)), name);
        }
    }
}
