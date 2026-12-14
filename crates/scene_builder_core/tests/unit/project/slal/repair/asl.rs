use super::*;

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn check_moves_codes_in_script_order() {
    let mut scene = v(&["1sv", "2fv", "1li"]);
    let mut stage = v(&[]);
    let found = check_asl_tags(&mut scene, &mut stage, 1);
    assert_eq!(found, vec!["li", "sv"]);
    assert_eq!(scene, v(&["2fv"]));
    assert_eq!(stage, v(&["1li", "1sv"]));
}

#[test]
fn sfx_tags_move_without_expanding() {
    let mut scene = v(&["1ks", "2ks"]);
    let mut stage = v(&[]);
    correct_aslsfx_tags(&mut scene, &mut stage, 1);
    assert_eq!(scene, v(&["2ks"]));
    assert_eq!(stage, v(&["1ks"]));
}

#[test]
fn slow_vaginal_stage() {
    let mut scene = v(&["vaginal", "leadin"]);
    let mut stage = v(&["1sv"]);
    implement_asl_tags(&mut scene, &mut stage, &v(&["sv"]));
    assert!(scene.is_empty());
    assert_eq!(stage, v(&["1sv", "vaginal", "posslow"]));
}

#[test]
fn spitroast_inherits_scene_anal() {
    let mut scene = v(&["anal"]);
    let mut stage = v(&["1sr"]);
    implement_asl_tags(&mut scene, &mut stage, &v(&["sr"]));
    assert!(scene.is_empty());
    assert_eq!(stage, v(&["1sr", "spitroast", "oral", "anal"]));
}

#[test]
fn skipped_when_postagged() {
    let mut scene = v(&["postagged", "vaginal"]);
    let mut stage = v(&["1sv"]);
    implement_asl_tags(&mut scene, &mut stage, &v(&["sv"]));
    assert_eq!(scene, v(&["postagged", "vaginal"]));
    assert_eq!(stage, v(&["1sv"]));
}
