//! SLATE tag handling, ported from the `SLATE` class in `slsb-convert.py`.
//!
//! - [`apply_slate_tags`] — scene-level `addtag` / `removetag` action-log edits
//!   (`SLATE.insert_slate_tags`)
//! - [`parse_slate_actionlogs`] / [`load_slate_actionlogs_dir`] — read the action-log JSON files
//!   (`Parsers.parse_slate_actionlogs`)
//! - [`implement_slate_tags`] — per-stage HentaiRim + ASL handling
//!   (`SLATE.implement_slate_tags`); the helpers live in [`super::hentairim`] and
//!   [`super::asl`]

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/slate.rs"]
mod tests;

use std::path::Path;

use crate::project::package::scene::position::Position;

use super::asl::{check_asl_tags, correct_aslsfx_tags, implement_asl_tags};
use super::hentairim::{check_hentairim_tags, implement_hentairim_tags, implement_position_tags};
use super::tag_utils::{bulk_add, bulk_remove};

/// One SLATE action-log entry (`anim`, `action`, `tag`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlateEntry {
    pub anim: String,
    pub action: String,
    pub tag: String,
}

/// Applies every `addtag` / `removetag` entry whose `anim` matches `scene_name`
/// (case-insensitive), in log order. Tags are lowercased. Pass an empty slice when no
/// action logs were found.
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

/// Parses one SLATE / HentaiRim action-log JSON document
/// (`{"stringList": {"slate.actionlog": ["action,anim,tag", ...]}}`).
///
/// Each item is split on the first two commas only, so the tag may contain commas. `action` is
/// lowercased, `anim` and `tag` trimmed. Items with fewer than three parts are skipped; a missing
/// `stringList` / `slate.actionlog` key is an error.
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

/// Reads every `*.json` in `dir` whose name starts with `slate_actionlog` or `hentairim`
/// (case-insensitive), in file-name order, and concatenates their entries. Returns an empty list
/// when the directory has no such files.
pub fn load_slate_actionlogs_dir(dir: &Path) -> Result<Vec<SlateEntry>, String> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .filter(|p| {
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_lowercase();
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

/// Moves SLATE's HentaiRim/ASL scene tags for one stage onto the stage (and onto the stage's
/// positions for HentaiRim) and expands them into regular tags.
///
/// `stage_num` is the number as it appears in the SLATE tags (e.g. the `1` in `1akis`).
/// The original only ran this when SLATE action logs had been found, so the caller must
/// make that check.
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
