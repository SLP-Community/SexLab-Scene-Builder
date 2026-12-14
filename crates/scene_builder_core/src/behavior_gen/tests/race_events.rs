use std::path::Path;

use crate::behavior_gen::race_events::{fixed_events_for_race, race_path_from_list};

#[test]
fn character_and_chaurus_event0() {
    assert_eq!(
        fixed_events_for_race("character")[0],
        "IdleForceDefaultState"
    );
    assert_eq!(fixed_events_for_race("chaurus")[0], "FNISDefault");
    assert_eq!(fixed_events_for_race("bear")[0], "returnToDefault");
    assert_eq!(fixed_events_for_race("draugr")[1], "1");
}

#[test]
fn race_path_extraction() {
    let p = Path::new("/x/meshes/actors/dlc02/scrib/animations/Pack/FNIS_Pack_scrib_List.txt");
    assert_eq!(race_path_from_list(p).as_deref(), Some("dlc02/scrib"));
}
