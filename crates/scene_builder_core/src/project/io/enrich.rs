use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use super::super::package::Package;
use crate::project::package::scene::{position::Position, Scene};
use serde::{Deserialize, Serialize};

use super::super::fnis::parse::{
    anim_objs_to_csv, fnis_tail_index, lookup_fnis_objects_in, parse_fnis_anim_files,
    parse_fnis_event_files, parse_fnis_footik_keys, parse_fnis_list, FnisAnimFile,
    FnisAnimObjects,
};

/// An FNIS AnimList's path and decoded text, read once and shared by every import step.
pub(crate) type FnisText = (PathBuf, String);

/// Read FNIS lists once; they are often not UTF-8, so decoding is lossy.
pub(crate) fn read_fnis_lists(paths: &[PathBuf]) -> Result<Vec<FnisText>, String> {
    paths
        .iter()
        .map(|p| {
            let bytes = std::fs::read(p).map_err(|e| e.to_string())?;
            Ok((p.clone(), String::from_utf8_lossy(&bytes).into_owned()))
        })
        .collect()
}

/// Result summary of an enrich pass (from FNIS lists).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct EnrichSummary {
    pub files: usize,
    pub animations_in_source: usize,
    pub scenes_enriched: usize,
    pub positions_updated: usize,
    pub unmatched_ids: Vec<String>,
}

impl EnrichSummary {
    pub fn message_fnis(&self) -> String {
        let mut msg = format!(
            "AnimList files: {}\nEvents with AnimObjects: {}\nScenes enriched: {}\nPositions updated: {}",
            self.files,
            self.animations_in_source,
            self.scenes_enriched,
            self.positions_updated
        );
        if !self.unmatched_ids.is_empty() {
            let preview: Vec<_> = self.unmatched_ids.iter().take(12).cloned().collect();
            msg.push_str(&format!(
                "\nUnmatched ({}): {}",
                self.unmatched_ids.len(),
                preview.join(", ")
            ));
            if self.unmatched_ids.len() > 12 {
                msg.push_str(", …");
            }
        }
        msg
    }
}

impl Package {
    /// Rewrite SLAL event names to the `.hkx` stems they play, via the FNIS lists, else a
    /// unique prefixed match under `pack_dir`. Unresolved events are kept. Returns the count.
    pub fn resolve_events_to_hkx_files(
        &mut self,
        fnis_lists: &[PathBuf],
        pack_dir: &Path,
    ) -> usize {
        let texts: Vec<FnisText> = fnis_lists
            .iter()
            .filter_map(|p| read_fnis_lists(std::slice::from_ref(p)).ok())
            .flatten()
            .collect();
        let mut on_disk: Vec<String> = Vec::new();
        collect_hkx_stems(pack_dir, 0, &mut on_disk);
        self.resolve_events_with(&texts, &on_disk)
    }

    /// Same as [`Self::resolve_events_to_hkx_files`], with the lists and the on-disk `.hkx`
    /// stems already gathered.
    pub(crate) fn resolve_events_with(
        &mut self,
        fnis_lists: &[FnisText],
        on_disk: &[String],
    ) -> usize {
        let mut by_event: HashMap<String, String> = HashMap::new();
        for (_, text) in fnis_lists {
            for (event, stem) in parse_fnis_event_files(text) {
                by_event.entry(event).or_insert(stem);
            }
        }
        let mut stems: HashMap<String, (&str, usize)> = HashMap::new();
        for s in on_disk {
            stems
                .entry(s.to_ascii_lowercase())
                .and_modify(|(_, n)| *n += 1)
                .or_insert((s.as_str(), 1));
        }

        let mut rewritten = 0;
        for scene in self.scenes.values_mut() {
            for stage in &mut scene.stages {
                let auto_name = stage.name_from_first_hkx();
                let mut changed = false;
                for pos in &mut stage.positions {
                    for ev in &mut pos.event {
                        let key = ev.trim().to_ascii_lowercase();
                        if key.is_empty() {
                            continue;
                        }
                        let stem = by_event
                            .get(&key)
                            .cloned()
                            .or_else(|| unique_prefixed_match(&key, &stems));
                        if let Some(stem) = stem {
                            if *ev != stem {
                                *ev = stem;
                                rewritten += 1;
                                changed = true;
                            }
                        }
                    }
                }
                // keep auto-derived stage names in step
                if changed && stage.name == auto_name {
                    let name = stage.name_from_first_hkx();
                    if !name.is_empty() {
                        stage.name = name;
                    }
                }
            }
        }
        rewritten
    }

