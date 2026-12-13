use std::error::Error;

use super::*;

type Test = Result<(), Box<dyn Error>>;

fn code<T>(result: Result<T, EngineError>) -> Option<&'static str> {
    result.err().map(|error| error.code)
}

#[test]
fn a_file_and_a_missing_path_are_refused() -> Test {
    let dir = std::env::temp_dir().join(format!("lapis-open-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir)?;
    let file = dir.join("a.txt");
    std::fs::write(&file, b"x")?;
    assert_eq!(code(opener(&file)), Some("path.notFolder"));
    assert_eq!(code(opener(&dir.join("missing"))), Some("path.notFolder"));
    assert_eq!(code(open_dir(&file)), Some("path.notFolder"));
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn a_folder_gets_the_os_command() -> Test {
    let dir = std::env::temp_dir().join(format!("lapis-open-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir)?;
    let (program, args) = opener(&dir).map_err(|e| e.message)?;
    let expected = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    assert_eq!(program, expected);
    assert_eq!(args, vec![dir.to_string_lossy().into_owned()]);
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}
