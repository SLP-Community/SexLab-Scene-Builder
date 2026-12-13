//! Finds a SLAL pack's JSON file and related FNIS lists / `sources.txt` on disk. No parsing.

use std::{
    fs,
    io::BufReader,
    path::{Path, PathBuf},
};

use super::super::constants::SLR_REGISTRY_DIR;
use super::repair::keywords;

/// Directory-walk depth cap shared by the recursive SLAL file collectors.
const MAX_WALK_DEPTH: usize = 10;

/// Find a direct child of `dir` matching `name` case-insensitively and return its path.
/// Real packs ship `Meshes`/`Actors`/`Animations` (capitalized, the Skyrim-mod convention);
/// a plain `dir.join(name)` only works by luck on case-insensitive filesystems (Windows).
/// On Linux/Android this must walk the real entries instead of assuming exact casing.
fn find_child_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let is_match = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case(name));
        if is_match {
            return Some(path);
        }
    }
    None
}

/// Check whether `path`'s final path component matches `expected` case-insensitively.
fn dir_name_eq_ci(path: &Path, expected: &str) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case(expected))
}

/// True when `dir` contains a `meshes/actors` hierarchy (case-insensitive).
fn has_meshes_actors(dir: &Path) -> bool {
    find_child_ci(dir, "meshes")
        .and_then(|m| find_child_ci(&m, "actors"))
        .is_some()
}

/// Resolve the SLAL mod root directory from a chosen SLAL `.json` file path.
///
/// Recognizes:
/// 1. Standard `<mod>/SLAnims/json/<pack>.json` layout → `<mod>`.
/// 2. `<mod>/<pack>.json` directly next to `meshes/actors` → `<mod>`.
/// 3. Nested layouts (e.g. `SKSE/Plugins/SexLab/Registry/Source/<pack>.json` or
///    `SLAnims/<pack>.json`) up to 5 levels above the JSON's parent → first ancestor
///    containing `meshes/actors`.
///
/// Returns `None` for standalone `.json` files outside a recognizable mod tree so callers
/// don't accidentally recursively crawl generic folders like `Downloads/`.
pub fn resolve_pack_root(json_path: &Path) -> Option<PathBuf> {
    let parent = json_path.parent()?;
    if parent.as_os_str().is_empty() {
        return None;
    }

    // Standard `<mod>/SLAnims/json/<pack>.json`
    if dir_name_eq_ci(parent, "json") {
        if let Some(slanims) = parent.parent().filter(|p| dir_name_eq_ci(p, "slanims")) {
            if let Some(mod_root) = slanims.parent() {
                if !mod_root.as_os_str().is_empty() {
                    return Some(mod_root.to_path_buf());
                }
            }
        }
    }

    if has_meshes_actors(parent) {
        return Some(parent.to_path_buf());
    }

    let mut cur = parent;
    for _ in 0..5 {
        let Some(anc) = cur.parent() else {
            break;
        };
        if anc.as_os_str().is_empty() {
            break;
        }
        if has_meshes_actors(anc) {
            return Some(anc.to_path_buf());
        }
        cur = anc;
    }

    None
}

/// Case-insensitively resolve `meshes/actors/character/animations` under `pack_dir`.
fn resolve_anim_dir_parent(pack_dir: &Path) -> Option<PathBuf> {
    let meshes = find_child_ci(pack_dir, "meshes")?;
    let actors = find_child_ci(&meshes, "actors")?;
    let character = find_child_ci(&actors, "character")?;
    find_child_ci(&character, "animations")
}

/// Check if a JSON file contains an animations array.
fn json_has_animations_array(path: &Path) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let Ok(v) = serde_json::from_reader::<_, serde_json::Value>(BufReader::new(file)) else {
        return false;
    };
    v.get("animations")
        .and_then(|a| a.as_array())
        .is_some_and(|a| !a.is_empty())
}

/// Prefer root `*.json`, then Registry Source `*.slsb.json`, then any nested SLAL JSON.
pub fn find_slal_json(dir: &Path) -> Result<PathBuf, String> {
    let mut root_candidates = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("json"))
                && json_has_animations_array(&path)
            {
                root_candidates.push(path);
            }
        }
    }
    if let Some(p) = root_candidates.into_iter().next() {
        return Ok(p);
    }

    let registry = dir.join(SLR_REGISTRY_DIR).join("Source");
    if registry.is_dir() {
        if let Ok(entries) = fs::read_dir(&registry) {
            let mut found = Vec::new();
            for entry in entries.flatten() {
                let path = entry.path();
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if path.is_file()
                    && (name.ends_with(".slsb.json") || name.ends_with(".json"))
                    && json_has_animations_array(&path)
                {
                    found.push(path);
                }
            }
            if let Some(p) = found.into_iter().next() {
                return Ok(p);
            }
        }
    }

    let mut nested = Vec::new();
    collect_json_with_animations(dir, &mut nested, 0)?;
    nested.into_iter().next().ok_or_else(|| {
        format!(
            "No SLAL JSON with an animations array found under {}",
            dir.display()
        )
    })
}

/// Recursively collect JSON files containing animations arrays.
fn collect_json_with_animations(
    dir: &Path,
    out: &mut Vec<PathBuf>,
    depth: usize,
) -> Result<(), String> {
    if depth > MAX_WALK_DEPTH {
        return Ok(());
    }
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            collect_json_with_animations(&path, out, depth + 1)?;
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            && json_has_animations_array(&path)
        {
            out.push(path);
        }
    }
    Ok(())
}

