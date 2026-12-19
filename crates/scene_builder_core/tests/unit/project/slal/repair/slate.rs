use super::*;

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn e(anim: &str, action: &str, tag: &str) -> SlateEntry {
    SlateEntry {
        anim: anim.into(),
        action: action.into(),
        tag: tag.into(),
    }
}

#[test]
fn log_entries_add_and_remove_for_matching_scene_only() {
    let mut t = v(&["old"]);
    let entries = [
        e("My Scene", "AddTag", "NewTag"),
        e("my scene", "RemoveTag", "OLD"),
        e("other", "AddTag", "nope"),
    ];
    apply_slate_tags("MY SCENE", &mut t, &entries);
    assert_eq!(t, v(&["newtag"]));
}

#[test]
fn stage_driver_moves_tags_and_tags_positions() {
    let mut scene = v(&["1akis", "1bsvp", "2akis"]);
    let mut stage = v(&[]);
    let mut positions = vec![Position::new(None), Position::new(None)];
    implement_slate_tags(&mut scene, &mut stage, 1, &mut positions);

    assert_eq!(positions[0].tags, v(&["kis", "bKissing"]));
    assert_eq!(positions[1].tags, v(&["svp", "pVaginal"]));
    assert!(scene.contains(&"postagged".to_string()));
    assert!(scene.contains(&"2akis".to_string())); // other stage untouched
    for t in ["1akis", "1bsvp", "kissing", "vaginal"] {
        assert!(stage.contains(&t.to_string()), "missing {t}");
    }
}

#[test]
fn stage_driver_handles_asl_and_sfx() {
    let mut scene = v(&["1fv", "1ks", "vaginal"]);
    let mut stage = v(&[]);
    implement_slate_tags(&mut scene, &mut stage, 1, &mut []);
    assert!(scene.is_empty());
    assert_eq!(stage, v(&["1fv", "vaginal", "posfast", "1ks"]));
}

#[test]
fn actionlog_parse_splits_first_two_commas_and_normalizes() {
    let json = r#"{"stringList":{"slate.actionlog":[
        "AddTag, My Scene ,Kissing, extra",
        "removetag,Other,x",
        "broken-entry"
    ]}}"#;
    let got = parse_slate_actionlogs(json).unwrap();
    assert_eq!(
        got,
        vec![
            e("My Scene", "addtag", "Kissing, extra"),
            e("Other", "removetag", "x")
        ]
    );
}

#[test]
fn actionlog_parse_errors_on_missing_key_or_bad_json() {
    assert!(parse_slate_actionlogs("{}").is_err());
    assert!(parse_slate_actionlogs("nope").is_err());
}

#[test]
fn actionlog_dir_loads_only_matching_files_in_name_order() {
    let dir = std::env::temp_dir().join(format!("slsb_actionlog_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let doc = |item: &str| format!(r#"{{"stringList":{{"slate.actionlog":["{item}"]}}}}"#);
    std::fs::write(dir.join("HentaiRim_b.json"), doc("addtag,B,two")).unwrap();
    std::fs::write(dir.join("slate_actionlog.json"), doc("addtag,A,one")).unwrap();
    std::fs::write(dir.join("other.json"), doc("addtag,C,three")).unwrap();
    std::fs::write(dir.join("slate_actionlog.txt"), "ignored").unwrap();

    let got = load_slate_actionlogs_dir(&dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    // "HentaiRim_b.json" sorts before "slate_actionlog.json" (byte order, uppercase first)
    assert_eq!(got, vec![e("B", "addtag", "two"), e("A", "addtag", "one")]);
}
