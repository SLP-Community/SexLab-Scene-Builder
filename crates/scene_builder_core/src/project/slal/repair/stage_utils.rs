//! Scene-furniture inference from scene names and tags.

#[cfg(test)]
#[path = "../../../../tests/unit/project/slal/repair/stage_utils.rs"]
mod tests;

use super::keywords::{self, allowed_furn};
use super::tag_utils::bulk_add;
use crate::definitions::FurnitureData;

/// Scene furniture inference. `cre_count` comes from [`PosCounts`](super::guess_pos_tags::PosCounts).
pub fn process_scene_furniture(
    scene_name: &str,
    scene_tags: &mut Vec<String>,
    furniture: &mut FurnitureData,
    pos_length: usize,
    anim_obj_found: bool,
    cre_count: u32,
) {
    incorporate_allowbed(scene_tags, furniture, pos_length, anim_obj_found, cre_count);
    incorporate_invisfurn(scene_name, scene_tags, furniture);
}

fn incorporate_allowbed(
    scene_tags: &mut Vec<String>,
    furniture: &mut FurnitureData,
    pos_length: usize,
    anim_obj_found: bool,
    cre_count: u32,
) {
    if anim_obj_found || pos_length > 2 {
        return;
    }
    let has = |t: &str| scene_tags.iter().any(|x| x == t);
    if has("invisfurn") || !has("lying") || cre_count > 0 {
        return;
    }
    furniture.allow_bed = true;
    bulk_add(scene_tags, &["allowbed"]);
}

/// Rules are independent, so the last matching keyword wins.
fn incorporate_invisfurn(scene_name: &str, scene_tags: &[String], furniture: &mut FurnitureData) {
    if !scene_tags.iter().any(|t| t == "invisfurn") {
        return;
    }
    let name = scene_name.to_lowercase();
    let to_vec = |cat: &str| -> Vec<String> {
        allowed_furn(cat)
            .unwrap_or_default()
            .iter()
            .map(|s| s.to_string())
            .collect()
    };

    if name.contains("bed") {
        furniture.furni_types = to_vec("beds");
    }
    if name.contains("chair") {
        let mut types = to_vec("chairs");
        types.extend(to_vec("thrones"));
        furniture.furni_types = types;
    }
    if name.contains("wall") {
        furniture.furni_types = to_vec("walls");
    }
    if name.contains("table") {
        if let Some(first) = keywords::allowed_furn("tables").and_then(|v| v.first()) {
            furniture.furni_types = vec![first.to_string()];
        }
    }
    if name.contains("counter") {
        if let Some(second) = keywords::allowed_furn("tables").and_then(|v| v.get(1)) {
            furniture.furni_types = vec![second.to_string()];
        }
    }
}
