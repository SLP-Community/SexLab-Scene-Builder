//! Builds and writes Behavior.hkx files, and walks trees of AnimLists.

use std::path::{Path, PathBuf};
use std::{fs, io};

use log::{info, warn};

use super::dump::write_sidecar_xml;
use crate::behavior_gen::BehaviorGenError;
use crate::behavior_gen::animlist::{group_sequences, parse_animlist};
use crate::behavior_gen::hkx::conv::xml_to_hkx_bytes;
use crate::behavior_gen::paths::{
    behavior_path_for_list, is_fnis_animlist_layout, pack_name_from_list,
};
use crate::behavior_gen::race_events::{fixed_events_for_race, race_path_from_list};
use crate::behavior_gen::xml_graph::{build_behavior_xml, build_sequence_behavior_xml};

/// Generate Behavior.hkx next to the natural behaviors folder for this list.
pub fn generate_behavior_for_list(list_path: &Path) -> Result<PathBuf, BehaviorGenError> {
    let file_name = list_path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if file_name.to_ascii_lowercase().contains("_canine_list.txt") {
        return Err(BehaviorGenError::Skipped(
            "canine alias AnimList (dog/wolf carry Behavior graphs)".into(),
        ));
    }
    if !is_fnis_animlist_layout(list_path) {
        return Err(BehaviorGenError::InvalidLayout(format!(
            "AnimList must be under meshes/actors/<race>/animations/<pack>/: {}",
            list_path.display()
        )));
    }
    let out = behavior_path_for_list(list_path).ok_or_else(|| {
        BehaviorGenError::InvalidLayout(format!(
            "cannot map Behavior path for {}",
            list_path.display()
        ))
    })?;
    generate_behavior_to(list_path, &out)?;
    Ok(out)
}

pub fn generate_behavior_to(list_path: &Path, out_hkx: &Path) -> Result<(), BehaviorGenError> {
    let pack = pack_name_from_list(list_path).ok_or_else(|| {
        BehaviorGenError::InvalidLayout(format!(
            "cannot determine pack name from {}",
            list_path.display()
        ))
    })?;
    let text = fs::read_to_string(list_path)?;
    let lines = parse_animlist(&text)?;
    if lines.is_empty() {
        return Err(BehaviorGenError::EmptyList);
    }
    let race = race_path_from_list(list_path).ok_or_else(|| {
        BehaviorGenError::InvalidLayout(format!(
            "could not parse race path from {}",
            list_path.display()
        ))
    })?;
    let fixed = fixed_events_for_race(&race);

    let xml = if lines.iter().all(|l| l.anim_type == "b") {
        build_behavior_xml(&pack, &lines, &fixed)
    } else {
        if let Some(bad) = lines
            .iter()
            .find(|l| !matches!(l.anim_type.as_str(), "s" | "+" | "b"))
        {
            return Err(BehaviorGenError::Skipped(format!(
                "unsupported AnimList type `{}`",
                bad.anim_type
            )));
        }
        let sequences = group_sequences(&lines)?;
        build_sequence_behavior_xml(&pack, &sequences, &fixed)
    };

    if let Some(parent) = out_hkx.parent() {
        fs::create_dir_all(parent)?;
    }

    let bytes = xml_to_hkx_bytes(&xml)?;

    // Write next to the destination, then rename into place so a failed write
    // never truncates an existing Behavior.hkx.
    let tmp_hkx = out_hkx.with_extension("hkx.slsb-tmp");
    if let Err(e) = fs::write(&tmp_hkx, &bytes).and_then(|_| fs::rename(&tmp_hkx, out_hkx)) {
        let _ = fs::remove_file(&tmp_hkx);
        return Err(e.into());
    }
    write_sidecar_xml(out_hkx, &bytes);

    info!(
        "Generated behavior {} from {}",
        out_hkx.display(),
        list_path.display()
    );
    Ok(())
}

/// Walk `root` for FNIS_*_List.txt and generate Behavior.hkx for each eligible list.
pub fn generate_behaviors_under(root: &Path) -> Result<Vec<PathBuf>, BehaviorGenError> {
    let mut generated = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    visit_lists(root, &mut |list| match generate_behavior_for_list(list) {
        Ok(path) => generated.push(path),
        Err(BehaviorGenError::Skipped(msg)) => {
            warn!("skipping {}: {msg}", list.display());
        }
        Err(e) => errors.push(format!("{}: {e}", list.display())),
    })?;
    if !errors.is_empty() {
        return Err(BehaviorGenError::Failed(errors.join("\n")));
    }
    Ok(generated)
}

pub(in crate::behavior_gen) fn visit_lists(dir: &Path, f: &mut dyn FnMut(&Path)) -> io::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            visit_lists(&path, f)?;
        } else if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
            if name.starts_with("FNIS_") && name.ends_with("_List.txt") {
                f(&path);
            }
        }
    }
    Ok(())
}
