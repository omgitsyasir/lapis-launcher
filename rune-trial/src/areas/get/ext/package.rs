//! What a package says about itself, read before it is installed.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Deserialize;

const NAME: &str = "lapis-extension.json";
/// Far more than any manifest needs.
const LIMIT: u64 = 4 << 20;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Manifest {
    pub id: String,
    pub version: String,
    pub kind: String,
    pub display_name: String,
    pub permissions: Vec<String>,
    pub provides: Vec<String>,
    pub entry_points: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Package {
    Zip(PathBuf),
    Folder(PathBuf),
}

impl Package {
    pub fn path(&self) -> &Path {
        match self {
            Package::Zip(path) | Package::Folder(path) => path,
        }
    }
}

fn text(mut source: impl Read) -> Result<String, String> {
    let mut text = String::new();
    let read = source.by_ref().take(LIMIT).read_to_string(&mut text);
    read.map_err(|e| format!("Its manifest cannot be read: {e}."))?;
    Ok(text)
}

/// Reads the manifest of a package. Touches the disk.
pub fn open(path: &Path) -> Result<(Package, Manifest), String> {
    let none = "This is no Lapis extension: it has no lapis-extension.json.";
    let (package, words) = if path.is_dir() {
        let file = File::open(path.join(NAME)).map_err(|_| none)?;
        (Package::Folder(path.to_path_buf()), text(file)?)
    } else if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
    {
        let file = File::open(path).map_err(|e| format!("It cannot be opened: {e}."))?;
        let archive = zip::ZipArchive::new(std::io::BufReader::new(file));
        let mut archive = archive.map_err(|e| format!("This zip is damaged: {e}."))?;
        let entry = archive.by_name(NAME).map_err(|_| none)?;
        (Package::Zip(path.to_path_buf()), text(entry)?)
    } else {
        return Err("Choose an extension's .zip file or its folder.".into());
    };
    let manifest: Manifest =
        serde_json::from_str(&words).map_err(|e| format!("Its manifest is damaged: {e}."))?;
    if manifest.id.is_empty() {
        return Err("Its manifest is damaged: it has no id.".into());
    }
    Ok((package, manifest))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    const WORDS: &str = r#"{ "id": "x", "displayName": "X", "kind": "Service",
        "permissions": ["network"], "schemaVersion": 2 }"#;

    #[test]
    fn folders_and_zips_say_what_they_ask_for() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(NAME), WORDS).unwrap();
        let (package, manifest) = open(dir.path()).unwrap();
        assert_eq!(package, Package::Folder(dir.path().into()));
        assert_eq!(manifest.permissions, ["network"]);

        let path = dir.path().join("x.zip");
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        zip.start_file(NAME, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(WORDS.as_bytes()).unwrap();
        zip.finish().unwrap();
        let (package, same) = open(&path).unwrap();
        assert_eq!(package, Package::Zip(path));
        assert_eq!(same, manifest);
    }

    #[test]
    fn anything_else_is_refused_in_words() {
        let dir = tempfile::tempdir().unwrap();
        assert!(open(dir.path()).unwrap_err().contains("no Lapis extension"));
        let bad = dir.path().join("bad.zip");
        std::fs::write(&bad, "x").unwrap();
        assert!(open(&bad).unwrap_err().contains("damaged"));
        assert!(open(&dir.path().join("x.txt")).is_err());
    }
}
