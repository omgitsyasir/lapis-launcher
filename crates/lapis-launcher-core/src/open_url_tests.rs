use super::*;

fn code(url: &str) -> Option<&'static str> {
    check_url(url).err().map(|e| e.code)
}

#[test]
fn https_addresses_pass() {
    assert_eq!(
        code("https://accounts.example.com/o/oauth2?x=1&y=%20"),
        None
    );
    assert_eq!(code("HTTPS://example.com"), None);
}

#[test]
fn anything_else_is_url_invalid() {
    for url in [
        "",
        "https://",
        "http://example.com",
        "file:///C:/Windows/notepad.exe",
        "javascript:alert(1)",
        "calc.exe",
        "ftp://example.com",
        "https://exa mple.com",
        "https://example.com/\"x",
        "https://example.com/'x",
        "https://example.com/`x",
        "https://example.com/\nx",
        "https://example.com/\tx",
        "https://example.com/\0",
        " https://example.com",
        "https://example.com ",
        "éhttps://example.com",
    ] {
        assert_eq!(code(url), Some("url.invalid"), "{url:?}");
    }
}

#[test]
fn the_length_limit_is_4096_bytes() {
    let long = |n: usize| format!("https://e.com/{}", "a".repeat(n - "https://e.com/".len()));
    assert_eq!(code(&long(MAX_URL_BYTES)), None);
    assert_eq!(code(&long(MAX_URL_BYTES + 1)), Some("url.invalid"));
}

#[test]
fn oauth_urls_with_ampersands_use_the_expected_os_opener() {
    let oauth_url = "https://accounts.google.com/o/oauth2/v2/auth?client_id=abc&redirect_uri=http%3A%2F%2F127.0.0.1&response_type=code&scope=drive.appdata";
    let (program, args) = opener(oauth_url).unwrap_or_default();
    if cfg!(target_os = "windows") {
        assert_eq!(program, "rundll32.exe");
        assert_eq!(
            args,
            vec![
                "url.dll,FileProtocolHandler".to_owned(),
                oauth_url.to_owned(),
            ]
        );
    } else if cfg!(target_os = "macos") {
        assert_eq!(program, "open");
        assert_eq!(args, vec![oauth_url.to_owned()]);
    } else {
        assert_eq!(program, "xdg-open");
        assert_eq!(args, vec![oauth_url.to_owned()]);
    }
    assert_eq!(
        opener("http://example.com").err().map(|e| e.code),
        Some("url.invalid")
    );
}
