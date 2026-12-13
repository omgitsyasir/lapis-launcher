//! A temp data folder, a throwaway signing key, signed zips packed in the test and a fake
//! release source. Nothing here touches the network or the real Lapis data folder.
#![allow(dead_code)]

use std::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};

use chrono::{DateTime, Utc};
use lapis_engine::{
    EngineConfig, ExtensionError, LapisEngine, Release, ReleaseAsset, ReleaseSource, ReleaseToken,
    RepoRef,
};
use lapis_extpack::args::PackRequest;
use lapis_extpack::{key, pack, Platform};
use uuid::Uuid;

pub type Test = Result<(), Box<dyn Error>>;

pub const EXT_ID: &str = "test.ext";
pub const PROVIDES: &str = "acquisition:test";

/// A fresh folder under the temp directory, removed on drop.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-ext-install-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    pub fn data(&self) -> PathBuf {
        self.0.join("data")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The public key and fingerprint of the throwaway key, made once per test process. Its seed
/// goes into `LAPIS_SIGNING_KEY` here and nowhere else.
pub fn test_key() -> Result<&'static (String, String), Box<dyn Error>> {
    static KEY: OnceLock<Result<(String, String), String>> = OnceLock::new();
    static GUARD: Mutex<()> = Mutex::new(());
    let _guard = GUARD.lock().map_err(|_| "key lock poisoned")?;
    KEY.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("lapis-ext-key-{}", Uuid::new_v4()));
        let made = (|| -> Result<(String, String), Box<dyn Error>> {
            std::fs::create_dir_all(&dir)?;
            let file = dir.join("seed");
            let generated = key::generate(&file)?;
            let seed = std::fs::read_to_string(&file)?;
            std::env::set_var(key::SEED_VARIABLE, seed.trim());
            Ok((generated.public_key, generated.fingerprint))
        })();
        let _ = std::fs::remove_dir_all(&dir);
        made.map_err(|e| e.to_string())
    })
    .as_ref()
    .map_err(|e| e.clone().into())
}

fn platform() -> Platform {
    if cfg!(windows) {
        Platform::Windows
    } else if cfg!(target_os = "macos") {
        Platform::Macos
    } else {
        Platform::Linux
    }
}

/// A signed `lapis-extension-<platform>.zip` for [`EXT_ID`] at `version`.
pub fn pack_zip(version: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let template = serde_json::json!({
        "schemaVersion": 1,
        "id": EXT_ID,
        "version": "0.0.1",
        "kind": "Acquisition",
        "displayName": "Test extension",
        "entryPoints": ["bin/sidecar"],
        "platforms": [platform().name()],
        "provides": [PROVIDES],
    });
    let script = format!("#!/bin/sh\necho {version}\n");
    pack_files(version, &template, &[("bin/sidecar", script.as_bytes())])
}

pub const EMU_ID: &str = "test.emu";

/// A signed Overlay pack that replaces `steam_api64.dll` and provides `overlay:steam-emulator`.
pub fn pack_emulator_zip() -> Result<Vec<u8>, Box<dyn Error>> {
    let template = serde_json::json!({
        "schemaVersion": 1,
        "id": EMU_ID,
        "version": "0.0.1",
        "kind": "Overlay",
        "displayName": "Test emulator",
        "platforms": [platform().name()],
        "provides": ["overlay:steam-emulator"],
        "permissions": ["gameFiles"],
        "overlay": {"replace": [{"target": "steam_api64.dll", "source": "bin/steam_api64.dll"}]},
    });
    pack_files("1.0.0", &template, &[("bin/steam_api64.dll", b"emulator")])
}

fn pack_files(
    version: &str,
    template: &serde_json::Value,
    files: &[(&str, &[u8])],
) -> Result<Vec<u8>, Box<dyn Error>> {
    test_key()?;
    let work = Scratch::new()?;
    let root = work.0.join("staging");
    for (path, bytes) in files {
        let file = root.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, bytes)?;
    }
    let manifest = work.0.join("template.json");
    std::fs::write(&manifest, template.to_string())?;
    let packed = pack::pack(&PackRequest {
        manifest,
        platform: platform(),
        root,
        out: work.0.join("out"),
        version: Some(version.to_owned()),
    })?;
    Ok(std::fs::read(packed.zip)?)
}

