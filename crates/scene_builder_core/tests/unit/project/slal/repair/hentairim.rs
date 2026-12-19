use super::*;

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn check_moves_matching_tags_to_stage() {
    let mut scene = v(&["1akis", "x", "2akis"]);
    let mut stage = v(&[]);
    let found = check_hentairim_tags(&mut scene, &mut stage, 1, "a");
    assert_eq!(found, vec!["kis"]);
    assert_eq!(scene, v(&["x", "2akis"]));
    assert_eq!(stage, v(&["1akis"]));
}

#[test]
fn kissing_stage_is_not_leadin() {
    let mut scene = v(&["kissing", "vaginal", "leadin"]);
    let mut stage = v(&["1akis"]);
    implement_hentairim_tags(&mut scene, &mut stage, &v(&["kis"]));
    assert_eq!(scene, v(&["postagged"]));
    assert_eq!(stage, v(&["1akis", "kissing", "posslow"]));
}

#[test]
fn lead_in_only_stage_gets_leadin() {
    let mut scene = v(&[]);
    let mut stage = v(&["1aldi"]);
    implement_hentairim_tags(&mut scene, &mut stage, &v(&["ldi"]));
    assert_eq!(stage, v(&["1aldi", "leadin"]));
}

#[test]
fn blowjob_plus_vaginal_becomes_spitroast() {
    let mut scene = v(&[]);
    let mut stage = v(&["1asbj", "1bsvp"]);
    implement_hentairim_tags(&mut scene, &mut stage, &v(&["sbj", "svp"]));
    for t in ["blowjob", "oral", "vaginal", "spitroast", "posslow"] {
        assert!(stage.contains(&t.to_string()), "missing {t}");
    }
    assert!(!stage.contains(&"anal".to_string()));
}

#[test]
fn double_pen_codes_add_vaginal_anal_and_dp() {
    let mut scene = v(&[]);
    let mut stage = v(&["1asdp"]);
    implement_hentairim_tags(&mut scene, &mut stage, &v(&["sdp"]));
    for t in ["vaginal", "anal", "doublepenetration", "posslow"] {
        assert!(stage.contains(&t.to_string()), "missing {t}");
    }
}

#[test]
fn position_tags_from_codes() {
    let mut p = v(&["kis", "svp", "fda"]);
    implement_position_tags(&mut p);
    for t in ["bKissing", "pVaginal", "aAnal"] {
        assert!(p.contains(&t.to_string()), "missing {t}");
    }
    assert!(!p.contains(&"LeadIn".to_string()));
}
