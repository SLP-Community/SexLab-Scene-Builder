use std::collections::HashMap;

use scene_builder_core::project::fnis::parse::*;

#[test]
fn parses_classic_o_line_anim_objects() {
    let text = r#"
Version V1.0

s -o,AVbHumanoidFootIKDisable B_Billyy_ChairDildo_A1_S1 Billyy_ChairDildo_A1_S1.hkx AOChairA AOShockyDogDildoB
+ -o B_Billyy_ChairDildo_A1_S2 Billyy_ChairDildo_A1_S2.hkx AOChairA AOShockyDogDildoB
b -md yhd9plain_a1 plain_a1.hkx
"#;
    let map = parse_fnis_list(text);
    assert_eq!(map.len(), 2);
    let a1 = map.get("b_billyy_chairdildo_a1_s1").unwrap();
    assert_eq!(
        a1.anim_objs,
        vec!["AOChairA".to_string(), "AOShockyDogDildoB".to_string()]
    );
    assert!(map.get("yhd9plain_a1").is_none());
}

#[test]
fn parses_slsb_b_line_with_hash_event() {
    let text = "b -o,md yhd9sap_highbenchfuck_a1 sap_highbenchfuck_a1.hkx sap_highbench\r\n";
    let map = parse_fnis_list(text);
    let e = map.get("yhd9sap_highbenchfuck_a1").unwrap();
    assert_eq!(e.anim_objs, vec!["sap_highbench".to_string()]);
}

#[test]
fn lookup_strips_slsb_hash_prefix() {
    let mut map = HashMap::new();
    map.insert(
        "b_billyy_chairdildo_a1_s1".into(),
        FnisAnimObjects {
            anim_objs: vec!["AOChairA".into()],
        },
    );
    let hit = lookup_fnis_objects(&map, "yhd9B_Billyy_ChairDildo_A1_S1").unwrap();
    assert_eq!(hit.0, "b_billyy_chairdildo_a1_s1");
    assert_eq!(hit.1.anim_objs, vec!["AOChairA".to_string()]);
}

#[test]
fn event_files_map_event_to_differently_named_file() {
    let text = "Version V1.0\r\n\r\ns -a,Tn Anubs_ABG_A1_S1 ABG_A1_S1.hkx \r\n+ Anubs_ABG_A1_S2 ABG_A1_S2.hkx \r\n";
    let pairs = parse_fnis_event_files(text);
    assert_eq!(
        pairs,
        vec![
            ("anubs_abg_a1_s1".to_string(), "ABG_A1_S1".to_string()),
            ("anubs_abg_a1_s2".to_string(), "ABG_A1_S2".to_string()),
        ]
    );
}

#[test]
fn unique_anim_options_extracts_only_extra_author_options() {
    let text = r#"
Version V1.0

s -o,AVbHumanoidFootIKDisable,WeirdOption B_Billyy_ChairDildo_A1_S1 Billyy_ChairDildo_A1_S1.hkx AOChairA
+ -o B_Billyy_ChairDildo_A1_S2 Billyy_ChairDildo_A1_S2.hkx AOChairA
b -md yhd9plain_a1 plain_a1.hkx
"#;
    let map = parse_unique_anim_options(text);
    // Controlled tokens (o, AVbHumanoidFootIKDisable) are stripped; only the real extra
    // option survives, keyed by the exact .hkx token as written.
    assert_eq!(
        map.get("Billyy_ChairDildo_A1_S1.hkx"),
        Some(&vec!["WeirdOption".to_string()])
    );
    // Lines with only controlled options contribute no entry at all.
    assert!(map.get("Billyy_ChairDildo_A1_S2.hkx").is_none());
    assert!(map.get("plain_a1.hkx").is_none());
}

#[test]
fn unique_anim_options_dedupes_and_is_case_insensitive_against_controlled_set() {
    let text = "s -Tn,Foo,foo,MD B_X_A1 X_A1.hkx\r\n";
    let map = parse_unique_anim_options(text);
    // `Tn`/`MD` are controlled (case-insensitively) and dropped; `foo` is deduped.
    assert_eq!(map.get("X_A1.hkx"), Some(&vec!["Foo".to_string()]));
}

#[test]
fn unique_anim_options_ignores_version_and_blank_lines() {
    let text = "\u{feff}Version V1.0\r\n\r\ns -Extra B_X_A1 X_A1.hkx\r\n";
    let map = parse_unique_anim_options(text);
    assert_eq!(map.get("X_A1.hkx"), Some(&vec!["Extra".to_string()]));
}

#[test]
fn extra_options_with_md_appends_md_after_any_extras() {
    assert_eq!(extra_options_with_md(&[]), "md");
    assert_eq!(
        extra_options_with_md(&["Foo".to_string(), "Bar".to_string()]),
        "Foo,Bar,md"
    );
}

#[test]
fn footik_keys_cover_event_and_file_stem_of_flagged_lines_only() {
    let text = "Version V1.0\r\n\r\n' NCK30_cowgirl1\r\ns -AVbHumanoidFootIKDisable NCK30_cowgirl1_A1_S1 NCK30_Cowgirl1_A1_S1.hkx\r\n+ NCK30_cowgirl1_A1_S2 NCK30_Cowgirl1_A1_S2.hkx\r\ns -o,avbhumanoidfootikdisable,md X_A2_S1 Y_A2_S1.hkx AOA\r\n";
    let keys = parse_fnis_footik_keys(text);
    assert!(keys.contains("nck30_cowgirl1_a1_s1"));
    assert!(keys.contains("x_a2_s1"));
    assert!(keys.contains("y_a2_s1"));
    assert!(!keys.contains("nck30_cowgirl1_a1_s2"));
}