/// Collect FNIS list files and source files directly inside `dir` (non-recursive).
pub fn collect_slal_enrich_files_shallow(
    dir: &Path,
    fnis_lists: &mut Vec<PathBuf>,
    source_files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_file() {
            classify_enrich_file(path, fnis_lists, source_files);
        }
    }
    Ok(())
}

/// Collect FNIS list files and source.txt files from a SLAL pack directory, plus the stem of
/// every `.hkx` file found along the way.
pub fn collect_slal_enrich_files(
    dir: &Path,
    fnis_lists: &mut Vec<PathBuf>,
    source_files: &mut Vec<PathBuf>,
    hkx_stems: &mut Vec<String>,
) -> Result<(), String> {
    collect_slal_enrich_files_rec(dir, fnis_lists, source_files, hkx_stems, 0)
}

fn classify_enrich_file(
    path: PathBuf,
    fnis_lists: &mut Vec<PathBuf>,
    source_files: &mut Vec<PathBuf>,
) {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let in_source_dir = path
        .parent()
        .is_some_and(|p| dir_name_eq_ci(p, "source") || dir_name_eq_ci(p, "sources"));
    if name.starts_with("fnis_") && name.ends_with("_list.txt") {
        fnis_lists.push(path);
    } else if name == "sources.txt"
        || (name.contains("sources") && name.ends_with(".txt"))
        || (in_source_dir && name.ends_with(".txt"))
    {
        source_files.push(path);
    }
}

/// Read a SLAL JSON's own `"name"` field, for display purposes.
/// `None` if the file can't be read/parsed or `name` is missing/blank.
pub fn slal_pack_display_name(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let v: serde_json::Value = serde_json::from_reader(BufReader::new(file)).ok()?;
    let name = v.get("name")?.as_str()?.trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// Recursively collect every valid SLAL JSON (one with a non-empty `animations` array) found
/// anywhere under `dir`, for folder imports that may contain more than one pack. Sorted for
/// stable display order.
pub fn find_all_slal_jsons(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    collect_json_with_animations(dir, &mut found, 0)?;
    found.sort();
    if found.is_empty() {
        return Err(format!(
            "No SLAL JSON with an animations array found under {}",
            dir.display()
        ));
    }
    Ok(found)
}

/// Recursive implementation of collect_slal_enrich_files.
fn collect_slal_enrich_files_rec(
    dir: &Path,
    fnis_lists: &mut Vec<PathBuf>,
    source_files: &mut Vec<PathBuf>,
    hkx_stems: &mut Vec<String>,
    depth: usize,
) -> Result<(), String> {
    if depth > MAX_WALK_DEPTH {
        return Ok(());
    }
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let is_dir = match entry.file_type() {
            Ok(ft) if !ft.is_symlink() => ft.is_dir(),
            _ => path.is_dir(),
        };
        if is_dir {
            collect_slal_enrich_files_rec(&path, fnis_lists, source_files, hkx_stems, depth + 1)?;
            continue;
        }
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("hkx"))
        {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                hkx_stems.push(stem.to_string());
            }
            continue;
        }
        classify_enrich_file(path, fnis_lists, source_files);
    }
    Ok(())
}

/// Check `source_files` for a file whose stem matches `json_path`'s stem (case-insensitive)
/// and extract its `anim_dir("...")` directive.
pub fn resolve_anim_dir_from_sources(json_path: &Path, source_files: &[PathBuf]) -> Option<String> {
    let json_base_name = json_path.file_stem()?.to_str()?;

    for source_path in source_files {
        let matches_stem = source_path
            .file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|stem| stem.eq_ignore_ascii_case(json_base_name));
        if !matches_stem {
            continue;
        }
        let Ok(bytes) = fs::read(source_path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        for line in text.lines() {
            if let Some(caps) = keywords::dir_name_pattern().captures(line) {
                if let Some(m) = caps.get(1) {
                    let name = m.as_str().trim();
                    if !name.is_empty() {
                        return Some(name.to_string());
                    }
                }
            }
        }
    }
    None
}

/// resolves a SLAL pack's `AnimDirName`, which is what the FNIS AnimList/behavior
/// files actually reference, as opposed to whatever the JSON's own `name` field
/// happens to hold (editors routinely ship these mismatched or stale).
///
/// Resolution order:
/// 1. Find a `source_files` entry whose file stem matches `json_path`'s stem
///    case-insensitively, and search it for an `anim_dir("...")` directive.
/// 2. Otherwise, look under `pack_dir/meshes/actors/character/animations`: if a subdirectory
///    named after the JSON's stem exists, use that; else if it contains exactly one
///    subdirectory, use that.
pub fn resolve_anim_dir_name(
    pack_dir: &Path,
    json_path: &Path,
    source_files: &[PathBuf],
) -> Option<String> {
    if let Some(from_src) = resolve_anim_dir_from_sources(json_path, source_files) {
        return Some(from_src);
    }

    let json_base_name = json_path.file_stem()?.to_str()?;
    let anim_dir_path = resolve_anim_dir_parent(pack_dir)?;
    // Case-insensitive match against the JSON stem, returning the folder's real
    // on-disk name (its actual casing), not `json_base_name` — those can differ.
    if let Some(hit) = find_child_ci(&anim_dir_path, json_base_name) {
        return hit.file_name()?.to_str().map(str::to_string);
    }
    let dirs: Vec<String> = fs::read_dir(&anim_dir_path)
        .ok()?
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    if dirs.len() == 1 {
        return Some(dirs.into_iter().next().unwrap());
    }
    None
}
