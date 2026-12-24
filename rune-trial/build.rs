//! Gives the program the Lapis icon and, in its properties, the launcher's version.

use std::path::Path;

/// The launcher's version: the one the workspace above gives its core, which the updater
/// compares with.
fn version(manifest: &str) -> Option<&str> {
    let table = manifest.split("[workspace.package]").nth(1)?;
    let line = table.lines().find(|l| l.starts_with("version"))?;
    line.split('"').nth(1)
}

fn resources(icon: &Path, version: &str) -> String {
    let plain = version.split('-').next().unwrap_or_default();
    let build = version.rsplit('.').next().filter(|_| version.contains('-'));
    let mut numbers: Vec<u16> = plain.split('.').filter_map(|n| n.parse().ok()).collect();
    numbers.resize(3, 0);
    numbers.push(build.and_then(|n| n.parse().ok()).unwrap_or(0));
    let numbers: Vec<String> = numbers.iter().map(u16::to_string).collect();
    let numbers = numbers.join(",");
    let icon = icon.display().to_string().replace('\\', "\\\\");
    format!(
        r#"1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "080904B0"
    BEGIN
      VALUE "CompanyName", "Lapis Gaming"
      VALUE "FileDescription", "Lapis Launcher"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "lapis-launcher"
      VALUE "OriginalFilename", "lapis-launcher.exe"
      VALUE "ProductName", "Lapis Launcher"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0809, 1200
  END
END
"#
    )
}

fn main() {
    let here = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let (icon, manifest) = (
        Path::new(&here).join("../icons/icon.ico"),
        Path::new(&here).join("../Cargo.toml"),
    );
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", icon.display());
    println!("cargo:rerun-if-changed={}", manifest.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let text = std::fs::read_to_string(&manifest).unwrap_or_default();
    let found = version(&text).unwrap_or("0.0.0");
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    let file = Path::new(&out).join("lapis.rc");
    // Without its resources the program still runs, so a failure here only warns.
    let made = std::fs::write(&file, resources(&icon, found)).map_err(|e| e.to_string());
    let made = made.and_then(|()| {
        embed_resource::compile(&file, embed_resource::NONE)
            .manifest_optional()
            .map_err(|e| e.to_string())
    });
    if let Err(error) = made {
        println!("cargo:warning=no icon or version in the program: {error}");
    }
}
