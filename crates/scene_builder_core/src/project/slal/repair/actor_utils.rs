//! Per-actor sex, submissive, vampire and scale inference, ported from the converter.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/actor_utils.rs"]
mod tests;

use super::guess_pos_tags::PosCounts;
use super::tag_utils::if_any_found;
use crate::project::package::scene::position::Position;
use crate::project::package::scene::position_info::PositionInfo;
use crate::project::package::scene::stage::Stage;

/// True if any stage has a nonzero `schlong` for the actor at `pos_num`.
pub fn actor_has_schlong(stages: &[Stage], pos_num: usize) -> bool {
    stages
        .iter()
        .any(|s| s.positions.get(pos_num).is_some_and(|p| p.slal_opts.schlong != 0))
}

/// True if any stage has `strap_on` set for the actor at `pos_num`.
pub fn actor_has_strap_on(stages: &[Stage], pos_num: usize) -> bool {
    stages
        .iter()
        .any(|s| s.positions.get(pos_num).is_some_and(|p| p.slal_opts.strap_on))
}

/// `ActorUtils.process_pos_flag_futa_1`. `event_name` is lowercased internally.
pub fn process_pos_flag_futa_1(
    scene_tags: &[String],
    scene_pos: &mut PositionInfo,
    pos_length: usize,
    pos_num: usize,
    event_name: &str,
) {
    let has = |t: &str| scene_tags.iter().any(|x| x == t);
    if !has("futa") {
        return;
    }
    let event = event_name.to_lowercase();
    if event.contains("kom_futaduo") {
        scene_pos.sex.female = false;
        scene_pos.sex.male = true;
    }
    if event.contains("futafurniture01(bed)") {
        if pos_num == 0 {
            scene_pos.sex.female = false;
            scene_pos.sex.futa = true;
        }
        if pos_num == 1 {
            scene_pos.sex.male = false;
            scene_pos.sex.female = true;
        }
    }
    if has("gs") && has("mf") && pos_length == 2 && !scene_pos.sex.male && pos_num == 1 {
        scene_pos.sex.female = false;
        scene_pos.sex.futa = true;
    }
}

/// Races the `hcos`-dominance rule applies to.
const HCOS_DOMINANT_RACES: &[&str] = &["Rabbit", "Skeever", "Horse"];

/// Like the converter's `process_pos_flag_sub`, using total counts.
pub fn process_pos_flag_sub(
    scene_tags: &[String],
    scene_pos: &mut PositionInfo,
    pos_num: usize,
    sub_tags: &[String],
    is_sub_scene: bool,
    counts: &PosCounts,
) {
    if !is_sub_scene {
        return;
    }
    let has = |t: &str| scene_tags.iter().any(|x| x == t);

    if counts.straight && counts.female == 1 && !has("femdom") && scene_pos.sex.female {
        scene_pos.submissive = true;
    }
    if counts.straight && counts.female == 2 && !has("femdom") && scene_pos.sex.female {
        scene_pos.submissive = true;
    }
    if counts.straight && (has("femdom") || has("ffffm")) && scene_pos.sex.male {
        scene_pos.submissive = true;
    }
    if counts.gay
        && ((counts.male == 2 && pos_num == 0)
            || (has("hcos") && HCOS_DOMINANT_RACES.contains(&scene_pos.race.as_str())))
    {
        scene_pos.submissive = true;
    }
    if counts.lesbian && pos_num == 0 {
        scene_pos.submissive = true;
    }

    let sub_has = |kw: &[&str]| sub_tags.iter().any(|t| kw.iter().any(|k| *k == t.as_str()));
    if sub_has(&["unconscious", "gore", "amputee"]) && scene_pos.submissive {
        scene_pos.submissive = false;
        scene_pos.dead = true;
    }
}

/// Like `process_pos_flag_futa_2`, taking flags directly.
pub fn process_pos_flag_futa_2(
    scene_tags: &[String],
    scene_pos: &mut PositionInfo,
    has_schlong: bool,
    has_strap_on: bool,
) {
    let has = |t: &str| scene_tags.iter().any(|x| x == t);
    if !has("futa") {
        return;
    }
    if has("anubs") && (has("ff") || has("fff")) && has_schlong {
        scene_pos.sex.female = false;
        scene_pos.sex.futa = true;
    }
    if (has("flufyfox") || has("milky")) && has_strap_on {
        scene_pos.sex.female = false;
        scene_pos.sex.futa = true;
    }
}

