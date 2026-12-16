use super::*;

#[test]
fn keys_ignore_case_and_extension() {
    assert_eq!(key("Cowgirl_A1_S1"), "cowgirl_a1_s1");
    assert_eq!(key(" cowgirl_A1_S1.HKX "), "cowgirl_a1_s1");
}

use std::time::{SystemTime, UNIX_EPOCH};

use crate::definitions::NanoID;
use crate::project::package::scene::position::Position;
use crate::project::package::scene::stage::Extra as StageExtra;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("hkx_index_{tag}_{}_{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn add_dir_blocking_indexes_hkx_only_and_respects_recursion() {
    let root = temp_dir("scan");
    let sub = root.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(root.join("Top_A1.HKX"), b"").unwrap();
    std::fs::write(root.join("notes.txt"), b"").unwrap();
    std::fs::write(sub.join("Deep_A1.hkx"), b"").unwrap();

    let flat = HkxIndex::new();
    assert_eq!(flat.add_dir_blocking(&root, false), 1);
    assert!(flat.lookup("top_a1").is_some());
    assert!(flat.lookup("Deep_A1").is_none());

    let deep = HkxIndex::new();
    assert_eq!(deep.add_dir_blocking(&root, true), 2);
    assert!(deep.lookup("Deep_A1.hkx").is_some());
    assert!(deep.lookup("notes").is_none());
    assert!(deep.version() > 0);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn unresolved_in_stage_skips_empty_and_known_stems() {
    let root = temp_dir("unresolved");
    std::fs::write(root.join("Known_A1.hkx"), b"").unwrap();
    let index = HkxIndex::new();
    index.add_dir_blocking(&root, false);

    let mut p0 = Position::new(None);
    p0.event = vec!["known_a1".into(), "Missing_A1".into(), "   ".into()];
    let mut p1 = Position::new(None);
    p1.event = vec![" Missing_A2.HKX ".into()];
    let stage = Stage {
        id: NanoID("stg1".into()),
        name: "Stage 1".into(),
        positions: vec![p0, p1],
        tags: vec![],
        extra: StageExtra::default(),
    };

    let mut out = Vec::new();
    unresolved_in_stage("Scene A", &stage, &index, &mut out);

    assert_eq!(out.len(), 2);
    assert_eq!(out[0].scene, "Scene A");
    assert_eq!(out[0].stage, "Stage 1");
    assert_eq!((out[0].position, out[0].event.as_str()), (0, "Missing_A1"));
    assert_eq!(out[0].key, "missing_a1");
    assert_eq!((out[1].position, out[1].key.as_str()), (1, "missing_a2"));

    let _ = std::fs::remove_dir_all(&root);
}
