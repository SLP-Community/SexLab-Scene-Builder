use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use scene_builder_core::definitions::racekeys::map_race_to_folder;
use scene_builder_core::definitions::{NanoID, Sex};
use scene_builder_core::project::fnis::{
    flush_fnis_lists, strip_actor_stage_suffix, write_fnis_line,
};
use scene_builder_core::project::io::export::{ExportOptions, dir_nonempty, merge_dir_contents};
use scene_builder_core::project::package::Package;
use scene_builder_core::project::package::scene::Scene;
use scene_builder_core::project::package::scene::position::Position;
use scene_builder_core::project::package::scene::position_info::PositionInfo;
use scene_builder_core::project::package::scene::stage::{Extra as StageExtra, Stage};
use scene_builder_core::project::slal::export::{
    scene_to_slal_animation, slal_actor_type, slal_timer_seconds,
};

fn test_stage(id: &str, positions: Vec<Position>, sound: &str) -> Stage {
    Stage {
        id: NanoID(id.into()),
        name: String::new(),
        positions,
        tags: vec![],
        extra: StageExtra {
            fixed_len: 0.0,
            nav_text: String::new(),
            sound: sound.into(),
        },
    }
}

fn test_pos(event: &str) -> Position {
    let mut p = Position::new(None);
    p.event = vec![event.into()];
    p
}

#[test]
fn fnis_mod_name_matches_pack_name_for_convert_workflow() {
    let mut pack = Package::new();
    pack.pack_name = "BPAnims".into();
    pack.pack_author = "Unknown".into();
    // Author must not change the FNIS folder — overlays expect animations/BPAnims/
    assert_eq!(pack.fnis_mod_name(), "BPAnims");
    assert_eq!(pack.slr_file_stem(), "BPAnims");

    pack.pack_name = "Billyy_Human".into();
    pack.pack_author = "Billyy".into();
    assert_eq!(pack.fnis_mod_name(), "Billyy_Human");

    pack.pack_name.clear();
    pack.prefix_hash = NanoID("yhd9".into());
    assert_eq!(pack.fnis_mod_name(), "yhd9");
}

#[test]
fn merge_dir_contents_overwrites_and_keeps_extras() {
    let tmp = std::env::temp_dir().join(format!("slsb_merge_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let src = tmp.join("src");
    let dst = tmp.join("dst");
    fs::create_dir_all(src.join("a")).unwrap();
    fs::create_dir_all(dst.join("a")).unwrap();
    fs::write(src.join("a/file.txt"), b"new").unwrap();
    fs::write(dst.join("a/file.txt"), b"old").unwrap();
    fs::write(dst.join("a/clip.hkx"), b"keep").unwrap();
    merge_dir_contents(&src, &dst).unwrap();
    assert_eq!(fs::read(dst.join("a/file.txt")).unwrap(), b"new");
    assert_eq!(fs::read(dst.join("a/clip.hkx")).unwrap(), b"keep");
    assert!(dir_nonempty(&dst));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn pack_version_round_trips_in_project_json_only() {
    let mut pack = Package::new();
    pack.pack_name = "AnPack".into();
    pack.pack_author = "Author".into();
    pack.pack_version = "1.2.3".into();
    let json = serde_json::to_string(&pack).unwrap();
    assert!(json.contains("\"pack_version\":\"1.2.3\""));
    let loaded: Package = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.pack_version, "1.2.3");
    let legacy = r#"{
            "version": 4,
            "pack_name": "AnPack",
            "pack_author": "Author",
            "prefix_hash": "abcd",
            "scenes": {}
        }"#;
    let legacy_pack: Package = serde_json::from_str(legacy).unwrap();
    assert!(legacy_pack.pack_version.is_empty());
}

#[test]
fn slr_uses_pack_name_and_optional_version() {
    let mut pack = Package::new();
    pack.pack_name = "BPAnims".into();
    pack.pack_author = "3jiou".into();
    assert_eq!(pack.fnis_mod_name(), "BPAnims");
    assert_eq!(pack.slr_file_stem(), "BPAnims");

    pack.pack_version = "1.2.3".into();
    assert_eq!(pack.fnis_mod_name(), "BPAnims");
    assert_eq!(pack.slr_file_stem(), "BPAnims_1.2.3");

    let out = std::env::temp_dir().join(format!("slsb_pack_paths_{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    pack.build(out.clone(), &ExportOptions::default()).unwrap();
    let slr = out
        .join("SKSE")
        .join("SexLab")
        .join("Registry")
        .join("BPAnims_1.2.3.slr");
    assert!(slr.is_file(), "missing {}", slr.display());
    pack.write_slal_json(&out).unwrap();
    let slal = out.join("SLAnims").join("json").join("BPAnims.json");
    assert!(slal.is_file(), "missing {}", slal.display());
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn strips_actor_stage_event_suffix() {
    assert_eq!(
        strip_actor_stage_suffix("B_B_CGGrind_A1_S1").as_deref(),
        Some("B_B_CGGrind")
    );
    assert_eq!(
        strip_actor_stage_suffix("B_B_CGGrind_A2_S5").as_deref(),
        Some("B_B_CGGrind")
    );
    assert_eq!(strip_actor_stage_suffix("NoSuffix"), None);
}

#[test]
fn male_with_futa_exports_as_male_strap_on() {
    let info = PositionInfo {
        sex: Sex {
            male: true,
            female: false,
            futa: true,
        },
        ..Default::default()
    };
    let (ty, _, strap) = slal_actor_type(&info).unwrap();
    assert_eq!(ty, "Male");
    assert!(strap);
}

#[test]
fn female_with_futa_exports_as_female() {
    let info = PositionInfo {
        sex: Sex {
            male: false,
            female: true,
            futa: true,
        },
        ..Default::default()
    };
    let (ty, _, strap) = slal_actor_type(&info).unwrap();
    assert_eq!(ty, "Female");
    assert!(!strap);
}

#[test]
fn male_and_female_without_futa_exports_as_type() {
    let info = PositionInfo {
        sex: Sex {
            male: true,
            female: true,
            futa: false,
        },
        ..Default::default()
    };
    let (ty, race, strap) = slal_actor_type(&info).unwrap();
    assert_eq!(ty, "type");
    assert!(race.is_none());
    assert!(!strap);
}

#[test]
fn futa_only_exports_as_type() {
    let info = PositionInfo {
        sex: Sex {
            male: false,
            female: false,
            futa: true,
        },
        ..Default::default()
    };
    let (ty, race, strap) = slal_actor_type(&info).unwrap();
    assert_eq!(ty, "type");
    assert!(race.is_none());
    assert!(!strap);
}

#[test]
fn all_genders_enabled_exports_as_type() {
    let info = PositionInfo {
        sex: Sex::all(),
        ..Default::default()
    };
    let (ty, race, strap) = slal_actor_type(&info).unwrap();
    assert_eq!(ty, "type");
    assert!(race.is_none());
    assert!(!strap);
}

#[test]
fn slal_import_parses_literal_type_as_all_genders_enabled() {
    let tmp = std::env::temp_dir().join(format!("slsb_typegender_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let json = tmp.join("pack.json");
    fs::write(
        &json,
        r#"{"name":"P","animations":[{"name":"X","actors":[
                {"type":"type","stages":[{"id":"Anubs_ABG_A1_S1"}]}]}]}"#,
    )
    .unwrap();
    let pack = Package::parse_slal_json(json).unwrap();
    let scene = pack.scenes.values().next().unwrap();
    let pos = &scene.stages[0].positions[0];
    assert!(pos.sex.male && pos.sex.female && pos.sex.futa);
    let _ = fs::remove_dir_all(&tmp);
}

/// Imports a three-stage animation with the given SLAL `stages` list; returns each stage's
/// `fixed_len`.
fn slal_stage_timers(dir: &str, stages: &str) -> Vec<f32> {
    let tmp = std::env::temp_dir().join(format!("{dir}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let json = tmp.join("pack.json");
    fs::write(
        &json,
        format!(
            r#"{{"name":"P","animations":[{{"name":"X","stages":{stages},"actors":[
                {{"type":"Female","stages":[{{"id":"X_A1_S1"}},{{"id":"X_A1_S2"}},{{"id":"X_A1_S3"}}]}}]}}]}}"#
        ),
    )
    .unwrap();
    let pack = Package::parse_slal_json(json).unwrap();
    let _ = fs::remove_dir_all(&tmp);
    let scene = pack.scenes.values().next().unwrap();
    scene.stages.iter().map(|s| s.extra.fixed_len).collect()
}

