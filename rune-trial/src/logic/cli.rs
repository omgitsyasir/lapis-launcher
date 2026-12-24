//! Headless CLI companion flags alongside the GUI (`--install`, `--launch`, `--export-library`,
//! `--diagnostics`, `--help`). Exit codes: 0 ok, 1 operation failed, 2 usage error.

use std::path::PathBuf;

use chrono::Utc;
use lapis_engine::LaunchRequestDto;
use lapis_launcher_core::Backend;
use lapis_launcher_core::automation;

use crate::logic::diagnostics::redact;
use crate::logic::diagnostics_export::write_bundle_zip;
use crate::maintenance;

/// Parsed headless CLI command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    Help,
    Version,
    Install(String),
    Launch(String),
    ExportLibrary(Option<String>),
    Diagnostics(Option<String>),
}

pub const USAGE: &str = "\
Lapis Launcher CLI

USAGE:
  lapis-launcher [--mock|--mock-empty] [--portable] [--kiosk]      Launch the desktop GUI
  lapis-launcher --install <gameId|canonicalId> [--mock]           Queue an install transfer headlessly
  lapis-launcher --launch <gameId|canonicalId|title> [--mock]      Launch an installed game headlessly
  lapis-launcher --export-library [path.json] [--mock]             Export the library as JSON (stdout if no path)
  lapis-launcher --diagnostics [bundle.zip] [--mock]               Export a redacted diagnostics zip
  lapis-launcher --version                                         Print version
  lapis-launcher --help                                            Print this help

EXIT CODES: 0 success · 1 operation failed · 2 usage error

NOTES:
  --portable stores data beside the executable in lapis-data/
  --kiosk opens fullscreen without the sidebar/topbar chrome (Steam Deck friendly)
  Game selectors accept UUID, canonical id, or exact title.
";

/// Parses headless CLI intent from process args. Returns `None` for normal GUI startup.
pub fn parse_command(args: &[String]) -> Result<Option<CliCommand>, String> {
    let mut command: Option<CliCommand> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let next_value = |i: usize, flag: &str| -> Result<String, String> {
            args.get(i + 1)
                .filter(|v| !v.starts_with("--"))
                .cloned()
                .ok_or_else(|| format!("{flag} requires a value. Run `lapis-launcher --help`."))
        };
        let optional_value = |i: usize| -> Option<String> {
            args.get(i + 1).filter(|v| !v.starts_with("--")).cloned()
        };
        match arg {
            "--help" | "-h" => command = Some(CliCommand::Help),
            "--version" | "-V" => command = Some(CliCommand::Version),
            "--install" => {
                let value = next_value(i, "--install")?;
                command = Some(CliCommand::Install(value));
                i += 1;
            }
            "--launch" => {
                let value = next_value(i, "--launch")?;
                command = Some(CliCommand::Launch(value));
                i += 1;
            }
            "--export-library" => {
                let value = optional_value(i);
                if value.is_some() {
                    i += 1;
                }
                command = Some(CliCommand::ExportLibrary(value));
            }
            "--diagnostics" => {
                let value = optional_value(i);
                if value.is_some() {
                    i += 1;
                }
                command = Some(CliCommand::Diagnostics(value));
            }
            _ => {}
        }
        i += 1;
    }
    Ok(command)
}

/// Runs a headless CLI command and returns the process exit code.
pub async fn run_command(command: CliCommand, backend: Backend) -> i32 {
    let code = match command {
        CliCommand::Help => {
            print!("{USAGE}");
            0
        }
        CliCommand::Version => {
            println!("lapis-launcher {}", env!("CARGO_PKG_VERSION"));
            0
        }
        CliCommand::Install(selector) => run_install(&backend, &selector).await,
        CliCommand::Launch(selector) => run_launch(&backend, &selector).await,
        CliCommand::ExportLibrary(path) => run_export_library(&backend, path.as_deref()).await,
        CliCommand::Diagnostics(path) => run_diagnostics(&backend, path.as_deref()).await,
    };
    let _ = backend.shutdown().await;
    code
}

async fn run_install(backend: &Backend, selector: &str) -> i32 {
    let games = match backend.list_games().await {
        Ok(g) => g,
        Err(err) => return fail(&format!("Could not read library: {}", err.message)),
    };
    let game = match automation::resolve_game(&games, selector) {
        Ok(g) => g,
        Err(err) => return fail(&err.message),
    };
    let data_dir = backend
        .data_dir()
        .unwrap_or_else(|| PathBuf::from("lapis-data"));
    let request = match automation::install_request_for_game(&game, &data_dir) {
        Ok(r) => r,
        Err(err) => return fail(&err.message),
    };
    match backend.enqueue_transfer(request).await {
        Ok(result) => {
            println!(
                "Queued install for {} ({}) · job {} · {}",
                game.title,
                game.canonical_id,
                result.job.id,
                if result.already_active {
                    "already active"
                } else {
                    "new transfer"
                }
            );
            0
        }
        Err(err) => fail(&format!("Install failed: {}", err.message)),
    }
}