    /// Drops trailing stages whose animation is neither on disk nor in an AnimList.
    /// Scenes with no present stage are left alone; gaps in the middle are kept.
    pub(crate) fn drop_trailing_stages_without_hkx(
        &mut self,
        fnis_lists: &[FnisText],
        on_disk: &[String],
    ) -> Vec<(String, Vec<String>)> {
        let mut listed: HashSet<String> = HashSet::new();
        for (_, text) in fnis_lists {
            for (event, _) in parse_fnis_event_files(text) {
                listed.insert(event);
            }
        }
        let disk: HashSet<String> = on_disk.iter().map(|s| s.to_ascii_lowercase()).collect();
        if listed.is_empty() && disk.is_empty() {
            return Vec::new();
        }
        let tail_listed = |key: &str| key.get(4..).is_some_and(|t| listed.contains(t));
        let present = |pos: &Position| -> bool {
            let name = pos.event_name.trim().to_ascii_lowercase();
            let first = pos
                .event
                .first()
                .map(|e| e.trim().to_ascii_lowercase())
                .unwrap_or_default();
            if name.is_empty() && first.is_empty() {
                return true;
            }
            disk.contains(&first)
                || listed.contains(&name)
                || listed.contains(&first)
                || tail_listed(&name)
                || tail_listed(&first)
        };

        let mut dropped_all = Vec::new();
        for scene in self.scenes.values_mut() {
            let Some(last_ok) = scene
                .stages
                .iter()
                .rposition(|st| st.positions.iter().all(|p| present(p)))
            else {
                continue;
            };
            if last_ok + 1 == scene.stages.len() {
                continue;
            }
            let removed = scene.stages.split_off(last_ok + 1);
            for st in &removed {
                scene.graph.remove(&st.id);
            }
            if let Some(last) = scene.stages.last() {
                if let Some(node) = scene.graph.get_mut(&last.id) {
                    node.dest.clear();
                }
            }
            if let Some(last) = scene.stages.last_mut() {
                for pos in &mut last.positions {
                    pos.climax = true;
                    pos.extra.climax = true;
                }
            }
            let ids: Vec<String> = removed
                .iter()
                .filter_map(|st| st.positions.first())
                .map(|p| p.event_name.clone())
                .collect();
            log::warn!(
                "Scene '{}': dropped {} trailing stage(s) with no animation in the pack: {}",
                scene.name,
                removed.len(),
                ids.join(", ")
            );
            dropped_all.push((scene.name.clone(), ids));
        }
        dropped_all
    }

    /// Infer the pack's on-disk `AnimDirName` (`.../animations/<AnimDirName>/FNIS_*_List.txt`)
    /// by finding which FNIS AnimList folder matches the most stage events in this package.
    /// Useful in multi-pack mods (e.g. Anubs) where several `SLAnims/json/*.json` files share
    /// one mod root and `SLAnims/source/` may be absent.
    pub(crate) fn resolve_anim_dir_from_fnis_lists(
        &self,
        fnis_lists: &[FnisText],
    ) -> Option<String> {
        let mut pack_events: HashSet<String> = HashSet::new();
        for scene in self.scenes.values() {
            for stage in &scene.stages {
                for pos in &stage.positions {
                    let ev = pos.event_name.trim();
                    if !ev.is_empty() {
                        pack_events.insert(ev.to_ascii_lowercase());
                    }
                    for e in &pos.event {
                        let e = e.trim();
                        if !e.is_empty() {
                            pack_events.insert(e.to_ascii_lowercase());
                        }
                    }
                }
            }
        }
        if pack_events.is_empty() {
            return None;
        }

        // Accumulate match counts per AnimDirName (a single pack can have both human and
        // creature lists under separate races sharing the same `<AnimDirName>`).
        let mut counts: HashMap<String, (String, usize)> = HashMap::new();
        for (list, text) in fnis_lists {
            let Some(anim_dir) = anim_dir_from_fnis_list_path(list) else {
                continue;
            };
            let mut list_events: HashSet<String> = HashSet::new();
            for (ev, _) in parse_fnis_event_files(text) {
                list_events.insert(ev);
            }
            let hits = pack_events
                .iter()
                .filter(|ev| {
                    list_events.contains(ev.as_str())
                        || (ev.len() > 4 && list_events.contains(&ev[4..]))
                })
                .count();
            if hits > 0 {
                let key = anim_dir.to_ascii_lowercase();
                counts
                    .entry(key)
                    .and_modify(|(_, c)| *c += hits)
                    .or_insert((anim_dir, hits));
            }
        }

        counts
            .into_values()
            .max_by(|(a_name, a_cnt), (b_name, b_cnt)| {
                a_cnt.cmp(b_cnt).then_with(|| b_name.cmp(a_name))
            })
            .map(|(name, _)| name)
    }

    /// Enrich package animations from FNIS AnimList files.
    pub fn enrich_from_fnis_animlists(
        &mut self,
        paths: &[PathBuf],
    ) -> Result<EnrichSummary, String> {
        self.enrich_from_fnis_texts(&read_fnis_lists(paths)?)
    }

