use super::*;

#[test]
fn fem_cre_body_only_has_expected_entries() {
    assert!(FEM_CRE_BODY_ONLY.contains(&"Hagraven"));
    assert!(FEM_CRE_BODY_ONLY.contains(&"Flame Atronach"));
    assert!(!FEM_CRE_BODY_ONLY.contains(&"Human"));
}

#[test]
fn allowed_furn_looks_up_known_categories() {
    assert_eq!(
        allowed_furn("beds"),
        Some(&["BedRoll", "BedDouble", "BedSingle"][..])
    );
    assert_eq!(allowed_furn("tables"), Some(&["Table", "TableCounter"][..]));
    assert_eq!(
        allowed_furn("contraptions"),
        Some(&["XCross", "Pillory"][..])
    );
    assert_eq!(allowed_furn("nope"), None);
}

#[test]
fn allowed_furn_variants_resolve_via_furniture_from_str() {
    for (_, variants) in ALLOWED_FURN {
        for variant in *variants {
            assert!(
                crate::definitions::Furniture::from_str(variant).is_some(),
                "unknown Furniture variant: {variant}"
            );
        }
    }
}

#[test]
fn bigguy_pattern_matches_base_scale() {
    let re = bigguy_pattern();
    let caps = re
        .captures("Some Scene BASE SCALE 1.25")
        .expect("should match");
    assert_eq!(&caps[2], "1.25");
    assert!(
        re.captures("Base Scale").is_none(),
        "requires a decimal value"
    );
}

#[test]
fn scaling_pattern_matches_set_scale_with_optional_value() {
    let re = scaling_pattern();
    let caps = re
        .captures("GS Giantess Set Scale 1.5 Something")
        .expect("should match");
    assert_eq!(&caps[2], "1.5");
    // value is optional, matching the Python
    assert!(re.captures("Set Scale").is_some());
}

#[test]
fn dir_name_pattern_extracts_directory() {
    let re = dir_name_pattern();
    let caps = re.captures(r#"anim_dir("BPAnims")"#).expect("should match");
    assert_eq!(&caps[1], "BPAnims");
    // case-insensitive, matching the Python's re.IGNORECASE
    assert!(re.captures(r#"ANIM_DIR("Foo")"#).is_some());
}