/// Installs the emulator pack, trusts its signer and approves it; `enabled` also turns it on.
pub async fn install_emulator(
    engine: &LapisEngine,
    scratch: &Scratch,
    enabled: bool,
) -> Result<(), Box<dyn Error>> {
    let zip = write_zip(&scratch.0, "emulator.zip", &pack_emulator_zip()?)?;
    let installed = engine.install_extension_file(&zip).await?;
    let key = installed.publisher_key.ok_or("no publisher key")?;
    engine.trust_publisher(&key, "Test publisher").await?;
    engine.approve(EMU_ID, &installed.version).await?;
    engine.set_enabled(EMU_ID, enabled).await?;
    Ok(())
}

#[derive(Debug)]
struct Entry {
    tag: String,
    published_at: DateTime<Utc>,
    bytes: Vec<u8>,
}

/// In-memory releases; every repository serves the same ones.
#[derive(Debug, Default)]
pub struct FakeReleases(Mutex<Vec<Entry>>);

impl FakeReleases {
    /// Adds a release published after the ones already there.
    pub fn publish(&self, tag: &str, bytes: Vec<u8>) -> Result<(), Box<dyn Error>> {
        let mut all = self.0.lock().map_err(|_| "releases poisoned")?;
        let published_at =
            DateTime::<Utc>::UNIX_EPOCH + chrono::Duration::days(all.len() as i64 + 1);
        all.push(Entry {
            tag: tag.to_owned(),
            published_at,
            bytes,
        });
        Ok(())
    }

    fn release(entry: &Entry) -> Release {
        Release {
            tag: entry.tag.clone(),
            draft: false,
            prerelease: false,
            published_at: entry.published_at,
            assets: vec![ReleaseAsset {
                name: format!("lapis-extension-{}.zip", platform().name()),
                size: entry.bytes.len() as u64,
                api_url: format!("fake://{}", entry.tag),
                browser_url: format!("fake://{}", entry.tag),
            }],
        }
    }

    fn all(&self) -> Result<Vec<Release>, ExtensionError> {
        let all = self.0.lock().map_err(|_| poisoned())?;
        Ok(all.iter().map(Self::release).collect())
    }
}

fn poisoned() -> ExtensionError {
    ExtensionError::DownloadFailed("the fake source is poisoned".to_owned())
}

impl ReleaseSource for FakeReleases {
    fn list(&self, _: &RepoRef, _: Option<&ReleaseToken>) -> Result<Vec<Release>, ExtensionError> {
        self.all()
    }

    fn by_tag(
        &self,
        _: &RepoRef,
        tag: &str,
        _: Option<&ReleaseToken>,
    ) -> Result<Release, ExtensionError> {
        let found = self.all()?.into_iter().find(|r| r.tag == tag);
        found.ok_or_else(|| ExtensionError::DownloadFailed(format!("no release {tag}")))
    }

    fn download(
        &self,
        asset: &ReleaseAsset,
        _: Option<&ReleaseToken>,
        writer: &mut dyn Write,
        _: &AtomicBool,
    ) -> Result<(), ExtensionError> {
        let all = self.0.lock().map_err(|_| poisoned())?;
        let entry = all
            .iter()
            .find(|e| format!("fake://{}", e.tag) == asset.api_url)
            .ok_or_else(|| ExtensionError::DownloadFailed("no such asset".to_owned()))?;
        Ok(writer.write_all(&entry.bytes)?)
    }
}

/// An engine over a temp data folder with `releases` as its only source.
pub async fn open(
    scratch: &Scratch,
    releases: &Arc<FakeReleases>,
) -> Result<LapisEngine, Box<dyn Error>> {
    let mut config = EngineConfig::new(scratch.data());
    config.ipc = false;
    config.release_source = releases.clone();
    let (engine, _) = LapisEngine::open(config).await?;
    Ok(engine)
}

pub fn write_zip(dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, Box<dyn Error>> {
    let path = dir.join(name);
    std::fs::write(&path, bytes)?;
    Ok(path)
}

pub mod p2p;