#[test]
fn slal_import_times_only_the_numbered_stage() {
    assert_eq!(
        slal_stage_timers("slsb_timer_1based", r#"[{"number":2,"timer":5.0}]"#),
        vec![0.0, 5000.0, 0.0]
    );
}

#[test]
fn slal_import_reads_zero_based_stage_numbers() {
    assert_eq!(
        slal_stage_timers(
            "slsb_timer_0based",
            r#"[{"number":0,"timer":3.0},{"number":1,"timer":4.0}]"#
        ),
        vec![3000.0, 4000.0, 0.0]
    );
}

#[test]
fn slal_export_emits_position_flags_and_sos() {
    let mut female = test_pos("TestAnim_A1_S1");
    female.slal_opts.open_mouth = true;
    female.slal_opts.silent = true;
    let mut male = test_pos("TestAnim_A2_S1");
    male.slal_opts.strap_on = true;
    male.slal_opts.schlong = 4;

    let stage = test_stage("stg1", vec![female, male], "");
    let scene = Scene {
        name: "Test Anim".into(),
        stages: vec![stage],
        positions: vec![
            PositionInfo {
                sex: Sex {
                    male: false,
                    female: true,
                    futa: false,
                },
                ..Default::default()
            },
            PositionInfo {
                sex: Sex {
                    male: true,
                    female: false,
                    futa: false,
                },
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    let anim = scene_to_slal_animation(&scene).unwrap();
    let actors = anim["actors"].as_array().unwrap();
    let f0 = &actors[0]["stages"][0];
    assert_eq!(f0["open_mouth"], true);
    assert_eq!(f0["silent"], true);
    assert!(f0.get("strap_on").is_none());
    assert!(f0.get("sos").is_none());

    let m0 = &actors[1]["stages"][0];
    assert_eq!(m0["strap_on"], true);
    assert_eq!(m0["sos"], 4);
    assert!(m0.get("open_mouth").is_none());
}

#[test]
fn slal_export_male_futa_still_writes_strap_on() {
    let male = test_pos("TestAnim_A1_S1");
    let stage = test_stage("stg1", vec![male], "");
    let scene = Scene {
        name: "Futa Slot".into(),
        stages: vec![stage],
        positions: vec![PositionInfo {
            sex: Sex {
                male: true,
                female: false,
                futa: true,
            },
            ..Default::default()
        }],
        ..Default::default()
    };
    let anim = scene_to_slal_animation(&scene).unwrap();
    assert_eq!(anim["actors"][0]["type"], "Male");
    assert_eq!(anim["actors"][0]["stages"][0]["strap_on"], true);
}

#[test]
fn slal_export_emits_anim_sound_and_stage_override() {
    let s1 = test_stage("stg1", vec![test_pos("SoundAnim_A1_S1")], "Squishing");
    let s2 = test_stage("stg2", vec![test_pos("SoundAnim_A1_S2")], "Sucking");
    let scene = Scene {
        name: "Sound Test".into(),
        stages: vec![s1, s2],
        positions: vec![PositionInfo {
            sex: Sex {
                male: false,
                female: true,
                futa: false,
            },
            ..Default::default()
        }],
        ..Default::default()
    };
    let anim = scene_to_slal_animation(&scene).unwrap();
    assert_eq!(anim["sound"], "Squishing");
    let stages = anim["stages"].as_array().unwrap();
    assert_eq!(stages.len(), 1);
    assert_eq!(stages[0]["number"], 2);
    assert_eq!(stages[0]["sound"], "Sucking");
}

#[test]
fn slal_import_sets_event_name_from_stage_id() {
    let tmp = std::env::temp_dir().join(format!("slsb_event_name_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let json = tmp.join("pack.json");
    fs::write(
        &json,
        r#"{"name":"P","animations":[{"name":"X","actors":[
                {"type":"Female","stages":[{"id":"Anubs_ABG_A1_S1"},{"id":"Anubs_ABG_A1_S2"}]},
                {"type":"Male","stages":[{"id":"Anubs_ABG_A2_S1"},{"id":"Anubs_ABG_A2_S2"}]}]}]}"#,
    )
    .unwrap();
    let pack = Package::parse_slal_json(json).unwrap();
    let scene = pack.scenes.values().next().unwrap();
    let names: Vec<_> = scene
        .stages
        .iter()
        .flat_map(|s| s.positions.iter().map(|p| p.slal_opts.event_name.clone()))
        .collect();
    assert_eq!(
        names,
        [
            "Anubs_ABG_A1_S1",
            "Anubs_ABG_A2_S1",
            "Anubs_ABG_A1_S2",
            "Anubs_ABG_A2_S2"
        ]
    );
    for stage in &scene.stages {
        for pos in &stage.positions {
            assert_eq!(pos.event, vec![pos.slal_opts.event_name.clone()]);
        }
    }
    let _ = fs::remove_dir_all(&tmp);
}

fn named_pos(event: &str, name: &str) -> Position {
    let mut p = test_pos(event);
    p.slal_opts.event_name = name.into();
    p
}

fn female_slot() -> PositionInfo {
    PositionInfo {
        sex: Sex {
            male: false,
            female: true,
            futa: false,
        },
        ..Default::default()
    }
}

fn two_stage_scene(id: &str, name: &str, n1: &str, n2: &str) -> Scene {
    let s1 = test_stage("s1", vec![named_pos("ABG_A1_S1", n1)], "");
    let s2 = test_stage("s2", vec![named_pos("ABG_A1_S2", n2)], "");
    Scene {
        id: NanoID(id.into()),
        name: name.into(),
        stages: vec![s1, s2],
        positions: vec![female_slot()],
        ..Default::default()
    }
}

#[test]
fn slal_export_uses_event_names_as_stage_ids_and_fnis_events() {
    let scene = two_stage_scene("sc1", "Big Guy", "Anubs_ABG_A1_S1", "Anubs_ABG_A1_S2");
    let anim = scene_to_slal_animation(&scene).unwrap();
    let stages = anim["actors"][0]["stages"].as_array().unwrap();
    assert_eq!(stages[0]["id"], "Anubs_ABG_A1_S1");
    assert_eq!(stages[1]["id"], "Anubs_ABG_A1_S2");
    assert_eq!(anim["id"], "Anubs_ABG");

    let tmp = std::env::temp_dir().join(format!("slsb_slal_names_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let mut pack = Package::new();
    pack.pack_name = "TestPack".into();
    pack.scenes.insert(scene.id.clone(), scene);
    pack.write_fnis_files_slal(&tmp).unwrap();
    let list = fs::read_to_string(
        tmp.join("meshes/actors/character/animations/TestPack/FNIS_TestPack_List.txt"),
    )
    .unwrap();
    assert!(list.contains("' Anubs_ABG"), "{list}");
    assert!(list.contains("s Anubs_ABG_A1_S1 ABG_A1_S1.hkx"), "{list}");
    assert!(list.contains("+ Anubs_ABG_A1_S2 ABG_A1_S2.hkx"), "{list}");
    // Native SLAL animlists carry no SLSB options (`md`, `a`, `Tn`, `o`).
    assert!(!list.contains("-md"), "{list}");
    assert!(!list.contains("b Anubs_ABG"), "{list}");
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn slal_export_falls_back_to_events_when_names_missing_or_repeated() {
    let dup = two_stage_scene("a", "Dup", "Same", "same");
    let anim = scene_to_slal_animation(&dup).unwrap();
    assert_eq!(anim["actors"][0]["stages"][0]["id"], "ABG_A1_S1");
    let missing = two_stage_scene("b", "Missing", "Only_One", "");
    let anim = scene_to_slal_animation(&missing).unwrap();
    assert_eq!(anim["actors"][0]["stages"][1]["id"], "ABG_A1_S2");

    let mut pack = Package::new();
    for sc in [
        two_stage_scene("c", "C", "Shared_1", "C_2"),
        two_stage_scene("d", "D", "Shared_1", "D_2"),
        two_stage_scene("e", "E", "E_1", "E_2"),
    ] {
        pack.scenes.insert(sc.id.clone(), sc);
    }
    let ids = pack.slal_name_scene_ids();
    assert_eq!(ids.len(), 1);
    assert!(ids.contains("e"));
}

#[test]
fn resolve_events_rewrites_prefixed_ids_to_real_hkx_names() {
    let tmp = std::env::temp_dir().join(format!("slsb_resolve_hkx_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let anims = tmp.join("Meshes/actors/character/animations/Anubs Bigguy");
    fs::create_dir_all(&anims).unwrap();
    fs::write(anims.join("ABG_A1_S1.hkx"), b"").unwrap();
    fs::write(anims.join("ABG_A1_S2.hkx"), b"").unwrap();
    fs::write(anims.join("Solo_A1_S1.hkx"), b"").unwrap();
    let list = anims.join("FNIS_Anubs Bigguy_List.txt");
    fs::write(
        &list,
        "s -a,Tn Anubs_ABG_A1_S1 ABG_A1_S1.hkx \r\n+ Anubs_ABG_A1_S2 ABG_A1_S2.hkx \r\n",
    )
    .unwrap();

    let mut p1 = test_pos("Anubs_ABG_A1_S1");
    p1.slal_opts.event_name = "Anubs_ABG_A1_S1".into();
    let mut s1 = test_stage("s1", vec![p1], "");
    s1.name = "Anubs_ABG_S1".into();
    let s2 = test_stage("s2", vec![test_pos("Anubs_ABG_A1_S2")], "");
    let s3 = test_stage("s3", vec![test_pos("Anubs_Solo_A1_S1")], "");
    let s4 = test_stage("s4", vec![test_pos("Anubs_Missing_A1_S1")], "");
    let mut pack = Package::new();
    let scene = Scene {
        name: "t".into(),
        stages: vec![s1, s2, s3, s4],
        ..Default::default()
    };
    pack.scenes.insert(scene.id.clone(), scene);

    let n = pack.resolve_events_to_hkx_files(&[list], &tmp);
    assert_eq!(n, 3);
    let scene = pack.scenes.values().next().unwrap();
    let ev = |i: usize| scene.stages[i].positions[0].event[0].clone();
    assert_eq!(ev(0), "ABG_A1_S1");
    assert_eq!(
        scene.stages[0].positions[0].slal_opts.event_name,
        "Anubs_ABG_A1_S1"
    );
    assert_eq!(ev(1), "ABG_A1_S2");
    assert_eq!(ev(2), "Solo_A1_S1");
    assert_eq!(ev(3), "Anubs_Missing_A1_S1");
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn enrich_from_fnis_overwrites_anim_obj_by_event() {
    let mut male = test_pos("yhd9B_Billyy_ChairDildo_A1_S1");
    male.anim_obj = String::new();
    let stage = test_stage("stg1", vec![male], "");
    let mut pack = Package::new();
    let scene = Scene {
        name: "Chair Dildo".into(),
        stages: vec![stage],
        positions: vec![PositionInfo {
            sex: Sex {
                male: false,
                female: true,
                futa: false,
            },
            ..Default::default()
        }],
        ..Default::default()
    };
    pack.scenes.insert(scene.id.clone(), scene);

    let tmp = std::env::temp_dir().join(format!("slsb_fnis_enrich_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let list = tmp.join("FNIS_Test_List.txt");
    fs::write(
        &list,
        "s -o B_Billyy_ChairDildo_A1_S1 Chair.hkx AOChairA AOShockyDogDildoB\n",
    )
    .unwrap();

    let summary = pack.enrich_from_fnis_animlists(&[list]).unwrap();
    assert_eq!(summary.positions_updated, 1);
    let scene = pack.scenes.values().next().unwrap();
    assert_eq!(
        scene.stages[0].positions[0].anim_obj,
        "AOChairA,AOShockyDogDildoB"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn import_slal_pack_enriched_auto_enriches_fnis_lists() {
    let tmp = std::env::temp_dir().join(format!("slsb_slal_pack_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let json = tmp.join("pack.json");
    fs::write(
        &json,
        r#"{
  "name": "TestPack",
  "animations": [
    {
      "name": "Chair Dildo",
      "creature_race": "",
      "tags": "Furniture",
      "actors": [
        {
          "type": "female",
          "stages": [
            { "id": "yhd9B_Billyy_ChairDildo_A1_S1" }
          ]
        }
      ]
    }
  ]
}"#,
    )
    .unwrap();

    let anim_dir = tmp
        .join("meshes")
        .join("actors")
        .join("character")
        .join("animations")
        .join("TestPack");
    fs::create_dir_all(&anim_dir).unwrap();
    fs::write(
        anim_dir.join("FNIS_TestPack_List.txt"),
        "s -o B_Billyy_ChairDildo_A1_S1 Chair.hkx AOChairA AOShockyDogDildoB\n",
    )
    .unwrap();

    let pack = Package::import_slal_pack_enriched(tmp.clone(), None).unwrap();
    assert_eq!(pack.pack_name, "TestPack");
    assert_eq!(pack.scenes.len(), 1);
    let scene = pack.scenes.values().next().unwrap();
    assert_eq!(
        scene.stages[0].positions[0].anim_obj,
        "AOChairA,AOShockyDogDildoB"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn slal_timer_converts_ms_to_seconds() {
    assert!((slal_timer_seconds(5000.0) - 5.0).abs() < f32::EPSILON);
    assert_eq!(slal_timer_seconds(0.0), 0.0);
}

#[test]
fn race_folders_use_forward_slashes() {
    assert_eq!(map_race_to_folder("Human").unwrap(), "character");
    assert_eq!(map_race_to_folder("Ash Hopper").unwrap(), "dlc02/scrib");
    assert_eq!(
        map_race_to_folder("Chaurus Hunter").unwrap(),
        "dlc01/chaurusflyer"
    );
    assert!(!map_race_to_folder("Boar").unwrap().contains('\\'));
}

#[test]
fn fnis_lists_use_nested_paths_and_crlf() {
    let tmp = std::env::temp_dir().join(format!("slsb_fnis_layout_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut events: HashMap<&str, Vec<String>> = HashMap::new();
    events.insert("Human", vec!["b -md abcdEvent Event.hkx".into()]);
    events.insert("Ash Hopper", vec!["b -md abcdHopper Hopper.hkx".into()]);
    flush_fnis_lists(&tmp, "AnPack", &events, false).unwrap();

    let human = tmp
        .join("meshes")
        .join("actors")
        .join("character")
        .join("animations")
        .join("AnPack")
        .join("FNIS_AnPack_List.txt");
    let hopper = tmp
        .join("meshes")
        .join("actors")
        .join("dlc02")
        .join("scrib")
        .join("animations")
        .join("AnPack")
        .join("FNIS_AnPack_scrib_List.txt");
    assert!(human.is_file(), "missing {}", human.display());
    assert!(hopper.is_file(), "missing {}", hopper.display());

    let human_bytes = fs::read(&human).unwrap();
    assert!(
        human_bytes.windows(2).any(|w| w == b"\r\n"),
        "AnimList must use CRLF for Pandora/FNIS on Windows"
    );
    assert_eq!(
        human_bytes.iter().filter(|&&b| b == b'\n').count(),
        human_bytes.windows(2).filter(|w| *w == b"\r\n").count(),
        "every LF must be part of CRLF"
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn write_fnis_line_emits_crlf() {
    let tmp = std::env::temp_dir().join(format!("slsb_fnis_line_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let path = tmp.join("list.txt");
    {
        let file = fs::File::create(&path).unwrap();
        let mut w = std::io::BufWriter::new(file);
        write_fnis_line(&mut w, "b -md abcdE E.hkx").unwrap();
        write_fnis_line(&mut w, "").unwrap();
    }
    assert_eq!(fs::read(&path).unwrap(), b"b -md abcdE E.hkx\r\n\r\n");
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn billy_human_build_writes_detectable_layout() {
    // Local-machine corpus: pass the Billyy_Human `.slsb.json` path via env var.
    let src = match std::env::var("SLSB_BILLY_HUMAN_SRC") {
        Ok(p) => PathBuf::from(p),
        Err(_) => {
            eprintln!("skip: set SLSB_BILLY_HUMAN_SRC to run the Billyy_Human build test");
            return;
        }
    };
    if !src.is_file() {
        panic!("SLSB_BILLY_HUMAN_SRC is not a file: {}", src.display());
    }
    let file = fs::File::open(&src).unwrap();
    let project = Package::from_file(file).unwrap();
    let out = std::env::temp_dir().join(format!("slsb_billy_build_{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    project.build(out.clone(), &ExportOptions::default()).unwrap();

    let list = out
        .join("meshes")
        .join("actors")
        .join("character")
        .join("animations")
        .join("Billyy_Human")
        .join("FNIS_Billyy_Human_List.txt");
    let behavior = out
        .join("meshes")
        .join("actors")
        .join("character")
        .join("behaviors")
        .join("FNIS_Billyy_Human_Behavior.hkx");
    let slr = out
        .join("SKSE")
        .join("SexLab")
        .join("Registry")
        .join("Billyy_Human.slr");
    assert!(list.is_file(), "missing AnimList {}", list.display());
    assert!(
        behavior.is_file(),
        "missing Behavior {}",
        behavior.display()
    );
    assert!(slr.is_file(), "missing registry {}", slr.display());
    let list_bytes = fs::read(&list).unwrap();
    assert!(list_bytes.windows(2).any(|w| w == b"\r\n"));
    // Behavior gen only succeeds when AnimList path matches Pandora layout.
    assert!(
        scene_builder_core::behavior_gen::behavior_path_for_list(&list).is_some(),
        "AnimList path not recognized as FNIS layout: {}",
        list.display()
    );

    let _ = fs::remove_dir_all(&out);
}

#[test]
fn slal_export_writes_add_cum_only_when_set() {
    let mut set_pos = test_pos("CumAnim_A1_S1");
    set_pos.slal_opts.add_cum = 3;
    let stage = test_stage("stg1", vec![set_pos, test_pos("CumAnim_A2_S1")], "");
    let scene = Scene {
        name: "Cum Test".into(),
        tags: vec!["Vaginal".into(), "Creampie".into()],
        stages: vec![stage],
        positions: vec![female_slot(), female_slot()],
        ..Default::default()
    };
    let anim = scene_to_slal_animation(&scene).unwrap();
    let actors = anim["actors"].as_array().unwrap();
    assert_eq!(actors[0]["add_cum"], 3);
    assert!(
        actors[1].get("add_cum").is_none(),
        "must not be inferred from tags"
    );
}

#[test]
fn slal_footik_flag_round_trips_from_fnis_list_to_slal_export_only() {
    let mut scene = two_stage_scene("sc1", "Big Guy", "Anubs_ABG_A1_S1", "Anubs_ABG_A1_S2");
    let mut pack = Package::new();
    pack.pack_name = "TestPack".into();
    scene.stages[0].positions[0].event = vec!["Anubs_ABG_A1_S1".into()];
    scene.stages[1].positions[0].event = vec!["Anubs_ABG_A1_S2".into()];
    pack.scenes.insert(scene.id.clone(), scene);

    let tmp = std::env::temp_dir().join(format!("slsb_slal_footik_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let src = tmp.join("FNIS_Src_List.txt");
    fs::write(
        &src,
        "Version V1.0\r\n\r\n' ABG\r\ns -AVbHumanoidFootIKDisable Anubs_ABG_A1_S1 ABG_A1_S1.hkx\r\n+ Anubs_ABG_A1_S2 ABG_A1_S2.hkx\r\n",
    )
    .unwrap();
    pack.enrich_from_fnis_animlists(&[src]).unwrap();
    let scene = pack.scenes.values().next().unwrap();
    assert!(scene.stages[0].positions[0].slal_opts.foot_ik_disable);
    assert!(!scene.stages[1].positions[0].slal_opts.foot_ik_disable);

    let out = tmp.join("out");
    pack.write_fnis_files_slal(&out).unwrap();
    let list = fs::read_to_string(
        out.join("meshes/actors/character/animations/TestPack/FNIS_TestPack_List.txt"),
    )
    .unwrap();
    assert!(
        list.contains("s -AVbHumanoidFootIKDisable Anubs_ABG_A1_S1 Anubs_ABG_A1_S1.hkx"),
        "{list}"
    );
    assert!(
        list.contains("+ Anubs_ABG_A1_S2 Anubs_ABG_A1_S2.hkx"),
        "{list}"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn slal_import_and_export_convert_legacy_offsets_and_invisfurn_anchors() {
    let tmp = std::env::temp_dir().join(format!("slsb_slal_offsets_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let json = tmp.join("pack.json");
    fs::write(
        &json,
        r#"{
  "name": "Anubs Invisible Furniture",
  "animations": [
    {
      "name": "Anubs Adult Table (Invisible)",
      "tags": "Anubs,Vaginal,MF,InvisFurn,Table",
      "actors": [
        {"type": "Female", "stages": [{"id": "Anubs_a_table_A1_S1", "forward": 56}]},
        {"type": "Male", "stages": [{"id": "Anubs_a_table_A2_S1", "forward": 56}]}
      ]
    },
    {
      "name": "Regular Floor",
      "tags": "Vaginal,MF",
      "actors": [
        {"type": "Female", "stages": [{"id": "Floor_A1_S1"}]},
        {"type": "Male", "stages": [{"id": "Floor_A2_S1", "forward": 40}]}
      ]
    },
    {
      "name": "Solo Anim",
      "tags": "Solo",
      "actors": [
        {"type": "Female", "stages": [{"id": "Solo_A1_S1", "forward": 15}]}
      ]
    }
  ]
}"#,
    )
    .unwrap();

    let pack = Package::parse_slal_json(json).unwrap();
    let find = |name: &str| pack.scenes.values().find(|s| s.name == name).unwrap();

    // Multi-actor InvisFurn Table: CalcCenterAdjuster halves 56 -> 28,
    // and markerTable.nif rim delta (-22.9) + Table furniture type land on scene.furniture.
    let table = find("Anubs Adult Table (Invisible)");
    assert_eq!(table.stages[0].positions[0].offset.y, 28.0);
    assert_eq!(table.stages[0].positions[1].offset.y, 28.0);
    assert_eq!(table.furniture.offset.y, -22.9);
    assert_eq!(table.furniture.offset.r, 0.0);
    assert_eq!(table.furniture.furni_types, vec!["Table"]);

    // Export round-trip: ignores furniture.offset (marker restores it in Legacy)
    // and inverts CalcCenterAdjuster so forward returns to 56 on both actors.
    let exported_table = scene_to_slal_animation(table).unwrap();
    assert_eq!(exported_table["actors"][0]["stages"][0]["forward"], 56.0);
    assert_eq!(exported_table["actors"][1]["stages"][0]["forward"], 56.0);

    // Asymmetric 2P scene: (0, 40) -> (-20, +20), and exports back to (omitted/0, 40).
    let floor = find("Regular Floor");
    assert_eq!(floor.stages[0].positions[0].offset.y, -20.0);
    assert_eq!(floor.stages[0].positions[1].offset.y, 20.0);
    assert_eq!(floor.furniture.offset.y, 0.0);

    let exported_floor = scene_to_slal_animation(floor).unwrap();
    assert!(exported_floor["actors"][0]["stages"][0].get("forward").is_none());
    assert_eq!(exported_floor["actors"][1]["stages"][0]["forward"], 40.0);

    // Solo scene: untouched on import and export.
    let solo = find("Solo Anim");
    assert_eq!(solo.stages[0].positions[0].offset.y, 15.0);
    let exported_solo = scene_to_slal_animation(solo).unwrap();
    assert_eq!(exported_solo["actors"][0]["stages"][0]["forward"], 15.0);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn import_slal_specific_json_from_multi_pack_mod_resolves_root_and_enriches() {
    use scene_builder_core::project::slal::discovery::resolve_pack_root;

    let tmp = std::env::temp_dir().join(format!("slsb_multi_slal_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let json_dir = tmp.join("SLAnims").join("json");
    let source_dir = tmp.join("SLAnims").join("source");
    let human_anim_dir = tmp
        .join("meshes")
        .join("actors")
        .join("character")
        .join("animations")
        .join("Anub");
    let creature_anim_dir = tmp
        .join("meshes")
        .join("actors")
        .join("canine")
        .join("animations")
        .join("AnubC");
    fs::create_dir_all(&json_dir).unwrap();
    fs::create_dir_all(&source_dir).unwrap();
    fs::create_dir_all(&human_anim_dir).unwrap();
    fs::create_dir_all(&creature_anim_dir).unwrap();

    let human_json = json_dir.join("Anub_Human.json");
    fs::write(
        &human_json,
        r#"{
  "name": "Anub's Human",
  "animations": [
    {
      "name": "Human Scene",
      "tags": "Vaginal,MF",
      "actors": [
        { "type": "Female", "stages": [{ "id": "Anub_HScene_A1_S1" }] }
      ]
    }
  ]
}"#,
    )
    .unwrap();

    let creature_json = json_dir.join("Anub_Creature.json");
    fs::write(
        &creature_json,
        r#"{
  "name": "Anub's Creature",
  "animations": [
    {
      "name": "Wolf Scene",
      "creature_race": "Canines",
      "tags": "Creature,Canine",
      "actors": [
        { "type": "Female", "stages": [{ "id": "AnubC_Wolf_A1_S1" }] },
        { "type": "CreatureMale", "race": "Canines", "stages": [{ "id": "AnubC_Wolf_A2_S1" }] }
      ]
    }
  ]
}"#,
    )
    .unwrap();

    // Author source file only for the human pack.
    fs::write(source_dir.join("Anub_Human.txt"), "anim_dir(\"Anub\")\n").unwrap();

    // Include a non-UTF-8 byte in a comment to verify lossy FNIS list reading.
    let mut human_fnis = b"' Anub\x92s comment\r\n".to_vec();
    human_fnis.extend_from_slice(
        b"s -o,AVbHumanoidFootIKDisable Anub_HScene_A1_S1 HScene_A1_S1.hkx AOBed\r\n",
    );
    fs::write(human_anim_dir.join("FNIS_Anub_List.txt"), human_fnis).unwrap();

    fs::write(
        creature_anim_dir.join("FNIS_AnubC_canine_List.txt"),
        "s AnubC_Wolf_A2_S1 Wolf_A2_S1.hkx\r\n",
    )
    .unwrap();

    assert_eq!(resolve_pack_root(&human_json), Some(tmp.clone()));
    assert_eq!(resolve_pack_root(&creature_json), Some(tmp.clone()));

    // Importing Anub_Human.json imports only the human pack, resolves AnimDirName from source,
    // enriches AnimObjects & FootIK, and resolves event -> HKX stem.
    let human_pack = Package::import_slal_pack_enriched(human_json, None).unwrap();
    assert_eq!(human_pack.pack_name, "Anub's Human");
    assert_eq!(human_pack.anim_dir_name, "Anub");
    assert_eq!(human_pack.scenes.len(), 1);
    let h_scene = human_pack.scenes.values().next().unwrap();
    assert_eq!(h_scene.name, "Human Scene");
    assert_eq!(h_scene.stages[0].positions[0].anim_obj, "AOBed");
    assert!(h_scene.stages[0].positions[0].slal_opts.foot_ik_disable);
    assert_eq!(h_scene.stages[0].positions[0].event, vec!["HScene_A1_S1"]);

    // Importing Anub_Creature.json (no source file, and character/animations only has "Anub")
    // still resolves AnimDirName to "AnubC" via its matched canine FNIS list.
    let creature_pack = Package::import_slal_pack_enriched(creature_json, None).unwrap();
    assert_eq!(creature_pack.pack_name, "Anub's Creature");
    assert_eq!(creature_pack.anim_dir_name, "AnubC");
    assert_eq!(creature_pack.scenes.len(), 1);
    let c_scene = creature_pack.scenes.values().next().unwrap();
    assert_eq!(c_scene.name, "Wolf Scene");
    assert_eq!(c_scene.stages[0].positions[1].event, vec!["Wolf_A2_S1"]);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn import_slal_standalone_json_has_no_mod_root_and_imports_cleanly() {
    use scene_builder_core::project::slal::discovery::resolve_pack_root;

    let tmp = std::env::temp_dir().join(format!("slsb_standalone_slal_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let json = tmp.join("LoosePack.json");
    fs::write(
        &json,
        r#"{
  "name": "LoosePack",
  "animations": [
    {
      "name": "Solo",
      "tags": "Solo",
      "actors": [
        { "type": "Female", "stages": [{ "id": "Loose_Solo_A1_S1" }] }
      ]
    }
  ]
}"#,
    )
    .unwrap();

    assert_eq!(resolve_pack_root(&json), None);
    let pack = Package::import_slal_pack_enriched(json, None).unwrap();
    assert_eq!(pack.pack_name, "LoosePack");
    assert_eq!(pack.scenes.len(), 1);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn slr_binary_merges_scene_tags_into_stages_and_writes_filtered_scene_count() {
    use scene_builder_core::definitions::Node;
    use scene_builder_core::encode_binary::EncodeBinary;

    let mut pack = Package::new();
    pack.pack_name = "Anubs Invis".into();
    pack.pack_author = "Anub".into();

    let mut good = two_stage_scene("sc123456", "Invis Table", "Ev_A1_S1", "Ev_A1_S2");
    good.id = NanoID("sc123456".into());
    good.stages[0].id = NanoID("st000001".into());
    good.stages[1].id = NanoID("st000002".into());
    good.root = good.stages[0].id.clone();
    good.graph.clear();
    good.graph.insert(
        good.stages[0].id.clone(),
        Node {
            dest: vec![good.stages[1].id.clone()],
            ..Node::default()
        },
    );
    good.graph.insert(good.stages[1].id.clone(), Node::default());
    good.tags = vec!["Anubs".into(), "Vaginal".into(), "Invis Furn".into()];
    // Stage 0 has no stage-only tags (matches fresh SLAL import); stage 1 adds one + a dup.
    good.stages[0].tags.clear();
    good.stages[1].tags = vec!["vaginal".into(), "Climax".into()];
    pack.scenes.insert(good.id.clone(), good);

    // Skipped scene (has_warnings = true) must not inflate the binary scene count.
    let mut skipped = two_stage_scene("sc999999", "Broken", "Bad_1", "Bad_2");
    skipped.id = NanoID("sc999999".into());
    skipped.has_warnings = true;
    pack.scenes.insert(skipped.id.clone(), skipped);

    let mut buf = Vec::new();
    pack.write_byte(&mut buf);

    // Parse the .slr v4 binary header & single scene to EOF.
    let mut cur = 0usize;
    let read_u8 = |cur: &mut usize| -> u8 {
        let v = buf[*cur];
        *cur += 1;
        v
    };
    let read_u64 = |cur: &mut usize| -> u64 {
        let v = u64::from_be_bytes(buf[*cur..*cur + 8].try_into().unwrap());
        *cur += 8;
        v
    };
    let read_str = |cur: &mut usize| -> String {
        let len = read_u64(cur) as usize;
        let s = String::from_utf8(buf[*cur..*cur + len].to_vec()).unwrap();
        *cur += len;
        s
    };
    let read_nanoid = |cur: &mut usize, len: usize| -> String {
        let s = String::from_utf8(buf[*cur..*cur + len].to_vec()).unwrap();
        *cur += len;
        s
    };

    assert_eq!(read_u8(&mut cur), 4);
    assert_eq!(read_str(&mut cur), "Anubs Invis");
    assert_eq!(read_str(&mut cur), "Anub");
    assert_eq!(read_nanoid(&mut cur, 4), pack.prefix_hash.0);
    assert_eq!(read_u64(&mut cur), 1, "must write filtered scene count");

    // Scene header
    assert_eq!(read_nanoid(&mut cur, 8), "sc123456");
    assert_eq!(read_str(&mut cur), "Invis Table");
    let pos_count = read_u64(&mut cur);
    assert_eq!(pos_count, 1);
    cur += 1 + 1 + 4 + 1; // race, sex, scale, flags

    // Stages
    let stage_count = read_u64(&mut cur);
    assert_eq!(stage_count, 2);
    let mut stage_tags = Vec::new();
    for _ in 0..stage_count {
        let _stage_id = read_nanoid(&mut cur, 8);
        let stage_pos_count = read_u64(&mut cur);
        for _ in 0..stage_pos_count {
            let _event = read_str(&mut cur);
            cur += 1 + 16 + 1; // climax, offset (4x i32), strip_data
            let ptag_count = read_u64(&mut cur);
            for _ in 0..ptag_count {
                let _ = read_str(&mut cur);
            }
        }
        cur += 4; // fixed_len
        let _nav = read_str(&mut cur);
        let tag_count = read_u64(&mut cur);
        let mut tags = Vec::new();
        for _ in 0..tag_count {
            tags.push(read_str(&mut cur));
        }
        stage_tags.push(tags);
    }

    assert_eq!(stage_tags[0], vec!["anubs", "vaginal", "invisfurn"]);
    assert_eq!(
        stage_tags[1],
        vec!["anubs", "vaginal", "invisfurn", "climax"]
    );

    // Graph
    let graph_count = read_u64(&mut cur);
    assert_eq!(graph_count, 2);
    for _ in 0..graph_count {
        let _k = read_nanoid(&mut cur, 8);
        let dest_count = read_u64(&mut cur);
        for _ in 0..dest_count {
            let _d = read_nanoid(&mut cur, 8);
        }
    }
    // Furniture (u32 flags + bool allow_bed + 4x i32 offset) + bool private
    cur += 4 + 1 + 16 + 1;
    assert_eq!(cur, buf.len(), "should consume entire .slr buffer cleanly");
}

#[test]
fn slal_import_drops_trailing_stages_without_hkx() {
    let tmp = std::env::temp_dir().join(format!("slsb_slal_missing_stage_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    fs::write(
        tmp.join("pack.json"),
        r#"{
  "name": "TestPack",
  "animations": [
    {
      "id": "Dummy", "name": "Dummy", "creature_race": "", "tags": "Vaginal",
      "actors": [
        { "type": "female", "stages": [
          { "id": "Dummy_A1_S1" }, { "id": "Dummy_A1_S2" },
          { "id": "Dummy_A1_S3" }, { "id": "Dummy_A1_S4" }
        ] }
      ]
    }
  ]
}"#,
    )
    .unwrap();
    let anim_dir = tmp
        .join("meshes")
        .join("actors")
        .join("character")
        .join("animations")
        .join("TestPack");
    fs::create_dir_all(&anim_dir).unwrap();
    fs::write(
        anim_dir.join("FNIS_TestPack_List.txt"),
        "s Dummy_A1_S1 Dummy_A1_S1.hkx\n+ Dummy_A1_S2 Dummy_A1_S2.hkx\n",
    )
    .unwrap();

    let pack = Package::import_slal_pack_enriched(tmp.clone(), None).unwrap();
    let scene = pack.scenes.values().next().unwrap();
    assert_eq!(scene.stages.len(), 2, "missing stages not dropped");
    assert_eq!(scene.graph.len(), 2);
    let last = scene.stages.last().unwrap();
    assert!(scene.graph[&last.id].dest.is_empty());
    assert!(last.positions[0].climax);
    let _ = fs::remove_dir_all(&tmp);
}
