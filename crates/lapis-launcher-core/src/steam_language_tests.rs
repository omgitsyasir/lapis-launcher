use super::*;

#[test]
fn every_steam_name_round_trips_through_its_tag() {
    for (name, tag) in STEAM_LANGUAGES {
        assert_eq!(to_bcp47(name), Some(*tag));
        assert_eq!(from_bcp47(tag), Some(*name), "{tag}");
        assert!(is_steam_language(name));
    }
    assert!(!is_steam_language("klingon"));
    assert_eq!(to_bcp47("klingon"), None);
}

#[test]
fn near_tags_land_on_the_closest_steam_language() {
    let cases = [
        ("en-US", "english"),
        ("zh-Hans", "schinese"),
        ("zh-SG", "schinese"),
        ("zh-Hant-TW", "tchinese"),
        ("zh-HK", "tchinese"),
        ("es-MX", "latam"),
        ("es-ES", "spanish"),
        ("es", "spanish"),
        ("pt-BR", "brazilian"),
        ("pt", "portuguese"),
        ("pt-AO", "portuguese"),
        ("nb", "norwegian"),
        ("nn-NO", "norwegian"),
        ("DE-at", "german"),
        ("EN", "english"),
    ];
    for (tag, steam) in cases {
        assert_eq!(from_bcp47(tag), Some(steam), "{tag}");
    }
    assert_eq!(from_bcp47("xx"), None);
    assert_eq!(from_bcp47(""), None);
}
