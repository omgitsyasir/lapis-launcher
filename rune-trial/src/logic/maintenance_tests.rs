use super::*;
use std::time::Duration;

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lapis-maint-{}-{label}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn measures_nested_dirs() {
    let dir = temp_dir("stats");
    let sub = dir.join("cache").join("images");
    let _ = std::fs::create_dir_all(&sub);
    let _ = std::fs::write(sub.join("a.img"), vec![1u8; 100]);
    let _ = std::fs::write(dir.join("b.log"), vec![2u8; 50]);
    let stats = dir_stats(&dir);
    assert_eq!(stats.bytes, 150);
    assert_eq!(stats.files, 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn prune_older_than_respects_age_window() {
    let dir = temp_dir("prune");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("old.log"), vec![0u8; 40]);
    // With a one-hour retention and "now" one hour ahead, the fresh file is old enough.
    let (freed, removed) = prune_older_than(
        &dir,
        Duration::from_secs(3600),
        SystemTime::now() + Duration::from_secs(3600),
    );
    assert_eq!(removed, 1);
    assert_eq!(freed, 40);
    let _ = std::fs::write(dir.join("fresh.log"), vec![0u8; 10]);
    let (freed2, removed2) = prune_older_than(&dir, Duration::from_secs(3600), SystemTime::now());
    assert_eq!(removed2, 0);
    assert_eq!(freed2, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn lru_eviction_enforces_cap_and_clear_removes_files() {
    let dir = temp_dir("lru");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("a.img"), vec![0u8; 100]);
    let _ = std::fs::write(dir.join("b.img"), vec![0u8; 100]);
    assert_eq!(evict_lru(&dir, 1000), 0);
    assert_eq!(dir_stats(&dir).files, 2);
    let freed = evict_lru(&dir, 0);
    assert_eq!(freed, 0);
    let freed = evict_lru(&dir, 100);
    assert_eq!(freed, 100);
    assert_eq!(dir_stats(&dir).bytes, 100);
    let cleared = clear_dir_files(&dir);
    assert_eq!(cleared, 100);
    assert_eq!(dir_stats(&dir).files, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn app_storage_breakdown_classifies_files() {
    let dir = temp_dir("breakdown");
    let _ = std::fs::create_dir_all(dir.join("logs"));
    let _ = std::fs::create_dir_all(dir.join("cache").join("images"));
    let _ = std::fs::create_dir_all(dir.join("updates"));
    let _ = std::fs::write(dir.join("library.db"), vec![0u8; 20]);
    let _ = std::fs::write(dir.join("logs").join("app.log"), vec![0u8; 10]);
    let _ = std::fs::write(
        dir.join("cache").join("images").join("x.img"),
        vec![0u8; 30],
    );
    let _ = std::fs::write(dir.join("updates").join("setup.exe"), vec![0u8; 40]);
    let _ = std::fs::write(dir.join("other.txt"), vec![0u8; 5]);
    let stats = app_storage_stats(&dir);
    assert_eq!(stats.db.bytes, 20);
    assert_eq!(stats.logs.bytes, 10);
    assert_eq!(stats.images.bytes, 30);
    assert_eq!(stats.updates.bytes, 40);
    assert_eq!(stats.other.bytes, 5);
    assert_eq!(stats.total.bytes, 105);
    let _ = std::fs::remove_dir_all(&dir);
}
