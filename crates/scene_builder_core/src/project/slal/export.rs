use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::BufWriter;
use std::path::Path;

use super::super::constants::{MS_PER_SECOND, SLAL_JSON_DIR};
use super::super::fnis::write::{sanitize_anim_id, strip_actor_stage_suffix};
use super::super::io::export::{ExportOptions, ExportReport, bundle_hkx};
use super::super::package::Package;
use super::super::package::scene::Scene;
use super::super::package::scene::position::Position;
use super::super::package::scene::position_info::PositionInfo;
use super::super::package::scene::stage::Stage;
use super::offsets::slal_forward_compensation;
use crate::definitions::racekeys::map_racekey_to_legacy;

impl Package {
    /// Export the full SLAL pack (JSON, FNIS lists, behaviors), staging then merging.
    pub fn write_slal_pack(
        &self,
        root_dir: &Path,
        opts: &ExportOptions,
    ) -> Result<ExportReport, String> {
        let mut report = ExportReport::default();
        self.write_pack_merged(root_dir, |staging| {
            self.write_slal_json(staging)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            self.write_fnis_files_slal(staging)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            self.generate_behaviors(staging)?;
            bundle_hkx(staging, opts, &mut report)?;
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        Ok(report)
    }

    /// Write the SLAL animations JSON.
    pub fn write_slal_json(&self, root_dir: &Path) -> Result<(), String> {
        let branching = self.branching_scene_names();
        if !branching.is_empty() {
            return Err(format!(
                "SLAL export requires linear stage chains. Branching scenes: {}",
                branching.join(", ")
            ));
        }

        let name_scenes = self.slal_name_scene_ids();
        let animations = self
            .scenes
            .values()
            .filter(|s| !s.has_warnings && !s.stages.is_empty())
            .map(|scene| scene_to_slal_animation_with(scene, name_scenes.contains(&scene.id.0)))
            .collect::<Result<Vec<_>, _>>()?;

        // File stem / mesh folder: the AnimDirName FNIS actually reads off disk.
        let pack_id = self.fnis_mod_name();
        // JSON name is the human-facing Package Name.
        let display_name = self.display_pack_name();

        let root = serde_json::json!({
            "animations": animations,
            "name": display_name,
        });

        let target_dir = root_dir.join(SLAL_JSON_DIR);
        fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
        let out_path = target_dir.join(format!("{}.json", pack_id));
        let file = fs::File::create(&out_path).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(BufWriter::new(file), &root).map_err(|e| e.to_string())?;
        log::info!("Wrote SLAL JSON to {}", out_path.display());
        Ok(())
    }
}

impl Package {
    /// Scenes whose event names are unique export them as stage ids.
    pub fn slal_name_scene_ids(&self) -> HashSet<String> {
        let mut candidates: Vec<(String, Vec<String>)> = Vec::new();
        let mut counts: HashMap<String, usize> = HashMap::new();
        for scene in self
            .scenes
            .values()
            .filter(|s| !s.has_warnings && !s.stages.is_empty())
        {
            let Ok(stages) = linear_stage_order(scene) else {
                continue;
            };
            if !scene_has_unique_event_names(&stages) {
                continue;
            }
            let names: Vec<String> = stages
                .iter()
                .flat_map(|s| s.positions.iter())
                .map(|p| p.slal_opts.event_name.trim().to_ascii_lowercase())
                .collect();
            for n in &names {
                *counts.entry(n.clone()).or_default() += 1;
            }
            candidates.push((scene.id.0.clone(), names));
        }
        candidates
            .into_iter()
            .filter(|(_, names)| names.iter().all(|n| counts.get(n) == Some(&1)))
            .map(|(id, _)| id)
            .collect()
    }
}

/// Every position has an Event Name and none repeat (case-insensitive).
pub(crate) fn scene_has_unique_event_names(stages: &[&Stage]) -> bool {
    let mut seen = HashSet::new();
    for stage in stages {
        for pos in &stage.positions {
            let name = pos.slal_opts.event_name.trim();
            if name.is_empty() || !seen.insert(name.to_ascii_lowercase()) {
                return false;
            }
        }
    }
    !seen.is_empty()
}

/// Event Name when `use_names`, else the first event (the `.hkx` stem).
pub(crate) fn position_slal_event(pos: &Position, use_names: bool) -> Option<String> {
    if use_names {
        let name = pos.slal_opts.event_name.trim();
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    pos.event.first().filter(|e| !e.is_empty()).cloned()
}

/// Determine SLAL actor type string from position info.
/// Returns (type_string, legacy_race_option, strap_on_bool).
pub fn slal_actor_type(info: &PositionInfo) -> Result<(String, Option<String>, bool), String> {
    let is_human = info.race == "Human" || info.race.is_empty();
    let male = info.sex.male;
    let female = info.sex.female;
    let futa = info.sex.futa;

    if is_human {
        if male && female {
            // Male + Female allowed: any actor fits the slot.
            Ok(("type".into(), None, false))
        } else if male {
            // Male-only, or Male+futa
            Ok(("Male".into(), None, futa))
        } else if female {
            Ok(("Female".into(), None, false))
        } else if futa {
            // Futa-only: SLAL has no futa type, so leave the slot open
            Ok(("type".into(), None, false))
        } else {
            Err("Position has no sex assigned".into())
        }
    } else {
        let legacy = map_racekey_to_legacy(&info.race)?;
        if female && !male {
            Ok(("CreatureFemale".into(), Some(legacy), false))
        } else {
            Ok(("CreatureMale".into(), Some(legacy), false))
        }
    }
}

/// Prefer the shared `{id}_A#_S#` event prefix over a sanitized scene name.
fn derive_slal_anim_id(scene: &Scene, stages: &[&Stage], use_names: bool) -> String {
    let fallback = sanitize_anim_id(&scene.name, &format!("Scene_{}", scene.id.0));
    let mut derived: Option<String> = None;
    for stage in stages {
        for pos in &stage.positions {
            let Some(event) = position_slal_event(pos, use_names) else {
                continue;
            };
            let Some(id) = strip_actor_stage_suffix(&event) else {
                return fallback;
            };
            match &derived {
                None => derived = Some(id),
                Some(existing) if existing == &id => {}
                Some(_) => return fallback,
            }
        }
    }
    derived.filter(|id| !id.is_empty()).unwrap_or(fallback)
}

/// Anim id shared by the JSON and FNIS writers.
pub fn slal_anim_id(scene: &Scene, stages: &[&Stage], use_names: bool) -> String {
    derive_slal_anim_id(scene, stages, use_names)
}

/// Convert SLSB milliseconds to SLAL seconds.
pub fn slal_timer_seconds(fixed_len_ms: f32) -> f32 {
    // `Stage.extra.fixed_len` is milliseconds; the GUI and SLAL JSON use seconds.
    if fixed_len_ms <= 0.0 {
        0.0
    } else {
        fixed_len_ms / MS_PER_SECOND
    }
}

/// Whole values are written as integers, as hand-written SLAL packs do.
fn slal_number(value: f32) -> serde_json::Value {
    if value.fract() == 0.0 {
        serde_json::json!(value as i64)
    } else {
        serde_json::json!(value)
    }
}

/// Convert a Scene to a SLAL animation JSON value.
pub fn scene_to_slal_animation(scene: &Scene) -> Result<serde_json::Value, String> {
    let use_names = scene_has_unique_event_names(&linear_stage_order(scene)?);
    scene_to_slal_animation_with(scene, use_names)
}

/// As [`scene_to_slal_animation`], with the caller deciding whether Event Names are used.
pub fn scene_to_slal_animation_with(
    scene: &Scene,
    use_names: bool,
) -> Result<serde_json::Value, String> {
    let stages = linear_stage_order(scene)?;
    let anim_id = derive_slal_anim_id(scene, &stages, use_names);
    let anim_name = if scene.name.is_empty() {
        anim_id.clone()
    } else {
        scene.name.clone()
    };

    // SLAL has one tag list per animation: merge scene and first-stage tags.
    let mut tag_set: Vec<String> = scene.tags.clone();
    if let Some(first_stage) = stages.first() {
        for t in &first_stage.tags {
            if !tag_set.iter().any(|existing| existing.eq_ignore_ascii_case(t)) {
                tag_set.push(t.clone());
            }
        }
    }
    // `postagged` describes position tags, which SLAL does not have
    tag_set.retain(|t| !t.is_empty() && !t.eq_ignore_ascii_case("postagged"));
    let tags = tag_set.join(",");

    let stage_forward_comp: Vec<f32> =
        stages.iter().map(|s| slal_forward_compensation(s)).collect();

    let mut actors = Vec::new();
    let mut creature_race: Option<String> = None;
    for (actor_idx, info) in scene.positions.iter().enumerate() {
        let (actor_type, race_legacy, strap_on) = slal_actor_type(info)?;
        if let Some(ref r) = race_legacy {
            if creature_race.is_none() {
                creature_race = Some(r.clone());
            }
        }

        let mut actor_stages = Vec::new();
        let mut add_cum = 0;
        for (stage_idx, stage) in stages.iter().enumerate() {
            let pos = stage.positions.get(actor_idx).ok_or_else(|| {
                format!(
                    "Scene '{}' stage '{}' missing position {}",
                    anim_name,
                    stage.id.0,
                    actor_idx + 1
                )
            })?;
            let event_id = position_slal_event(pos, use_names).unwrap_or_else(|| {
                format!("{}_A{}_S{}", anim_id, actor_idx + 1, actor_stages.len() + 1)
            });

            // SLAL keeps add_cum per actor: first non-zero value across the actor's stages.
            if add_cum == 0 {
                add_cum = pos.slal_opts.add_cum;
            }
            let mut stage_obj = serde_json::json!({ "id": event_id });
            let off = &pos.offset;
            let forward = off.y + stage_forward_comp[stage_idx];
            // Match Skyrim Location: X=side, Y=forward, Z=up
            for (key, value) in [
                ("side", off.x),
                ("forward", forward),
                ("up", off.z),
                ("rotate", off.r),
            ] {
                if value != 0.0 {
                    stage_obj[key] = slal_number(value);
                }
            }
            if pos.slal_opts.strap_on || strap_on {
                stage_obj["strap_on"] = serde_json::json!(true);
            }
            if pos.slal_opts.open_mouth {
                stage_obj["open_mouth"] = serde_json::json!(true);
            }
            if pos.slal_opts.silent {
                stage_obj["silent"] = serde_json::json!(true);
            }
            if pos.slal_opts.schlong != 0 {
                stage_obj["sos"] = serde_json::json!(pos.slal_opts.schlong as i64);
            }
            if pos.event.len() > 1 {
                log::warn!(
                    "SLAL export uses only the first anim event for {} position {}",
                    anim_name,
                    actor_idx + 1
                );
            }
            actor_stages.push(stage_obj);
        }

        let mut actor = serde_json::json!({});
        if add_cum != 0 {
            actor["add_cum"] = serde_json::json!(add_cum as i64);
        }
        if let Some(race) = race_legacy {
            actor["race"] = serde_json::json!(race);
        }
        actor["stages"] = serde_json::json!(actor_stages);
        actor["type"] = serde_json::json!(actor_type);
        actors.push(actor);
    }

    let anim_sound = stages
        .iter()
        .map(|s| s.extra.sound.trim())
        .find(|s| !s.is_empty())
        .map(|s| s.to_string());

    let mut stage_params = Vec::new();
    for (i, stage) in stages.iter().enumerate() {
        let mut stage_param = serde_json::Map::new();
        let mut has_fields = false;
        if stage.extra.fixed_len > 0.0 {
            stage_param.insert(
                "timer".into(),
                serde_json::json!(slal_timer_seconds(stage.extra.fixed_len)),
            );
            has_fields = true;
        }
        let stage_sound = stage.extra.sound.trim();
        if !stage_sound.is_empty() {
            let differs = anim_sound.as_deref().map(|a| a != stage_sound).unwrap_or(false);
            if differs {
                stage_param.insert("sound".into(), serde_json::json!(stage_sound));
                has_fields = true;
            }
        }
        if has_fields {
            stage_param.insert("number".into(), serde_json::json!(i + 1));
            stage_params.push(serde_json::Value::Object(stage_param));
        }
        if !stage.extra.nav_text.is_empty() {
            log::warn!(
                "Dropping nav_text on scene '{}' stage {} (not supported in SLAL)",
                anim_name,
                i + 1
            );
        }
    }

    let mut anim = serde_json::json!({
        "actors": actors,
        "id": anim_id,
        "name": anim_name,
    });
    if let Some(sound) = anim_sound {
        anim["sound"] = serde_json::json!(sound);
    }
    if !tags.is_empty() {
        anim["tags"] = serde_json::json!(tags);
    }
    if let Some(race) = creature_race {
        anim["creature_race"] = serde_json::json!(race);
    }
    if !stage_params.is_empty() {
        anim["stages"] = serde_json::json!(stage_params);
    }
    if scene.private {
        log::warn!(
            "Scene '{}' is private; flag is not represented in SLAL JSON",
            anim_name
        );
    }
    Ok(anim)
}

/// Get stages in linear order for SLAL export (validates no branching).
pub fn linear_stage_order(scene: &Scene) -> Result<Vec<&Stage>, String> {
    let label = if scene.name.is_empty() {
        scene.id.0.as_str()
    } else {
        scene.name.as_str()
    };

    for node in scene.graph.values() {
        if node.dest.len() > 1 {
            return Err(format!(
                "Scene '{}' has branching stages (SLAL export requires a linear chain)",
                label
            ));
        }
    }

    if scene.graph.is_empty() {
        return Ok(scene.stages.iter().collect());
    }

    let mut ordered = Vec::new();
    let mut visited: HashSet<String> = HashSet::new();
    let mut current = Some(scene.root.clone());
    while let Some(id) = current {
        if !visited.insert(id.0.clone()) {
            return Err(format!("Scene '{}' has a cycle in its stage graph", label));
        }
        let stage = scene
            .get_stage(&id)
            .ok_or_else(|| format!("Scene '{}' references missing stage '{}'", label, id.0))?;
        ordered.push(stage);
        current = scene.graph.get(&id).and_then(|n| n.dest.first().cloned());
    }

    if ordered.len() != scene.stages.len() {
        return Err(format!(
            "Scene '{}' is not a single linear chain (unreachable or disconnected stages)",
            label
        ));
    }
    Ok(ordered)
}
