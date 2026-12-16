//! Per-scene repair pass for a freshly imported legacy SLAL package. Opt-in; not run on every import.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/pipeline.rs"]
mod tests;

use std::collections::HashMap;

use super::guess_pos_tags::{self, PosCounts};
use super::slate::{self, SlateEntry};
use super::tag_utils::bulk_add;
use super::{actor_utils, stage_utils, tags_repairer};
use crate::project::constants::FLEXIBILITY_LVL_FUTA;
use crate::project::package::Package;
use crate::project::package::scene::Scene;

#[derive(Debug, Clone, Copy)]
pub struct RepairOptions {
    pub enforce_official_tags: bool,
    pub improve_action_tags: bool,
}

impl Default for RepairOptions {
    fn default() -> Self {
        Self {
            enforce_official_tags: true,
            improve_action_tags: true,
        }
    }
}

/// Runs the repair pass over every scene in `pkg`.
pub fn repair_package(pkg: &mut Package, slate_entries: &[SlateEntry]) {
    repair_package_with(pkg, slate_entries, RepairOptions::default());
}

pub fn repair_package_with(pkg: &mut Package, slate_entries: &[SlateEntry], opts: RepairOptions) {
    let anim_dir_name = pkg.fnis_mod_name();
    for scene in pkg.scenes.values_mut() {
        repair_scene_with(scene, &anim_dir_name, slate_entries, opts);
    }
}

/// Applies the flexible-futa rule to each position at `flexibility_lvl`. Level 0 disables it.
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

/// Runs the repair steps for one scene, in the converter's order.
pub fn repair_scene(scene: &mut Scene, anim_dir_name: &str, slate_entries: &[SlateEntry]) {
    repair_scene_with(
        scene,
        anim_dir_name,
        slate_entries,
        RepairOptions::default(),
    );
}

pub fn repair_scene_with(
    scene: &mut Scene,
    anim_dir_name: &str,
    slate_entries: &[SlateEntry],
    opts: RepairOptions,
) {
    let RepairOptions {
        enforce_official_tags,
        improve_action_tags,
    } = opts;
    // Tags are compared lowercase; original casing is restored where unchanged.
    let original_casing: HashMap<String, String> =
        scene.tags.iter().map(|t| (t.to_lowercase(), t.clone())).collect();
    for tag in &mut scene.tags {
        *tag = tag.to_lowercase();
    }

    apply_flexible_futa(scene, FLEXIBILITY_LVL_FUTA);

    // An empty first event becomes an empty string instead of crashing.
    let first_event_name = scene
        .stages
        .first()
        .and_then(|s| s.positions.first())
        .and_then(|p| p.event.first())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    slate::apply_slate_tags(&scene.name, &mut scene.tags, slate_entries);
    if enforce_official_tags {
        tags_repairer::update_scene_tags(
            &scene.name,
            &mut scene.tags,
            anim_dir_name,
            &first_event_name,
        );
        tags_repairer::fix_leadin_tag(&mut scene.tags);
    }

    if improve_action_tags {
        for (i, stage) in scene.stages.iter_mut().enumerate() {
            let stage_num = i + 1;
            slate::implement_slate_tags(
                &mut scene.tags,
                &mut stage.tags,
                stage_num,
                &mut stage.positions,
            );
        }
    }

    // Same value as the converter's incremental check, computed in one scan after the loop.
    let anim_obj_found = scene.stages.iter().any(|stage| {
        stage
            .positions
            .iter()
            .any(|p| !p.anim_obj.is_empty() && !p.anim_obj.to_lowercase().contains("cum"))
    });

    let has_cre_vamplord = scene.positions.iter().any(|p| p.race == "Vampire Lord");
    let sub_tags = if enforce_official_tags {
        tags_repairer::fix_submissive_tags(&scene.name, &mut scene.tags, anim_dir_name)
    } else {
        Vec::new()
    };
    let is_sub_scene = !sub_tags.is_empty();
    let counts = PosCounts::from_positions(&scene.positions);
    let pos_length = scene.positions.len();

    for pos_num in 0..pos_length {
        actor_utils::relax_creature_gender(&mut scene.positions[pos_num]);
        // Harmless to run per position; `bulk_add` is a no-op once set.
        if enforce_official_tags {
            tags_repairer::fix_vampire_tags(
                &scene.name,
                &mut scene.tags,
                &first_event_name,
                has_cre_vamplord,
            );
        }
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

    if enforce_official_tags {
        tags_repairer::fix_toys_tag(&mut scene.tags, anim_obj_found);
    }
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
        // SexLab P+ reads position tags for interaction detection only in scenes tagged PosTagged.
        if !scene.stages.is_empty() {
            bulk_add(&mut scene.tags, &["postagged"]);
        }
    }

    // These two packs are private.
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
