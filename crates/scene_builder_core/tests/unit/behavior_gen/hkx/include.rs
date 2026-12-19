use std::fs;
use std::path::PathBuf;

use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("pack_hkx_{tag}_{}_{nanos}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn copies_referenced_clips_next_to_their_list_and_reports_missing() {
    let src = temp_dir("src");
    let pack = temp_dir("pack");
    fs::write(src.join("Ev_A1_S1.hkx"), b"one").unwrap();
    fs::write(src.join("Ev_A2_S1.hkx"), b"two").unwrap();

    let anim_dir = pack.join("meshes/actors/character/animations/MyPack");
    fs::create_dir_all(&anim_dir).unwrap();
    fs::write(
        anim_dir.join("FNIS_MyPack_List.txt"),
        "b -md hash_Ev_A1_S1 Ev_A1_S1.hkx\r\nb -md hash_Ev_A2_S1 Sub\\Ev_A2_S1.hkx\r\nb -md hash_Gone Gone.hkx\r\n",
    )
    .unwrap();

    let index = HkxIndex::new();
    index.add_dir_blocking(&src, true);

    let report = copy_animation_hkx_under(&pack, &index).unwrap();
    assert_eq!(report.copied, 2);
    assert_eq!(report.missing, vec!["Gone".to_string()]);
    assert_eq!(fs::read(anim_dir.join("Ev_A1_S1.hkx")).unwrap(), b"one");
    assert_eq!(
        fs::read(anim_dir.join("Sub").join("Ev_A2_S1.hkx")).unwrap(),
        b"two"
    );

    let _ = fs::remove_dir_all(&src);
    let _ = fs::remove_dir_all(&pack);
}

#[test]
fn list_paths_cannot_escape_the_list_folder() {
    let dir = PathBuf::from("pack/meshes/actors/character/animations/P");
    let dest = clip_destination(&dir, "..\\..\\evil.hkx", "evil");
    assert_eq!(dest, dir.join("evil.hkx"));
}
