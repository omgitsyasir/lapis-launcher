//! What a folder would mean for an install: how much room there is and what it holds.

use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Space {
    pub folder: PathBuf,
    /// Free bytes on its drive, when Windows says.
    pub free: Option<u64>,
    /// It exists and holds something.
    pub occupied: bool,
    /// Why nothing can be installed there.
    pub refused: Option<String>,
}

impl Space {
    /// Whether `needed` bytes fit; unknown sizes count as fitting.
    pub fn fits(&self, needed: Option<u64>) -> bool {
        match (self.free, needed) {
            (Some(free), Some(needed)) => free >= needed,
            _ => true,
        }
    }
}

/// Why the engine would not install into `folder`, told before anything starts.
fn refusal(folder: &Path) -> Option<&'static str> {
    if !folder.is_absolute() {
        return Some("Give the whole path, like D:\\Games\\Celeste.");
    }
    let parts: Vec<Component> = folder.components().collect();
    if parts.iter().any(|p| matches!(p, Component::ParentDir)) {
        return Some("The path must not contain “..”.");
    }
    if !parts.iter().any(|p| matches!(p, Component::Normal(_))) {
        return Some("Choose a folder on the drive, not the drive itself.");
    }
    folder.is_file().then_some("This is a file, not a folder.")
}

/// Looks at `folder`. Touches the disk, so call it off the window's thread.
pub fn look(folder: PathBuf) -> Space {
    let refused = refusal(&folder).map(str::to_string);
    let there = folder.ancestors().find(|p| p.is_dir());
    let refused = refused.or_else(|| {
        there
            .is_none()
            .then(|| "There is no such drive on this computer.".to_string())
    });
    let mut inside = std::fs::read_dir(&folder).ok();
    Space {
        free: there.and_then(free),
        occupied: inside.as_mut().is_some_and(|i| i.next().is_some()),
        refused,
        folder,
    }
}

#[cfg(windows)]
fn free(folder: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            folder: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
    }
    let wide: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut available = 0;
    // SAFETY: `wide` ends in a zero, `available` outlives the call, and the other two
    // results may be null.
    let answered = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (answered != 0).then_some(available)
}

#[cfg(not(windows))]
fn free(_: &Path) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_with_something_in_it_is_told() {
        let dir = tempfile::tempdir().unwrap();
        let empty = look(dir.path().to_path_buf());
        assert!(!empty.occupied && empty.refused.is_none());
        std::fs::write(dir.path().join("save.dat"), "1").unwrap();
        assert!(look(dir.path().to_path_buf()).occupied);
        // One that does not exist yet is measured by its drive.
        let new = look(dir.path().join("a").join("b"));
        assert!(!new.occupied && new.refused.is_none());
        #[cfg(windows)]
        assert!(new.free.is_some_and(|free| free > 0));
    }

    #[test]
    fn folders_the_engine_refuses_are_told_first() {
        let dir = tempfile::tempdir().unwrap();
        assert!(look("Games".into()).refused.is_some());
        assert!(look(dir.path().join("..").join("x")).refused.is_some());
        let root = dir.path().ancestors().last().unwrap();
        assert!(look(root.to_path_buf()).refused.is_some());
    }

    #[test]
    fn unknown_sizes_do_not_block() {
        let space = Space {
            free: Some(10),
            ..Space::default()
        };
        assert!(space.fits(None) && space.fits(Some(10)) && !space.fits(Some(11)));
    }
}
