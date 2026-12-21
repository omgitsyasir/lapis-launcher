//! Shared host save-file tree scan: plain `Send` snapshots walked on the blocking pool and
//! converted to gpui-kit `TreeItem`s on the UI thread.

use std::path::{Path, PathBuf};

use gpui_kit::component::tree::TreeItem;

use crate::widgets::format_bytes;

/// Plain, `Send` directory snapshot produced on the blocking pool before building `TreeItem`s.
pub(crate) enum SaveTreeEntry {
    Dir {
        name: String,
        children: Vec<SaveTreeEntry>,
    },
    File {
        name: String,
        size: u64,
    },
}

/// Walks `roots` (bounded by entry count and depth) into a plain snapshot; safe to run on a
/// blocking thread.
pub(crate) fn scan_save_tree(roots: &[PathBuf]) -> Vec<SaveTreeEntry> {
    const MAX_ENTRIES: usize = 80;
    const MAX_DEPTH: usize = 4;

    fn walk(dir: &Path, depth: usize, remaining: &mut usize, out: &mut Vec<SaveTreeEntry>) {
        if depth > MAX_DEPTH || *remaining == 0 {
            return;
        }
        let Ok(read) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<(bool, String, PathBuf, u64)> = read
            .filter_map(|e| e.ok())
            .map(|e| {
                let p = e.path();
                let meta = e.metadata().ok();
                let is_dir = meta.as_ref().is_some_and(|m| m.is_dir());
                let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                let name = e.file_name().to_string_lossy().into_owned();
                (is_dir, name, p, size)
            })
            .collect();
        entries.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase()))
        });
        for (is_dir, name, path, size) in entries {
            if *remaining == 0 {
                return;
            }
            *remaining -= 1;
            if is_dir {
                let mut children = Vec::new();
                walk(&path, depth + 1, remaining, &mut children);
                out.push(SaveTreeEntry::Dir { name, children });
            } else {
                out.push(SaveTreeEntry::File { name, size });
            }
        }
    }

    let mut out = Vec::new();
    let mut remaining = MAX_ENTRIES;
    for root in roots {
        if root.is_dir() && remaining > 0 {
            remaining -= 1;
            let name = root
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| root.to_string_lossy().into_owned());
            let mut children = Vec::new();
            walk(root, 1, &mut remaining, &mut children);
            out.push(SaveTreeEntry::Dir { name, children });
        }
    }
    out
}

/// Converts a scanned snapshot into gpui-kit tree items (UI thread only).
pub(crate) fn to_tree_items(entries: Vec<SaveTreeEntry>) -> Vec<TreeItem> {
    fn convert(entries: Vec<SaveTreeEntry>, counter: &mut usize) -> Vec<TreeItem> {
        entries
            .into_iter()
            .map(|entry| {
                let id = format!("save-tree-{}", *counter);
                *counter += 1;
                match entry {
                    SaveTreeEntry::Dir { name, children } => TreeItem::new(id, format!("{name}/"))
                        .folder(true)
                        .expanded(true)
                        .children(convert(children, counter)),
                    SaveTreeEntry::File { name, size } => {
                        TreeItem::new(id, format!("{name} ({})", format_bytes(size)))
                    }
                }
            })
            .collect()
    }
    let mut counter = 0usize;
    convert(entries, &mut counter)
}
