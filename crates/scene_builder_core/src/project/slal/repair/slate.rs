//! SLATE tag handling: action-log edits and per-stage HentaiRim and ASL tags.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/slate.rs"]
mod tests;

use std::path::Path;

use super::asl::{check_asl_tags, correct_aslsfx_tags, implement_asl_tags};
use super::hentairim::{check_hentairim_tags, implement_hentairim_tags, implement_position_tags};
use super::tag_utils::{bulk_add, bulk_remove};
use crate::project::package::scene::position::Position;

/// One SLATE action-log entry (`anim`, `action`, `tag`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlateEntry {
    pub anim: String,
    pub action: String,
    pub tag: String,
}

/// Applies every `addtag` / `removetag` whose `anim` matches `scene_name` (case-insensitive), in log order.
/// Tags are lowercased. An empty slice means no logs were found.
pub fn apply_slate_tags(scene_name: &str, scene_tags: &mut Vec<String>, entries: &[SlateEntry]) {
    let scene = scene_name.to_lowercase();
    for entry in entries {
        if scene != entry.anim.to_lowercase() {
            continue;
        }
        let tag = entry.tag.to_lowercase();
        match entry.action.to_lowercase().as_str() {
            "addtag" => bulk_add(scene_tags, &[tag.as_str()]),
            "removetag" => bulk_remove(scene_tags, &[tag.as_str()]),
            _ => {}
        }
    }
}

/// Parses one SLATE action-log JSON document into `(action, anim, tag)` entries.
pub fn parse_slate_actionlogs(text: &str) -> Result<Vec<SlateEntry>, String> {
    let info: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let items = info
        .get("stringList")
        .and_then(|v| v.get("slate.actionlog"))
        .and_then(|v| v.as_array())
        .ok_or_else(|| "missing stringList.slate.actionlog".to_string())?;

    let mut out = Vec::with_capacity(items.len());
    for item in items.iter().filter_map(|v| v.as_str()) {
        let mut parts = item.splitn(3, ',');
        if let (Some(action), Some(anim), Some(tag)) = (parts.next(), parts.next(), parts.next()) {
            out.push(SlateEntry {
                action: action.to_lowercase(),
                anim: anim.trim().to_string(),
                tag: tag.trim().to_string(),
            });
        }
    }
    Ok(out)
}

pub fn parse_slate_actionlog_file(path: &Path) -> Result<Vec<SlateEntry>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse_slate_actionlogs(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Reads and concatenates the SLATE and HentaiRim action logs in a folder.
pub fn load_slate_actionlogs_dir(dir: &Path) -> Result<Vec<SlateEntry>, String> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
            name.ends_with(".json")
                && (name.starts_with("slate_actionlog") || name.starts_with("hentairim"))
        })
        .collect();
    files.sort();

    let mut out = Vec::new();
    for f in files {
        out.extend(parse_slate_actionlog_file(&f)?);
    }
    Ok(out)
}

/// Letter SLATE uses for a position index (`a`..`e`; later positions have no letter).
fn position_letter(index: usize) -> &'static str {
    match index {
        0 => "a",
        1 => "b",
        2 => "c",
        3 => "d",
        4 => "e",
        _ => "",
    }
}

/// Moves a stage's HentaiRim and ASL scene tags onto the stage and expands them.
pub fn implement_slate_tags(
    scene_tags: &mut Vec<String>,
    stage_tags: &mut Vec<String>,
    stage_num: usize,
    stage_positions: &mut [Position],
) {
    let mut rimtags: Vec<String> = Vec::new();
    for (i, position) in stage_positions.iter_mut().enumerate() {
        let found = check_hentairim_tags(scene_tags, stage_tags, stage_num, position_letter(i));
        if !found.is_empty() {
            bulk_add(&mut rimtags, &found);
            // position-specific tags
            bulk_add(&mut position.tags, &found);
            implement_position_tags(&mut position.tags);
        }
    }
    if !rimtags.is_empty() {
        implement_hentairim_tags(scene_tags, stage_tags, &rimtags);
    }
    let asltags = check_asl_tags(scene_tags, stage_tags, stage_num);
    if !asltags.is_empty() {
        let asltags: Vec<String> = asltags.into_iter().map(String::from).collect();
        implement_asl_tags(scene_tags, stage_tags, &asltags);
    }
    correct_aslsfx_tags(scene_tags, stage_tags, stage_num);
}