    /// [`Self::enrich_from_fnis_animlists`] over lists that are already read.
    pub(crate) fn enrich_from_fnis_texts(
        &mut self,
        lists: &[FnisText],
    ) -> Result<EnrichSummary, String> {
        let mut summary = EnrichSummary {
            files: lists.len(),
            ..Default::default()
        };
        let mut merged: HashMap<String, FnisAnimObjects> = HashMap::new();
        let mut footik: HashMap<String, FnisAnimObjects> = HashMap::new();
        for (_, text) in lists {
            for key in parse_fnis_footik_keys(text) {
                footik.insert(key, FnisAnimObjects::default());
            }
            for (event, objs) in parse_fnis_list(text) {
                merged.insert(event, objs);
            }
        }
        summary.animations_in_source = merged.len();

        let merged_tails = fnis_tail_index(&merged);
        let mut matched_events: HashSet<String> = HashSet::new();
        for scene in self.scenes.values_mut() {
            let updated =
                apply_fnis_animlist_objects(scene, &merged, &merged_tails, &mut matched_events);
            if updated > 0 {
                summary.scenes_enriched += 1;
                summary.positions_updated += updated;
            }
        }
        for event in merged.keys() {
            if !matched_events.contains(event) {
                summary.unmatched_ids.push(event.clone());
            }
        }
        summary.unmatched_ids.sort();

        if !footik.is_empty() {
            let footik_tails = fnis_tail_index(&footik);
            for scene in self.scenes.values_mut() {
                for stage in &mut scene.stages {
                    for pos in &mut stage.positions {
                        let Some(event) = pos.event.first().filter(|e| !e.is_empty()) else {
                            continue;
                        };
                        if lookup_fnis_objects_in(&footik, &footik_tails, event).is_some() {
                            pos.foot_ik_disable = true;
                        }
                    }
                }
            }
        }
        self.apply_fnis_anim_files(lists);
        Ok(summary)
    }

    fn apply_fnis_anim_files(&mut self, lists: &[FnisText]) {
        let mut by_event: HashMap<String, FnisAnimFile> = HashMap::new();
        for (_, text) in lists {
            for file in parse_fnis_anim_files(text) {
                by_event.entry(file.event.clone()).or_insert(file);
            }
        }
        for scene in self.scenes.values_mut() {
            for stage in &mut scene.stages {
                for pos in &mut stage.positions {
                    let name = pos.event_name.trim().to_ascii_lowercase();
                    for (i, event) in pos.event.iter().enumerate() {
                        let key = event.trim().to_ascii_lowercase();
                        let file = (i == 0)
                            .then(|| by_event.get(&name))
                            .flatten()
                            .or_else(|| by_event.get(&key))
                            .or_else(|| key.get(4..).and_then(|k| by_event.get(k)));
                        let Some(file) = file else {
                            continue;
                        };
                        let stem = file.stem.to_ascii_lowercase();
                        if file.dir.is_empty() {
                            self.hkx_dirs.shift_remove(&stem);
                        } else {
                            self.hkx_dirs.insert(stem, file.dir.clone());
                        }
                        if i == 0 {
                            pos.fnis_options = file.options.clone();
                        }
                    }
                }
            }
        }
    }
}

/// Extract `<AnimDirName>` when `list_path` sits at `.../animations/<AnimDirName>/FNIS_*_List.txt`.
fn anim_dir_from_fnis_list_path(list_path: &Path) -> Option<String> {
    let anim_dir = list_path.parent()?;
    let animations_dir = anim_dir.parent()?;
    let is_animations = animations_dir
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("animations"));
    if !is_animations {
        return None;
    }
    anim_dir.file_name()?.to_str().map(str::to_string)
}

/// Apply AnimObjects from FNIS lists onto matching stage positions (overwrites when found).
fn apply_fnis_animlist_objects(
    scene: &mut Scene,
    map: &HashMap<String, FnisAnimObjects>,
    tails: &HashMap<&str, &str>,
    matched_events: &mut HashSet<String>,
) -> usize {
    let mut updated = 0;
    for stage in &mut scene.stages {
        for pos in &mut stage.positions {
            let Some(event) = pos.event.first().filter(|e| !e.is_empty()) else {
                continue;
            };
            let Some((map_key, objs)) = lookup_fnis_objects_in(map, tails, event) else {
                continue;
            };
            matched_events.insert(map_key.to_string());
            let converted = anim_objs_to_csv(&objs.anim_objs);
            if converted.is_empty() {
                continue;
            }
            if pos.anim_obj != converted {
                pos.anim_obj = converted;
                updated += 1;
            }
        }
    }
    updated
}

fn collect_hkx_stems(dir: &Path, depth: usize, out: &mut Vec<String>) {
    if depth > 10 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir() {
            collect_hkx_stems(&path, depth + 1, out);
        } else if path
            .extension()
            .map_or(false, |e| e.eq_ignore_ascii_case("hkx"))
        {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                out.push(stem.to_string());
            }
        }
    }
}

/// The single stem equal to `event` minus a leading `<prefix>_`. `stems` maps each lowercase
/// stem to its original spelling and how many files carry it.
fn unique_prefixed_match(event_lower: &str, stems: &HashMap<String, (&str, usize)>) -> Option<String> {
    let mut found: Option<&str> = None;
    let mut total = 0;
    for (i, _) in event_lower.match_indices('_') {
        if let Some(&(orig, n)) = stems.get(&event_lower[i + 1..]) {
            total += n;
            found = Some(orig);
        }
    }
    found.filter(|_| total == 1).map(str::to_string)
}
