use lapis_engine::{ApprovalState, ExtensionKind, InstalledExtension};

use super::*;

fn extension(approval: ApprovalState) -> InstalledExtension {
    InstalledExtension {
        id: "a.b".to_owned(),
        version: "1.0.0".to_owned(),
        kind: ExtensionKind::Acquisition,
        display_name: "A".to_owned(),
        enabled: false,
        is_executable: true,
        folder: String::new(),
        source_key: "folder".to_owned(),
        publisher_key: None,
        installed_at: Default::default(),
        provides: Vec::new(),
        permissions: Vec::new(),
        approval,
        problem: None,
    }
}

fn overview(approval: ApprovalState) -> ExtensionsOverview {
    ExtensionsOverview {
        extensions: vec![extension(approval)],
        errors: Vec::new(),
        publishers: Vec::new(),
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
fn only_approved_builds_can_be_enabled() {
    for (state, ok) in [
        (ApprovalState::Approved, true),
        (ApprovalState::NotRequired, true),
        (ApprovalState::Needed, false),
        (ApprovalState::Changed, false),
        (ApprovalState::Refused, false),
    ] {
        let result = ensure_enableable(&overview(state), "a.b", true);
        assert_eq!(result.is_ok(), ok, "{state:?}");
        assert!(ensure_enableable(&overview(state), "a.b", false).is_ok());
    }
    assert!(ensure_enableable(&overview(ApprovalState::Needed), "other", true).is_ok());
}

#[test]
fn bad_keys_have_no_fingerprint() {
    assert_eq!(fingerprint("nope"), None);
}
