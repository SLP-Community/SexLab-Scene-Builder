use super::*;
use crate::definitions::NanoID;
use crate::project::package::scene::position::Position;
use crate::project::package::scene::stage::Extra as StageExtra;

fn stage_with_y(ys: &[f32]) -> Stage {
    let positions = ys
        .iter()
        .map(|&y| {
            let mut p = Position::new(None);
            p.offset.y = y;
            p
        })
        .collect();
    Stage {
        id: NanoID("stg1".into()),
        name: String::new(),
        positions,
        tags: vec![],
        extra: StageExtra::default(),
    }
}

fn ys(stage: &Stage) -> Vec<f32> {
    stage.positions.iter().map(|p| p.offset.y).collect()
}

fn tags(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn center_adjust_leaves_solo_stage_unchanged() {
    let mut stage = stage_with_y(&[56.0]);
    apply_legacy_center_adjust(&mut stage);
    assert_eq!(ys(&stage), vec![56.0]);
}

#[test]
fn center_adjust_halves_shared_forward_for_multi_actor() {
    let mut table = stage_with_y(&[56.0, 56.0]);
    apply_legacy_center_adjust(&mut table);
    assert_eq!(ys(&table), vec![28.0, 28.0]);

    let mut wall = stage_with_y(&[-56.0, -56.0]);
    apply_legacy_center_adjust(&mut wall);
    assert_eq!(ys(&wall), vec![-28.0, -28.0]);

    let mut threesome = stage_with_y(&[-40.0, -40.0, -40.0]);
    apply_legacy_center_adjust(&mut threesome);
    assert_eq!(ys(&threesome), vec![-20.0, -20.0, -20.0]);
}

#[test]
fn center_adjust_centers_asymmetric_pair() {
    let mut pair = stage_with_y(&[0.0, 40.0]);
    apply_legacy_center_adjust(&mut pair);
    assert_eq!(ys(&pair), vec![-20.0, 20.0]);

    let mut skeever = stage_with_y(&[-13.0, 0.0]);
    apply_legacy_center_adjust(&mut skeever);
    assert_eq!(ys(&skeever), vec![-6.5, 6.5]);
}

#[test]
fn center_adjust_tie_breaker_matches_reverse_papyrus_order() {
    // In sslBaseAnimation.psc, CalcCenterAdjuster iterates backwards from Actors-1 down to 0
    // with strict `>`, so on a tie (+20 vs -20), the last actor (-20) wins -> +10 shift.
    let mut stage = stage_with_y(&[20.0, -20.0]);
    apply_legacy_center_adjust(&mut stage);
    assert_eq!(ys(&stage), vec![30.0, -10.0]);
}

#[test]
fn forward_compensation_inverts_center_adjust_for_all_distributions() {
    let cases: &[&[f32]] = &[
        &[15.0],
        &[0.0, 0.0],
        &[28.0, 28.0],
        &[-28.0, -28.0],
        &[-20.0, 20.0],
        &[-5.0, 15.0],
        &[-30.0, 10.0],
        &[-10.0, 5.0, 20.0],
    ];
    for &target in cases {
        let stage = stage_with_y(target);
        let comp = slal_forward_compensation(&stage);
        let exported: Vec<f32> = target.iter().map(|&y| y + comp).collect();
        let mut reimported = stage_with_y(&exported);
        apply_legacy_center_adjust(&mut reimported);
        assert_eq!(ys(&reimported), target, "round-trip failed for {target:?}");
    }
}

#[test]
fn invisfurn_marker_offsets_for_consistent_tag_types() {
    assert_eq!(
        invisfurn_furniture_offset(
            "Pack",
            "Anubs Adult Table (Invisible)",
            &tags(&["InvisFurn", "Table"])
        ),
        Some(Offset {
            x: 0.0,
            y: -22.9,
            z: 0.0,
            r: 0.0
        })
    );
    assert_eq!(
        invisfurn_furniture_offset("Pack", "Counter Sex", &tags(&["InvisFurn", "Counter"])),
        Some(Offset {
            x: 0.0,
            y: -22.1,
            z: 0.0,
            r: 0.0
        })
    );
    assert_eq!(
        invisfurn_furniture_offset(
            "Pack",
            "Wall Front",
            &tags(&["InvisFurn", "Wall", "WallBaseboard"])
        ),
        Some(Offset {
            x: 0.0,
            y: -28.5,
            z: 0.0,
            r: 0.0
        })
    );
    assert_eq!(
        invisfurn_furniture_offset("Pack", "Alchemy", &tags(&["InvisFurn", "AlchemyWB"])),
        Some(Offset {
            x: 0.0,
            y: -18.3,
            z: 0.0,
            r: 0.0
        })
    );
    assert_eq!(
        invisfurn_furniture_offset("Pack", "Enchant", &tags(&["InvisFurn", "EnchantingWB"])),
        Some(Offset {
            x: 0.0,
            y: -16.7,
            z: 0.0,
            r: 0.0
        })
    );
    assert_eq!(
        invisfurn_furniture_offset("Pack", "Bench", &tags(&["InvisFurn", "BenchNoble4"])),
        Some(Offset {
            x: 0.0,
            y: 36.0,
            z: 0.0,
            r: 180.0
        })
    );
    assert_eq!(
        invisfurn_furniture_offset(
            "Pack",
            "Throne Worship",
            &tags(&["InvisFurn", "Throne", "ThroneRiften", "ChairNoble"])
        ),
        Some(Offset {
            x: 0.0,
            y: 49.0,
            z: 0.0,
            r: 180.0
        })
    );
}

#[test]
fn invisfurn_skips_chair_bed_and_non_invisfurn_scenes() {
    // Mixed-convention categories stay untouched.
    assert_eq!(
        invisfurn_furniture_offset("Pack", "Chair Doggy Invis", &tags(&["InvisFurn", "Chair"])),
        None
    );
    assert_eq!(
        invisfurn_furniture_offset(
            "Pack",
            "Adult Bed Invis",
            &tags(&["InvisFurn", "Bed", "DoubleBed"])
        ),
        None
    );
    // AnimObject furniture packs (e.g., Billyy) without InvisFurn must never match.
    assert_eq!(
        invisfurn_furniture_offset(
            "Billyy_HumanFurniture",
            "Billyy Alchemy WorkBench Fuck",
            &tags(&["Furniture", "AlchemyWB", "WorkBench"])
        ),
        None
    );
    assert_eq!(
        invisfurn_furniture_offset(
            "Anubs Human",
            "Anubs Throne Femdom",
            &tags(&["Furniture", "Cowgirl"])
        ),
        None
    );
}

#[test]
fn invisfurn_falls_back_to_scene_name_and_pack_name() {
    // Anubs_Shota_Invis.json omits the `Table` tag and only mentions Table in the name.
    assert_eq!(
        invisfurn_furniture_offset(
            "Anubs Shota Invisible Furniture ",
            "AnubsShota Table 2 (Invisible)",
            &tags(&["InvisFurn", "smF"])
        ),
        Some(Offset {
            x: 0.0,
            y: -22.9,
            z: 0.0,
            r: 0.0
        })
    );
    // HUMAN INVIS.json omits `InvisFurn` on its wall scenes, relying on the pack name.
    assert_eq!(
        invisfurn_furniture_offset(
            "Anubs Invisible Furniture",
            "Anubs  Wall Front",
            &tags(&["Anubs", "Standing", "wall"])
        ),
        Some(Offset {
            x: 0.0,
            y: -28.5,
            z: 0.0,
            r: 0.0
        })
    );
    // Chair scene with only `InvisFurn` tag still returns None.
    assert_eq!(
        invisfurn_furniture_offset(
            "Anubs Invisible Furniture",
            "Anubs Adult Chair Sexlab PPlus  Test(Invisible)",
            &tags(&["InvisFurn"])
        ),
        None
    );
}

#[test]
fn invisfurn_furniture_types_maps_all_categories_and_skips_non_invis() {
    assert_eq!(
        invisfurn_furniture_types(
            "Anubs Invisible Furniture",
            "Anubs Adult Table (Invisible)",
            &tags(&["InvisFurn", "Table"])
        ),
        Some(tags(&["Table"]))
    );
    assert_eq!(
        invisfurn_furniture_types(
            "Anubs Invisible Furniture",
            "Anubs Counter Barstool (Invisible)",
            &tags(&["InvisFurn", "Counter"])
        ),
        Some(tags(&["TableCounter"]))
    );
    assert_eq!(
        invisfurn_furniture_types(
            "Anubs Invisible Furniture",
            "Anubs  Wall Front",
            &tags(&["Anubs", "Standing", "wall"])
        ),
        Some(tags(&["Wall", "Railing"]))
    );
    assert_eq!(
        invisfurn_furniture_types(
            "Anubs Invisible Furniture",
            "Anubs Adult Bed (invisible)",
            &tags(&["Anubs", "Cowgirl"])
        ),
        Some(tags(&["BedRoll", "BedSingle", "BedDouble"]))
    );
    assert_eq!(
        invisfurn_furniture_types(
            "Anubs Invisible Furniture",
            "Anubs Adult Chair Sexlab PPlus  Test(Invisible)",
            &tags(&["InvisFurn"])
        ),
        Some(tags(&[
            "Chair",
            "ChairCommon",
            "ChairWood",
            "ChairBar",
            "ChairNoble",
            "ChairMisc",
            "Throne",
            "ThroneRiften",
            "ThroneNordic",
        ]))
    );
    // Non-InvisFurn scenes (e.g. AnimObject furniture) must stay None.
    assert_eq!(
        invisfurn_furniture_types(
            "Billyy_HumanFurniture",
            "Billyy Chair Fuck",
            &tags(&["Furniture", "Chair"])
        ),
        None
    );
}
