use std::{fs, io::BufReader, path::PathBuf, time::Instant};

use crate::definitions::{
    racekeys::map_legacy_to_racekey,
    tags::{canonical_tag, contains_tag},
    NanoID, Node, Sex,
};
use crate::Progress;

use super::super::constants::{FLEXIBILITY_LVL_FUTA, MS_PER_SECOND};
use super::super::package::{
    scene::{position::Position, stage::Stage, Scene},
    Package,
};
use super::super::io::enrich::read_fnis_lists;
use super::discovery;
use super::offsets::{
    apply_legacy_center_adjust, invisfurn_furniture_offset, invisfurn_furniture_types,
};
use super::repair::pipeline::{apply_flexible_futa_package, repair_package};
use super::repair::slate::load_slate_actionlogs_dir;

impl Package {
    /// Import a SLAL pack from either a specific SLAL `.json` file or a pack folder:
    /// locate the mod root (if any), parse the JSON, then auto-enrich from FNIS lists.
    /// Source files are only consulted to resolve the pack's real `AnimDirName`.
    pub fn import_slal_pack_enriched(
        path: PathBuf,
        progress: Option<&dyn Progress>,
    ) -> Result<Package, String> {
        let t0 = Instant::now();
        if let Some(p) = progress {
            p.set_message("Reading SLAL JSON…");
        }
        let (json_path, pack_dir) = if path.is_file() {
            let root = discovery::resolve_pack_root(&path);
            (path, root)
        } else if path.is_dir() {
            let json = discovery::find_slal_json(&path)?;
            (json, Some(path))
        } else {
            return Err(format!("SLAL pack path does not exist: {}", path.display()));
        };

        let mut fnis_lists = Vec::new();
        let mut source_files = Vec::new();
        let mut on_disk_hkx = Vec::new();
        if let Some(p) = progress {
            p.set_message("Scanning FNIS lists and sources…");
            p.set_fraction(0.25);
        }
        if let Some(ref dir) = pack_dir {
            discovery::collect_slal_enrich_files(
                dir,
                &mut fnis_lists,
                &mut source_files,
                &mut on_disk_hkx,
            )?;
        } else if let Some(parent) = json_path.parent().filter(|p| p.is_dir()) {
            discovery::collect_slal_enrich_files_shallow(
                parent,
                &mut fnis_lists,
                &mut source_files,
            )?;
        }

        log::info!("import timing: scan files {:?}", t0.elapsed());
        let fnis_texts = read_fnis_lists(&fnis_lists)?;
        let mut prjct = Package::parse_slal_json(json_path.clone())?;
        log::info!("import timing: parse json {:?}", t0.elapsed());

        // Resolve the real on-disk AnimDirName:
        // 1. Author source file matching the JSON stem (`anim_dir("...")`)
        // 2. FNIS AnimList folder matching this JSON's actual event names (handles multi-pack
        //    mods like Anubs and creature-only packs even when source files aren't shipped)
        // 3. Fallback to `meshes/actors/character/animations` stem or single-dir lookup
        let resolved_anim_dir = discovery::resolve_anim_dir_from_sources(&json_path, &source_files)
            .or_else(|| prjct.resolve_anim_dir_from_fnis_lists(&fnis_texts))
            .or_else(|| {
                pack_dir
                    .as_deref()
                    .and_then(|d| discovery::resolve_anim_dir_name(d, &json_path, &source_files))
            });

        if let Some(anim_dir_name) = resolved_anim_dir {
            if !prjct.pack_name.eq_ignore_ascii_case(&anim_dir_name) {
                log::info!(
                    "Resolved AnimDirName '{}' (JSON 'name' was '{}')",
                    anim_dir_name,
                    prjct.pack_name
                );
            }
            // Lock the real on-disk AnimDirName so later edits to the "Package Name"
            // field don't rename the exported meshes folder.
            prjct.anim_dir_name = anim_dir_name;
            // Re-check InvisFurn marker offsets & furniture types using the resolved
            // AnimDirName in case the SLAL JSON's "name" didn't indicate an InvisFurn pack.
            for scene in prjct.scenes.values_mut() {
                if scene.furniture.offset == crate::definitions::Offset::default() {
                    if let Some(marker_offset) =
                        invisfurn_furniture_offset(&prjct.anim_dir_name, &scene.name, &scene.tags)
                    {
                        scene.furniture.offset = marker_offset;
                    }
                }
                let is_default_furn = scene.furniture.furni_types.is_empty()
                    || (scene.furniture.furni_types.len() == 1
                        && scene.furniture.furni_types[0] == "None");
                if is_default_furn {
                    if let Some(furn_types) =
                        invisfurn_furniture_types(&prjct.anim_dir_name, &scene.name, &scene.tags)
                    {
                        scene.furniture.furni_types = furn_types;
                    }
                }
            }
        }

        if !fnis_lists.is_empty() {
            if let Some(p) = progress {
                p.set_message("Enriching from FNIS lists…");
                p.set_fraction(0.5);
            }
            let summary = prjct.enrich_from_fnis_texts(&fnis_texts)?;
            log::info!(
                "FNIS enrich: {} list(s), {} event(s), {} position(s) updated, {} unmatched",
                summary.files,
                summary.animations_in_source,
                summary.positions_updated,
                summary.unmatched_ids.len()
            );
        }

        log::info!("import timing: fnis enrich {:?}", t0.elapsed());
        // after the FNIS enrich, which matches by event name
        let resolved = prjct.resolve_events_with(&fnis_texts, &on_disk_hkx);
        log::info!("Resolved {} event(s) to their .hkx file names", resolved);
        // Drop trailing stages the pack doesn't ship.
        prjct.drop_trailing_stages_without_hkx(&fnis_texts, &on_disk_hkx);
        log::info!("import timing: resolve hkx {:?}", t0.elapsed());

        // Run the SLAL -> SexLab P+ repair pass (tag cleanup, SLATE logs if present,
        // actor flags/scaling, furniture allow_bed/invisfurn, and per-position InterType
        // tag inference). Must run after FNIS enrich so `anim_obj` is already populated.
        if let Some(p) = progress {
            p.set_message("Repairing SLAL tags & positions…");
            p.set_fraction(0.8);
        }
        let slate_entries = pack_dir
            .as_deref()
            .and_then(|dir| match load_slate_actionlogs_dir(dir) {
                Ok(entries) => Some(entries),
                Err(e) => {
                    log::warn!("Skipping SLATE action logs in {}: {e}", dir.display());
                    None
                }
            })
            .unwrap_or_default();
        repair_package(&mut prjct, &slate_entries);
        log::info!("import timing: repair {:?}", t0.elapsed());
        // Re-canonicalize official tag casing for the GUI (custom tags stay unchanged).
        for scene in prjct.scenes.values_mut() {
            let mut canonical_scene = Vec::with_capacity(scene.tags.len());
            for t in &scene.tags {
                let c = canonical_tag(t);
                if !c.is_empty() && !contains_tag(&canonical_scene, &c) {
                    canonical_scene.push(c);
                }
            }
            scene.tags = canonical_scene;
            for stage in &mut scene.stages {
                let mut canonical_stage = Vec::with_capacity(stage.tags.len());
                for t in &stage.tags {
                    let c = canonical_tag(t);
                    if !c.is_empty() && !contains_tag(&canonical_stage, &c) {
                        canonical_stage.push(c);
                    }
                }
                stage.tags = canonical_stage;
            }
        }

        if let Some(p) = progress {
            p.set_fraction(1.0);
            p.set_message("Done");
        }
        log::info!(
            "SLAL pack import: JSON {}, root {}, FNIS lists {}, sources {}",
            json_path.display(),
            pack_dir
                .as_ref()
                .map(|d| d.display().to_string())
                .unwrap_or_else(|| "(standalone)".into()),
            fnis_lists.len(),
            source_files.len(),
        );
        Ok(prjct)
    }

