use super::*;

fn real() -> Result<PathBuf, EngineError> {
    Ok(PathBuf::from("real"))
}

fn never() -> Result<PathBuf, EngineError> {
    Err(EngineError {
        code: "internal",
        message: "the real folder must not be asked for".into(),
        notices: Vec::new(),
        data: None,
    })
}

#[test]
fn debug_build_opens_the_requested_folder() {
    let picked = pick_data_dir(Some("scratch".into()), true, never);
    assert_eq!(picked.ok(), Some(PathBuf::from("scratch")));
}

#[test]
fn release_build_refuses_a_set_override_without_touching_the_real_folder() {
    let picked = pick_data_dir(Some("scratch".into()), false, never);
    let error = picked.err().map(|e| e.message).unwrap_or_default();
    assert!(error.contains(OVERRIDE_VAR), "{error}");
    assert!(error.contains("untouched"), "{error}");
}

#[test]
fn no_override_opens_the_real_folder_in_either_build() {
    assert_eq!(
        pick_data_dir(None, true, real).ok(),
        Some(PathBuf::from("real"))
    );
    assert_eq!(
        pick_data_dir(None, false, real).ok(),
        Some(PathBuf::from("real"))
    );
}

#[test]
fn an_empty_override_counts_as_unset() {
    assert_eq!(
        pick_data_dir(Some("".into()), false, real).ok(),
        Some(PathBuf::from("real"))
    );
}
