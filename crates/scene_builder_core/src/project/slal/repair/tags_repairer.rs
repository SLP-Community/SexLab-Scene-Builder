//! Scene-tag repair rules, ported from `TagsRepairer` in `slsb-convert.py`.
//!
//! Order per scene, same as the converter's `process_scene`:
//! 1. [`super::slate::apply_slate_tags`] (SLATE log edits)
//! 2. [`update_scene_tags`]
//! 3. [`fix_leadin_tag`]
//! 4. for each stage (`stage_num = index + 1`): [`super::slate::implement_slate_tags`]
//! 5. [`fix_submissive_tags`]
//! 6. [`fix_vampire_tags`]
//! 7. [`fix_toys_tag`]

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/tags_repairer.rs"]
mod tests;

use super::keywords;
use super::tag_utils::{
    bulk_add, bulk_remove, if_any_found, if_then_add, if_then_remove, if_then_replace,
    remove_similar,
};

/// Matches the Python `''` argument to `if_then_remove`: an empty-string needle is a substring
/// of everything, so a rule using it **never fires**. The original script has this quirk in
/// the `furniture` and `leadin` removals; it is preserved here for identical output. Replace
/// with `&[]` to make those rules active.
const PYTHON_NOOP_GUARD: &[&str] = &[""];

pub fn update_scene_tags(
    scene_name: &str,
    tags: &mut Vec<String>,
    anim_dir_name: &str,
    event_name: &str,
) {
    let lookup = [
        scene_name.to_lowercase(),
        anim_dir_name.to_lowercase(),
        event_name.to_lowercase(),
    ];
    let lookup = &lookup[..];
    const NONE: &[&str] = &[];

    // tags corrections
    if_then_add(tags, lookup, &["laying"], &["eggs", "egg"], &["lying"]);
    if_then_remove(tags, &["laying", "lying"], &["eggs", "egg"], "laying");
    if_then_replace(tags, "invfurn", "invisfurn");
    if_then_replace(tags, "invisible obj", "invisfurn");
    if_then_replace(tags, "cunnilingius", "cunnilingus");
    if_then_replace(tags, "agressive", "aggressive");
    if_then_replace(tags, "femodm", "femdom");

    // furniture tags
    if_then_add(tags, lookup, &["inv"], NONE, &["invisfurn"]);
    if_then_add(tags, lookup, keywords::FURNITURE, NONE, &["furniture"]);
    if_then_remove(
        tags,
        &["invisfurn", "furniture"],
        PYTHON_NOOP_GUARD,
        "furniture",
    );

    // unofficial standardization
    if_then_add(
        tags,
        lookup,
        &[
            "femdom",
            "amazon",
            "cowgirl",
            "femaledomination",
            "female domination",
            "leito xcross standing",
        ],
        NONE,
        &["femdom"],
    );
    if_then_add(
        tags,
        lookup,
        &[
            "basescale",
            "base scale",
            "setscale",
            "set scale",
            "bigguy",
            "bigman",
        ],
        NONE,
        &["scaling"],
    );
    if_then_add(tags, lookup, keywords::FUTA, NONE, &["futa"]);
    bulk_remove(tags, &["vampire", "vampirelord"]); // added later after special checks

    // official standard tags
    if_then_add(
        tags,
        lookup,
        &["mage", "staff", "alteration", "rune", "magicdildo", "magic"],
        NONE,
        &["magic"],
    );
    if_then_add(
        tags,
        lookup,
        &["dp", "doublepen"],
        NONE,
        &["doublepenetration"],
    );
    if_then_add(
        tags,
        lookup,
        &["tp", "triplepen"],
        NONE,
        &["triplepenetration"],
    );
    if_then_add(
        tags,
        lookup,
        &["doublepenetration"],
        NONE,
        &["vaginal", "anal"],
    );
    if_then_add(
        tags,
        lookup,
        &["triplepenetration"],
        NONE,
        &["oral", "vaginal", "anal"],
    );
    if_then_add(tags, lookup, &["guro", "execution"], NONE, &["gore"]);
    if_then_add(tags, lookup, &["choke", "choking"], NONE, &["asphyxiation"]);
    if_then_add(tags, lookup, &["titfuck", "tittyfuck"], NONE, &["boobjob"]);
    if_then_add(tags, lookup, &["trib", "tribbing"], NONE, &["tribadism"]);
    if_then_add(tags, lookup, &["doggystyle", "doggy"], NONE, &["doggy"]);
    if_then_add(tags, lookup, &["facesit"], NONE, &["facesitting"]);
    if_then_add(tags, lookup, &["lotus"], NONE, &["lotusposition"]);
    if_then_add(tags, lookup, &["spank"], NONE, &["spanking"]);
    if_then_add(tags, lookup, &["rimjob"], NONE, &["rimming"]);
    if_then_add(tags, lookup, &["kiss"], NONE, &["kissing"]);
    if_then_add(tags, lookup, &["hold"], NONE, &["holding"]);
    if_then_add(tags, lookup, &["69"], NONE, &["sixtynine"]);
    if_then_add(tags, lookup, &["sixtynine"], NONE, &["oral"]);
    remove_similar(tags);
    bulk_remove(tags, &[""]);
}

