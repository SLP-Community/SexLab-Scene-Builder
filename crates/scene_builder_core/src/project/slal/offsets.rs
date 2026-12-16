//! Converts legacy SexLab / SLAL / InvisFurn offsets to and from SexLab P+ coordinates.

#[cfg(test)]
#[path = "../../../tests/unit/project/slal/offsets.rs"]
mod tests;

use super::super::package::scene::stage::Stage;
use crate::definitions::Offset;

// Marker offsets relative to SexLab P+'s furniture anchor.
const MARKER_TABLE: Offset = Offset {
    x: 0.0,
    y: -22.9,
    z: 0.0,
    r: 0.0,
};
const MARKER_COUNTER: Offset = Offset {
    x: 0.0,
    y: -22.1,
    z: 0.0,
    r: 0.0,
};
const MARKER_WALL: Offset = Offset {
    x: 0.0,
    y: -28.5,
    z: 0.0,
    r: 0.0,
};
const MARKER_ALCHEMY: Offset = Offset {
    x: 0.0,
    y: -18.3,
    z: 0.0,
    r: 0.0,
};
const MARKER_ENCHANTING: Offset = Offset {
    x: 0.0,
    y: -16.7,
    z: 0.0,
    r: 0.0,
};
const MARKER_WORKBENCH: Offset = Offset {
    x: 0.0,
    y: -22.9,
    z: 0.0,
    r: 0.0,
};
const MARKER_BENCH: Offset = Offset {
    x: 0.0,
    y: 36.0,
    z: 0.0,
    r: 180.0,
};
const MARKER_THRONE: Offset = Offset {
    x: 0.0,
    y: 49.0,
    z: 0.0,
    r: 180.0,
};

/// Applies legacy SexLab's `sslBaseAnimation.CalcCenterAdjuster` to a stage's position
/// offsets (`offset.y`). Solo stages (`positions.len() <= 1`) are left unchanged.
pub fn apply_legacy_center_adjust(stage: &mut Stage) {
    if stage.positions.len() <= 1 {
        return;
    }
    // Matches `CalcCenterAdjuster`: scan backwards, keep the first largest `|forward|`.
    let mut adjuster = 0.0_f32;
    for pos in stage.positions.iter().rev() {
        let forward = pos.offset.y;
        if forward.abs() > adjuster.abs() {
            adjuster = forward;
        }
    }
    let center_adjust = adjuster * -0.5;
    if center_adjust != 0.0 {
        for pos in &mut stage.positions {
            pos.offset.y += center_adjust;
            if pos.offset.y == 0.0 {
                pos.offset.y = 0.0; // avoid -0.0
            }
        }
    }
}

/// Per-stage `forward` compensation so legacy `CalcCenterAdjuster` reproduces each `offset.y`.
pub fn slal_forward_compensation(stage: &Stage) -> f32 {
    if stage.positions.len() <= 1 {
        return 0.0;
    }
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for pos in &stage.positions {
        min_y = min_y.min(pos.offset.y);
        max_y = max_y.max(pos.offset.y);
    }
    let comp = if min_y + max_y >= 0.0 { max_y } else { min_y };
    if comp == 0.0 { 0.0 } else { comp }
}

/// Furniture offset aligning an `InvisFurn` scene with P+. `None` for other scenes.
pub fn invisfurn_furniture_offset(
    pack_name: &str,
    scene_name: &str,
    tags: &[String],
) -> Option<Offset> {
    if !is_invisfurn_scene(pack_name, scene_name, tags) {
        return None;
    }

    // 1. Prefer explicit FurnitureMarkerSex marker tags (`FurnitureMarkerSexAPI.psc`).
    let has_tag = |needle: &str| tags.iter().any(|t| t.eq_ignore_ascii_case(needle));
    let has_any_tag = |needles: &[&str]| needles.iter().any(|n| has_tag(n));

    if has_tag("counter") {
        return Some(MARKER_COUNTER);
    }
    if has_tag("table") {
        return Some(MARKER_TABLE);
    }
    if has_any_tag(&["wall", "wallbaseboard"]) {
        return Some(MARKER_WALL);
    }
    if has_tag("alchemywb") {
        return Some(MARKER_ALCHEMY);
    }
    if has_tag("enchantingwb") {
        return Some(MARKER_ENCHANTING);
    }
    if has_tag("workbench") {
        return Some(MARKER_WORKBENCH);
    }
    if has_any_tag(&["throne", "throneriften", "thronenordic"]) {
        return Some(MARKER_THRONE);
    }
    if has_any_tag(&["bench", "benchcommon", "benchnoble4"]) {
        return Some(MARKER_BENCH);
    }
    if has_any_tag(&[
        "chair",
        "chairgeneric",
        "chairlowback",
        "chairbackless",
        "chairnoble",
        "bed",
        "doublebed",
    ]) {
        return None;
    }

    // 2. Fallback to scene-name keywords for InvisFurn packs that omit the furniture tag.
    let name = scene_name.to_lowercase();
    if name.contains("counter") {
        return Some(MARKER_COUNTER);
    }
    if name.contains("alchemy") {
        return Some(MARKER_ALCHEMY);
    }
    if name.contains("enchant") {
        return Some(MARKER_ENCHANTING);
    }
    if name.contains("workbench") {
        return Some(MARKER_WORKBENCH);
    }
    if name.contains("table") {
        return Some(MARKER_TABLE);
    }
    if name.contains("wall") {
        return Some(MARKER_WALL);
    }
    if name.contains("throne") {
        return Some(MARKER_THRONE);
    }
    if name.contains("bench") {
        return Some(MARKER_BENCH);
    }

    None
}

