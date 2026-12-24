use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn parses_headless_flags_and_usage_errors() {
    assert_eq!(parse_command(&args(&[])), Ok(None));
    assert_eq!(parse_command(&args(&["--mock"])), Ok(None));
    assert_eq!(
        parse_command(&args(&["--install", "steam:123"])),
        Ok(Some(CliCommand::Install("steam:123".to_owned())))
    );
    assert_eq!(
        parse_command(&args(&["--help"])),
        Ok(Some(CliCommand::Help))
    );
    assert_eq!(
        parse_command(&args(&["--export-library", "out.json"])),
        Ok(Some(CliCommand::ExportLibrary(Some("out.json".to_owned()))))
    );
    assert_eq!(
        parse_command(&args(&["--diagnostics"])),
        Ok(Some(CliCommand::Diagnostics(None)))
    );
    assert!(parse_command(&args(&["--launch"])).is_err());
}

#[tokio::test]
async fn headless_commands_work_against_mock() {
    let backend = Backend::mock();
    assert_eq!(run_command(CliCommand::Version, backend.clone()).await, 0);
    let path = std::env::temp_dir().join(format!("lapis-cli-lib-{}.json", std::process::id()));
    assert_eq!(
        run_command(
            CliCommand::ExportLibrary(Some(path.to_string_lossy().into_owned())),
            backend.clone()
        )
        .await,
        0
    );
    assert!(path.is_file());
    let _ = std::fs::remove_file(&path);

    let games = backend.list_games().await.unwrap_or_default();
    if let Some(installed) = games.iter().find(|g| g.state.has_files()).cloned() {
        let launch_backend = Backend::mock();
        assert_eq!(
            run_command(CliCommand::Launch(installed.id.to_string()), launch_backend).await,
            0
        );
    }
    let diag_path = std::env::temp_dir().join(format!("lapis-cli-diag-{}.zip", std::process::id()));
    assert_eq!(
        run_command(
            CliCommand::Diagnostics(Some(diag_path.to_string_lossy().into_owned())),
            Backend::mock()
        )
        .await,
        0
    );
    assert!(diag_path.is_file());
    let _ = std::fs::remove_file(&diag_path);
}
