//! How this copy of Lapis was started: `--mock`, `--mock-empty`, `--portable`, `--kiosk`.

use std::path::PathBuf;
use std::sync::OnceLock;

use crate::logic::prefs;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Library {
    /// The player's own.
    #[default]
    Real,
    /// Invented games and an engine that only pretends.
    Mock,
    /// The same without any game.
    MockEmpty,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mode {
    pub library: Library,
    /// Only this session: the setting itself is left alone.
    pub kiosk: bool,
    pub portable: bool,
}

static MODE: OnceLock<Mode> = OnceLock::new();

impl Mode {
    pub fn from_args(args: &[String]) -> Mode {
        let has = |flag: &str| args.iter().any(|a| a == flag);
        let library = if has("--mock-empty") {
            Library::MockEmpty
        } else if has("--mock") || std::env::var_os("LAPIS_TRIAL_MOCK").is_some() {
            Library::Mock
        } else {
            Library::Real
        };
        Mode {
            library,
            kiosk: has("--kiosk"),
            // A pretended library has no folder to carry along.
            portable: has("--portable") && library == Library::Real,
        }
    }

    /// Settles the mode for the whole run. Call it before anything reads a file.
    pub fn settle(self) {
        if self.portable
            && let Ok(exe) = std::env::current_exe()
            && let Some(folder) = exe.parent()
        {
            prefs::set_portable_dir(folder.join("lapis-data"));
        }
        let _ = MODE.set(self);
    }
}

pub fn now() -> Mode {
    let mut mode = *MODE.get_or_init(|| Mode::from_args(&[]));
    // Tests never read the library of whoever runs them.
    if cfg!(test) && std::env::var_os("LAPIS_DATA_DIR").is_none() {
        mode.library = Library::Mock;
    }
    mode
}

/// Whether the library is invented, so nothing of the player's may be read or written.
pub fn mocked() -> bool {
    now().library != Library::Real
}

/// Where this app keeps what the older launcher knows nothing of: its own choices, the
/// pictures it downloaded and the copies it makes of the library's database.
pub fn own_dir() -> Option<PathBuf> {
    if cfg!(test) {
        return Some(std::env::temp_dir().join(format!("lapis-test-{}", std::process::id())));
    }
    let named = std::env::var_os("LAPIS_DATA_DIR").filter(|dir| !dir.is_empty());
    if let Some(dir) = prefs::portable_dir() {
        return Some(dir.join("rune"));
    }
    if let Some(dir) = named.filter(|_| cfg!(debug_assertions)) {
        return Some(PathBuf::from(dir).join("rune"));
    }
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("dev.lapis.rune-trial"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode(args: &[&str]) -> Mode {
        Mode::from_args(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn flags_choose_the_library() {
        assert_eq!(mode(&["lapis", "--mock"]).library, Library::Mock);
        assert_eq!(mode(&["lapis", "--mock-empty"]).library, Library::MockEmpty);
        assert!(mode(&["lapis", "--kiosk"]).kiosk);
    }

    #[test]
    fn a_mock_is_never_portable() {
        assert!(!mode(&["lapis", "--portable", "--mock"]).portable);
    }
}