/// Furniture types that make P+ treat an `InvisFurn` scene as furniture. `None` if not applicable.
pub fn invisfurn_furniture_types(
    pack_name: &str,
    scene_name: &str,
    tags: &[String],
) -> Option<Vec<String>> {
    if !is_invisfurn_scene(pack_name, scene_name, tags) {
        return None;
    }

    let to_vec = |items: &[&str]| items.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    let beds = || to_vec(&["BedRoll", "BedSingle", "BedDouble"]);
    let walls = || to_vec(&["Wall", "Railing"]);
    let chairs_and_thrones = || {
        to_vec(&[
            "Chair",
            "ChairCommon",
            "ChairWood",
            "ChairBar",
            "ChairNoble",
            "ChairMisc",
            "Throne",
            "ThroneRiften",
            "ThroneNordic",
        ])
    };
    let thrones = || to_vec(&["Throne", "ThroneRiften", "ThroneNordic"]);
    let benches = || to_vec(&["Bench", "BenchNoble"]);

    // 1. Prefer explicit FurnitureMarkerSex marker tags.
    let has_tag = |needle: &str| tags.iter().any(|t| t.eq_ignore_ascii_case(needle));
    let has_any_tag = |needles: &[&str]| needles.iter().any(|n| has_tag(n));

    if has_tag("counter") {
        return Some(to_vec(&["TableCounter"]));
    }
    if has_tag("table") {
        return Some(to_vec(&["Table"]));
    }
    if has_any_tag(&["wall", "wallbaseboard"]) {
        return Some(walls());
    }
    if has_tag("alchemywb") {
        return Some(to_vec(&["CraftAlchemy"]));
    }
    if has_tag("enchantingwb") {
        return Some(to_vec(&["CraftEnchanting"]));
    }
    if has_tag("workbench") {
        return Some(to_vec(&["CraftWorkbench"]));
    }
    if has_any_tag(&["throne", "throneriften", "thronenordic"]) {
        return Some(thrones());
    }
    if has_any_tag(&["bench", "benchcommon", "benchnoble4"]) {
        return Some(benches());
    }
    if has_any_tag(&[
        "chair",
        "chairgeneric",
        "chairlowback",
        "chairbackless",
        "chairnoble",
    ]) {
        return Some(chairs_and_thrones());
    }
    if has_any_tag(&["bed", "doublebed", "doublebeds"]) {
        return Some(beds());
    }

    // 2. Fallback to scene-name keywords for InvisFurn packs that omit the furniture tag.
    let name = scene_name.to_lowercase();
    if name.contains("counter") {
        return Some(to_vec(&["TableCounter"]));
    }
    if name.contains("alchemy") {
        return Some(to_vec(&["CraftAlchemy"]));
    }
    if name.contains("enchant") {
        return Some(to_vec(&["CraftEnchanting"]));
    }
    if name.contains("workbench") {
        return Some(to_vec(&["CraftWorkbench"]));
    }
    if name.contains("table") {
        return Some(to_vec(&["Table"]));
    }
    if name.contains("wall") {
        return Some(walls());
    }
    if name.contains("throne") {
        return Some(thrones());
    }
    if name.contains("bench") {
        return Some(benches());
    }
    if name.contains("chair") {
        return Some(chairs_and_thrones());
    }
    if name.contains("bed") {
        return Some(beds());
    }

    None
}

fn is_invisfurn_scene(pack_name: &str, scene_name: &str, tags: &[String]) -> bool {
    if tags.iter().any(|t| {
        t.eq_ignore_ascii_case("invisfurn")
            || t.eq_ignore_ascii_case("invfurn")
            || t.eq_ignore_ascii_case("invisible obj")
    }) {
        return true;
    }
    pack_name.to_ascii_lowercase().contains("invis")
        || scene_name.to_ascii_lowercase().contains("invis")
}
