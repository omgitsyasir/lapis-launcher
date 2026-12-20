//! Workspace automation CLI (`cargo run -p xtask -- <subcommand>`).

mod docs_check;
mod error;
mod fetch;
mod pins;
mod rust_safety;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use error::XtaskError;
use fetch::FetchOptions;
use pins::Platform;

const USAGE: &str = "\
Usage: xtask <COMMAND> [OPTIONS]

Commands:
  fetch-extensions   Download and verify pinned bundled extensions
  docs-check         Verify dispatch surface, bundled pins, safety, and logo rules

Options for fetch-extensions:
  --dry-run                Validate bundled-extensions.json without network/writes
  --platform <windows|linux>  Override host platform asset
  --pins <path>            Override path to bundled-extensions.json
  --out <dir>              Override output directory (default: resources/extensions)
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("xtask error: {err}");
            ExitCode::FAILURE
        }
    }
}

enum Action {
    Help,
    Fetch(FetchOptions),
    DocsCheck,
}

fn run() -> Result<(), XtaskError> {
    let repo_root = repo_root()?;
    match parse_action(&repo_root, std::env::args().skip(1))? {
        Action::Help => {
            println!("{USAGE}");
            Ok(())
        }
        Action::Fetch(opts) => fetch::run(&opts),
        Action::DocsCheck => docs_check::run(&repo_root),
    }
}

fn parse_action(
    repo_root: &Path,
    mut args: impl Iterator<Item = String>,
) -> Result<Action, XtaskError> {
    let Some(cmd) = args.next() else {
        println!("{USAGE}");
        return Err(XtaskError::Usage("missing subcommand".to_owned()));
    };

    match cmd.as_str() {
        "-h" | "--help" => Ok(Action::Help),
        "fetch-extensions" => parse_fetch_args(repo_root, args),
        "docs-check" => {
            if let Some(extra) = args.next() {
                return Err(XtaskError::Usage(format!(
                    "unexpected argument '{extra}' for docs-check"
                )));
            }
            Ok(Action::DocsCheck)
        }
        other => Err(XtaskError::Usage(format!(
            "unknown subcommand '{other}'\n\n{USAGE}"
        ))),
    }
}

fn repo_root() -> Result<PathBuf, XtaskError> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| XtaskError::Usage("failed to locate workspace root".to_owned()))
}

fn parse_fetch_args(
    repo_root: &Path,
    mut args: impl Iterator<Item = String>,
) -> Result<Action, XtaskError> {
    let mut opts = FetchOptions::with_defaults(repo_root)?;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dry-run" => opts.dry_run = true,
            "--platform" => {
                let val = next_value("--platform", &mut args)?;
                opts.platform = Platform::parse(&val)?;
            }
            "--pins" => {
                let val = next_value("--pins", &mut args)?;
                opts.pins_path = resolve_path(repo_root, &val);
            }
            "--out" => {
                let val = next_value("--out", &mut args)?;
                opts.out_dir = resolve_path(repo_root, &val);
            }
            "-h" | "--help" => return Ok(Action::Help),
            other => {
                return Err(XtaskError::Usage(format!(
                    "unknown option '{other}' for fetch-extensions"
                )));
            }
        }
    }
    Ok(Action::Fetch(opts))
}

fn next_value(flag: &str, args: &mut impl Iterator<Item = String>) -> Result<String, XtaskError> {
    args.next()
        .ok_or_else(|| XtaskError::Usage(format!("{flag} requires a value")))
}

fn resolve_path(repo_root: &Path, raw: &str) -> PathBuf {
    let p = PathBuf::from(raw);
    if p.is_absolute() {
        p
    } else {
        repo_root.join(p)
    }
}
