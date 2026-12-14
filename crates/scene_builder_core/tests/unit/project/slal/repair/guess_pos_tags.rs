use super::*;
use crate::definitions::Sex;

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn actor(male: bool, female: bool, futa: bool) -> PositionInfo {
    PositionInfo {
        sex: Sex { male, female, futa },
        ..Default::default()
    }
}
fn m() -> PositionInfo {
    actor(true, false, false)
}
fn f() -> PositionInfo {
    actor(false, true, false)
}
fn u() -> PositionInfo {
    actor(false, false, true)
}

/// Runs the guesser on one stage and returns each position's tags.
fn guess(scene: &[&str], actors: &[PositionInfo], sub_scene: bool) -> Vec<Vec<String>> {
    let counts = PosCounts::from_positions(actors);
    let mut positions: Vec<Position> = actors.iter().map(|_| Position::new(None)).collect();
    guess_stage_pos_tags(&v(scene), actors, &counts, sub_scene, &mut positions);
    positions.into_iter().map(|p| p.tags).collect()
}

#[test]
fn counts_classify_the_lineup() {
    let c = PosCounts::from_positions(&[m(), f()]);
    assert!(c.straight && !c.gay && !c.lesbian);
    assert_eq!((c.male, c.female, c.futa_only), (1, 1, 0));

    let c = PosCounts::from_positions(&[u(), m()]);
    assert!(c.futa_w_male && !c.straight);
    let c = PosCounts::from_positions(&[u(), f()]);
    assert!(c.futa_w_female);
    let c = PosCounts::from_positions(&[u(), u()]);
    assert!(c.futa_w_futa);
    assert!(PosCounts::from_positions(&[f(), f()]).lesbian);
    assert!(PosCounts::from_positions(&[m(), m()]).gay);
}

#[test]
fn counts_split_humans_and_creatures() {
    let wolf = PositionInfo {
        race: "Wolf".into(),
        ..m()
    };
    let c = PosCounts::from_positions(&[f(), wolf]);
    assert_eq!((c.human_female, c.cre_male, c.cre_count), (1, 1, 1));
}

#[test]
fn male_futa_actor_is_not_futa_only() {
    let both = actor(true, false, true);
    assert_eq!(PosCounts::from_positions(&[both]).futa_only, 0);
}

#[test]
fn straight_vaginal_male_active_female_passive() {
    let t = guess(&["vaginal"], &[m(), f()], false);
    assert_eq!(t, vec![v(&["aVaginal"]), v(&["pVaginal"])]);
}

#[test]
fn straight_anal() {
    let t = guess(&["anal"], &[f(), m()], false);
    assert_eq!(t, vec![v(&["pAnal"]), v(&["aAnal"])]);
}

#[test]
fn blowjob_female_mouth_active() {
    let t = guess(&["oral", "blowjob"], &[m(), f()], false);
    assert_eq!(t, vec![v(&["pOral"]), v(&["aOral"])]);
}

#[test]
fn cunnilingus_male_mouth_active() {
    let t = guess(&["oral", "cunnilingus"], &[m(), f()], false);
    assert_eq!(t, vec![v(&["aOral"]), v(&["pOral"])]);
}

#[test]
fn sixtynine_gives_both_roles() {
    let t = guess(&["sixtynine"], &[m(), f()], false);
    assert_eq!(t, vec![v(&["aOral", "pOral"]), v(&["aOral", "pOral"])]);
}

#[test]
fn sixtynine_still_adds_penetration_tag() {
    // `oral` is ignored under sixtynine, but vaginal is not
    let t = guess(&["sixtynine", "vaginal"], &[m(), f()], false);
    assert_eq!(t[0], v(&["aOral", "pOral", "aVaginal"]));
    assert_eq!(t[1], v(&["aOral", "pOral", "pVaginal"]));
}

#[test]
fn only_the_first_matching_kind_is_tagged_for_two_actors() {
    // oral wins over vaginal outside spitroast/dp/tp
    let t = guess(&["oral", "vaginal"], &[m(), f()], false);
    assert_eq!(t, vec![v(&["pOral"]), v(&["aOral"])]);
}

#[test]
fn spitroast_assigns_male_roles_by_order() {
    let t = guess(&["spitroast", "vaginal", "oral"], &[m(), f(), m()], false);
    assert_eq!(t[0], v(&["aVaginal"])); // first male: penetration
    assert_eq!(t[1], v(&["aOral", "pVaginal"])); // female takes both
    assert_eq!(t[2], v(&["aOral"])); // second male: mouth
}

#[test]
fn spitroast_with_anal_uses_anal_for_first_male() {
    let t = guess(&["spitroast", "anal"], &[m(), f(), m()], false);
    assert_eq!(t[0], v(&["aAnal"]));
    assert_eq!(t[2], v(&["aOral"]));
}

#[test]
fn double_penetration_vaginal_then_anal() {
    let t = guess(&["doublepenetration"], &[m(), f(), m()], false);
    assert_eq!(t[0], v(&["aVaginal"]));
    assert_eq!(t[2], v(&["aAnal"]));
}

