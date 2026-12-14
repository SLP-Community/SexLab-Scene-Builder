//! HentaiRim tag handling, ported from `SLATE.check_hentairim_tags`,
//! `SLATE.implement_hentairim_tags` and `SLATE.implement_position_tags`.
//!
//! SLATE encodes per-stage, per-position HentaiRim info as scene tags of the form
//! `<stage><position letter><code>` (e.g. `1akis`). These are moved from the scene onto the
//! stage and expanded into regular interaction tags.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/hentairim.rs"]
mod tests;

use std::collections::HashSet;

use super::keywords;
use super::tag_utils::{bulk_add, bulk_remove, if_any_found, if_in_then_add, if_then_add};

const NO_LOOKUP: &[&str] = &[];
const NONE: &[&str] = &[];

/// HentaiRim codes, in the order the original script checks them.
/// ldi lead-in, kis kissing, eno/eni end penis outside/inside; s/f = slow/fast:
/// sst/fst/bst stimulation, cun cunnilingus, sbj/fbj giving blowjob, svp/fvp vaginal,
/// sap/fap anal, scg/fcg vaginal cowgirl, sac/fac anal cowgirl, sdp/fdp double pen,
/// sdv/fdv giving vaginal, sda/fda giving anal, shj/fhj handjob, stf/ftf titfuck,
/// smf/fmf getting blowjob, sfj/ffj footjob.
const RIM_CODES: [&str; 32] = [
    "ldi", "kis", "eno", "eni", "sst", "fst", "bst", "cun", "sbj", "fbj", "svp", "fvp", "sap",
    "fap", "scg", "fcg", "sac", "fac", "sdp", "fdp", "sdv", "fdv", "sda", "fda", "shj", "fhj",
    "stf", "ftf", "smf", "fmf", "sfj", "ffj",
];

/// Finds `<stage><pos_ind><code>` tags on the scene, moves each onto the stage, and returns
/// the codes found (in script order). `pos_ind` is `"a"`..`"e"` for positions 0..4, else `""`.
pub fn check_hentairim_tags(
    scene_tags: &mut Vec<String>,
    stage_tags: &mut Vec<String>,
    stage_num: usize,
    pos_ind: &str,
) -> Vec<&'static str> {
    let present: HashSet<String> = scene_tags.iter().cloned().collect();
    let mut found = Vec::new();
    for code in RIM_CODES {
        let static_tag = format!("{stage_num}{pos_ind}{code}");
        if present.contains(&static_tag) {
            found.push(code);
            // ensure stage-specificity for rim-tags
            bulk_remove(scene_tags, &[static_tag.as_str()]);
            bulk_add(stage_tags, &[static_tag.as_str()]);
        }
    }
    found
}

