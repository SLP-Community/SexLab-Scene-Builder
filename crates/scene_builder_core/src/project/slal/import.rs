use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::super::constants::MS_PER_SECOND;
use super::super::io::enrich::{FnisText, read_fnis_lists};
use super::super::package::Package;
use super::super::package::scene::Scene;
use super::super::package::scene::position::Position;
use super::super::package::scene::stage::Stage;
use super::discovery;
use super::offsets::{
    apply_legacy_center_adjust, invisfurn_furniture_offset, invisfurn_furniture_types,
};
use super::repair::pipeline::repair_package_with;
use super::repair::slate::{SlateEntry, load_slate_actionlogs_dir};
use crate::Progress;
use crate::definitions::racekeys::map_legacy_to_racekey;
use crate::definitions::tags::{canonical_tag, contains_tag};
use crate::definitions::{NanoID, Node, Sex};

/// Extra inputs for a SLAL import beyond the pack itself.
#[derive(Debug, Clone)]
pub struct SlalImportOptions {
    pub extra_slate_dirs: Vec<PathBuf>,
    /// Whether to run the internal (non-SLATE) tag-fixing heuristics during the repair pass.
    pub fix_tags: bool,
    /// Whether to read and apply SLATE action logs.
    pub apply_slate: bool,
}

impl Default for SlalImportOptions {
    fn default() -> Self {
        Self {
            extra_slate_dirs: Vec::new(),
            fix_tags: true,
            apply_slate: true,
        }
    }
}

impl Package {
    /// Imports a SLAL pack from a `.json` or folder, then enriches it from FNIS lists.
    pub fn import_slal_pack_enriched(
        path: PathBuf,
        progress: Option<&dyn Progress>,
    ) -> Result<Package, String> {
        Self::import_slal_pack_with(path, progress, &SlalImportOptions::default())
    }

