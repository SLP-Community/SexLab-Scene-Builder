use super::*;
use crate::definitions::NanoID;

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn pos() -> PositionInfo {
    PositionInfo::default()
}

fn stage_with(schlong: i8, strap_on: bool) -> Stage {
    let mut p = Position::new(None);
    p.slal_opts.schlong = schlong;
    p.slal_opts.strap_on = strap_on;
    Stage {
        id: NanoID("s".into()),
        name: "Stage 1".into(),
        positions: vec![p],
        tags: vec![],
        extra: Default::default(),
    }
}

#[test]
fn has_schlong_and_strap_on_check_any_stage() {
    let stages = vec![
        stage_with(0, false),
        stage_with(5, false),
        stage_with(0, true),
    ];
    assert!(actor_has_schlong(&stages, 0));
    assert!(actor_has_strap_on(&stages, 0));
    let stages = vec![stage_with(0, false)];
    assert!(!actor_has_schlong(&stages, 0));
    assert!(!actor_has_strap_on(&stages, 0));
    // out-of-range position index is simply false, never panics
    assert!(!actor_has_schlong(&stages, 5));
}

#[test]
fn futa_1_requires_futa_tag() {
    let mut p = pos();
    process_pos_flag_futa_1(&v(&[]), &mut p, 2, 0, "kom_futaduo_a1");
    assert!(p.sex.male); // unchanged (default)
}

#[test]
fn futa_1_kom_futaduo_forces_male() {
    let mut p = pos();
    p.sex.female = true;
    process_pos_flag_futa_1(&v(&["futa"]), &mut p, 2, 0, "KOM_FutaDuo_A1");
    assert!(p.sex.male);
    assert!(!p.sex.female);
}

#[test]
fn futa_1_futafurniture_sets_pos0_futa_pos1_female() {
    let mut p0 = pos();
    process_pos_flag_futa_1(&v(&["futa"]), &mut p0, 2, 0, "FutaFurniture01(Bed)_a1");
    assert!(p0.sex.futa && !p0.sex.female);

    let mut p1 = pos();
    p1.sex.male = true;
    process_pos_flag_futa_1(&v(&["futa"]), &mut p1, 2, 1, "FutaFurniture01(Bed)_a2");
    assert!(p1.sex.female && !p1.sex.male);
}

#[test]
fn futa_1_gs_mf_duo_second_nonmale_becomes_futa() {
    let mut p = pos();
    p.sex.male = false;
    p.sex.female = true;
    process_pos_flag_futa_1(&v(&["futa", "gs", "mf"]), &mut p, 2, 1, "evt");
    assert!(p.sex.futa && !p.sex.female);
}

#[test]
fn flag_sub_straight_single_female_is_submissive() {
    let counts = PosCounts {
        straight: true,
        male: 1,
        female: 1,
        ..Default::default()
    };
    let mut p = pos();
    p.sex.male = false;
    p.sex.female = true;
    process_pos_flag_sub(&v(&[]), &mut p, 0, &v(&[]), true, &counts);
    assert!(p.submissive);
}

#[test]
fn flag_sub_not_applied_outside_sub_scene() {
    let counts = PosCounts {
        straight: true,
        male: 1,
        female: 1,
        ..Default::default()
    };
    let mut p = pos();
    p.sex.male = false;
    p.sex.female = true;
    process_pos_flag_sub(&v(&[]), &mut p, 0, &v(&[]), false, &counts);
    assert!(!p.submissive);
}

#[test]
fn flag_sub_femdom_blocks_female_default_rule_but_flips_male() {
    let counts = PosCounts {
        straight: true,
        male: 1,
        female: 1,
        ..Default::default()
    };
    let mut female = pos();
    female.sex.male = false;
    female.sex.female = true;
    process_pos_flag_sub(&v(&["femdom"]), &mut female, 0, &v(&[]), true, &counts);
    assert!(!female.submissive);

    let mut male = pos(); // default is male
    process_pos_flag_sub(&v(&["femdom"]), &mut male, 1, &v(&[]), true, &counts);
    assert!(male.submissive);
}

#[test]
fn flag_sub_unconscious_sub_tag_converts_submissive_to_dead() {
    let counts = PosCounts {
        straight: true,
        male: 1,
        female: 1,
        ..Default::default()
    };
    let mut p = pos();
    p.sex.male = false;
    p.sex.female = true;
    process_pos_flag_sub(&v(&[]), &mut p, 0, &v(&["unconscious"]), true, &counts);
    assert!(!p.submissive);
    assert!(p.dead);
}

#[test]
fn flag_sub_lesbian_first_actor_submissive() {
    let counts = PosCounts {
        lesbian: true,
        ..Default::default()
    };
    let mut p = pos();
    process_pos_flag_sub(&v(&[]), &mut p, 0, &v(&[]), true, &counts);
    assert!(p.submissive);
}

#[test]
fn futa_2_uses_precomputed_flags_not_actor_key() {
    let mut p = pos();
    process_pos_flag_futa_2(&v(&["futa", "anubs", "ff"]), &mut p, true, false);
    assert!(p.sex.futa && !p.sex.female);

    let mut p2 = pos();
    process_pos_flag_futa_2(&v(&["futa", "anubs", "ff"]), &mut p2, false, false);
    assert!(!p2.sex.futa, "no schlong flag -> no change");

    let mut p3 = pos();
    process_pos_flag_futa_2(&v(&["futa", "flufyfox"]), &mut p3, false, true);
    assert!(p3.sex.futa && !p3.sex.female);
}