/// Expands the HentaiRim `rimtags` (codes) found for a stage into stage tags, and marks the
/// scene `postagged`.
pub fn implement_hentairim_tags(
    scene_tags: &mut Vec<String>,
    stage_tags: &mut Vec<String>,
    rimtags: &[String],
) {
    bulk_add(scene_tags, &["postagged"]);
    // removes all scene tags that would be added by HentaiRim
    let mut hentairim_tags = keywords::HENTAIRIM_TAGS.to_vec();
    hentairim_tags.push("leadin");
    bulk_remove(scene_tags, &hentairim_tags);

    // each stage tagged differently based on HentaiRim interactions
    if_in_then_add(stage_tags, rimtags, &["sst", "fst", "bst"], "stimulation");
    if_in_then_add(stage_tags, rimtags, &["kis"], "kissing");
    if_in_then_add(stage_tags, rimtags, &["shj", "fhj"], "handjob");
    if_in_then_add(stage_tags, rimtags, &["sfj", "ffj"], "footjob");
    if_in_then_add(stage_tags, rimtags, &["stf", "ftf"], "boobjob");
    if_in_then_add(
        stage_tags,
        rimtags,
        &["sbj", "fbj", "smf", "fmf"],
        "blowjob",
    );
    if_in_then_add(stage_tags, rimtags, &["cun"], "cunnilingus");
    if_in_then_add(
        stage_tags,
        rimtags,
        &["sbj", "fbj", "smf", "fmf", "cun"],
        "oral",
    );
    if_in_then_add(
        stage_tags,
        rimtags,
        &["scg", "fcg", "sac", "fac"],
        "cowgirl",
    );
    if_in_then_add(
        stage_tags,
        rimtags,
        &["svp", "fvp", "sdv", "fdv", "scg", "fcg", "sdp", "fdp"],
        "vaginal",
    );
    if_in_then_add(
        stage_tags,
        rimtags,
        &["sap", "fap", "sda", "fda", "sac", "fac", "sdp", "fdp"],
        "anal",
    );
    if stage_tags.iter().any(|t| t == "blowjob") {
        if_then_add(
            stage_tags,
            NO_LOOKUP,
            &["vaginal"],
            &["anal"],
            &["spitroast"],
        );
        if_then_add(
            stage_tags,
            NO_LOOKUP,
            &["anal"],
            &["vaginal"],
            &["spitroast"],
        );
        if stage_tags.iter().any(|t| t == "vaginal") && stage_tags.iter().any(|t| t == "anal") {
            // unconditional push, exactly like the original (no duplicate check)
            stage_tags.push("triplepenetration".to_string());
        }
    }
    if rimtags.iter().any(|t| t == "sdp" || t == "fdp") {
        bulk_add(stage_tags, &["doublepenetration"]);
    }
    if_in_then_add(
        stage_tags,
        rimtags,
        &[
            "fst", "bst", "fvp", "fap", "fcg", "fac", "fdp", "fdv", "fda", "fhj", "ftf", "fmf",
            "ffj", "fbj",
        ],
        "posfast",
    );
    if_in_then_add(
        stage_tags,
        rimtags,
        &[
            "sst", "svp", "sap", "scg", "sac", "sdp", "sdv", "sda", "shj", "stf", "smf", "sfj",
            "kis", "sbj",
        ],
        "posslow",
    );
    if !if_any_found::<_, &str>(stage_tags.as_slice(), keywords::HENTAIRIM_TAGS, &[])
        && !if_any_found::<_, &str>(stage_tags.as_slice(), &["eno", "eni"], &[])
    {
        bulk_add(stage_tags, &["leadin"]);
    }
}

/// Derives position-level (inter) tags from the HentaiRim codes already on a position's tags.
pub fn implement_position_tags(pos_tags: &mut Vec<String>) {
    if_then_add(pos_tags, NO_LOOKUP, &["ldi"], NONE, &["LeadIn"]);
    if_then_add(pos_tags, NO_LOOKUP, &["kis"], NONE, &["bKissing"]);
    if_then_add(
        pos_tags,
        NO_LOOKUP,
        &["sst", "fst", "bst"],
        NONE,
        &["pStimulation"],
    );
    if_then_add(pos_tags, NO_LOOKUP, &["shj", "fhj"], NONE, &["pHandJob"]);
    if_then_add(pos_tags, NO_LOOKUP, &["sfj", "ffj"], NONE, &["pFootJob"]);
    if_then_add(pos_tags, NO_LOOKUP, &["stf", "ftf"], NONE, &["pBoobJob"]);
    if_then_add(
        pos_tags,
        NO_LOOKUP,
        &["cun", "sbj", "fbj"],
        NONE,
        &["aOral"],
    );
    if_then_add(pos_tags, NO_LOOKUP, &["smf", "fmf"], NONE, &["pOral"]);
    if_then_add(pos_tags, NO_LOOKUP, &["sdv", "fdv"], NONE, &["aVaginal"]);
    if_then_add(
        pos_tags,
        NO_LOOKUP,
        &["svp", "fvp", "scg", "fcg", "sdp", "fdp"],
        NONE,
        &["pVaginal"],
    );
    if_then_add(pos_tags, NO_LOOKUP, &["sda", "fda"], NONE, &["aAnal"]);
    if_then_add(
        pos_tags,
        NO_LOOKUP,
        &["sap", "fap", "sac", "fac", "sdp", "fdp"],
        NONE,
        &["pAnal"],
    );
}
