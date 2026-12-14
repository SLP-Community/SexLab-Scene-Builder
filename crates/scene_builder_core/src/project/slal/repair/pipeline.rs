//! Orchestrates the per-scene repair pass over a freshly-imported legacy SLAL [`Package`],
//! ported from `PackageProcessor.process_scene`/`process_stage` in `slsb-convert.py`.
//!
//! This is pure wiring: every rule it calls was already ported and tested (see the port
//! handoff doc, §1 and §3a). Entry points:
//!
//! - [`repair_scene`] — one scene, in the Python's `process_scene` order.
//! - [`repair_package`] — every scene in a [`Package`], given its SLATE action-log entries.
//! - [`repair_slal_pack`] — convenience wrapper that also loads the action logs from the
//!   pack's own directory ([`slate::load_slate_actionlogs_dir`]).
//!
//! **Not wired into [`Package::import_slal_pack_enriched`] here.** The handoff doc's open question —
//! whether this repair pass should run automatically on every legacy import, or stay an
//! opt-in step — is unresolved; calling it is left to whoever decides that, rather than
//! being forced on every caller of `import_slal_pack_enriched`.
//!
//! ## Deliberate omissions (kept out on purpose, not forgotten)
//!
//! - **`stage['tags'] = scene_tags + stage['tags']`** (the Python's final step) is not
//!   replicated. The Rust tag model keeps scene tags and stage tags as two distinct,
//!   non-overlapping sets (see `project::tags` and `Scene::add_tag`/`Stage::add_tag`); the
//!   Python only flattened them together because its SLSB JSON had no separate scene-tag
//!   concept. Merging happens at export time instead (see [`slal::export`](super::super::export)).
//! - **`ActorUtils.process_pos_animobjects`**, **`ParamUtils.incorporate_slal_json_data`**,
//!   and **`ParamUtils.process_stage_params`** are not called: all three are superseded by
//!   data the native import already populates directly on `Position`/`Stage.extra` (see the
//!   handoff doc §2). There is nothing left for them to do here.
//! - **`ActorUtils.allow_flexible_futa`** is not called from [`repair_scene`]. Its one Python
//!   call site (`ParamUtils.incorporate_slal_json_data`) always passed `flexibility_lvl=3`.
//!   It is applied at the end of SLAL import instead, via [`apply_flexible_futa_package`] and
//!   `constants::FLEXIBILITY_LVL_FUTA` (see `Package::parse_slal_json`), so the editor shows
//!   the futa flag and the output matches the convert script.
//! - **`ActorUtils.process_pos_leadin`** is not called, matching the Python: its own call
//!   site in `process_stage` is commented out there too.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/pipeline.rs"]
mod tests;

use std::collections::HashMap;
use std::path::Path;

use crate::project::package::scene::Scene;
use crate::project::package::Package;

use super::actor_utils;
use super::guess_pos_tags::{self, PosCounts};
use super::slate::{self, SlateEntry};
use super::stage_utils;
use super::tag_utils::bulk_add;
use super::tags_repairer;

/// Runs the repair pass over every scene in `pkg`, using `pkg.fnis_mod_name()` (resolved
/// `anim_dir_name`, falling back to `pack_name`) as the `anim_dir_name` the Python passed to
/// every scene.
pub fn repair_package(pkg: &mut Package, slate_entries: &[SlateEntry]) {
    let anim_dir_name = pkg.fnis_mod_name();
    for scene in pkg.scenes.values_mut() {
        repair_scene(scene, &anim_dir_name, slate_entries);
    }
}

