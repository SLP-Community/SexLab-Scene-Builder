//! Fixed FNIS event names (indices 0-10) for each race. Events 2-10 are shared; events 0 and 1 vary by race.

const EVENTS_2_TO_10: &[&str] = &[
    "AnimObjLoad",
    "AnimObjDraw",
    "HeadTrackingOff",
    "HeadTrackingOn",
    "StartAnimatedCamera",
    "EndAnimatedCamera",
    "IdleChairSitting",
    "IdleChairGetUp",
    "FNISreserve1",
];

/// Build the 11 fixed event names for a race folder under `meshes/actors/`.
pub fn fixed_events_for_race(race_path: &str) -> [&'static str; 11] {
    let (e0, e1) = event0_and_unequip(race_path);
    [
        e0,
        e1,
        EVENTS_2_TO_10[0],
        EVENTS_2_TO_10[1],
        EVENTS_2_TO_10[2],
        EVENTS_2_TO_10[3],
        EVENTS_2_TO_10[4],
        EVENTS_2_TO_10[5],
        EVENTS_2_TO_10[6],
        EVENTS_2_TO_10[7],
        EVENTS_2_TO_10[8],
    ]
}

fn event0_and_unequip(race_path: &str) -> (&'static str, &'static str) {
    let race = race_path.trim_matches('/').to_ascii_lowercase();
    // Event 1 is AnimObjectUnequip except draugr/falmer (FNIS embeds "1").
    let unequip = match race.as_str() {
        "draugr" | "falmer" => "1",
        _ => "AnimObjectUnequip",
    };
    let e0 = match race.as_str() {
        "character" => "IdleForceDefaultState",
        "chaurus" | "dwarvenspider" => "FNISDefault",
        "dragon" => "Reset",
        "frostbitespider" => "ReturnToDefault",
        "ambient/hare" | "slaughterfish" => "ReturnDefaultState",
        "vampirelord" | "werewolfbeast" => "idleReturnToDefault",
        // Furniture / centurion-style
        "draugr"
        | "dlc02/dwarvenballistacenturion"
        | "dwarvenspherecenturion"
        | "dwarvensteamcenturion"
        | "dlc02/hmdaedra" => "forceFurnExit",
        // Default for most creature races
        _ => "returnToDefault",
    };
    (e0, unequip)
}

/// Derive `actors/<race_path>` from an AnimList path.
pub fn race_path_from_list(list_path: &std::path::Path) -> Option<String> {
    // .../meshes/actors/<race_path>/animations/<pack>/FNIS_*_List.txt
    let components: Vec<&str> = list_path.iter().filter_map(|c| c.to_str()).collect();
    let meshes_idx = components.iter().position(|c| c.eq_ignore_ascii_case("meshes"))?;
    let actors_idx = meshes_idx + 1;
    if !components.get(actors_idx)?.eq_ignore_ascii_case("actors") {
        return None;
    }
    let race = &components[actors_idx + 1..];
    let anim_rel = race.iter().position(|c| c.eq_ignore_ascii_case("animations"))?;
    if anim_rel == 0 {
        return None;
    }
    Some(race[..anim_rel].join("/"))
}
