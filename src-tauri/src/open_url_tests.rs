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
fn the_opener_takes_the_address_as_one_argument() {
    let url = "https://example.com/a?b=c&d=e";
    let (program, args) = opener(url).unwrap_or_default();
    assert!(["explorer", "open", "xdg-open"].contains(&program.as_str()));
    assert_eq!(args, vec![url.to_owned()]);
    assert!(opener("http://example.com").is_err());
}
