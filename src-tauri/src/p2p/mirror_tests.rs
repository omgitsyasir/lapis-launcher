use std::path::Path;

use super::*;
use crate::p2p::Scratch;

type Test = Result<(), Box<dyn std::error::Error>>;

fn install(dir: &Path) -> Test {
    std::fs::create_dir_all(dir.join("a").join("b"))?;
    std::fs::create_dir_all(dir.join(".lapis-vanilla"))?;
    std::fs::write(dir.join(".lapis-vanilla").join("tree.json"), "{}")?;
    std::fs::write(dir.join("game.exe"), "MZ")?;
    std::fs::write(dir.join("a").join("b").join("x.bin"), "x")?;
    Ok(())
}

/// A directory link at `link` pointing to `target`; false where the OS refuses.
fn dir_link(target: &Path, link: &Path) -> bool {
    if cfg!(windows) {
        std::process::Command::new("cmd")
            .arg("/C")
            .arg("mklink")
            .arg("/J")
            .arg(link)
            .arg(target)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    } else {
        #[cfg(unix)]
        return std::os::unix::fs::symlink(target, link).is_ok();
        #[allow(unreachable_code)]
        false
    }
}

#[test]
fn the_mirror_has_the_files_but_not_the_vanilla_folder() -> Test {
    let dir = Scratch::new()?;
    let (src, root) = (dir.0.join("src"), dir.0.join("mirrors"));
    install(&src)?;
    let out = root.join("one");
    build(&root, &src, &out, 4)?;
    build(&root, &src, &out, 4)?;
    assert!(out.join("game.exe").is_file() && out.join("a").join("b").join("x.bin").is_file());
    assert!(!out.join(".lapis-vanilla").exists());
    remove(&root, &out);
    assert!(!out.exists());
    Ok(())
}

#[test]
fn removing_a_mirror_leaves_the_install_intact() -> Test {
    let dir = Scratch::new()?;
    let (src, root) = (dir.0.join("src"), dir.0.join("mirrors"));
    install(&src)?;
    let out = root.join("one");
    build(&root, &src, &out, 4)?;
    // A link planted inside the mirror that points into the install.
    let linked = dir_link(&src, &out.join("into-install"));
    remove(&root, &out);
    assert!(!out.exists());
    assert_eq!(std::fs::read(src.join("game.exe"))?, b"MZ");
    assert_eq!(std::fs::read(src.join("a").join("b").join("x.bin"))?, b"x");
    assert!(src.join(".lapis-vanilla").join("tree.json").is_file());
    assert!(linked || cfg!(not(any(windows, unix))), "no link was made");
    Ok(())
}

#[test]
fn only_folders_inside_the_mirror_root_are_removed() -> Test {
    let dir = Scratch::new()?;
    let (src, root) = (dir.0.join("src"), dir.0.join("mirrors"));
    install(&src)?;
    std::fs::create_dir_all(&root)?;
    remove(&root, &src);
    remove(&root, &root);
    remove(&root, &root.join(".."));
    assert!(src.join("game.exe").is_file() && root.is_dir());
    // A mirror folder that is itself a link into the install is refused, not followed.
    if dir_link(&src, &root.join("sneaky")) {
        remove(&root, &root.join("sneaky"));
        assert!(src.join("game.exe").is_file());
    }
    Ok(())
}

#[test]
fn a_full_volume_fails_the_copy_with_no_space() {
    let e = io::Error::other(NoSpace { need: 5, free: 1 });
    assert!(no_space(&e).is_some());
    assert!(no_space(&io::Error::other("x")).is_none());
}

#[test]
fn a_recorded_mirror_matches_only_on_path_hash_and_folder() -> Test {
    let dir = Scratch::new()?;
    let to = dir.0.join("mirror");
    std::fs::create_dir_all(&to)?;
    let recorded = to.to_string_lossy().into_owned();
    assert!(matches(&to, &recorded, Some("h1"), "h1"));
    assert!(!matches(&to, &recorded, Some("h0"), "h1"));
    assert!(!matches(&to, &recorded, None, "h1"));
    assert!(!matches(&to, "elsewhere", Some("h1"), "h1"));
    let gone = dir.0.join("gone");
    assert!(!matches(&gone, &gone.to_string_lossy(), Some("h1"), "h1"));
    Ok(())
}
