//! Per-actor sex / submissive / vampire / scale inference, ported from `ActorUtils` in
//! `slsb-convert.py`.
//!
//! These operate on a scene's canonical per-actor identity ([`PositionInfo`], i.e.
//! `Scene.positions`) — the same objects [`super::guess_pos_tags`] reads — plus, for
//! [`process_pos_leadin`], a single stage's [`Position`]. There is no orchestrator wiring
//! these in yet (see the handoff doc); once there is, the call order should match
//! `PackageProcessor.process_scene`'s per-position loop:
//! [`relax_creature_gender`] → `TagsRepairer::fix_vampire_tags` (already ported) →
//! [`process_pos_flag_futa_1`] → [`process_pos_flag_sub`] →
//! (`ParamUtils.incorporate_slal_json_data`, superseded — see [`actor_has_schlong`] /
//! [`actor_has_strap_on`]) → [`process_pos_flag_vampire`] → [`process_pos_flag_futa_3`] →
//! [`process_pos_scaling`].
//!
//! ## Deliberate differences from the Python
//!
//! - [`process_pos_flag_futa_2`] and [`allow_flexible_futa`] no longer take `actor_key` /
//!   `pos_num` to look up `StoredData.tmp_params['has_schlong'/'has_strap_on']`. The Python
//!   built those as comma-joined strings of actor numbers during JSON parsing (via
//!   `ParamUtils`, itself superseded — see the handoff doc §2), then checked membership with
//!   a **substring** test (`actor_key[1:] in "...‍"`), which is itself fragile (e.g. the digit
//!   `"1"` is a substring of `"12"`). Since the Rust import already stores `schlong`/
//!   `strap_on` directly on every stage's [`Position`], the per-actor flag can just be read
//!   straight off the already-imported [`Stage`]s — see [`actor_has_schlong`] /
//!   [`actor_has_strap_on`]. Callers pass the resulting `bool`s in directly.
//! - `ActorUtils.process_pos_animobjects` is **not** ported: it copied `anim_obj` from
//!   `StoredData.slal_fnislists_data`, which came from `Parsers.parse_slal_fnislists` — not
//!   ported either, since its only other consumers (`ConvertUtils.hardlink_hkx_files`,
//!   `Editors.edit_output_fnis`) are part of the obsolete subprocess pipeline. `anim_obj` is
//!   already populated natively by `package::io::enrich::enrich_from_fnis_animlists`. If a
//!   gap shows up in practice, revisit this rather than re-adding the old data source.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/actor_utils.rs"]
mod tests;

use super::guess_pos_tags::PosCounts;
use super::tag_utils::if_any_found;
use crate::project::package::scene::position::Position;
use crate::project::package::scene::position_info::PositionInfo;
use crate::project::package::scene::stage::Stage;

/// True if any stage has a nonzero `schlong` value for the actor at `pos_num`. Replaces
/// `StoredData.tmp_params['has_schlong']` (see module docs).
pub fn actor_has_schlong(stages: &[Stage], pos_num: usize) -> bool {
    stages
        .iter()
        .any(|s| s.positions.get(pos_num).is_some_and(|p| p.schlong != 0))
}

/// True if any stage has `strap_on` set for the actor at `pos_num`. Replaces
/// `StoredData.tmp_params['has_strap_on']` (see module docs).
pub fn actor_has_strap_on(stages: &[Stage], pos_num: usize) -> bool {
    stages
        .iter()
        .any(|s| s.positions.get(pos_num).is_some_and(|p| p.strap_on))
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

/// Races the `hcos`-dominance rule below applies to (ported inline from the Python's set
/// literal in `process_pos_flag_sub`).
const HCOS_DOMINANT_RACES: &[&str] = &["Rabbit", "Skeever", "Horse"];

/// `ActorUtils.process_pos_flag_sub`. `counts` must be `PosCounts::from_positions` over the
/// same scene's positions (same struct [`super::guess_pos_tags::guess_missing_pos_tags`]
/// uses — `male`/`female` here are its *total* counts, not the `human_*`/`cre_*` splits).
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

/// `ActorUtils.process_pos_flag_futa_2`. See module docs for why this takes `has_schlong` /
/// `has_strap_on` directly instead of `actor_key`.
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

/// `ActorUtils.process_pos_flag_futa_3`.
///
/// **Preserves a Python quirk on purpose:** the original's `billyy`/`2futa` branch checks
/// `pos_num == 0|1`, which in Python is `0 | 1` (bitwise OR) = `1`, i.e. `pos_num == 1` —
/// *not* "`pos_num` is 0 or 1" as the `0|1` almost certainly was meant to read. Kept exact
/// for identical output; change to `pos_num == 0 || pos_num == 1` if the intent should win
/// instead.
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

/// `ActorUtils.process_pos_flag_vampire`. `event_name` is matched as given (case-sensitive
/// substring, like the rest of `if_any_found`'s callers in this crate); lowercase it first if
/// the source isn't already lowercase.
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

/// `ActorUtils.process_pos_scaling`.
///
/// **Fixes a latent crash, documented rather than silently dropped:** the Python calls
/// `float(scaling_value.group(2))` unconditionally in the `elif scaling_value:` branch, but
/// `SCALING_PATTERN`'s value group is optional (a bare `"Set Scale"` with no number matches
/// with `group(2) is None`), which would raise `TypeError` in Python. Here, a `None` capture
/// just skips the scaling adjustments for that branch instead of panicking.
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

/// `ActorUtils.process_pos_leadin`.
///
/// **Not currently called in the Python either:** `PackageProcessor.process_stage` has this
/// call commented out (`#ActorUtils.process_pos_leadin(scene_tags, stage_pos)`). Ported for
/// parity and available if the orchestrator decides to enable it, but it should stay unwired
/// by default to match current upstream behavior.
pub fn process_pos_leadin(scene_tags: &[String], stage_pos: &mut Position) {
    if scene_tags.iter().any(|t| t == "leadin") {
        stage_pos.strip_data.default = false;
        stage_pos.strip_data.helmet = true;
        stage_pos.strip_data.gloves = true;
    }
}

/// `ActorUtils.allow_flexible_futa`.
///
/// **Flag worth a second look before wiring up:** in the Python, the only call site
/// (`ParamUtils.incorporate_slal_json_data`) always passes `flexibility_lvl=3`, which makes
/// the `flexibility_lvl > 2` branch below — `futa = true` **unconditionally** for any
/// non-stricter, non-explicitly-futa, Human position — always fire once the earlier guards
/// pass. That branch is kept faithfully, but it is a very permissive default (effectively:
/// "any Human actor whose scene doesn't already say `futa`, with `stricter_futa` off, becomes
/// futa"). Decide deliberately what `flexibility_lvl` the orchestrator should pass; don't
/// default to `3` without reading this.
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
