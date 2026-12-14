use super::*;

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn allowbed_sets_flag_and_tag_when_lying_and_no_creatures() {
    let mut tags = v(&["lying"]);
    let mut furn = FurnitureData::default();
    incorporate_allowbed(&mut tags, &mut furn, 2, false, 0);
    assert!(furn.allow_bed);
    assert!(tags.iter().any(|t| t == "allowbed"));
}

#[test]
fn allowbed_noop_when_anim_obj_found() {
    let mut tags = v(&["lying"]);
    let mut furn = FurnitureData::default();
    incorporate_allowbed(&mut tags, &mut furn, 2, true, 0);
    assert!(!furn.allow_bed);
    assert!(!tags.iter().any(|t| t == "allowbed"));
}

#[test]
fn allowbed_noop_when_pos_length_over_two() {
    let mut tags = v(&["lying"]);
    let mut furn = FurnitureData::default();
    incorporate_allowbed(&mut tags, &mut furn, 3, false, 0);
    assert!(!furn.allow_bed);
}

#[test]
fn allowbed_noop_when_invisfurn_tagged() {
    let mut tags = v(&["lying", "invisfurn"]);
    let mut furn = FurnitureData::default();
    incorporate_allowbed(&mut tags, &mut furn, 2, false, 0);
    assert!(!furn.allow_bed);
}

#[test]
fn allowbed_noop_without_lying_tag() {
    let mut tags = v(&["vaginal"]);
    let mut furn = FurnitureData::default();
    incorporate_allowbed(&mut tags, &mut furn, 2, false, 0);
    assert!(!furn.allow_bed);
}

#[test]
fn allowbed_noop_when_creatures_present() {
    let mut tags = v(&["lying"]);
    let mut furn = FurnitureData::default();
    incorporate_allowbed(&mut tags, &mut furn, 2, false, 1);
    assert!(!furn.allow_bed);
}

#[test]
fn allowbed_does_not_duplicate_tag_if_already_present() {
    let mut tags = v(&["lying", "allowbed"]);
    let mut furn = FurnitureData::default();
    incorporate_allowbed(&mut tags, &mut furn, 2, false, 0);
    assert_eq!(tags.iter().filter(|t| *t == "allowbed").count(), 1);
}

#[test]
fn invisfurn_noop_without_invisfurn_tag() {
    let tags = v(&[]);
    let mut furn = FurnitureData::default();
    incorporate_invisfurn("Some Bed Scene", &tags, &mut furn);
    assert_eq!(
        furn.furni_types,
        vec!["None".to_string()],
        "untouched default"
    );
}

#[test]
fn invisfurn_bed_name_sets_beds_list() {
    let tags = v(&["invisfurn"]);
    let mut furn = FurnitureData::default();
    incorporate_invisfurn("Fancy Bed Scene", &tags, &mut furn);
    assert_eq!(furn.furni_types, vec!["BedRoll", "BedDouble", "BedSingle"]);
}

#[test]
fn invisfurn_chair_name_sets_chairs_plus_thrones() {
    let tags = v(&["invisfurn"]);
    let mut furn = FurnitureData::default();
    incorporate_invisfurn("Throne Chair Scene", &tags, &mut furn);
    assert_eq!(
        furn.furni_types,
        vec![
            "Chair",
            "ChairCommon",
            "ChairWood",
            "ChairBar",
            "ChairNoble",
            "ChairMisc",
            "Throne",
            "ThroneRiften",
            "ThroneNordic"
        ]
    );
}

#[test]
fn invisfurn_wall_name_sets_walls_list() {
    let tags = v(&["invisfurn"]);
    let mut furn = FurnitureData::default();
    incorporate_invisfurn("Against The Wall", &tags, &mut furn);
    assert_eq!(furn.furni_types, vec!["Wall", "Railing"]);
}

#[test]
fn invisfurn_table_name_picks_first_tables_entry() {
    let tags = v(&["invisfurn"]);
    let mut furn = FurnitureData::default();
    incorporate_invisfurn("On The Table", &tags, &mut furn);
    assert_eq!(furn.furni_types, vec!["Table"]);
}

#[test]
fn invisfurn_counter_name_picks_second_tables_entry() {
    let tags = v(&["invisfurn"]);
    let mut furn = FurnitureData::default();
    incorporate_invisfurn("Kitchen Counter", &tags, &mut furn);
    assert_eq!(furn.furni_types, vec!["TableCounter"]);
}

#[test]
fn invisfurn_matches_case_insensitively() {
    let tags = v(&["invisfurn"]);
    let mut furn = FurnitureData::default();
    incorporate_invisfurn("BED ROOM", &tags, &mut furn);
    assert_eq!(furn.furni_types, vec!["BedRoll", "BedDouble", "BedSingle"]);
}

#[test]
fn invisfurn_last_independent_match_wins_not_first() {
    // Mirrors the Python: each `if` is independent (not `elif`), so a name matching several
    // keywords ends up with whichever check runs last — here "chair" is checked after "bed".
    let tags = v(&["invisfurn"]);
    let mut furn = FurnitureData::default();
    incorporate_invisfurn("Bed And Chair Scene", &tags, &mut furn);
    assert_eq!(
        furn.furni_types,
        vec![
            "Chair",
            "ChairCommon",
            "ChairWood",
            "ChairBar",
            "ChairNoble",
            "ChairMisc",
            "Throne",
            "ThroneRiften",
            "ThroneNordic"
        ],
        "chair check runs after bed check, so it overwrites it"
    );
}

#[test]
fn process_scene_furniture_runs_both_subrules_together() {
    let mut tags = v(&["lying"]);
    let mut furn = FurnitureData::default();
    process_scene_furniture("Plain Bed Scene", &mut tags, &mut furn, 2, false, 0);
    // No `invisfurn` tag, so only the allow-bed rule fires; furni_types is untouched.
    assert!(furn.allow_bed);
    assert!(tags.iter().any(|t| t == "allowbed"));
    assert_eq!(furn.furni_types, vec!["None".to_string()]);
}

#[test]
fn process_scene_furniture_invisfurn_blocks_allowbed_but_sets_furni_types() {
    let mut tags = v(&["lying", "invisfurn"]);
    let mut furn = FurnitureData::default();
    process_scene_furniture("Fancy Bed Scene", &mut tags, &mut furn, 2, false, 0);
    assert!(!furn.allow_bed, "invisfurn blocks the allow-bed rule");
    assert_eq!(furn.furni_types, vec!["BedRoll", "BedDouble", "BedSingle"]);
}
