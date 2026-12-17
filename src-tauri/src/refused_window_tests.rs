use super::*;

fn one_window() -> Config {
    let mut config = Config::default();
    config.app.windows.push(WindowConfig::default());
    config
}

#[test]
fn a_refused_start_takes_the_window_and_moves_its_profile_to_temp() {
    let mut config = one_window();
    let refused = RefusedWindows::from(
        &mut config,
        Some("scratch".into()),
        false,
        Path::new("temp"),
    );
    assert_eq!(refused.windows.len(), 1);
    assert!(config.app.windows.iter().all(|w| !w.create));
    assert_eq!(refused.profile, Path::new("temp").join(PROFILE_DIR));
}

#[test]
fn a_normal_start_leaves_the_windows_to_tauri() {
    for (requested, honour) in [(None, false), (Some("scratch".into()), true)] {
        let mut config = one_window();
        let kept = RefusedWindows::from(&mut config, requested, honour, Path::new("temp"));
        assert!(kept.windows.is_empty());
        assert!(config.app.windows.iter().all(|w| w.create));
    }
}
