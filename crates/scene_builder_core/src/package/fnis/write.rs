//! Generates FNIS AnimList files for SLSB and legacy-SLAL export. Reading them is [`super::parse`]'s job.

use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};

use super::super::project::Package;
use regex::Regex;

/// Split animation object string (comma-separated or space-separated).
pub fn split_anim_objs(anim_obj: &str) -> Vec<String> {
    // Accept comma-separated (SLSB JSON) and space-separated (FNIS / paste) forms.
    anim_obj
        .split(|c: char| c == ',' || c.is_whitespace())
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// Get FNIS race key aliases for folder grouping.
fn fnis_race_aliases(race: &str) -> Vec<&str> {
    match race {
        "Canine" => vec!["Canine", "Dog", "Wolf"],
        "Dog" | "Wolf" => vec![race, "Canine"],
        "Chaurus" | "Chaurus Reaper" => vec!["Chaurus"],
        "Spider" | "Large Spider" | "Giant Spider" => vec!["Spider"],
        "Boar" | "Boar (Mounted)" | "Boar (Any)" => vec!["Boar (Any)"],
        _ => vec![race],
    }
}

/// Insert FNIS lines with race aliases.
fn insert_fnis_race_lines<'a>(
    events: &mut HashMap<&'a str, Vec<String>>,
    race: &'a str,
    lines: Vec<String>,
) {
    for key in fnis_race_aliases(race) {
        events
            .entry(key)
            .and_modify(|list| list.extend(lines.iter().cloned()))
            .or_insert_with(|| lines.clone());
    }
}

/// Write a single line with CRLF ending for FNIS compatibility.
pub fn write_fnis_line(file: &mut BufWriter<fs::File>, line: &str) -> Result<(), std::io::Error> {
    file.write_all(line.as_bytes())?;
    file.write_all(b"\r\n")?;
    Ok(())
}

/// Flush FNIS event lists to per-race files on disk.
pub fn flush_fnis_lists(
    root_dir: &Path,
    pack_name: &str,
    events: &HashMap<&str, Vec<String>>,
    slal_header: bool,
) -> Result<(), std::io::Error> {
    for (racekey, anim_events) in events {
        let target_folder = crate::definitions::racekeys::map_race_to_folder(racekey)
            .expect(format!("Cannot find folder for RaceKey {}", racekey).as_str());
        // Join component-wise so Linux and Windows both get meshes/actors/<race>/...
        // (a single "meshes\\actors\\..." string is one path segment on Unix).
        let mut path = root_dir.join("meshes").join("actors");
        for part in target_folder.split(['/', '\\']).filter(|p| !p.is_empty()) {
            path.push(part);
        }
        path.push("animations");
        path.push(pack_name);
        let crt = Path::new(&target_folder)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(target_folder.as_str());
        fs::create_dir_all(&path)?;

        let create = |file_path: PathBuf| -> Result<(), std::io::Error> {
            let name = file_path.to_str().unwrap_or("NONE").to_string();
            let file = fs::File::create(file_path)?;
            let mut file = BufWriter::new(file);
            // FNIS / Pandora AnimLists on Windows are CRLF; LF-only lists are often ignored.
            if slal_header {
                write_fnis_line(&mut file, "Version V1.0")?;
                write_fnis_line(&mut file, "")?;
            }
            log::info!(
                "Adding {} lines to race {} (file: {})",
                anim_events.len(),
                racekey,
                name
            );
            for anim_event in anim_events {
                write_fnis_line(&mut file, anim_event)?;
            }
            Ok(())
        };
        match crt {
            "character" => create(path.join(format!("FNIS_{}_List.txt", pack_name))),
            "canine" => match *racekey {
                "Canine" => create(path.join(format!("FNIS_{}_canine_List.txt", pack_name))),
                "Dog" => create(path.join(format!("FNIS_{}_dog_List.txt", pack_name))),
                _ => create(path.join(format!("FNIS_{}_wolf_List.txt", pack_name))),
            },
            _ => create(path.join(format!("FNIS_{}_{}_List.txt", pack_name, crt))),
        }?;
    }
    Ok(())
}