#[test]
fn futa_3_billyy_2futa_bug_only_fires_for_pos_num_1() {
    // Preserves the Python's `pos_num == 0|1` (== 1) quirk: pos_num 0 must NOT flip.
    let mut p0 = pos();
    process_pos_flag_futa_3(&v(&["futa", "billyy", "2futa"]), &mut p0, 3, 0);
    assert!(
        !p0.sex.futa,
        "pos_num 0 is not covered by the preserved `0|1` == 1 bug"
    );

    let mut p1 = pos();
    process_pos_flag_futa_3(&v(&["futa", "billyy", "2futa"]), &mut p1, 3, 1);
    assert!(p1.sex.futa && !p1.sex.female);
}

#[test]
fn futa_3_solo_flips_female_to_futa() {
    let mut p = pos();
    p.sex.male = false;
    p.sex.female = true;
    process_pos_flag_futa_3(&v(&["futa", "solo"]), &mut p, 1, 0);
    assert!(p.sex.futa && !p.sex.female);
}

#[test]
fn futa_3_ff_flips_male_to_futa_as_fallback() {
    let mut p = pos(); // default male
    process_pos_flag_futa_3(&v(&["futa", "ff"]), &mut p, 2, 1);
    assert!(p.sex.futa && !p.sex.male);
}

#[test]
fn vampire_flag_male_default_and_keyword_override_for_female() {
    let mut male = pos();
    process_pos_flag_vampire(&v(&["vampire"]), &mut male, "evt");
    assert!(male.vampire);

    let mut female_plain = pos();
    female_plain.sex.male = false;
    female_plain.sex.female = true;
    process_pos_flag_vampire(&v(&["vampire"]), &mut female_plain, "evt");
    assert!(
        !female_plain.vampire,
        "plain female with no matching keyword stays untouched"
    );

    let mut female_femdom = pos();
    female_femdom.sex.male = false;
    female_femdom.sex.female = true;
    process_pos_flag_vampire(&v(&["vampire", "femdom"]), &mut female_femdom, "evt");
    assert!(female_femdom.vampire);
}

#[test]
fn scaling_bigguy_pattern_sets_male_scale() {
    let mut p = pos();
    process_pos_scaling("Some Scene Base Scale 1.25", &v(&["bigguy"]), &mut p);
    assert_eq!(p.scale, 1.25);
}

#[test]
fn scaling_set_scale_without_value_does_not_panic_or_change_scale() {
    let mut p = pos();
    process_pos_scaling("Set Scale", &v(&["scaling"]), &mut p);
    assert_eq!(
        p.scale, 1.0,
        "no numeric value captured -> left alone, no crash"
    );
}

#[test]
fn scaling_gs_orc_sets_male_gs_giantess_sets_female() {
    let mut orc = pos();
    process_pos_scaling("GS Orc Set Scale 1.3", &v(&["scaling"]), &mut orc);
    assert_eq!(orc.scale, 1.3);

    let mut giantess = pos();
    giantess.sex.male = false;
    giantess.sex.female = true;
    process_pos_scaling("GS Giantess Set Scale 1.4", &v(&["scaling"]), &mut giantess);
    assert_eq!(giantess.scale, 1.4);
}

#[test]
fn scaling_default_human_male_fallback() {
    let mut p = pos();
    process_pos_scaling("Plain Scene", &v(&["bigguy"]), &mut p);
    assert_eq!(p.scale, 1.15);
}

#[test]
fn leadin_sets_strip_data_when_tagged() {
    let mut stage_pos = Position::new(None);
    process_pos_leadin(&v(&["leadin"]), &mut stage_pos);
    assert!(!stage_pos.strip_data.default);
    assert!(stage_pos.strip_data.helmet);
    assert!(stage_pos.strip_data.gloves);
}

#[test]
fn leadin_noop_without_tag() {
    let mut stage_pos = Position::new(None);
    process_pos_leadin(&v(&[]), &mut stage_pos);
    assert!(stage_pos.strip_data.default);
}

#[test]
fn flexible_futa_respects_stricter_flag_and_existing_futa_tag() {
    let counts = PosCounts::default();
    let mut p = pos();
    allow_flexible_futa(&v(&[]), &mut p, true, 3, false, &counts);
    assert!(!p.sex.futa, "stricter_futa=true blocks everything");

    let mut p2 = pos();
    allow_flexible_futa(&v(&["futa"]), &mut p2, false, 3, false, &counts);
    assert!(
        !p2.sex.futa,
        "already-explicit futa tag is left alone by this function"
    );
}

#[test]
fn flexible_futa_level_3_is_unconditional_once_gated() {
    let counts = PosCounts::default();
    let mut p = pos();
    allow_flexible_futa(&v(&[]), &mut p, false, 3, false, &counts);
    assert!(
        p.sex.futa,
        "preserves the permissive tier-3 Python behavior"
    );
}

#[test]
fn flexible_futa_non_human_race_never_affected() {
    let counts = PosCounts::default();
    let mut p = pos();
    p.race = "Dragon".into();
    allow_flexible_futa(&v(&[]), &mut p, false, 3, false, &counts);
    assert!(!p.sex.futa);
}

#[test]
fn relax_creature_gender_opens_both_sexes_for_listed_races() {
    let mut p = pos();
    p.race = "Hagraven".into();
    p.sex.male = false;
    relax_creature_gender(&mut p);
    assert!(p.sex.male && p.sex.female);

    let mut human = pos();
    relax_creature_gender(&mut human);
    assert!(human.sex.male && !human.sex.female, "Human is untouched");
}
