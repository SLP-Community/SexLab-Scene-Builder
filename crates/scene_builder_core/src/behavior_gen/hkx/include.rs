//! Copies the animation `.hkx` files an exported pack's AnimLists reference into the pack,
//! so the pack is standalone. Files are found by stem through an [`HkxIndex`].

#[cfg(test)]
#[path = "../../../tests/unit/behavior_gen/hkx/include.rs"]
mod tests;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::{fs, io};

use super::super::animlist::parse_animlist;
use super::super::paths::is_fnis_animlist_layout;
use super::index::HkxIndex;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HkxCopyReport {
    pub copied: usize,
    pub missing: Vec<String>,
}

pub fn copy_animation_hkx_under(root: &Path, index: &HkxIndex) -> io::Result<HkxCopyReport> {
    let mut lists = Vec::new();
    collect_animlists(root, &mut lists)?;
    lists.sort();

    let mut report = HkxCopyReport::default();
    let mut written: HashSet<PathBuf> = HashSet::new();
    let mut missing_seen: HashSet<String> = HashSet::new();

    for list in lists {
        let Some(list_dir) = list.parent() else {
            continue;
        };
        let text = fs::read_to_string(&list)?;
        let lines = parse_animlist(&text).map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: {e}", list.display()),
            )
        })?;
        for line in &lines {
            let stem = line.file_stem();
            if stem.is_empty() {
                continue;
            }
            let Some(src) = index.lookup(stem) else {
                if missing_seen.insert(stem.to_ascii_lowercase()) {
                    report.missing.push(stem.to_string());
                }
                continue;
            };
            let dest = clip_destination(list_dir, &line.file, stem);
            if !written.insert(dest.clone()) {
                continue;
            }
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&src, &dest).map_err(|e| {
                io::Error::new(
                    e.kind(),
                    format!("copy {} -> {}: {e}", src.display(), dest.display()),
                )
            })?;
            report.copied += 1;
        }
    }
    Ok(report)
}

/// Where the list's `file` entry points, under the folder holding the list. Never leaves it.
fn clip_destination(list_dir: &Path, file: &str, stem: &str) -> PathBuf {
    let parts: Vec<&str> = file
        .split(['\\', '/'])
        .filter(|p| !p.is_empty() && *p != "." && *p != "..")
        .collect();
    let mut dest = list_dir.to_path_buf();
    for dir in parts.iter().take(parts.len().saturating_sub(1)) {
        dest.push(dir);
    }
    dest.push(format!("{stem}.hkx"));
    dest
}

fn collect_animlists(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_animlists(&path, out)?;
        } else if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
            if name.starts_with("FNIS_")
                && name.ends_with("_List.txt")
                && is_fnis_animlist_layout(&path)
            {
                out.push(path);
            }
        }
    }
    Ok(())
}
