//! ASL / ASL-SFX tag handling, ported from `SLATE.check_asl_tags`, `SLATE.implement_asl_tags`
//! and `SLATE.correct_aslsfx_tags`.
//!
//! ASL encodes per-stage info as scene tags of the form `<stage><code>` (e.g. `2fv`). These are
//! moved from the scene onto the stage and (for non-SFX codes) expanded into interaction tags.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/asl.rs"]
mod tests;

use std::collections::HashSet;

use super::keywords;
use super::tag_utils::{bulk_add, bulk_remove, if_in_then_add, if_then_add};

const NO_LOOKUP: &[&str] = &[];

/// ASL codes in script order: en end stage, li lead-in, sb/fb slow/fast oral,
/// sv/fv vaginal, sa/fa anal, sr spit roast, dp double pen, tp triple pen, ba/bv (unknown).
const ASL_CODES: [&str; 13] = [
    "en", "li", "sb", "fb", "sv", "fv", "sa", "fa", "sr", "dp", "tp", "ba", "bv",
];

/// ASL sound-effect codes: na none, ks kissing, ss/ms/fs/rs slow/medium/fast/rapid slushing,
/// sc/mc/fc slow/medium/fast clapping.
const ASL_SFX_CODES: [&str; 9] = ["na", "ks", "ss", "ms", "fs", "rs", "sc", "mc", "fc"];

/// Moves every `<stage><code>` tag in `codes` from the scene to the stage; returns the codes hit.
fn move_stage_codes(
    scene_tags: &mut Vec<String>,
    stage_tags: &mut Vec<String>,
    stage_num: usize,
    codes: &[&'static str],
) -> Vec<&'static str> {
    let present: HashSet<String> = scene_tags.iter().cloned().collect();
    let mut found = Vec::new();
    for &code in codes {
        let static_tag = format!("{stage_num}{code}");
        if present.contains(&static_tag) {
            found.push(code);
            bulk_remove(scene_tags, &[static_tag.as_str()]);
            bulk_add(stage_tags, &[static_tag.as_str()]);
        }
    }
    found
}

/// Moves ASL stage tags onto the stage and returns the codes found.
pub fn check_asl_tags(
    scene_tags: &mut Vec<String>,
    stage_tags: &mut Vec<String>,
    stage_num: usize,
) -> Vec<&'static str> {
    move_stage_codes(scene_tags, stage_tags, stage_num, &ASL_CODES)
}

/// Moves ASL-SFX stage tags onto the stage (nothing is expanded or returned).
pub fn correct_aslsfx_tags(
    scene_tags: &mut Vec<String>,
    stage_tags: &mut Vec<String>,
    stage_num: usize,
) {
    move_stage_codes(scene_tags, stage_tags, stage_num, &ASL_SFX_CODES);
}

/// Expands ASL codes into stage tags. Skipped entirely when the scene is already `postagged`
/// (HentaiRim took precedence).
pub fn implement_asl_tags(
    scene_tags: &mut Vec<String>,
    stage_tags: &mut Vec<String>,
    asltags: &[String],
) {
    if scene_tags.iter().any(|t| t == "postagged") {
        return;
    }
    // stores info on vaginal/anal tag presence (for spitroast)
    if_then_add(
        scene_tags,
        NO_LOOKUP,
        &["anal"],
        &["vaginal"],
        &["sranaltmp"],
    );
    if_then_add(
        scene_tags,
        NO_LOOKUP,
        &["vaginal"],
        &["anal"],
        &["srvagtmp"],
    );
    // removes all scene tags that would be added by ASL
    let mut asl_tags = keywords::ASL_TAGS.to_vec();
    asl_tags.push("leadin");
    bulk_remove(scene_tags, &asl_tags);

    // each stage tagged differently based on ASL interactions
    if_in_then_add(stage_tags, asltags, &["li"], "leadin");
    if_in_then_add(stage_tags, asltags, &["sb", "fb"], "oral");
    if_in_then_add(stage_tags, asltags, &["sv", "fv"], "vaginal");
    if_in_then_add(stage_tags, asltags, &["sa", "fa"], "anal");
    if asltags.iter().any(|t| t == "sr") {
        bulk_add(stage_tags, &["spitroast", "oral"]);
        if_in_then_add(stage_tags, scene_tags.as_slice(), &["sranaltmp"], "anal");
        if_in_then_add(stage_tags, scene_tags.as_slice(), &["srvagtmp"], "vaginal");
    }
    if asltags.iter().any(|t| t == "dp") {
        bulk_add(stage_tags, &["doublepenetration", "vaginal", "anal"]);
    }
    if asltags.iter().any(|t| t == "tp") {
        bulk_add(
            stage_tags,
            &["triplepenetration", "oral", "vaginal", "anal"],
        );
    }
    if_in_then_add(stage_tags, asltags, &["sb", "sv", "sa"], "posslow");
    if_in_then_add(stage_tags, asltags, &["fb", "fv", "fa"], "posfast");
    bulk_remove(scene_tags, &["sranaltmp", "srvagtmp"]);
}