    /// [`import_slal_pack_enriched`](Self::import_slal_pack_enriched) with extra [`SlalImportOptions`].
    pub fn import_slal_pack_with(
        path: PathBuf,
        progress: Option<&dyn Progress>,
        options: &SlalImportOptions,
    ) -> Result<Package, String> {
        let t0 = Instant::now();
        if let Some(p) = progress {
            p.set_message("Reading SLAL JSON…");
        }
        let (json_path, pack_dir) = locate_json_and_pack_dir(path)?;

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
        let mut prjct = Package::parse_slal_json_without_furniture(json_path.clone())?;
        log::info!("import timing: parse json {:?}", t0.elapsed());

        prjct.resolve_and_lock_anim_dir_name(
            &json_path,
            &source_files,
            pack_dir.as_deref(),
            &fnis_texts,
        );
        prjct.apply_invisfurn_anchors();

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

        // Run the SLAL repair pass after FNIS enrich, so `anim_obj` is populated.
        if let Some(p) = progress {
            p.set_message("Repairing SLAL tags & positions…");
            p.set_fraction(0.8);
        }
        let slate_entries = collect_slate_entries(pack_dir.as_deref(), options);
        repair_package_with(&mut prjct, &slate_entries, options.fix_tags);
        log::info!("import timing: repair {:?}", t0.elapsed());
        prjct.canonicalize_tag_casing();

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

    /// Parses a SLAL JSON file into a Package, anchoring InvisFurn scenes to the pack name.
    pub fn parse_slal_json(path: PathBuf) -> Result<Package, String> {
        let mut prjct = Self::parse_slal_json_without_furniture(path)?;
        prjct.apply_invisfurn_anchors();
        Ok(prjct)
    }

    /// Parses a SLAL JSON file into a Package. Furniture stays unset until the AnimDirName is
    /// known.
    fn parse_slal_json_without_furniture(path: PathBuf) -> Result<Package, String> {
        let file = fs::File::open(&path).map_err(|e| e.to_string())?;

        let slal: serde_json::Value =
            serde_json::from_reader(BufReader::new(file)).map_err(|e| e.to_string())?;

        let mut prjct = Package::new();
        prjct.version = 0; // SLAL files are always version 0
        prjct.pack_name = slal["name"] // Set SLAL JSON's "name" field to the FNIS AnimDirName.
            .as_str()
            .ok_or("Missing name attribute")?
            .into();

        let anims = slal["animations"].as_array().ok_or("Missing animations attribute")?;
        for animation in anims {
            let scene = build_scene_from_animation(animation)?;
            prjct.scenes.insert(scene.id.clone(), scene);
        }
        log::info!(
            "Loaded {} Animations from {}",
            prjct.scenes.len(),
            path.to_str().unwrap_or_default()
        );
        prjct.update_to_latest_version()?;
        Ok(prjct)
    }

    /// Sets the AnimDirName from the pack's sources, FNIS lists, or folders, so renames can't
    /// move the meshes folder.
    fn resolve_and_lock_anim_dir_name(
        &mut self,
        json_path: &Path,
        source_files: &[PathBuf],
        pack_dir: Option<&Path>,
        fnis_texts: &[FnisText],
    ) {
        let resolved = discovery::resolve_anim_dir_from_sources(json_path, source_files)
            .or_else(|| self.resolve_anim_dir_from_fnis_lists(fnis_texts))
            .or_else(|| {
                pack_dir.and_then(|d| discovery::resolve_anim_dir_name(d, json_path, source_files))
            });
        let Some(anim_dir_name) = resolved else {
            return;
        };
        if !self.pack_name.eq_ignore_ascii_case(&anim_dir_name) {
            log::info!(
                "Resolved AnimDirName '{}' (JSON 'name' was '{}')",
                anim_dir_name,
                self.pack_name
            );
        }
        self.anim_dir_name = anim_dir_name;
    }

    /// Sets each InvisFurn scene's furniture offset and types from its marker, keyed by the
    /// AnimDirName.
    fn apply_invisfurn_anchors(&mut self) {
        let pack = self.fnis_mod_name();
        for scene in self.scenes.values_mut() {
            if let Some(offset) = invisfurn_furniture_offset(&pack, &scene.name, &scene.tags) {
                scene.furniture.offset = offset;
            }
            if let Some(types) = invisfurn_furniture_types(&pack, &scene.name, &scene.tags) {
                scene.furniture.furni_types = types;
            }
        }
    }

    /// Rewrites scene and stage tags to the official spelling. Custom tags stay as written.
    fn canonicalize_tag_casing(&mut self) {
        for scene in self.scenes.values_mut() {
            scene.tags = canonical_unique_tags(&scene.tags);
            for stage in &mut scene.stages {
                stage.tags = canonical_unique_tags(&stage.tags);
            }
        }
    }
}

/// Builds one `Scene` from a SLAL JSON `"animations"` entry.
fn build_scene_from_animation(animation: &serde_json::Value) -> Result<Scene, String> {
    let mut scene = Scene::default();
    scene.name = animation["name"].as_str().ok_or("Missing name attribute")?.into();
    let crt_race = animation["creature_race"].as_str().unwrap_or_default();
    let actors = animation["actors"].as_array().ok_or("Missing actors attribute")?;

    populate_stages_and_positions(&mut scene, actors, crt_race)?;

    // Legacy SexLab applies CalcCenterAdjuster to every multi-actor stage.
    for stage in &mut scene.stages {
        apply_legacy_center_adjust(stage);
    }

    scene.tags = parse_scene_tags(animation);
    apply_scene_sound(&mut scene, animation);
    apply_stage_extras(&mut scene, animation);
    name_stages_from_hkx(&mut scene);
    build_scene_graph(&mut scene);
    mark_final_stage_climax(&mut scene);

    Ok(scene)
}

/// Initializes each stage's positions from the actors' per-stage events.
fn populate_stages_and_positions(
    scene: &mut Scene,
    actors: &[serde_json::Value],
    crt_race: &str,
) -> Result<(), String> {
    for (n, position) in actors.iter().enumerate() {
        let sex = position["type"].as_str().unwrap_or("male").to_lowercase();
        let events = position["stages"].as_array().ok_or("Missing stages attribute")?;
        let actor_add_cum = position.get("add_cum").and_then(|v| v.as_i64()).unwrap_or(0) as i32;

        if scene.stages.is_empty() {
            for _ in 0..events.len() {
                scene.stages.push(Stage::new(scene));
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
            apply_event_to_position(edit_position, evt, &sex, position, crt_race, actor_add_cum)?;
        }
    }
    Ok(())
}

/// Copies one SLAL stage event's fields onto the matching `Position`.
fn apply_event_to_position(
    edit_position: &mut Position,
    evt: &serde_json::Value,
    sex: &str,
    position: &serde_json::Value,
    crt_race: &str,
    actor_add_cum: i32,
) -> Result<(), String> {
    let id: String = evt["id"].as_str().ok_or("Missing id attribute")?.into();
    // `event` is repointed at the real .hkx later on pack import
    edit_position.slal_opts.event_name = id.clone();
    edit_position.event = vec![id];
    edit_position.slal_opts.add_cum = actor_add_cum;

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
        edit_position.slal_opts.open_mouth = true;
    }
    if evt.get("silent").and_then(|v| v.as_bool()) == Some(true) {
        edit_position.slal_opts.silent = true;
    }
    if let Some(sos) = evt.get("sos").and_then(|v| v.as_i64()) {
        // Persist in project JSON (not .slr).
        edit_position.slal_opts.schlong = sos.clamp(i8::MIN as i64, i8::MAX as i64) as i8;
    }
    // strap_on may be bool or string in the wild
    if evt.get("strap_on").and_then(|v| v.as_bool()) == Some(true)
        || evt.get("strap_on").and_then(|v| v.as_str()) == Some("True")
        || evt.get("strap_on").and_then(|v| v.as_str()) == Some("true")
    {
        edit_position.slal_opts.strap_on = true;
    }

    match sex {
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
            edit_position.race =
                map_legacy_to_racekey(position["race"].as_str().unwrap_or(crt_race))?;
        }
        "creaturefemale" => {
            edit_position.sex = Sex::female();
            edit_position.race =
                map_legacy_to_racekey(position["race"].as_str().unwrap_or(crt_race))?;
        }
        "type" => {
            edit_position.sex = Sex::all();
            edit_position.race = "Human".into();
        }
        other => return Err(format!("Unrecognized gender: {}", other)),
    }
    Ok(())
}