/// Adds/removes the submissive-related scene tags according to keyword hits in the tags,
/// scene name and animation directory name. Returns the sub tags that ended up set, in the
/// order: unconscious, gore, amputee, ryona, humiliation, forced, asphyxiation, spanking,
/// dominant.
pub fn fix_submissive_tags(
    scene_name: &str,
    scene_tags: &mut Vec<String>,
    anim_dir_name: &str,
) -> Vec<String> {
    let s = scene_name.to_lowercase();
    let d = anim_dir_name.to_lowercase();
    let extra = [s.as_str(), d.as_str()];
    let found = |kw: &[&str]| if_any_found(scene_tags.as_slice(), kw, &extra);

    let mut forced = found(keywords::FORCED);
    if scene_tags.iter().any(|t| t == "aggressive") && found(keywords::USES_ONLY_AGG_TAG) {
        forced = true;
    }
    let flags: [(&str, bool); 9] = [
        ("unconscious", found(keywords::UNCONSCIOUS)),
        ("gore", found(&["guro", "gore"])),
        ("amputee", found(&["amputee"])),
        ("ryona", found(&["nya", "molag", "psycheslavepunishment"])),
        ("humiliation", found(&["humiliation", "punishment"])),
        ("forced", forced),
        ("asphyxiation", found(&["asphyxiation"])),
        ("spanking", found(&["spanking"])),
        ("dominant", found(keywords::DOMINANT)),
    ];

    let mut subtags_found = Vec::new();
    for (sub_tag, flag) in flags {
        if flag {
            subtags_found.push(sub_tag.to_string());
            if !scene_tags.iter().any(|t| t == sub_tag) {
                scene_tags.push(sub_tag.to_string());
            }
        } else if let Some(pos) = scene_tags.iter().position(|t| t == sub_tag) {
            scene_tags.remove(pos);
        }
    }
    subtags_found
}

/// Adds `leadin` when the scene has lead-in-style tags and none of the "real act" tags.
pub fn fix_leadin_tag(scene_tags: &mut Vec<String>) {
    if_then_remove(scene_tags, &["leadin"], PYTHON_NOOP_GUARD, "leadin");
    let has = |kw: &[&str]| {
        scene_tags
            .iter()
            .any(|t| kw.iter().any(|k| *k == t.as_str()))
    };
    if has(keywords::LEADIN) && !has(keywords::NOT_LEADIN) {
        bulk_add(scene_tags, &["leadin"]);
    }
}

/// `vampirelord` when a creature position is a Vampire Lord, else `vampire` when the event or
/// scene name mentions it. `event_name` is matched as given (case-sensitive), like the original.
pub fn fix_vampire_tags(
    scene_name: &str,
    scene_tags: &mut Vec<String>,
    event_name: &str,
    has_cre_vamplord: bool,
) {
    if has_cre_vamplord {
        bulk_add(scene_tags, &["vampirelord"]);
    } else if event_name.contains("vamp") || scene_name.to_lowercase().contains("vamp") {
        bulk_add(scene_tags, &["vampire"]);
    }
}

pub fn fix_toys_tag(scene_tags: &mut Vec<String>, anim_obj_found: bool) {
    if anim_obj_found {
        bulk_add(scene_tags, &["toys"]);
    } else {
        bulk_remove(scene_tags, &["toys"]);
    }
}