#[test]
fn double_penetration_derived_from_vaginal_and_anal() {
    let t = guess(&["vaginal", "anal"], &[m(), f(), m()], false);
    assert_eq!(t[0], v(&["aVaginal"]));
    assert_eq!(t[1], v(&["pVaginal", "pAnal"]));
    assert_eq!(t[2], v(&["aAnal"]));
}

#[test]
fn triple_penetration_tag_alone_reaches_tp_arm() {
    let t = guess(&["triplepenetration"], &[m(), m(), m(), f()], false);
    assert_eq!(t[0], v(&["aVaginal"]));
    assert_eq!(t[1], v(&["aAnal"]));
    assert_eq!(t[2], v(&["aOral"]));
    assert!(t[3].is_empty());
}

#[test]
fn derived_triple_penetration_is_shadowed_by_spitroast_like_python() {
    let t = guess(&["oral", "vaginal", "anal"], &[m(), m(), m(), f()], false);
    assert_eq!(t[0], v(&["aVaginal"]));
    assert_eq!(t[1], v(&["aOral"]));
    assert_eq!(t[2], v(&["aVaginal"]));
}

#[test]
fn spitroast_needs_three_positions() {
    let t = guess(&["spitroast", "vaginal"], &[m(), f()], false);
    assert_eq!(t, vec![v(&["aVaginal"]), v(&["pVaginal"])]);
}

#[test]
fn lesbian_toys_second_actor_penetrates() {
    let t = guess(&["vaginal", "toys"], &[f(), f()], false);
    assert_eq!(t, vec![v(&["pVaginal"]), v(&["aVaginal"])]);
}

#[test]
fn lesbian_without_toys_has_no_active_party() {
    let t = guess(&["vaginal"], &[f(), f()], false);
    assert_eq!(t, vec![v(&["pVaginal"]), v(&["pVaginal"])]);
}

#[test]
fn sub_scene_makes_the_dominant_one_active() {
    let sub = PositionInfo {
        submissive: true,
        ..f()
    };
    let t = guess(&["vaginal", "toys"], &[sub, f()], true);
    assert_eq!(t, vec![v(&["pVaginal"]), v(&["aVaginal"])]);
    let sub2 = PositionInfo {
        submissive: true,
        ..f()
    };
    let t = guess(&["vaginal", "toys"], &[f(), sub2], true);
    assert_eq!(t, vec![v(&["aVaginal"]), v(&["pVaginal"])]);
}

#[test]
fn futa_with_male_anal_futa_is_active() {
    let t = guess(&["anal"], &[m(), u()], false);
    assert_eq!(t, vec![v(&["pAnal"]), v(&["aAnal"])]);
}

#[test]
fn futa_with_male_vaginal_male_is_active() {
    let t = guess(&["vaginal"], &[u(), m()], false);
    assert_eq!(t, vec![v(&["pVaginal"]), v(&["aVaginal"])]);
}

#[test]
fn futa_with_female_futa_penetrates() {
    let t = guess(&["vaginal"], &[f(), u()], false);
    assert_eq!(t, vec![v(&["pVaginal"]), v(&["aVaginal"])]);
}

#[test]
fn creature_takes_the_mouth_role_between_women() {
    let wolf = PositionInfo {
        race: "Wolf".into(),
        ..f()
    };
    let t = guess(&["oral", "blowjob"], &[wolf, f()], false);
    assert_eq!(t, vec![v(&["aOral"]), v(&["pOral"])]);
}

#[test]
fn cunnilingus_between_women_second_actor_is_active() {
    let t = guess(&["oral", "cunnilingus"], &[f(), f()], false);
    assert_eq!(t, vec![v(&["pOral"]), v(&["aOral"])]);
}

#[test]
fn gay_cunnilingus_matches_no_rule_so_everyone_is_passive() {
    let t = guess(&["oral", "cunnilingus"], &[m(), m()], false);
    assert_eq!(t, vec![v(&["pOral"]), v(&["pOral"])]);
}

#[test]
fn no_relevant_scene_tags_changes_nothing() {
    let t = guess(&["kissing"], &[m(), f()], false);
    assert_eq!(t, vec![Vec::<String>::new(), Vec::new()]);
}

#[test]
fn existing_position_tags_are_kept_and_not_duplicated() {
    let actors = [m(), f()];
    let counts = PosCounts::from_positions(&actors);
    let mut positions = vec![Position::new(None), Position::new(None)];
    positions[0].tags = v(&["custom", "aVaginal"]);
    guess_stage_pos_tags(&v(&["vaginal"]), &actors, &counts, false, &mut positions);
    assert_eq!(positions[0].tags, v(&["custom", "aVaginal"]));
    assert_eq!(positions[1].tags, v(&["pVaginal"]));
}

#[test]
fn stage_longer_than_scene_is_truncated_not_a_panic() {
    let actors = [m(), f()];
    let counts = PosCounts::from_positions(&actors);
    let mut positions = vec![
        Position::new(None),
        Position::new(None),
        Position::new(None),
    ];
    guess_stage_pos_tags(&v(&["vaginal"]), &actors, &counts, false, &mut positions);
    assert!(positions[2].tags.is_empty());
}