/// Parses an animation's comma-separated `"tags"` field into canonical, de-duplicated tags.
fn parse_scene_tags(animation: &serde_json::Value) -> Vec<String> {
    animation["tags"]
        .as_str()
        .map(|tags| {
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
            list
        })
        .unwrap_or_default()
}

/// Sets the animation-level `"sound"` on every stage that doesn't already have one.
fn apply_scene_sound(scene: &mut Scene, animation: &serde_json::Value) {
    let Some(sound) = animation.get("sound").and_then(|v| v.as_str()).map(str::trim) else {
        return;
    };
    if sound.is_empty() {
        return;
    }
    for stage in &mut scene.stages {
        if stage.extra.sound.is_empty() {
            stage.extra.sound = sound.to_string();
        }
    }
}

/// Applies per-stage timer/sound overrides from the animation's `"stages"`/`"stage"` array.
fn apply_stage_extras(scene: &mut Scene, animation: &serde_json::Value) {
    let Some(stage_extra) = animation
        .get("stages")
        .or_else(|| animation.get("stage"))
        .and_then(|v| v.as_array())
    else {
        return;
    };
    // SLAL stages count from 1; treat as 0-based only if an entry says 0.
    let zero_based = stage_extra.iter().any(|extra| extra["number"].as_i64() == Some(0));

    for (i, stage) in scene.stages.iter_mut().enumerate() {
        let number = if zero_based { i as i64 } else { i as i64 + 1 };
        for extra in stage_extra {
            if extra["number"].as_i64() != Some(number) {
                continue;
            }
            // SLAL timer is seconds; SLSB stores milliseconds.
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

/// Names each stage after its HKX, minus the `_A<n>` token, unless already named.
fn name_stages_from_hkx(scene: &mut Scene) {
    for stage in &mut scene.stages {
        if stage.extra.nav_text.trim().is_empty() {
            let name = stage.name_from_first_hkx();
            if !name.is_empty() {
                stage.name = name;
            }
        }
    }
}

/// Chains the stages into a linear graph, last stage first.
fn build_scene_graph(scene: &mut Scene) {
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
}

/// Marks the last stage's positions as the climax.
fn mark_final_stage_climax(scene: &mut Scene) {
    if let Some(last) = scene.stages.last_mut() {
        for position in &mut last.positions {
            position.climax = true;
            position.extra.climax = true;
        }
    }
}

fn canonical_unique_tags(tags: &[String]) -> Vec<String> {
    let mut canonical_tags = Vec::with_capacity(tags.len());
    for tag in tags {
        let canonical = canonical_tag(tag);
        if !canonical.is_empty() && !contains_tag(&canonical_tags, &canonical) {
            canonical_tags.push(canonical);
        }
    }
    canonical_tags
}

/// Splits an import path into the SLAL JSON and, when known, the pack's root folder.
fn locate_json_and_pack_dir(path: PathBuf) -> Result<(PathBuf, Option<PathBuf>), String> {
    if path.is_file() {
        let root = discovery::resolve_pack_root(&path);
        Ok((path, root))
    } else if path.is_dir() {
        let json = discovery::find_slal_json(&path)?;
        Ok((json, Some(path)))
    } else {
        Err(format!("SLAL pack path does not exist: {}", path.display()))
    }
}

/// SLATE/HentaiRim action logs from the pack folder plus any extra folders in `options`.
fn collect_slate_entries(pack_dir: Option<&Path>, options: &SlalImportOptions) -> Vec<SlateEntry> {
    let mut entries = Vec::new();
    if !options.apply_slate {
        return entries;
    }
    let extra_dirs = options
        .extra_slate_dirs
        .iter()
        .map(PathBuf::as_path)
        .filter(|d| Some(*d) != pack_dir);
    for dir in pack_dir.into_iter().chain(extra_dirs) {
        match load_slate_actionlogs_dir(dir) {
            Ok(found) => {
                log::info!(
                    "Read {} SLATE log entr(ies) from {}",
                    found.len(),
                    dir.display()
                );
                entries.extend(found);
            }
            Err(e) => log::warn!("Skipping SLATE action logs in {}: {e}", dir.display()),
        }
    }
    entries
}
