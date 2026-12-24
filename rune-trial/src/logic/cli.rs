//! Headless CLI companion flags alongside the GUI (`--install`, `--launch`, `--export-library`,
//! `--diagnostics`, `--help`). Exit codes: 0 ok, 1 operation failed, 2 usage error.

use std::path::PathBuf;

use chrono::Utc;
use lapis_engine::LaunchRequestDto;
use lapis_launcher_core::Backend;
use lapis_launcher_core::automation;
use lapis_launcher_core::updates::CURRENT_VERSION;

use crate::engine::source;
use crate::logic::diagnostics::redact;
use crate::logic::diagnostics_export::{crash_reports, manifest, write_bundle_zip};
use crate::logic::maintenance;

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
    // Without this a command would run on an empty library and call it a success.
    if let Ok(status) = backend.get_engine_status().await
        && let Some(error) = &status.error
    {
        return fail(&crate::engine::why(error));
    }
    let code = match command {
        CliCommand::Help => {
            print!("{USAGE}");
            0
        }
        CliCommand::Version => {
            println!("lapis-launcher {}", CURRENT_VERSION);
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
    match source::install(backend, game.id).await {
        Ok(Some(job)) => {
            println!(
                "Queued install for {} ({}) · job {}",
                game.title, game.canonical_id, job.id
            );
            0
        }
        Ok(None) => fail(source::NO_SERVER),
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
        format!("Version: {}", CURRENT_VERSION),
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
        files.extend(crash_reports(&maintenance::crash_logs_dir(&dir)));
    }
    files.push(manifest(&files, now));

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
#[path = "cli_tests.rs"]
mod tests;