impl Package {
    /// Write SLSB-format FNIS AnimList files.
    pub(crate) fn write_fnis_files_slsb(&self, root_dir: &Path) -> Result<(), std::io::Error> {
        let mut events: HashMap<&str, Vec<String>> = HashMap::new();
        let mut control: HashSet<&str> = HashSet::from(["__BLANK__", "__DEFAULT__"]);
        for (_, scene) in &self.scenes {
            if scene.has_warnings {
                continue;
            }
            assert_eq!(
                scene
                    .stages
                    .first()
                    .expect(&format!("Scene {} has 0 Stages", scene.id.0))
                    .positions
                    .len(),
                scene.positions.len()
            );
            for stage in &scene.stages {
                for i in 0..stage.positions.len() {
                    let stage_position = &stage.positions[i];
                    let scene_position = &scene.positions[i];
                    let event = &stage_position.event[0];
                    if control.contains(event.as_str()) {
                        continue;
                    }
                    control.insert(event);
                    let files: Vec<String> = stage_position
                        .event
                        .iter()
                        .map(|e| self.hkx_path(e))
                        .collect();
                    let lines = make_fnis_lines(
                        &stage_position.event,
                        &files,
                        &self.prefix_hash.0,
                        stage.extra.fixed_len > 0.0,
                        &split_anim_objs(&stage_position.anim_obj),
                    );
                    insert_fnis_race_lines(&mut events, scene_position.race.as_str(), lines);
                }
            }
        }
        flush_fnis_lists(root_dir, &self.fnis_mod_name(), &events, false)
    }

    /// Write SLAL-format FNIS AnimList files.
    pub fn write_fnis_files_slal(&self, root_dir: &Path) -> Result<(), String> {
        let branching = self.branching_scene_names();
        if !branching.is_empty() {
            return Err(format!(
                "SLAL FNIS export requires linear stage chains. Branching scenes: {}",
                branching.join(", ")
            ));
        }

        let name_scenes = self.slal_name_scene_ids();
        let mut events: HashMap<&str, Vec<String>> = HashMap::new();
        for scene in self
            .scenes
            .values()
            .filter(|s| !s.has_warnings && !s.stages.is_empty())
        {
            let use_names = name_scenes.contains(&scene.id.0);
            let stages = super::super::slal::export::linear_stage_order(scene)?;
            let anim_id = super::super::slal::export::slal_anim_id(scene, &stages, use_names);

            // One `' <anim_id>` comment per animation, not per actor: actors sharing a
            // race land in the same AnimList file, so their `s`/`+` blocks are collected
            // here and only then written out once under a single shared header.
            let mut race_blocks: HashMap<&str, Vec<String>> = HashMap::new();
            for actor_idx in 0..scene.positions.len() {
                let race = scene.positions[actor_idx].race.as_str();
                let mut stage_rows: Vec<SlalStageRow> = Vec::new();
                for stage in &stages {
                    let pos = stage.positions.get(actor_idx).ok_or_else(|| {
                        format!(
                            "Scene '{}' missing position {} on a stage",
                            anim_id,
                            actor_idx + 1
                        )
                    })?;
                    let file = pos
                        .event
                        .first()
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| {
                            format!(
                                "Scene '{}' actor {} has an empty anim event",
                                anim_id,
                                actor_idx + 1
                            )
                        })?;
                    if file == "__BLANK__" || file == "__DEFAULT__" {
                        stage_rows.clear();
                        break;
                    }
                    let event = super::super::slal::export::position_slal_event(pos, use_names)
                        .unwrap_or_else(|| file.clone());
                    stage_rows.push((
                        event,
                        self.hkx_path(&file),
                        split_anim_objs(&pos.anim_obj),
                        pos.foot_ik_disable,
                        pos.fnis_options.clone(),
                    ));
                }
                if stage_rows.is_empty() {
                    continue;
                }
                let lines = make_fnis_lines_slal_actor(&stage_rows);
                race_blocks.entry(race).or_default().extend(lines);
            }
            for (race, mut lines) in race_blocks {
                let mut full = Vec::with_capacity(lines.len() + 2);
                full.push(format!("' {}", anim_id));
                full.append(&mut lines);
                full.push(String::new());
                insert_fnis_race_lines(&mut events, race, full);
            }
        }

        flush_fnis_lists(root_dir, &self.fnis_mod_name(), &events, true).map_err(|e| e.to_string())
    }
}

/// Strip `_A#_S#` actor/stage suffix from event ID (e.g., "B_B_CGGrind_A1_S1" → "B_B_CGGrind").
/// Returns `None` if the pattern doesn't match.
pub fn strip_actor_stage_suffix(event: &str) -> Option<String> {
    static SUFFIX_RE: OnceLock<Regex> = OnceLock::new();
    let re = SUFFIX_RE.get_or_init(|| Regex::new(r"(?i)_(A\d+_S\d+)$").expect("static regex is valid"));
    let caps = re.captures(event)?;
    let base = &event[..caps.get(0).unwrap().start()];
    if base.is_empty() {
        None
    } else {
        Some(base.to_string())
    }
}