/// `ActorUtils.allow_flexible_futa` over every position of one scene, at `flexibility_lvl`
/// (see [`FLEXIBILITY_LVL_FUTA`](crate::project::constants::FLEXIBILITY_LVL_FUTA)).
///
/// Like the Python, the actor line-up counts are taken once before the loop, so a position
/// flipped to futa here does not change the counts the later positions are judged against.
/// `stricter_futa` is always off: set the level to `0` to disable the behavior.
pub fn apply_flexible_futa(scene: &mut Scene, flexibility_lvl: i32) {
    let counts = PosCounts::from_positions(&scene.positions);
    for pos_num in 0..scene.positions.len() {
        let has_strap_on = actor_utils::actor_has_strap_on(&scene.stages, pos_num);
        actor_utils::allow_flexible_futa(
            &scene.tags,
            &mut scene.positions[pos_num],
            false,
            flexibility_lvl,
            has_strap_on,
            &counts,
        );
    }
}

/// [`apply_flexible_futa`] for every scene in `pkg`.
pub fn apply_flexible_futa_package(pkg: &mut Package, flexibility_lvl: i32) {
    for scene in pkg.scenes.values_mut() {
        apply_flexible_futa(scene, flexibility_lvl);
    }
}

/// Loads the pack's SLATE/HentaiRim action logs from `pack_dir` and runs [`repair_package`].
/// Convenience for the common case ([`Package::import_slal_pack_enriched`]'s own directory); call
/// [`repair_package`] directly if the entries are already loaded or come from elsewhere.
pub fn repair_slal_pack(pkg: &mut Package, pack_dir: &Path) -> Result<(), String> {
    let slate_entries = slate::load_slate_actionlogs_dir(pack_dir)?;
    repair_package(pkg, &slate_entries);
    Ok(())
}

