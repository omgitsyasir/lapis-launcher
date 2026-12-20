//! `xtask fetch-extensions` subcommand: validates pins and downloads/verifies zips.

use std::collections::HashSet;
use std::fs;
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::time::Duration;

use zip::ZipArchive;

use crate::error::XtaskError;
use crate::pins::{Pin, Platform, load_and_validate_pins, release_zip_url};

const MAX_ZIP_BYTES: u64 = 128 * 1024 * 1024;

/// CLI options for `fetch-extensions`.
#[derive(Debug, Clone)]
pub struct FetchOptions {
    pub dry_run: bool,
    pub platform: Platform,
    pub pins_path: PathBuf,
    pub out_dir: PathBuf,
}

impl FetchOptions {
    /// Builds default options rooted at `repo_root`.
    pub fn with_defaults(repo_root: &Path) -> Result<Self, XtaskError> {
        Ok(Self {
            dry_run: false,
            platform: Platform::current()?,
            pins_path: repo_root.join("bundled-extensions.json"),
            out_dir: repo_root.join("resources").join("extensions"),
        })
    }
}

/// Runs `fetch-extensions`.
pub fn run(opts: &FetchOptions) -> Result<(), XtaskError> {
    let pins = load_and_validate_pins(&opts.pins_path)?;
    if opts.dry_run {
        println!(
            "fetch-extensions dry-run: {} pin(s) valid in {}",
            pins.len(),
            opts.pins_path.display()
        );
        for pin in &pins {
            let url = release_zip_url(pin, opts.platform);
            let dest = opts.out_dir.join(format!("{}.zip", pin.id));
            println!("  {} @ {} -> {} ({})", pin.id, pin.tag, url, dest.display());
        }
        return Ok(());
    }

    install_crypto_provider();
    fs::create_dir_all(&opts.out_dir).map_err(|source| XtaskError::Io {
        path: opts.out_dir.clone(),
        source,
    })?;

    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let github_token = std::env::var("GITHUB_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());

    let mut failures = Vec::new();
    for pin in &pins {
        match fetch_one(
            &agent,
            github_token.as_deref(),
            pin,
            opts.platform,
            &opts.out_dir,
        ) {
            Ok(msg) => println!("{} @ {}: {msg}", pin.id, pin.tag),
            Err(err) => {
                eprintln!("{} @ {}: FAILED ({err})", pin.id, pin.tag);
                failures.push(format!("{}: {err}", pin.id));
            }
        }
    }

    remove_stale_zips(&opts.out_dir, &pins)?;

    if !failures.is_empty() {
        return Err(XtaskError::Validation(format!(
            "{} of {} extension(s) failed:\n- {}",
            failures.len(),
            pins.len(),
            failures.join("\n- ")
        )));
    }
    Ok(())
}

#[allow(deprecated)]
fn install_crypto_provider() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

fn fetch_one(
    agent: &ureq::Agent,
    github_token: Option<&str>,
    pin: &Pin,
    platform: Platform,
    out_dir: &Path,
) -> Result<String, XtaskError> {
    let url = release_zip_url(pin, platform);
    let mut req = agent.get(&url).header("User-Agent", "lapis-xtask");
    if let Some(token) = github_token
        && url.starts_with("https://github.com/")
    {
        req = req.header("Authorization", &format!("Bearer {token}"));
    }

    let mut response = req.call().map_err(|err| XtaskError::Http {
        url: url.clone(),
        message: err.to_string(),
    })?;
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_ZIP_BYTES)
        .read_to_vec()
        .map_err(|err| XtaskError::Http {
            url,
            message: err.to_string(),
        })?;

    verify_zip_bytes(&pin.id, &bytes)?;

    let target = out_dir.join(format!("{}.zip", pin.id));
    let part = out_dir.join(format!("{}.zip.part", pin.id));
    fs::write(&part, &bytes).map_err(|source| XtaskError::Io {
        path: part.clone(),
        source,
    })?;
    fs::rename(&part, &target).map_err(|source| {
        let _ = fs::remove_file(&part);
        XtaskError::Io {
            path: target,
            source,
        }
    })?;

    let mb = bytes.len() as f64 / (1024.0 * 1024.0);
    Ok(format!("downloaded and verified ({mb:.2} MB)"))
}

/// Verifies that `bytes` is a non-empty, uncorrupted ZIP archive.
pub fn verify_zip_bytes(name: &str, bytes: &[u8]) -> Result<(), XtaskError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|err| XtaskError::Zip {
        name: name.to_owned(),
        message: err.to_string(),
    })?;
    if archive.is_empty() {
        return Err(XtaskError::Zip {
            name: name.to_owned(),
            message: "archive contains zero entries".to_owned(),
        });
    }
    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx).map_err(|err| XtaskError::Zip {
            name: name.to_owned(),
            message: err.to_string(),
        })?;
        io::copy(&mut entry, &mut io::sink()).map_err(|err| XtaskError::Zip {
            name: name.to_owned(),
            message: format!("entry '{}' failed integrity read: {err}", entry.name()),
        })?;
    }
    Ok(())
}

fn remove_stale_zips(out_dir: &Path, pins: &[Pin]) -> Result<(), XtaskError> {
    let keep: HashSet<String> = pins.iter().map(|p| format!("{}.zip", p.id)).collect();
    let entries = fs::read_dir(out_dir).map_err(|source| XtaskError::Io {
        path: out_dir.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| XtaskError::Io {
            path: out_dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.ends_with(".zip") && !keep.contains(name) {
            fs::remove_file(&path).map_err(|source| XtaskError::Io {
                path: path.clone(),
                source,
            })?;
            println!("removed stale {name}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    #[test]
    fn verifies_valid_zip_and_rejects_garbage() -> Result<(), Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut buf));
            writer.start_file("manifest.json", SimpleFileOptions::default())?;
            writer.write_all(br#"{"id":"test"}"#)?;
            writer.finish()?;
        }
        verify_zip_bytes("test", &buf)?;

        let Err(err) = verify_zip_bytes("bad", b"not a zip") else {
            panic!("expected garbage bytes to fail ZIP verification");
        };
        assert!(err.to_string().contains("ZIP verification failed"));
        Ok(())
    }
}