/// Sanitize string to alphanumeric + underscores for animation IDs.
pub fn sanitize_anim_id(name: &str, fallback: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();
    if cleaned.is_empty() {
        fallback.to_string()
    } else {
        cleaned
    }
}

fn make_fnis_lines(
    events: &[String],
    files: &[String],
    hash: &str,
    fixed_len: bool,
    anim_obj: &[String],
) -> Vec<String> {
    // SexLab P+: a single-event stage is a plain `b` line, hash prefixes the event,
    // always -md. A "Sequenced Stage" (events.len() > 1) is a classic FNIS sequence
    // instead: `s` for the first clip, `+` for the rest - only the first event is
    // registered with SexLab, the following clips are chained automatically by
    // Havok, so they must stay a sequence rather than independent `b` lines.
    if events.len() == 1 {
        let opts = slsb_fnis_options(fixed_len, !anim_obj.is_empty());
        return vec![make_fnis_line(
            "b", &events[0], &files[0], hash, &opts, anim_obj,
        )];
    }
    let last = events.len() - 1;
    events
        .iter()
        .enumerate()
        .map(|(i, event)| {
            let anim_type = if i == 0 { "s" } else { "+" };
            let opts = slsb_fnis_options(fixed_len && i == last, !anim_obj.is_empty());
            make_fnis_line(anim_type, event, &files[i], hash, &opts, anim_obj)
        })
        .collect()
}

fn slsb_fnis_options(fixed_len: bool, has_anim_obj: bool) -> String {
    match (has_anim_obj, fixed_len) {
        (false, false) => "md".into(),
        (false, true) => "md,a,Tn".into(),
        (true, false) => "o,md".into(),
        (true, true) => "o,md,a,Tn".into(),
    }
}

// SLAL animations are Havok-driven stage chains: the first stage of an actor is an `s` line and
// every following stage of that same actor is a `+` line, so the generated behavior can move
// between stages without scripting. One `s` block per actor, a fresh `s` for the next actor.
// Event names are un-hashed to match SLAL JSON stage ids.

// `AVbHumanoidFootIKDisable` is written only where the position carries it (parsed from the
// SLAL FNIS animlist); the SLSB/P+ writer never emits it.

// Stage rows are `(event, file_path, anim_objs, foot_ik_disable, extra_options)`.
type SlalStageRow = (String, String, Vec<String>, bool, Vec<String>);

fn slal_fnis_options(has_anim_obj: bool, foot_ik_disable: bool, extra: &[String]) -> String {
    let mut opts: Vec<&str> = extra.iter().map(String::as_str).collect();
    if has_anim_obj {
        opts.push("o");
    }
    if foot_ik_disable {
        opts.push("AVbHumanoidFootIKDisable");
    }
    opts.join(",")
}

/// Lines for a single actor's stage chain only (`s` then `+`...) — no header comment,
/// no trailing blank line. The caller writes the shared `' <anim_id>` header once and
/// appends every actor's block under it before adding one trailing blank line.
fn make_fnis_lines_slal_actor(stages: &[SlalStageRow]) -> Vec<String> {
    stages
        .iter()
        .enumerate()
        .map(|(i, (event, file, anim_obj, foot_ik, extra))| {
            let options = slal_fnis_options(!anim_obj.is_empty(), *foot_ik, extra);
            let anim_type = if i == 0 { "s" } else { "+" };
            make_fnis_line(anim_type, event, file, "", &options, anim_obj)
        })
        .collect()
}

/// One FNIS AnimList line: `<type><options> <hash><event> <file>.hkx<animobjs>`.
/// An empty `hash` omits the prefix (SLAL sequence lines are un-hashed).
fn make_fnis_line(
    anim_type: &str,
    event: &str,
    file: &str,
    hash: &str,
    options: &str,
    anim_obj: &[String],
) -> String {
    format!(
        "{}{} {}{} {}.hkx{}",
        anim_type,
        fnis_option_token(options),
        hash,
        event,
        file,
        anim_obj
            .iter()
            .fold(String::from(""), |acc, x| format!("{} {}", acc, x))
    )
}

fn fnis_option_token(options: &str) -> String {
    if options.is_empty() {
        String::new()
    } else {
        format!(" -{}", options)
    }
}
