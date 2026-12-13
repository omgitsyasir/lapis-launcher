//! The key file against a temp data folder; never the real one.

use std::error::Error;
use std::path::PathBuf;

use uuid::Uuid;

use super::*;

type Test = Result<(), Box<dyn Error>>;

const KEY: &str = "0123456789abcdef0123456789ABCDEF";

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-l2-cfg-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn read(dir: &Path) -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::from_str(&std::fs::read_to_string(
        config_path(dir),
    )?)?)
}

#[test]
fn no_file_means_no_key() -> Test {
    let scratch = Scratch::new()?;
    assert!(!key_status(&scratch.0).configured);
    Ok(())
}

#[test]
fn a_valid_key_is_written_and_other_members_stay() -> Test {
    let scratch = Scratch::new()?;
    let path = config_path(&scratch.0);
    std::fs::create_dir_all(path.parent().ok_or("no parent")?)?;
    std::fs::write(&path, r#"{"other": {"a": 1}}"#)?;
    set_steam_key(&scratch.0, SecretKey::new(format!("  {KEY} ")))?;
    assert!(key_status(&scratch.0).configured);
    let file = read(&scratch.0)?;
    assert_eq!(file[KEY_MEMBER], KEY);
    assert_eq!(file["other"]["a"], 1);
    assert!(!path.with_file_name("config.json.tmp").exists());
    Ok(())
}

#[test]
fn an_invalid_key_is_refused_without_echo_or_change() -> Test {
    let scratch = Scratch::new()?;
    set_steam_key(&scratch.0, SecretKey::new(KEY.to_owned()))?;
    let before = std::fs::read_to_string(config_path(&scratch.0))?;
    let bad = "zz-not-a-key-but-secret-looking";
    let Err(failure) = set_steam_key(&scratch.0, SecretKey::new(bad.to_owned())) else {
        return Err("an invalid key was accepted".into());
    };
    assert_eq!(failure.code, "providers.invalidKey");
    assert!(!failure.message.contains(bad));
    assert_eq!(std::fs::read_to_string(config_path(&scratch.0))?, before);
    Ok(())
}

#[test]
fn an_empty_key_clears() -> Test {
    let scratch = Scratch::new()?;
    set_steam_key(&scratch.0, SecretKey::new(KEY.to_owned()))?;
    set_steam_key(&scratch.0, SecretKey::new("  ".to_owned()))?;
    assert!(!key_status(&scratch.0).configured);
    assert!(read(&scratch.0)?[KEY_MEMBER].is_null());
    Ok(())
}

#[test]
fn an_unreadable_file_is_left_alone() -> Test {
    let scratch = Scratch::new()?;
    let path = config_path(&scratch.0);
    std::fs::create_dir_all(path.parent().ok_or("no parent")?)?;
    for content in ["{ not json", "[1, 2]"] {
        std::fs::write(&path, content)?;
        let Err(failure) = set_steam_key(&scratch.0, SecretKey::new(KEY.to_owned())) else {
            return Err("an unreadable file was overwritten".into());
        };
        assert_eq!(failure.code, "providers.configUnreadable");
        assert_eq!(std::fs::read_to_string(&path)?, content);
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn the_file_is_private_on_unix() -> Test {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new()?;
    set_steam_key(&scratch.0, SecretKey::new(KEY.to_owned()))?;
    let mode = std::fs::metadata(config_path(&scratch.0))?
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    Ok(())
}

#[test]
fn debug_output_hides_the_key() {
    assert!(!format!("{:?}", SecretKey::new(KEY.to_owned())).contains(KEY));
}
