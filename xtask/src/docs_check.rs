//! `xtask docs-check` subcommand: verifies backend dispatch, bundled pins, safety, and logo rules.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::error::XtaskError;
use crate::pins::load_and_validate_pins;
use crate::rust_safety::{check_no_unwrap_expect, collect_files};

/// Runs all repository consistency checks.
pub fn run(repo_root: &Path) -> Result<(), XtaskError> {
    let mut findings = Vec::new();

    let dispatch_count = check_dispatch(repo_root, &mut findings)?;
    let pin_count = check_bundled_extensions(repo_root, &mut findings)?;
    let checked_files = check_no_unwrap_expect(repo_root, &mut findings)?;
    check_no_legacy_logo(repo_root, &mut findings)?;

    if !findings.is_empty() {
        let joined = findings
            .into_iter()
            .map(|f| format!("- {f}"))
            .collect::<Vec<_>>()
            .join("\n");
        return Err(XtaskError::Validation(joined));
    }

    println!(
        "docs-check ok: {dispatch_count} dispatch fn(s), {pin_count} bundled extension(s), \
         {checked_files} production Rust file(s) clean, 0 legacy logo references."
    );
    Ok(())
}

fn check_dispatch(repo_root: &Path, findings: &mut Vec<String>) -> Result<usize, XtaskError> {
    let dispatch_path = repo_root.join("crates/lapis-launcher-core/src/backend/dispatch.rs");
    let src = read_text(&dispatch_path)?;
    let names = extract_dispatch_fns(&src);

    if names.is_empty() {
        findings.push(format!(
            "no dispatched functions found in {}",
            dispatch_path.display()
        ));
        return Ok(0);
    }

    let mut seen = HashSet::new();
    for name in &names {
        if !seen.insert(name.as_str()) {
            findings.push(format!("duplicate dispatch fn `{name}` in dispatch.rs"));
        }
    }

    let live_src = read_dir_rs(&repo_root.join("crates/lapis-launcher-core/src/live"))?;
    let mock_src = read_dir_rs(&repo_root.join("crates/lapis-launcher-core/src/mock"))?;
    for name in &seen {
        if !contains_fn_impl(&live_src, name) {
            findings.push(format!("dispatch fn `{name}` missing in live backend"));
        }
        if !contains_fn_impl(&mock_src, name) {
            findings.push(format!("dispatch fn `{name}` missing in mock backend"));
        }
    }

    Ok(seen.len())
}

fn extract_dispatch_fns(src: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_macro_def = false;
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("macro_rules! dispatch") {
            in_macro_def = true;
        }
        if in_macro_def {
            if trimmed == "}" {
                in_macro_def = false;
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("fn ")
            && let Some((name, _)) = rest.split_once("(&self")
            && is_ident(name.trim())
        {
            names.push(name.trim().to_owned());
        } else if let Some(rest) = trimmed.strip_prefix("pub async fn ")
            && let Some((name, _)) = rest.split_once('(')
            && is_ident(name.trim())
        {
            names.push(name.trim().to_owned());
        }
    }
    names
}

fn contains_fn_impl(haystack: &str, fn_name: &str) -> bool {
    let async_sig = format!("pub async fn {fn_name}(");
    let sync_sig = format!("pub fn {fn_name}(");
    haystack.contains(&async_sig) || haystack.contains(&sync_sig)
}

fn is_ident(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn check_bundled_extensions(
    repo_root: &Path,
    findings: &mut Vec<String>,
) -> Result<usize, XtaskError> {
    let pins_path = repo_root.join("bundled-extensions.json");
    let pins = load_and_validate_pins(&pins_path)?;

    let doc_path = repo_root.join("docs/reference/bundled-extensions.md");
    if !doc_path.is_file() {
        findings.push(format!("missing {}", doc_path.display()));
        return Ok(pins.len());
    }
    let doc = read_text(&doc_path)?;
    for pin in &pins {
        if !doc.contains(&pin.id) {
            findings.push(format!(
                "bundled extension `{}` not referenced in {}",
                pin.id,
                doc_path.display()
            ));
        }
    }
    Ok(pins.len())
}

fn check_no_legacy_logo(repo_root: &Path, findings: &mut Vec<String>) -> Result<(), XtaskError> {
    if !repo_root.join("icons/lapis-gem.svg").is_file() {
        findings.push("missing icons/lapis-gem.svg".to_owned());
    }

    let legacy_logo = ["lapis", ".svg"].concat();
    let dirs = ["crates", "icons", "docs", "xtask", ".github"];
    let files = [
        "README.md",
        "CLAUDE.md",
        "justfile",
        "Cargo.toml",
        "bundled-extensions.json",
    ];

    let mut targets = Vec::new();
    for d in dirs {
        let p = repo_root.join(d);
        if p.exists() {
            collect_files(&p, &mut targets)?;
        }
    }
    for f in files {
        let p = repo_root.join(f);
        if p.is_file() {
            targets.push(p);
        }
    }

    for path in targets {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        if text.contains(&legacy_logo) {
            let rel = path.strip_prefix(repo_root).unwrap_or(&path);
            findings.push(format!(
                "legacy logo reference '{}' found in {}",
                legacy_logo,
                rel.display()
            ));
        }
    }
    Ok(())
}

fn read_dir_rs(dir: &Path) -> Result<String, XtaskError> {
    let mut files = Vec::new();
    collect_files(dir, &mut files)?;
    let mut combined = String::new();
    for file in files {
        if file.extension().and_then(|e| e.to_str()) == Some("rs") {
            combined.push_str(&read_text(&file)?);
            combined.push('\n');
        }
    }
    Ok(combined)
}

fn read_text(path: &Path) -> Result<String, XtaskError> {
    fs::read_to_string(path).map_err(|source| XtaskError::Io {
        path: path.to_path_buf(),
        source,
    })
}
