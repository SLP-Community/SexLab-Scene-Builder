use super::*;
use crate::definitions::NanoID;
use crate::definitions::Sex;
use crate::package::project::scene::position::Position;
use crate::package::project::scene::stage::{Extra as StageExtra, Stage};

fn tags(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn position(event: &str, sex: Sex, race: &str) -> Position {
    let mut p = Position::new(None);
    p.event = vec![event.to_string()];
    p.event_name = event.to_string();
    p.sex = sex;
    p.race = race.to_string();
    p
}

fn stage(positions: Vec<Position>) -> Stage {
    Stage {
        id: NanoID::new_nanoid(),
        name: "Stage 1".into(),
        positions,
        tags: Vec::new(),
        extra: StageExtra::default(),
    }
}

/// Builds a one-stage scene, deriving `scene.positions` from that stage's positions, the way
/// real SLAL import does.
fn make_scene(name: &str, slal_tags: &[&str], positions: Vec<Position>) -> Scene {
    let mut scene = Scene {
        name: name.to_string(),
        tags: tags(slal_tags),
        ..Scene::default()
    };
    scene.stages = vec![stage(positions)];
    scene.positions = scene.stages[0]
        .positions
        .iter()
        .map(|p| p.extract_position_info())
        .collect();
    scene.root = scene.stages[0].id.clone();
    scene
}

fn e(anim: &str, action: &str, tag: &str) -> SlateEntry {
    SlateEntry {
        anim: anim.into(),
        action: action.into(),
        tag: tag.into(),
    }
}

#[test]
fn corrects_tags_and_guesses_missing_position_tags() {
    let mut scene = make_scene(
        "Chair Fun",
        &["agressive", "vaginal"],
        vec![
            position("Ev_A1_S1", Sex::male(), "Human"),
            position("Ev_A2_S1", Sex::female(), "Human"),
        ],
    );
    repair_scene(&mut scene, "SomePack", &[]);

    assert!(scene.tags.contains(&"aggressive".to_string()));
    assert!(!scene.tags.contains(&"agressive".to_string()));
    assert!(scene.tags.contains(&"furniture".to_string())); // "chair" in the scene name

    // No prior interaction tags on either position, so the guesser fills them in.
    assert_eq!(scene.stages[0].positions[0].tags, tags(&["aVaginal"]));
    assert_eq!(scene.stages[0].positions[1].tags, tags(&["pVaginal"]));
}

#[test]
fn applies_slate_action_log_entries() {
    let mut scene = make_scene("My Scene", &[], vec![position("ev", Sex::male(), "Human")]);
    let entries = [e("My Scene", "AddTag", "NewTag")];
    repair_scene(&mut scene, "pack", &entries);
    assert!(scene.tags.contains(&"newtag".to_string()));
}

#[test]
fn marks_known_private_packs_only() {
    let mut zaz = make_scene("x", &[], vec![position("ev", Sex::male(), "Human")]);
    repair_scene(&mut zaz, "ZaZAnimsSLSB", &[]);
    assert!(zaz.private);

    let mut other = make_scene("x", &[], vec![position("ev", Sex::male(), "Human")]);
    repair_scene(&mut other, "SomeOtherPack", &[]);
    assert!(!other.private);
}

#[test]
fn submissive_scene_flags_the_right_position() {
    // "forced" makes this a submissive scene; straight + single female -> female submits.
    let mut scene = make_scene(
        "Scene",
        &["forced"],
        vec![
            position("Ev_A1_S1", Sex::male(), "Human"),
            position("Ev_A2_S1", Sex::female(), "Human"),
        ],
    );
    repair_scene(&mut scene, "pack", &[]);
    assert!(!scene.positions[0].submissive);
    assert!(scene.positions[1].submissive);
}

#[test]
fn toys_tag_follows_a_non_cum_anim_obj() {
    let mut with_obj = position("ev", Sex::male(), "Human");
    with_obj.anim_obj = "SomeToy".into();
    let mut scene = make_scene(
        "Scene",
        &[],
        vec![with_obj, position("ev2", Sex::female(), "Human")],
    );
    repair_scene(&mut scene, "pack", &[]);
    assert!(scene.tags.contains(&"toys".to_string()));

    let mut cum_obj = position("ev", Sex::male(), "Human");
    cum_obj.anim_obj = "CumObject".into();
    let mut scene2 = make_scene(
        "Scene",
        &[],
        vec![cum_obj, position("ev2", Sex::female(), "Human")],
    );
    repair_scene(&mut scene2, "pack", &[]);
    assert!(!scene2.tags.contains(&"toys".to_string()));
}

#[test]
fn postagged_scene_skips_the_guesser() {
    let mut scene = make_scene(
        "Scene",
        &["vaginal", "postagged"],
        vec![
            position("Ev_A1_S1", Sex::male(), "Human"),
            position("Ev_A2_S1", Sex::female(), "Human"),
        ],
    );
    repair_scene(&mut scene, "pack", &[]);
    assert!(scene.stages[0].positions[0].tags.is_empty());
    assert!(scene.stages[0].positions[1].tags.is_empty());
}

#[test]
fn guessed_scene_is_marked_postagged() {
    let mut scene = make_scene(
        "Scene",
        &["vaginal"],
        vec![
            position("Ev_A1_S1", Sex::male(), "Human"),
            position("Ev_A2_S1", Sex::female(), "Human"),
        ],
    );
    repair_scene(&mut scene, "pack", &[]);
    assert_eq!(scene.stages[0].positions[0].tags, tags(&["aVaginal"]));
    assert!(scene.tags.contains(&"postagged".to_string()));
}

#[test]
fn repair_package_processes_every_scene() {
    let mut pkg = Package::new();
    pkg.pack_name = "pack".into();
    pkg.save_scene(make_scene(
        "a",
        &["agressive"],
        vec![position("ev", Sex::male(), "Human")],
    ));
    pkg.save_scene(make_scene(
        "b",
        &["agressive"],
        vec![position("ev", Sex::male(), "Human")],
    ));

    repair_package(&mut pkg, &[]);
    for scene in pkg.scenes.values() {
        assert!(scene.tags.contains(&"aggressive".to_string()));
    }
}

#[test]
fn repair_slal_pack_loads_action_logs_from_disk() {
    let dir = std::env::temp_dir().join(format!("slsb_pipeline_actionlog_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("slate_actionlog.json"),
        r#"{"stringList":{"slate.actionlog":["addtag,My Scene,fromdisk"]}}"#,
    )
    .unwrap();

    let mut pkg = Package::new();
    pkg.pack_name = "pack".into();
    pkg.save_scene(make_scene(
        "My Scene",
        &[],
        vec![position("ev", Sex::male(), "Human")],
    ));

    let result = repair_slal_pack(&mut pkg, &dir);
    let _ = std::fs::remove_dir_all(&dir);

    assert!(result.is_ok());
    let scene = pkg.scenes.values().next().unwrap();
    assert!(scene.tags.contains(&"fromdisk".to_string()));
}

#[test]
fn flexible_futa_adds_futa_to_every_human_and_keeps_existing_sex() {
    let mut scene = make_scene(
        "Plain",
        &[],
        vec![
            position("Ev_A1_S1", Sex::male(), "Human"),
            position("Ev_A2_S1", Sex::female(), "Human"),
            position("Ev_A3_S1", Sex::male(), "Dragon"),
        ],
    );
    apply_flexible_futa(&mut scene, 3);

    let [m, f, dragon] = &scene.positions[..] else {
        panic!("expected 3 positions")
    };
    assert!(m.sex.male && m.sex.futa, "futa is added next to male");
    assert!(f.sex.female && f.sex.futa, "futa is added next to female");
    assert!(!dragon.sex.futa, "non-Human positions are never touched");
}

#[test]
fn flexible_futa_skips_futa_tagged_scenes_and_level_zero() {
    let mut tagged = make_scene(
        "Tagged",
        &["futa"],
        vec![position("Ev_A1_S1", Sex::female(), "Human")],
    );
    apply_flexible_futa(&mut tagged, 3);
    assert!(
        !tagged.positions[0].sex.futa,
        "explicit futa scenes keep their own flags"
    );

    let mut off = make_scene(
        "Off",
        &[],
        vec![position("Ev_A1_S1", Sex::female(), "Human")],
    );
    apply_flexible_futa(&mut off, 0);
    assert!(!off.positions[0].sex.futa, "level 0 disables the behavior");
}

#[test]
fn flexible_futa_level_two_only_flags_strap_on_positions() {
    let mut strapped = position("Ev_A2_S1", Sex::female(), "Human");
    strapped.strap_on = true;
    let mut scene = make_scene(
        "Strap",
        &[],
        vec![position("Ev_A1_S1", Sex::female(), "Human"), strapped],
    );
    apply_flexible_futa(&mut scene, 2);
    assert!(!scene.positions[0].sex.futa);
    assert!(scene.positions[1].sex.futa);
}

#[test]
fn flexible_futa_package_covers_every_scene() {
    let mut pkg = Package::new();
    for name in ["One", "Two"] {
        let scene = make_scene(name, &[], vec![position("Ev_A1_S1", Sex::male(), "Human")]);
        pkg.scenes.insert(scene.id.clone(), scene);
    }
    apply_flexible_futa_package(&mut pkg, 3);
    assert!(pkg.scenes.values().all(|s| s.positions[0].sex.futa));
}
