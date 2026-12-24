//! Storage growth stats, safe retention pruning, and LRU eviction for app-managed folders.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Recursive size/file count for a folder.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DirStats {
    pub bytes: u64,
    pub files: usize,
}

impl DirStats {
    pub fn add(&mut self, other: DirStats) {
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.files = self.files.saturating_add(other.files);
    }
}

/// One file entry used for age pruning and LRU eviction.
#[derive(Debug, Clone)]
struct FileEntry {
    path: PathBuf,
    bytes: u64,
    modified: SystemTime,
    accessed: SystemTime,
}

fn collect_entries(dir: &Path, out: &mut Vec<FileEntry>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            collect_entries(&path, out);
        } else if meta.is_file() {
            let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            let accessed = meta.accessed().unwrap_or(modified);
            out.push(FileEntry {
                path,
                bytes: meta.len(),
                modified,
                accessed,
            });
        }
    }
}

/// Measures total bytes and file count under `dir` (missing folders report zero).
#[allow(dead_code)]
pub fn dir_stats(dir: &Path) -> DirStats {
    let mut entries = Vec::new();
    collect_entries(dir, &mut entries);
    DirStats {
        bytes: entries.iter().map(|e| e.bytes).sum(),
        files: entries.len(),
    }
}

/// Deletes files under `dir` whose modified time is older than `max_age` relative to `now`.
/// Returns `(freed_bytes, removed_files)`. Directories are never removed.
pub fn prune_older_than(dir: &Path, max_age: Duration, now: SystemTime) -> (u64, u32) {
    let cutoff = now.checked_sub(max_age).unwrap_or(SystemTime::UNIX_EPOCH);
    let mut entries = Vec::new();
    collect_entries(dir, &mut entries);
    let mut freed = 0u64;
    let mut removed = 0u32;
    for entry in entries {
        if entry.modified < cutoff && std::fs::remove_file(&entry.path).is_ok() {
            freed = freed.saturating_add(entry.bytes);
            removed = removed.saturating_add(1);
        }
    }
    (freed, removed)
}

/// Evicts least-recently-used files under `dir` until total size is `<= cap_bytes`.
/// Returns bytes freed. A `cap_bytes` of 0 disables the cap.
pub fn evict_lru(dir: &Path, cap_bytes: u64) -> u64 {
    if cap_bytes == 0 {
        return 0;
    }
    let mut entries = Vec::new();
    collect_entries(dir, &mut entries);
    let mut total: u64 = entries.iter().map(|e| e.bytes).sum();
    if total <= cap_bytes {
        return 0;
    }
    // Oldest access first; ties broken by modified time then path for determinism.
    entries.sort_by(|a, b| {
        a.accessed
            .cmp(&b.accessed)
            .then_with(|| a.modified.cmp(&b.modified))
            .then_with(|| a.path.cmp(&b.path))
    });
    let mut freed = 0u64;
    for entry in entries {
        if total <= cap_bytes {
            break;
        }
        if std::fs::remove_file(&entry.path).is_ok() {
            total = total.saturating_sub(entry.bytes);
            freed = freed.saturating_add(entry.bytes);
        }
    }
    freed
}

/// Removes all files under `dir`, returning bytes freed. Keeps directories in place.
pub fn clear_dir_files(dir: &Path) -> u64 {
    let mut entries = Vec::new();
    collect_entries(dir, &mut entries);
    let mut freed = 0u64;
    for entry in entries {
        if std::fs::remove_file(&entry.path).is_ok() {
            freed = freed.saturating_add(entry.bytes);
        }
    }
    freed
}

/// Breakdown of app-managed storage inside the launcher data folder.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AppStorageStats {
    pub db: DirStats,
    pub logs: DirStats,
    pub images: DirStats,
    pub updates: DirStats,
    pub other: DirStats,
    pub total: DirStats,
}

fn is_db_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    name.ends_with(".db")
        || name.ends_with(".sqlite")
        || name.ends_with(".sqlite3")
        || name.ends_with(".db-wal")
        || name.ends_with(".db-shm")
        || name.ends_with(".sqlite-wal")
        || name.ends_with(".sqlite-shm")
        || name.ends_with(".sqlite3-wal")
        || name.ends_with(".sqlite3-shm")
}

fn is_log_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("log"))
}

/// Measures database, log, image-cache, update-staging, and other app-managed files under
/// `data_dir`. Only root files plus `logs/`, `cache/`, and `updates/` are walked so installed
/// game folders are never traversed on render.
pub fn app_storage_stats(data_dir: &Path) -> AppStorageStats {
    let logs_dir = data_dir.join("logs");
    let cache_dir = data_dir.join("cache");
    let images_dir = cache_dir.join("images");
    let updates_dir = data_dir.join("updates");
    let mut stats = AppStorageStats::default();
    let mut classify = |entry: &FileEntry, in_cache_or_logs: bool| {
        let stat = DirStats {
            bytes: entry.bytes,
            files: 1,
        };
        stats.total.add(stat);
        if entry.path.starts_with(&logs_dir) {
            stats.logs.add(stat);
        } else if entry.path.starts_with(&images_dir) {
            stats.images.add(stat);
        } else if in_cache_or_logs && entry.path.starts_with(&cache_dir) {
            stats.other.add(stat);
        } else if entry.path.starts_with(&updates_dir) {
            stats.updates.add(stat);
        } else if is_db_file(&entry.path) {
            stats.db.add(stat);
        } else if is_log_file(&entry.path) {
            stats.logs.add(stat);
        } else {
            stats.other.add(stat);
        }
    };
    for dir in [&logs_dir, &cache_dir, &updates_dir] {
        let mut entries = Vec::new();
        collect_entries(dir, &mut entries);
        for entry in &entries {
            classify(entry, true);
        }
    }
    if let Ok(read) = std::fs::read_dir(data_dir) {
        for entry in read.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            let accessed = meta.accessed().unwrap_or(modified);
            classify(
                &FileEntry {
                    path: entry.path(),
                    bytes: meta.len(),
                    modified,
                    accessed,
                },
                false,
            );
        }
    }
    stats
}

/// App log directory (`<data_dir>/logs`).
pub fn logs_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

/// App image cache directory (`<data_dir>/cache/images`).
pub fn images_cache_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("cache").join("images")
}

/// Update staging directory (`<data_dir>/updates`).
pub fn updates_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("updates")
}

/// Crash log directory (`<data_dir>/logs`).
pub fn crash_logs_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

#[cfg(test)]
#[path = "maintenance_tests.rs"]
mod tests;