    /// Parse a SLAL JSON file into a Package.
    pub fn parse_slal_json(path: PathBuf) -> Result<Package, String> {
        let file = fs::File::open(&path).map_err(|e| e.to_string())?;

        let slal: serde_json::Value =
            serde_json::from_reader(BufReader::new(file)).map_err(|e| e.to_string())?;

        let mut prjct = Package::new();
        prjct.version = 0; // SLAL files are always version 0
        prjct.pack_name = slal["name"] // Set SLAL JSON's "name" field to the FNIS AnimDirName.
            .as_str()
            .ok_or("Missing name attribute")?
            .into();

        let anims = slal["animations"]
            .as_array()
            .ok_or("Missing animations attribute")?;
        for animation in anims {
            let mut scene = Scene::default();
            scene.name = animation["name"]
                .as_str()
                .ok_or("Missing name attribute")?
                .into();
            let crt_race = animation["creature_race"].as_str().unwrap_or_default();
            let actors = animation["actors"]
                .as_array()
                .ok_or("Missing actors attribute")?;

            // initialize stages and copy information for every position into the respective stage
            for (n, position) in actors.iter().enumerate() {
                let sex = position["type"].as_str().unwrap_or("male").to_lowercase();
                let events = position["stages"]
                    .as_array()
                    .ok_or("Missing stages attribute")?;
                let actor_add_cum = position
                    .get("add_cum")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;

                if scene.stages.is_empty() {
                    for _ in 0..events.len() {
                        scene.stages.push(Stage::new(&scene));
                    }
                    if scene.stages.is_empty() {
                        return Err("Scene has no stages".into());
                    }
                    for stage in &mut scene.stages {
                        stage.positions = vec![Position::new(None); actors.len()];
                    }
                }
                for (i, evt) in events.iter().enumerate() {
                    let edit_position = &mut scene.stages[i].positions[n];
                    let id: String = evt["id"].as_str().ok_or("Missing id attribute")?.into();
                    // `event` is repointed at the real .hkx later on pack import
                    edit_position.event_name = id.clone();
                    edit_position.event = vec![id];
                    edit_position.add_cum = actor_add_cum;
                    // SLAL stage offsets (Skyrim: X=side, Y=forward, Z=up)
                    if let Some(v) = evt.get("side").and_then(|v| v.as_f64()) {
                        edit_position.offset.x = v as f32;
                    }
                    if let Some(v) = evt.get("forward").and_then(|v| v.as_f64()) {
                        edit_position.offset.y = v as f32;
                    }
                    if let Some(v) = evt.get("up").and_then(|v| v.as_f64()) {
                        edit_position.offset.z = v as f32;
                    }
                    if let Some(v) = evt.get("rotate").and_then(|v| v.as_f64()) {
                        edit_position.offset.r = v as f32;
                    }
                    if evt.get("open_mouth").and_then(|v| v.as_bool()) == Some(true) {
                        edit_position.open_mouth = true;
                    }
                    if evt.get("silent").and_then(|v| v.as_bool()) == Some(true) {
                        edit_position.silent = true;
                    }
                    if let Some(sos) = evt.get("sos").and_then(|v| v.as_i64()) {
                        // Persist in project JSON (not .slr); mirrors convert tracking
                        edit_position.schlong = sos.clamp(i8::MIN as i64, i8::MAX as i64) as i8;
                    }
                    // strap_on may be bool or string in the wild
                    if evt.get("strap_on").and_then(|v| v.as_bool()) == Some(true)
                        || evt.get("strap_on").and_then(|v| v.as_str()) == Some("True")
                        || evt.get("strap_on").and_then(|v| v.as_str()) == Some("true")
                    {
                        edit_position.strap_on = true;
                    }
                    match sex.as_str() {
                        "male" => {
                            edit_position.sex = Sex::male();
                            edit_position.race = "Human".into();
                        }
                        "female" => {
                            edit_position.sex = Sex::female();
                            edit_position.race = "Human".into();
                        }
                        "creaturemale" => {
                            edit_position.sex = Sex::male();
                            edit_position.race = map_legacy_to_racekey(
                                position["race"].as_str().unwrap_or(crt_race),
                            )?;
                        }
                        "creaturefemale" => {
                            edit_position.sex = Sex::female();
                            edit_position.race = map_legacy_to_racekey(
                                position["race"].as_str().unwrap_or(crt_race),
                            )?;
                        }
                        "type" => {
                            edit_position.sex = Sex::all();
                            edit_position.race = "Human".into();
                        }
                        _ => {
                            return Err(format!("Unrecognized gender: {}", sex));
                        }
                    }
                }
            }
            // Legacy SexLab applies CalcCenterAdjuster to every multi-actor stage.
            for stage in &mut scene.stages {
                apply_legacy_center_adjust(stage);
            }
            // finalize stage data, adding climax to last positions
            let tags = animation["tags"]
                .as_str()
                .and_then(|tags| {
                    let mut list: Vec<String> = Vec::new();
                    for raw in tags.split(',') {
                        let t = raw.trim();
                        if t.is_empty() {
                            continue;
                        }
                        // SLAL tags are case-insensitive; map to official spelling.
                        let t = canonical_tag(t);
                        if !contains_tag(&list, &t) {
                            list.push(t);
                        }
                    }
                    Some(list)
                })
                .unwrap_or_default();
            if let Some(anim_sound) = animation.get("sound").and_then(|v| v.as_str()) {
                let sound = anim_sound.trim();
                if !sound.is_empty() {
                    for stage in &mut scene.stages {
                        if stage.extra.sound.is_empty() {
                            stage.extra.sound = sound.to_string();
                        }
                    }
                }
            }
            let stage_extra = animation
                .get("stages")
                .or_else(|| animation.get("stage"))
                .and_then(|v| v.as_array());
            // SLAL numbers stages from 1. Read an animation as 0-based only when one of its
            // entries says 0: accepting both per entry put every timer on two stages.
            let zero_based = stage_extra
                .is_some_and(|v| v.iter().any(|extra| extra["number"].as_i64() == Some(0)));
            for (i, stage) in scene.stages.iter_mut().enumerate() {
                let number = if zero_based { i as i64 } else { i as i64 + 1 };
                // NOTE: SLAL only has one flat tag list per anim (no per-stage concept),
                // so it belongs on the Scene, not duplicated onto every Stage.
                if let Some(extra_vec) = stage_extra {
                    for extra in extra_vec {
                        if extra["number"].as_i64() != Some(number) {
                            continue;
                        }
                        // SLAL timer is seconds; SLSB store milliseconds
                        let timer_sec = extra["timer"].as_f64().unwrap_or_default();
                        if timer_sec > 0.0 {
                            stage.extra.fixed_len = (timer_sec as f32 * MS_PER_SECOND).round();
                        }
                        if let Some(sound) = extra.get("sound").and_then(|v| v.as_str()) {
                            let sound = sound.trim();
                            if !sound.is_empty() {
                                stage.extra.sound = sound.to_string();
                            }
                        }
                    }
                }
            }
            scene.tags = tags;
            if let Some(marker_offset) =
                invisfurn_furniture_offset(&prjct.pack_name, &scene.name, &scene.tags)
            {
                scene.furniture.offset = marker_offset;
            }
            if let Some(furn_types) =
                invisfurn_furniture_types(&prjct.pack_name, &scene.name, &scene.tags)
            {
                scene.furniture.furni_types = furn_types;
            }
            // Name each stage after its HKX (minus the `_A<n>` token, keeping `_S<n>`)
            // so the graph shows meaningful names right after import.
            for stage in &mut scene.stages {
                if stage.extra.nav_text.trim().is_empty() {
                    let name = stage.name_from_first_hkx();
                    if !name.is_empty() {
                        stage.name = name;
                    }
                }
            }
            // build graph
            scene.root = scene.stages[0].id.clone();
            let mut prev_id: Option<NanoID> = None;
            for stage in scene.stages.iter_mut().rev() {
                let mut value = Node::default();
                if let Some(id) = prev_id {
                    value.dest = vec![id];
                }
                scene.graph.insert(stage.id.clone(), value);
                prev_id = Some(stage.id.clone());
            }
            // Mark climax after graph build.
            if let Some(last) = scene.stages.last_mut() {
                for position in &mut last.positions {
                    position.climax = true;
                    position.extra.climax = true;
                }
            }
            // add to prjct
            prjct.scenes.insert(scene.id.clone(), scene);
        }
        log::info!(
            "Loaded {} Animations from {}",
            prjct.scenes.len(),
            path.to_str().unwrap_or_default()
        );
        prjct.update_to_latest_version()?;
        // Scene-level `positions` (what the editor shows and SLSB writes) only exist after the
        // version update above, so edits to positions data must run after it.
        apply_flexible_futa_package(&mut prjct, FLEXIBILITY_LVL_FUTA);
        Ok(prjct)
    }
}
