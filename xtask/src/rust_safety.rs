//! Scans non-test production Rust files in `crates/` for `.unwrap()` / `.expect()`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::XtaskError;

/// Verifies that no `.unwrap()` or `.expect()` calls appear in production Rust code under `crates/`.
pub fn check_no_unwrap_expect(
    repo_root: &Path,
    findings: &mut Vec<String>,
) -> Result<usize, XtaskError> {
    let mut rs_files = Vec::new();
    collect_files(&repo_root.join("crates"), &mut rs_files)?;
    let mut checked = 0usize;

    for path in rs_files {
        if is_test_path(&path) || path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        checked += 1;
        let raw = fs::read_to_string(&path).map_err(|source| XtaskError::Io {
            path: path.clone(),
            source,
        })?;
        let prod = strip_non_prod_rust(&raw);
        for (idx, line) in prod.lines().enumerate() {
            if line.contains(".unwrap(") || line.contains(".expect(") {
                let rel = path.strip_prefix(repo_root).unwrap_or(&path);
                findings.push(format!(
                    "forbidden .unwrap()/.expect() in {}:{}",
                    rel.display(),
                    idx + 1
                ));
            }
        }
    }
    Ok(checked)
}

fn is_test_path(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name == "tests.rs" || name.ends_with("_tests.rs") {
        return true;
    }
    path.components()
        .any(|c| matches!(c.as_os_str().to_str(), Some("tests")))
}

/// Collects all files recursively under `dir`.
pub fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), XtaskError> {
    let entries = fs::read_dir(dir).map_err(|source| XtaskError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| XtaskError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// Masks `#[cfg(test)]` items, line comments, and string literals while preserving line numbers.
pub fn strip_non_prod_rust(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut lines = src.lines().peekable();
    let mut skip_brace_depth: i32 = 0;
    let mut skip_next_item = false;

    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if skip_brace_depth > 0 {
            skip_brace_depth += count_char(line, '{') - count_char(line, '}');
            if skip_brace_depth < 0 {
                skip_brace_depth = 0;
            }
            out.push('\n');
            continue;
        }

        if skip_next_item {
            if trimmed.starts_with("#[") {
                out.push('\n');
                continue;
            }
            let opens = count_char(line, '{');
            let closes = count_char(line, '}');
            if opens > closes {
                skip_brace_depth = opens - closes;
            }
            skip_next_item = false;
            out.push('\n');
            continue;
        }

        if trimmed.starts_with("#[cfg(test)]") {
            let rest = trimmed.trim_start_matches("#[cfg(test)]").trim();
            if rest.is_empty() {
                skip_next_item = true;
            } else if count_char(rest, '{') > count_char(rest, '}') {
                skip_brace_depth = count_char(rest, '{') - count_char(rest, '}');
            }
            out.push('\n');
            continue;
        }

        let code_only = line.split("//").next().unwrap_or("");
        out.push_str(&blank_quoted_strings(code_only));
        if lines.peek().is_some() {
            out.push('\n');
        }
    }
    out
}

fn count_char(s: &str, target: char) -> i32 {
    s.chars().filter(|&c| c == target).count() as i32
}

fn blank_quoted_strings(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_string = false;
    let mut escaped = false;
    for ch in line.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
                out.push('"');
            }
        } else if ch == '"' {
            in_string = true;
            out.push('"');
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_cfg_test_and_strings() {
        let sample = r#"
fn prod() {
    let msg = ".unwrap()";
    // .expect("ignored")
}

#[cfg(test)]
mod tests {
    #[test]
    fn ok_in_test() {
        Some(1).unwrap();
    }
}
"#;
        let stripped = strip_non_prod_rust(sample);
        assert!(!stripped.contains(".unwrap("));
        assert!(!stripped.contains(".expect("));
    }
}
