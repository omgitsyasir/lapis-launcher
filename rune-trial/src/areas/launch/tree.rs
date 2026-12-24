//! The save files of a game as they are on this PC now.

use std::path::{Path, PathBuf};

use lapis_domain::{ConfigPathRule, GameEntity, SavePathKind, SavePathRule, glob_matches};
use lapis_engine::EngineError;
use lapis_launcher_core::Backend;
use rune::{El, col, icon, row, spacer, text};
use uuid::Uuid;

use super::{load as from_engine, shared::*};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, note};

const MOST_LINES: usize = 80;
const MOST_DEPTH: usize = 4;
/// How many folder entries a count looks at before it gives up.
const MOST_COUNTED: usize = 20_000;
/// How far below a rule's folder the first file is looked for.
const LEVELS: usize = 4;

/// Where saves are, and which files there count.
#[derive(Debug, Clone, PartialEq)]
pub struct Root {
    pub path: PathBuf,
    pub include: Vec<String>,
    /// Whether `include` reaches into subfolders.
    pub deep: bool,
}

impl Root {
    fn all(path: PathBuf) -> Self {
        Self {
            path,
            include: Vec::new(),
            deep: true,
        }
    }

    fn takes(&self, name: &str, depth: usize) -> bool {
        let fits = |glob: &String| glob_matches(glob, name, cfg!(windows));
        self.include.is_empty() || ((self.deep || depth == 1) && self.include.iter().any(fits))
    }
}

#[derive(Debug, PartialEq)]
pub struct Line {
    pub depth: usize,
    pub name: String,
    /// `None` for a folder.
    pub bytes: Option<u64>,
}

#[derive(Debug, Default)]
pub struct Tree {
    pub roots: Vec<PathBuf>,
    pub lines: Vec<Line>,
    /// There is more than is listed.
    pub cut: bool,
}

struct Found {
    name: String,
    path: PathBuf,
    folder: bool,
    bytes: u64,
}

/// Folders first, then by name. Links are not followed, so a loop cannot happen.
fn inside(folder: &Path) -> Vec<Found> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut list: Vec<Found> = entries
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            Some(Found {
                name: e.file_name().to_string_lossy().into_owned(),
                path: e.path(),
                folder: meta.is_dir(),
                bytes: meta.len(),
            })
        })
        .collect();
    list.sort_by_cached_key(|f| (!f.folder, f.name.to_lowercase()));
    list
}

pub fn scan(roots: &[Root]) -> Tree {
    let mut tree = Tree::default();
    for root in roots {
        let Ok(meta) = std::fs::metadata(&root.path) else {
            continue;
        };
        tree.roots.push(root.path.clone());
        let file = meta.is_file();
        tree.lines.push(Line {
            depth: 0,
            name: root.path.display().to_string(),
            bytes: file.then_some(meta.len()),
        });
        if !file {
            walk(root, &root.path, 1, &mut tree);
        }
    }
    tree
}

fn walk(root: &Root, folder: &Path, depth: usize, tree: &mut Tree) {
    for found in inside(folder) {
        if !found.folder && !root.takes(&found.name, depth) {
            continue;
        }
        if tree.lines.len() >= MOST_LINES || depth > MOST_DEPTH {
            tree.cut = true;
            return;
        }
        tree.lines.push(Line {
            depth,
            name: found.name,
            bytes: (!found.folder).then_some(found.bytes),
        });
        if found.folder {
            walk(root, &found.path, depth + 1, tree);
        }
    }
}

/// Every file a root takes, at most `MOST_COUNTED` entries deep.
pub fn files(root: &Root) -> Vec<(PathBuf, u64)> {
    if let Ok(meta) = std::fs::metadata(&root.path)
        && meta.is_file()
    {
        return vec![(root.path.clone(), meta.len())];
    }
    let mut list = Vec::new();
    let mut seen = 0;
    let mut open = vec![(root.path.clone(), 1)];
    while let Some((folder, depth)) = open.pop() {
        for found in inside(&folder) {
            seen += 1;
            if seen > MOST_COUNTED {
                return list;
            }
            if found.folder {
                open.push((found.path, depth + 1));
            } else if root.takes(&found.name, depth) {
                list.push((found.path, found.bytes));
            }
        }
    }
    list
}