async fn run_launch(backend: &Backend, selector: &str) -> i32 {
    let games = match backend.list_games().await {
        Ok(g) => g,
        Err(err) => return fail(&format!("Could not read library: {}", err.message)),
    };
    let game = match automation::resolve_game(&games, selector) {
        Ok(g) => g,
        Err(err) => return fail(&err.message),
    };
    let request = LaunchRequestDto {
        game_id: game.id,
        action: None,
        rom: None,
        client_id: None,
        compat: None,
        extra_args: Vec::new(),
        attributes: Default::default(),
    };
    match backend.launch_game(request).await {
        Ok(result) => {
            println!(
                "Launched {} ({}){}",
                game.title,
                game.canonical_id,
                result
                    .pid
                    .map(|pid| format!(" · pid {pid}"))
                    .unwrap_or_default()
            );
            0
        }
        Err(err) => fail(&format!("Launch failed: {}", err.message)),
    }
}

async fn run_export_library(backend: &Backend, path: Option<&str>) -> i32 {
    let games = match backend.list_games().await {
        Ok(g) => g,
        Err(err) => return fail(&format!("Could not read library: {}", err.message)),
    };
    let json = automation::library_export_json(&games);
    match path {
        Some(p) => {
            let target = PathBuf::from(p);
            if let Some(parent) = target.parent().filter(|d| !d.as_os_str().is_empty())
                && let Err(err) = std::fs::create_dir_all(parent)
            {
                return fail(&format!("Could not create folder: {err}"));
            }
            match std::fs::write(&target, &json) {
                Ok(()) => {
                    println!("Exported {} game(s) to {}", games.len(), target.display());
                    0
                }
                Err(err) => fail(&format!("Could not write {}: {err}", target.display())),
            }
        }
        None => {
            println!("{json}");
            0
        }
    }
}

async fn run_diagnostics(backend: &Backend, path: Option<&str>) -> i32 {
    let now = Utc::now();
    let mut lines = vec![
        "Lapis Launcher CLI diagnostics".to_owned(),
        format!("Generated: {}", now.to_rfc3339()),
        format!("Version: {}", env!("CARGO_PKG_VERSION")),
        format!(
            "Backend: {}",
            if backend.is_mock() { "mock" } else { "live" }
        ),
        format!("Data dir: {:?}", backend.data_dir()),
    ];
    match backend.get_engine_status().await {
        Ok(status) => lines.push(format!(
            "Engine connected: {} · error: {:?}",
            status.connected, status.error
        )),
        Err(err) => lines.push(format!("Engine status unavailable: {}", err.message)),
    }
    let games = backend.list_games().await.unwrap_or_default();
    let installed = games.iter().filter(|g| g.state.has_files()).count();
    lines.push(format!("Games: {} (installed {installed})", games.len()));
    match backend.list_extensions().await {
        Ok(overview) => lines.push(format!(
            "Extensions: {} installed · {} load error(s)",
            overview.extensions.len(),
            overview.errors.len()
        )),
        Err(err) => lines.push(format!("Extensions unavailable: {}", err.message)),
    }
    let transfers = backend.list_transfers(100).await.unwrap_or_default();
    lines.push(format!("Transfers: {}", transfers.len()));
    let conflicts = backend.list_conflicts(None).await.unwrap_or_default();
    lines.push(format!("Sync conflicts: {}", conflicts.len()));
    let status_text = redact(&lines.join("\n"));

    let mut files: Vec<(String, Vec<u8>)> = vec![
        ("status.txt".to_owned(), status_text.into_bytes()),
        (
            "library.json".to_owned(),
            automation::library_export_json(&games).into_bytes(),
        ),
    ];
    if let Some(dir) = backend.data_dir() {
        let crash_dir = maintenance::crash_logs_dir(&dir);
        if let Ok(read) = std::fs::read_dir(&crash_dir) {
            let mut crash_files: Vec<PathBuf> = read
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("crash-") && n.ends_with(".log"))
                })
                .collect();
            crash_files.sort();
            crash_files.reverse();
            for p in crash_files.into_iter().take(3) {
                if let Ok(text) = std::fs::read_to_string(&p) {
                    let name = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("crash.log")
                        .to_owned();
                    files.push((format!("logs/{name}"), redact(&text).into_bytes()));
                }
            }
        }
    }
    let manifest = serde_json::json!({
        "schema": "lapis-diagnostics-v1",
        "generatedAt": now.to_rfc3339(),
        "version": env!("CARGO_PKG_VERSION"),
        "source": "cli",
        "redacted": true,
        "files": files.iter().map(|(n, b)| serde_json::json!({ "name": n, "bytes": b.len() })).collect::<Vec<_>>(),
    });
    files.push((
        "manifest.json".to_owned(),
        manifest.to_string().into_bytes(),
    ));

    let target = match path {
        Some(p) => PathBuf::from(p),
        None => {
            let dir = backend.data_dir().unwrap_or_else(std::env::temp_dir);
            dir.join(format!(
                "lapis-diagnostics-cli-{}.zip",
                now.format("%Y%m%d-%H%M%S")
            ))
        }
    };
    match write_bundle_zip(&target, &files) {
        Ok(()) => {
            println!("Diagnostics bundle saved to {}", target.display());
            0
        }
        Err(err) => fail(&format!("Could not write diagnostics bundle: {err}")),
    }
}

fn fail(message: &str) -> i32 {
    eprintln!("error: {message}");
    1
}

#[cfg(test)]
mod tests {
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
        let diag_path =
            std::env::temp_dir().join(format!("lapis-cli-diag-{}.zip", std::process::id()));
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
}
