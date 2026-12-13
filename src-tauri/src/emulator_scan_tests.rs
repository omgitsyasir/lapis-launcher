use std::error::Error;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::*;

type Test = Result<(), Box<dyn Error>>;

struct Tree(PathBuf);

impl Tree {
    fn new() -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-scan-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn put(&self, path: &str) -> Result<(), Box<dyn Error>> {
        let file = self.0.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, b"x")?;
        Ok(())
    }

    fn dirs(&self) -> Result<Vec<String>, EngineError> {
        find_target_dirs(
            &self.0,
            &["steam_api64.dll".to_owned(), "steam_api.dll".to_owned()],
        )
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn code(result: Result<Vec<String>, EngineError>) -> Option<&'static str> {
    result.err().map(|e| e.code)
}

#[test]
fn folders_are_found_relative_distinct_and_sorted() -> Test {
    let tree = Tree::new()?;
    tree.put("Engine/Binaries/Steam_API64.DLL")?;
    tree.put("steam_api.dll")?;
    tree.put("steam_api64.dll")?;
    tree.put("Engine/Binaries/other.txt")?;
    assert_eq!(tree.dirs()?, vec!["", "Engine/Binaries"]);
    Ok(())
}

#[test]
fn vanilla_copies_are_skipped_and_nothing_found_is_refused() -> Test {
    let tree = Tree::new()?;
    tree.put(".lapis-vanilla/steam_api64.dll")?;
    tree.put(".LAPIS-vanilla/bin/steam_api.dll")?;
    assert_eq!(code(tree.dirs()), Some("emulator.noTarget"));
    assert_eq!(
        code(find_target_dirs(
            Path::new("/no/such/dir"),
            &["a".to_owned()]
        )),
        Some("emulator.noTarget")
    );
    Ok(())
}

#[test]
fn too_many_folders_are_refused() -> Test {
    let tree = Tree::new()?;
    for n in 0..=MAX_DIRS {
        tree.put(&format!("d{n}/steam_api.dll"))?;
    }
    assert_eq!(code(tree.dirs()), Some("emulator.tooManyTargets"));
    Ok(())
}

#[test]
fn deep_folders_are_not_searched() -> Test {
    let tree = Tree::new()?;
    tree.put("a/b/c/d/e/f/g/h/i/steam_api.dll")?;
    assert_eq!(code(tree.dirs()), Some("emulator.noTarget"));
    tree.put("a/b/c/d/e/f/g/h/steam_api.dll")?;
    assert_eq!(tree.dirs()?, vec!["a/b/c/d/e/f/g/h"]);
    Ok(())
}
