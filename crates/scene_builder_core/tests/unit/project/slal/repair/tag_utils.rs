use super::*;

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}
const NONE: &[&str] = &[];

#[test]
fn any_found_is_substring_and_checks_extra() {
    assert!(if_any_found(&v(&["kissing"]), &["kiss"], NONE));
    assert!(!if_any_found(&v(&["hug"]), &["kiss"], NONE));
    assert!(if_any_found(&v(&["hug"]), &["kiss"], &["a kiss here"]));
    assert!(!if_any_found(&v(&["hug"]), &[], NONE));
}

#[test]
fn then_add_respects_not_any_and_dedup() {
    let mut t = v(&["kissing"]);
    if_then_add(&mut t, NONE, &["kiss"], &[], &["holding"]);
    assert_eq!(t, v(&["kissing", "holding"]));
    if_then_add(&mut t, NONE, &["kiss"], &["hold"], &["spanking"]);
    assert_eq!(t, v(&["kissing", "holding"]));
    if_then_add(&mut t, NONE, &["kiss"], &[], &["holding"]);
    assert_eq!(t, v(&["kissing", "holding"]));
}

#[test]
fn then_add_uses_lookup() {
    let mut t = v(&[]);
    if_then_add(&mut t, &["bigguy"], &["bigguy"], &[], &["scaling"]);
    assert_eq!(t, v(&["scaling"]));
}

#[test]
fn then_add_chains_within_one_call() {
    let mut t = v(&["doublepenetration"]);
    if_then_add(
        &mut t,
        NONE,
        &["doublepenetration"],
        &[],
        &["vaginal", "anal"],
    );
    assert_eq!(t, v(&["doublepenetration", "vaginal", "anal"]));
}

#[test]
fn in_then_add() {
    let mut t = v(&[]);
    if_in_then_add(&mut t, &v(&["x_dp_y"]), &["dp"], "doublepenetration");
    assert_eq!(t, v(&["doublepenetration"]));
    if_in_then_add(&mut t, &v(&["x_dp_y"]), &["dp"], "doublepenetration");
    assert_eq!(t.len(), 1);
}

#[test]
fn then_remove_conditions() {
    let mut t = v(&["laying", "lying", "eggs"]);
    if_then_remove(&mut t, &["laying", "lying"], &["eggs", "egg"], "laying");
    assert_eq!(t.len(), 3);
    let mut t = v(&["laying", "lying"]);
    if_then_remove(&mut t, &["laying", "lying"], &["eggs", "egg"], "laying");
    assert_eq!(t, v(&["lying"]));
    let mut t = v(&["laying"]);
    if_then_remove(&mut t, &["laying", "lying"], &[], "laying");
    assert_eq!(t, v(&["laying"]));
}

#[test]
fn replace() {
    let mut t = v(&["invfurn"]);
    if_then_replace(&mut t, "invfurn", "invisfurn");
    assert_eq!(t, v(&["invisfurn"]));
    let mut t = v(&["invfurn", "invisfurn"]);
    if_then_replace(&mut t, "invfurn", "invisfurn");
    assert_eq!(t, v(&["invisfurn"]));
    let mut t = v(&["a"]);
    if_then_replace(&mut t, "b", "c");
    assert_eq!(t, v(&["a"]));
}

#[test]
fn bulk_ops_and_dedupe() {
    let mut t = v(&["a"]);
    bulk_add(&mut t, &["", "a", "b"]);
    assert_eq!(t, v(&["a", "b"]));
    bulk_remove(&mut t, &["a", "zzz", ""]);
    assert_eq!(t, v(&["b"]));
    let mut t = v(&["b", "a", "b", "a", "c"]);
    remove_similar(&mut t);
    assert_eq!(t, v(&["b", "a", "c"]));
    // bulk_remove drops only the first occurrence, like list.remove
    let mut t = v(&["x", "x"]);
    bulk_remove(&mut t, &["x"]);
    assert_eq!(t, v(&["x"]));
}
