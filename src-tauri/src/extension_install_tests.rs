use lapis_engine::{ExtensionKind, InstalledExtension};

use super::*;

fn extension(problem: Option<&str>) -> InstalledExtension {
    InstalledExtension {
        id: "a.b".to_owned(),
        version: "1.0.0".to_owned(),
        kind: ExtensionKind::Acquisition,
        display_name: "A".to_owned(),
        enabled: false,
        is_executable: true,
        folder: String::new(),
        source_key: "folder".to_owned(),
        source: lapis_engine::ExtensionSource::Folder,
        installed_at: Default::default(),
        provides: Vec::new(),
        permissions: Vec::new(),
        problem: problem.map(str::to_owned),
    }
}

fn overview(problem: Option<&str>) -> ExtensionsOverview {
    ExtensionsOverview {
        extensions: vec![extension(problem)],
        errors: Vec::new(),
    }
}

#[test]
fn source_is_trimmed_and_blank_becomes_none() {
    let dto = InstallSourceDto {
        repo: " a/b ".to_owned(),
        tag: Some("  ".to_owned()),
        tag_prefix: Some(" p- ".to_owned()),
    };
    let options = dto.options();
    assert_eq!(dto.repo(), "a/b");
    assert_eq!(options.tag, None);
    assert_eq!(options.tag_prefix.as_deref(), Some("p-"));
    assert!(options.asset_pattern.is_none() && options.github_token.is_none());
}

#[test]
fn zip_paths_are_checked() {
    assert!(check_zip_path("C:/x/lapis-extension-windows.ZIP").is_ok());
    for bad in ["", "  ", "a.txt", "a", "a.zip.exe"] {
        let refused = check_zip_path(bad).err();
        assert_eq!(
            refused.map(|e| e.code),
            Some("extension.badArchive"),
            "{bad}"
        );
    }
}

#[test]
fn only_extensions_without_a_problem_can_be_enabled() {
    assert!(ensure_enableable(&overview(None), "a.b", true).is_ok());
    let broken = overview(Some("Its files are damaged."));
    let refused = ensure_enableable(&broken, "a.b", true).err();
    assert_eq!(refused.map(|e| e.code), Some("extension.notUsable"));
    assert!(ensure_enableable(&broken, "a.b", false).is_ok());
    assert!(ensure_enableable(&broken, "other", true).is_ok());
}

#[test]
fn a_folder_path_is_trimmed_and_must_not_be_blank() {
    assert_eq!(
        check_folder_path("  C:/ext/mine  ").ok(),
        Some(PathBuf::from("C:/ext/mine"))
    );
    for bad in ["", "   "] {
        let refused = check_folder_path(bad).err();
        assert_eq!(
            refused.map(|e| e.code),
            Some("extension.invalidManifest"),
            "{bad}"
        );
    }
}
