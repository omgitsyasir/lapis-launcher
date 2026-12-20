use super::*;

#[test]
fn sha256_matches_known_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"The quick brown fox jumps over the lazy dog"),
        "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592"
    );
}

#[test]
fn normalizes_and_verifies_checksums() {
    assert_eq!(
        normalize_checksum(
            "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD"
        ),
        Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned())
    );
    assert_eq!(normalize_checksum("not-a-hash"), None);
    assert!(verify_sha256(
        b"abc",
        "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    ));
    assert!(!verify_sha256(
        b"abcd",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    ));
    assert!(!verify_sha256(b"abc", ""));
}

#[test]
fn parses_sums_manifest_and_picks_asset() {
    let digest_a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let digest_b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let text = format!(
        "# comment\n{digest_a}  lapis-launcher-gpui-v1-windows-x64-setup.exe\n{digest_b} *lapis-launcher-gpui-v1-linux-x64.tar.gz\nbad line\n"
    );
    let sums = parse_sha256sums(&text);
    assert_eq!(sums.len(), 2);
    assert_eq!(
        checksum_for_asset(&sums, "lapis-launcher-gpui-v1-windows-x64-setup.exe"),
        Some(digest_a.to_owned())
    );
    assert_eq!(
        checksum_for_asset(&sums, "lapis-launcher-gpui-v1-linux-x64.tar.gz"),
        Some(digest_b.to_owned())
    );
    assert_eq!(checksum_for_asset(&sums, "missing.exe"), None);
}

#[test]
fn asset_name_strips_query_and_folders() {
    assert_eq!(
        asset_name_from_url("https://example.com/download/Setup.exe?raw=1#frag"),
        "Setup.exe"
    );
    assert_eq!(asset_name_from_url("plain-name"), "plain-name");
}