/// Where a rule points on this PC. The engine alone knows what its variables stand for, so it
/// is asked for a file below the rule's folder, and the way back up gives the folder.
pub async fn resolve(
    backend: &Backend,
    id: Uuid,
    rule: &SavePathRule,
) -> Result<Option<Root>, EngineError> {
    if rule.kind != SavePathKind::File || rule.is_regex {
        return Ok(None);
    }
    let base = rule.path.trim_end_matches(['/', '\\']);
    for level in 0..=LEVELS {
        let probe = ConfigPathRule {
            path: format!("{base}{}", "/*".repeat(level)),
            snapshot: false,
        };
        let found = backend.test_config_path(id, probe).await?.matched_files;
        let above = found.first().and_then(|f| f.ancestors().nth(level));
        if let Some(path) = above {
            return Ok(Some(Root {
                path: path.to_path_buf(),
                include: rule.include.clone(),
                deep: rule.recursive,
            }));
        }
    }
    Ok(None)
}

/// Every place the saves of a game are in, once each.
async fn roots(backend: &Backend, game: &GameEntity) -> Result<Vec<Root>, EngineError> {
    let mut roots: Vec<Root> = Vec::new();
    for rule in &game.save_paths {
        // One rule that cannot be used here must not hide the others.
        if let Ok(Some(root)) = resolve(backend, game.id, rule).await {
            roots.push(root);
        }
    }
    if let Ok(dir) = backend.emulator_save_dir(game.id).await
        && dir.exists
    {
        roots.push(Root::all(dir.path));
    }
    let mut seen = Vec::new();
    roots.retain(|root| {
        let new = !seen.contains(&root.path);
        seen.push(root.path.clone());
        new
    });
    Ok(roots)
}

pub async fn load(backend: Backend, id: Uuid) -> Result<Tree, EngineError> {
    let game = from_engine::game(&backend, id).await?;
    let roots = roots(&backend, &game).await?;
    from_engine::off(move || scan(&roots)).await
}

pub fn view(tree: &Tree) -> El {
    if tree.lines.is_empty() {
        return note(
            "No save files were found on this PC. Play the game once, or check where its saves \
             are kept.",
        );
    }
    let mut list = col().w_full().gap(2.0);
    for line in &tree.lines {
        let glyph = match line.bytes {
            None => &icons::FOLDER,
            Some(_) => &icons::SAVE,
        };
        let bytes = line.bytes.map(size).unwrap_or_default();
        list = list.child(
            row()
                .w_full()
                .h(24.0)
                .gap(8.0)
                .center_y()
                .child(rune::el().w(line.depth as f32 * 16.0))
                .child(icon(glyph, 13.0).color(muted()))
                .child(text(line.name.clone()).font(BODY).color(ink()).truncate())
                .child(spacer())
                .child(text(bytes).font(LABEL).color(muted())),
        );
    }
    if tree.cut {
        list = list.child(note(
            "There is more here than is listed. Open the folder to see all.",
        ));
    }
    list
}

pub fn open_buttons(prefix: &str, tree: &Tree) -> El {
    let opens = tree.roots.iter().enumerate().map(|(place, path)| {
        let label = match tree.roots.len() {
            1 => "Open folder".to_string(),
            _ => format!("Open folder {}", place + 1),
        };
        let path = path.clone();
        button(&format!("{prefix}-open-{place}"), &icons::EXTERNAL, &label)
            .on_press(move |_: &mut State| open(&path))
    });
    buttons(opens)
}

/// Shows a folder, or the one a file is in.
pub fn open(path: &Path) {
    let folder = match path.parent() {
        Some(parent) if path.is_file() => parent,
        _ => path,
    };
    crate::system::open_folder(folder);
}

/// The artwork, trailers and screenshots Lapis keeps for every game.
fn media_button() -> Option<El> {
    let folder = crate::extensions::data_dir()?.join("media");
    let button = button("saves-media", &icons::FILM, "Open the media folder")
        .on_press(move |_: &mut State| crate::system::open_folder(&folder));
    Some(buttons([button]))
}

pub fn card(s: &State) -> El {
    super::shared::card(&icons::FOLDER, "Save files on this PC", col()).child(
        s.areas
            .launch
            .game
            .tree
            .view("Looking for save files…", |tree| {
                col()
                    .w_full()
                    .gap(12.0)
                    .child(view(tree))
                    .child(open_buttons("saves", tree))
                    .children(media_button())
            }),
    )
}