/// Runs the repair pass over one scene, in the same order as `PackageProcessor.process_scene`:
///
/// 1. [`slate::apply_slate_tags`] (SLATE `addtag`/`removetag` log edits)
/// 2. [`tags_repairer::update_scene_tags`]
/// 3. [`tags_repairer::fix_leadin_tag`]
/// 4. per stage: [`slate::implement_slate_tags`]
/// 5. [`tags_repairer::fix_submissive_tags`]
/// 6. per position: [`actor_utils::relax_creature_gender`] →
///    [`tags_repairer::fix_vampire_tags`] → [`actor_utils::process_pos_flag_futa_1`] →
///    [`actor_utils::process_pos_flag_sub`] → [`actor_utils::process_pos_flag_futa_2`] →
///    [`actor_utils::process_pos_flag_vampire`] → [`actor_utils::process_pos_flag_futa_3`] →
///    [`actor_utils::process_pos_scaling`]
/// 7. [`tags_repairer::fix_toys_tag`]
/// 8. [`stage_utils::process_scene_furniture`]
/// 9. [`guess_pos_tags::guess_missing_pos_tags`] (only when `scene_tags` has no `postagged`),
///    then `postagged` is added to the scene tags
///
/// `anim_dir_name` is the pack's resolved `AnimDirName` (`Package::pack_name` after
/// `discovery::resolve_anim_dir_name`, see the handoff doc §1), not the raw SLAL JSON `name`.
pub fn repair_scene(scene: &mut Scene, anim_dir_name: &str, slate_entries: &[SlateEntry]) {
    // All ported repair rules compare tags as lowercase strings (matching slsb-convert.py),
    // so tags are lowercased for the duration of this function. Original casing is restored
    // below for any tag that survives unchanged; official tags get re-capitalized afterward
    // by the caller's canonical-tag pass, and tags the rules add use their own literal case.
    let original_casing: HashMap<String, String> = scene
        .tags
        .iter()
        .map(|t| (t.to_lowercase(), t.clone()))
        .collect();
    for tag in &mut scene.tags {
        *tag = tag.to_lowercase();
    }

    // `first_event_name`: the Python read `stages[0]['positions'][0]['event'][0]`
    // unconditionally (crashing on an empty scene); an empty/missing event here just yields
    // an empty string, same effective behavior for every rule that consumes it.
    let first_event_name = scene
        .stages
        .first()
        .and_then(|s| s.positions.first())
        .and_then(|p| p.event.first())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    slate::apply_slate_tags(&scene.name, &mut scene.tags, slate_entries);
    tags_repairer::update_scene_tags(
        &scene.name,
        &mut scene.tags,
        anim_dir_name,
        &first_event_name,
    );
    tags_repairer::fix_leadin_tag(&mut scene.tags);

    for (i, stage) in scene.stages.iter_mut().enumerate() {
        let stage_num = i + 1;
        slate::implement_slate_tags(
            &mut scene.tags,
            &mut stage.tags,
            stage_num,
            &mut stage.positions,
        );
    }

    // Python computed this incrementally (stopping once true) purely as a micro-optimization;
    // scanning every stage up front after the loop above gives the identical final value.
    let anim_obj_found = scene.stages.iter().any(|stage| {
        stage
            .positions
            .iter()
            .any(|p| !p.anim_obj.is_empty() && !p.anim_obj.to_lowercase().contains("cum"))
    });

    let has_cre_vamplord = scene.positions.iter().any(|p| p.race == "Vampire Lord");
    let sub_tags = tags_repairer::fix_submissive_tags(&scene.name, &mut scene.tags, anim_dir_name);
    let is_sub_scene = !sub_tags.is_empty();
    let counts = PosCounts::from_positions(&scene.positions);
    let pos_length = scene.positions.len();

    for pos_num in 0..pos_length {
        actor_utils::relax_creature_gender(&mut scene.positions[pos_num]);
        // Called once per position, same as the Python — redundant (bulk_add is a no-op
        // once the tag is set) but harmless, and kept for identical call-order/output.
        tags_repairer::fix_vampire_tags(
            &scene.name,
            &mut scene.tags,
            &first_event_name,
            has_cre_vamplord,
        );
        actor_utils::process_pos_flag_futa_1(
            &scene.tags,
            &mut scene.positions[pos_num],
            pos_length,
            pos_num,
            &first_event_name,
        );
        actor_utils::process_pos_flag_sub(
            &scene.tags,
            &mut scene.positions[pos_num],
            pos_num,
            &sub_tags,
            is_sub_scene,
            &counts,
        );
        let has_schlong = actor_utils::actor_has_schlong(&scene.stages, pos_num);
        let has_strap_on = actor_utils::actor_has_strap_on(&scene.stages, pos_num);
        actor_utils::process_pos_flag_futa_2(
            &scene.tags,
            &mut scene.positions[pos_num],
            has_schlong,
            has_strap_on,
        );
        actor_utils::process_pos_flag_vampire(
            &scene.tags,
            &mut scene.positions[pos_num],
            &first_event_name,
        );
        actor_utils::process_pos_flag_futa_3(
            &scene.tags,
            &mut scene.positions[pos_num],
            pos_length,
            pos_num,
        );
        actor_utils::process_pos_scaling(&scene.name, &scene.tags, &mut scene.positions[pos_num]);
    }

    tags_repairer::fix_toys_tag(&mut scene.tags, anim_obj_found);
    stage_utils::process_scene_furniture(
        &scene.name,
        &mut scene.tags,
        &mut scene.furniture,
        pos_length,
        anim_obj_found,
        counts.cre_count,
    );

    if !scene.tags.iter().any(|t| t == "postagged") {
        guess_pos_tags::guess_missing_pos_tags(
            &scene.tags,
            &scene.positions,
            &mut scene.stages,
            is_sub_scene,
        );
        // SexLab P+ reads position tags for interaction detection (the
        // bFallbackToTagsForDetection fallback) only in scenes tagged PosTagged.
        if !scene.stages.is_empty() {
            bulk_add(&mut scene.tags, &["postagged"]);
        }
    }

    // Python: `if anim_dir_name in ('ZaZAnimsSLSB', 'DDSL'): scene['private'] = True`
    if anim_dir_name == "ZaZAnimsSLSB" || anim_dir_name == "DDSL" {
        scene.private = true;
    }

    for tag in &mut scene.tags {
        if let Some(orig) = original_casing.get(tag) {
            *tag = orig.clone();
        }
    }

    if let Some(pos) = scene.tags.iter().position(|t| t == "postagged") {
        let tag = scene.tags.remove(pos);
        scene.tags.push(tag);
    }
}
