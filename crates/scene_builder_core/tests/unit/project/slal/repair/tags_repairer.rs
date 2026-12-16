use super::*;

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn corrects_typos_and_derives_tags() {
    let mut t = v(&["agressive", "cunnilingius", "dp"]);
    update_scene_tags("Chair Kiss", &mut t, "pack", "ev_a1_s1");
    assert!(t.contains(&"aggressive".into()));
    assert!(t.contains(&"cunnilingus".into()));
    assert!(t.contains(&"doublepenetration".into()));
    assert!(t.contains(&"vaginal".into()) && t.contains(&"anal".into()));
    assert!(t.contains(&"furniture".into())); // from "chair" in the scene name
    assert!(t.contains(&"kissing".into()));
    assert!(!t.contains(&"agressive".into()));
}

#[test]
fn laying_becomes_lying_unless_eggs() {
    let mut t = v(&["laying"]);
    update_scene_tags("a", &mut t, "b", "c");
    assert_eq!(t, v(&["lying"]));
    // `eggs` blocks both rules only when it is one of the tags themselves
    let mut t = v(&["laying", "eggs"]);
    update_scene_tags("a", &mut t, "b", "c");
    assert_eq!(t, v(&["laying", "eggs"]));
}

#[test]
fn invisfurn_and_furniture_both_kept_like_python() {
    let mut t = v(&["invisfurn"]);
    update_scene_tags("chair", &mut t, "", "");
    assert!(t.contains(&"invisfurn".into()) && t.contains(&"furniture".into()));
}

#[test]
fn removes_vampire_tags_and_dedups() {
    let mut t = v(&["vampire", "x", "x", "vampirelord"]);
    update_scene_tags("n", &mut t, "d", "e");
    assert_eq!(t, v(&["x"]));
}

#[test]
fn submissive_flags_add_and_clear() {
    let mut t = v(&["aggressive", "gore", "spanking"]);
    let found = fix_submissive_tags("Leito Scene", &mut t, "leito");
    assert_eq!(found, v(&["gore", "forced", "spanking"]));
    assert!(t.contains(&"forced".into()));

    let mut t = v(&["ryona"]);
    let found = fix_submissive_tags("plain", &mut t, "dir");
    assert!(found.is_empty());
    assert!(t.is_empty());
}

#[test]
fn leadin_rules() {
    let mut t = v(&["kissing"]);
    fix_leadin_tag(&mut t);
    assert!(t.contains(&"leadin".into()));
    let mut t = v(&["kissing", "vaginal"]);
    fix_leadin_tag(&mut t);
    assert!(!t.contains(&"leadin".into()));
}

#[test]
fn vampire_and_toys() {
    let mut t = v(&[]);
    fix_vampire_tags("Vamp Feed", &mut t, "ev", false);
    assert_eq!(t, v(&["vampire"]));
    fix_vampire_tags("x", &mut t, "ev", true);
    assert_eq!(t, v(&["vampire", "vampirelord"]));
    fix_toys_tag(&mut t, true);
    assert!(t.contains(&"toys".into()));
    fix_toys_tag(&mut t, false);
    assert!(!t.contains(&"toys".into()));
}
