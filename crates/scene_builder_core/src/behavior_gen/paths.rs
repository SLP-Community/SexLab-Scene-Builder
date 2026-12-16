//! Pure path math: maps an AnimList path to its Behavior.hkx / pack path. No file I/O.

use std::path::{Path, PathBuf};

/// True when `list_path` is `.../meshes/actors/<race...>/animations/<pack>/FNIS_*_List.txt`.
pub(super) fn is_fnis_animlist_layout(list_path: &Path) -> bool {
    let components: Vec<&str> = list_path.iter().filter_map(|c| c.to_str()).collect();
    let Some(meshes_idx) = components.iter().position(|c| c.eq_ignore_ascii_case("meshes")) else {
        return false;
    };
    let actors_idx = meshes_idx + 1;
    if !components
        .get(actors_idx)
        .is_some_and(|c| c.eq_ignore_ascii_case("actors"))
    {
        return false;
    }
    let Some(anim_rel) = components[actors_idx + 1..]
        .iter()
        .position(|c| c.eq_ignore_ascii_case("animations"))
    else {
        return false;
    };
    let anim_idx = actors_idx + 1 + anim_rel;
    // meshes/actors/<≥1 race components>/animations/<pack>/file
    anim_rel > 0 && components.len() == anim_idx + 3
}

/// Derive Behavior.hkx output path from an FNIS AnimList path.
pub fn behavior_path_for_list(list_path: &Path) -> Option<PathBuf> {
    let file_name = list_path.file_name()?.to_str()?;
    if !file_name.starts_with("FNIS_") || !file_name.ends_with("_List.txt") {
        return None;
    }
    // Skip canine alias lists (dog/wolf carry the graphs).
    if file_name.to_ascii_lowercase().contains("_canine_list.txt") {
        return None;
    }
    if !is_fnis_animlist_layout(list_path) {
        return None;
    }

    let stem = file_name.trim_end_matches("_List.txt");
    let behavior_name = format!("{stem}_Behavior.hkx");

    // .../animations/<pack>/FNIS_*_List.txt → .../behaviors[/ wolf]/FNIS_*_Behavior.hkx
    let anim_dir = list_path.parent()?;
    let actors_branch = anim_dir.parent()?.parent()?; // .../actors/<race_path>
    let is_wolf = file_name.to_ascii_lowercase().contains("_wolf_list.txt");
    let behavior_dir = if is_wolf {
        actors_branch.join("behaviors wolf")
    } else {
        actors_branch.join("behaviors")
    };
    Some(behavior_dir.join(behavior_name))
}

/// Pack folder name from AnimList directory (`.../animations/<pack>/`).
pub fn pack_name_from_list(list_path: &Path) -> Option<String> {
    list_path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
}