/// Like `process_pos_flag_futa_3`. Keeps the converter's `pos_num == 0|1` quirk (true only for 1).
pub fn process_pos_flag_futa_3(
    scene_tags: &[String],
    scene_pos: &mut PositionInfo,
    pos_length: usize,
    pos_num: usize,
) {
    let has = |t: &str| scene_tags.iter().any(|x| x == t);
    if !has("futa") {
        return;
    }
    if has("solo")
        || has("futaall")
        || (has("anubs") && has("mf"))
        || (has("ff") && (has("frotting") || has("milking")))
    {
        if scene_pos.sex.female {
            scene_pos.sex.female = false;
            scene_pos.sex.futa = true;
        }
    } else if has("billyy") && has("2futa") && pos_length == 3 {
        if pos_num == 1 {
            scene_pos.sex.female = false;
            scene_pos.sex.futa = true;
        }
    } else if has("ff") && scene_pos.sex.male {
        scene_pos.sex.male = false;
        scene_pos.sex.futa = true;
    }
}

/// Like `process_pos_flag_vampire`. Case-sensitive substring match on `event_name`.
pub fn process_pos_flag_vampire(
    scene_tags: &[String],
    scene_pos: &mut PositionInfo,
    event_name: &str,
) {
    if !scene_tags.iter().any(|t| t == "vampire") {
        return;
    }
    let keywords = [
        "vampirefemale",
        "vampirelesbian",
        "femdom",
        "cowgirl",
        "vampfeedf",
    ];
    if if_any_found(scene_tags, &keywords, &[event_name]) && scene_pos.sex.female {
        scene_pos.vampire = true;
    } else if scene_pos.sex.male {
        scene_pos.vampire = true;
    }
}

/// Like `process_pos_scaling`. A missing scale value skips the adjustment instead of panicking.
pub fn process_pos_scaling(scene_name: &str, scene_tags: &[String], scene_pos: &mut PositionInfo) {
    let has = |t: &str| scene_tags.iter().any(|x| x == t);
    if !(has("bigguy") || has("scaling")) {
        return;
    }
    let name = scene_name.to_lowercase();

    if let Some(caps) = super::keywords::bigguy_pattern().captures(&name) {
        if let Some(value) = caps.get(2).and_then(|m| m.as_str().parse::<f32>().ok()) {
            if scene_pos.sex.male {
                scene_pos.scale = round2(value);
            }
        }
        return;
    }
    if let Some(caps) = super::keywords::scaling_pattern().captures(&name) {
        if let Some(value) = caps.get(2).and_then(|m| m.as_str().parse::<f32>().ok()) {
            let value = round2(value);
            if name.contains("gs orc") && scene_pos.sex.male {
                scene_pos.scale = value;
            }
            if name.contains("gs giantess") && scene_pos.sex.female {
                scene_pos.scale = value;
            }
            if name.contains("hcos small") && scene_pos.race == "Dragon" {
                scene_pos.scale = value;
            }
        }
        return;
    }
    if scene_pos.sex.male && scene_pos.race == "Human" {
        scene_pos.scale = 1.15;
    }
}

fn round2(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}

/// Like `process_pos_leadin`. Unused by default, matching the converter.
pub fn process_pos_leadin(scene_tags: &[String], stage_pos: &mut Position) {
    if scene_tags.iter().any(|t| t == "leadin") {
        stage_pos.strip_data.default = false;
        stage_pos.strip_data.helmet = true;
        stage_pos.strip_data.gloves = true;
    }
}

/// Like `allow_flexible_futa`. Only applied when the level is set explicitly.
pub fn allow_flexible_futa(
    scene_tags: &[String],
    scene_pos: &mut PositionInfo,
    stricter_futa: bool,
    flexibility_lvl: i32,
    has_strap_on: bool,
    counts: &PosCounts,
) {
    if stricter_futa
        || flexibility_lvl <= 0
        || scene_tags.iter().any(|t| t == "futa")
        || scene_pos.race != "Human"
    {
        return;
    }
    if flexibility_lvl > 0
        && counts.cre_count > 0
        && counts.human_male > 0
        && counts.human_female == 0
    {
        scene_pos.sex.futa = true;
    }
    if flexibility_lvl > 1 && has_strap_on {
        scene_pos.sex.futa = true;
    }
    if flexibility_lvl > 2 {
        scene_pos.sex.futa = true;
    }
}

/// `ActorUtils.relax_creature_gender`.
pub fn relax_creature_gender(scene_pos: &mut PositionInfo) {
    if super::keywords::FEM_CRE_BODY_ONLY.contains(&scene_pos.race.as_str()) {
        scene_pos.sex.female = true;
        scene_pos.sex.male = true;
    }
}
