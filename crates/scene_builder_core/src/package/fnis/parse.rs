//! Reads FNIS AnimList files. Writing them is [`super::write`]'s job.

use std::collections::{HashMap, HashSet};
use std::path::Path;

/// One AnimList line's AnimObjects, keyed later by event name (lowercase).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FnisAnimObjects {
    pub anim_objs: Vec<String>,
}

/// Parse a FNIS AnimList into event → AnimObject names.
///
/// Tokens after the `.hkx` file are treated as AnimObjects (author hand-edits).
/// Event names are stored lowercased for matching.
pub fn parse_fnis_list(text: &str) -> HashMap<String, FnisAnimObjects> {
    let mut out: HashMap<String, FnisAnimObjects> = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('\'') {
            continue;
        }
        let splits: Vec<&str> = line.split_whitespace().collect();
        if splits.is_empty() {
            continue;
        }
        let first = splits[0].to_ascii_lowercase();
        if first == "version" || first.ends_with("version") {
            continue;
        }

        let mut anim_file: Option<&str> = None;
        let mut anim_event: Option<&str> = None;
        let mut anim_objects: Vec<String> = Vec::new();

        for (i, split) in splits.iter().enumerate() {
            if split.len() <= 1 {
                continue;
            }
            if split.starts_with('-') {
                continue;
            }
            if split.to_ascii_lowercase().contains(".hkx") {
                anim_file = Some(split);
                if i > 0 {
                    anim_event = Some(splits[i - 1]);
                }
            } else if anim_event.is_some() {
                let obj = (*split).to_string();
                if !anim_objects.iter().any(|o| o.eq_ignore_ascii_case(&obj)) {
                    anim_objects.push(obj);
                }
            }
        }

        let (Some(_), Some(event)) = (anim_file, anim_event) else {
            continue;
        };
        if anim_objects.is_empty() {
            continue;
        }
        out.insert(
            event.to_ascii_lowercase(),
            FnisAnimObjects {
                anim_objs: anim_objects,
            },
        );
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnisAnimFile {
    pub event: String,
    pub stem: String,
    /// Folder of the file relative to the list, `\`-separated, empty if beside it.
    pub dir: String,
    /// Options other than `o` and `AVbHumanoidFootIKDisable`, which are modeled separately.
    pub options: Vec<String>,
}

pub fn parse_fnis_anim_files(text: &str) -> Vec<FnisAnimFile> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('\'') {
            continue;
        }
        let splits: Vec<&str> = line.split_whitespace().collect();
        let Some(i) = splits
            .iter()
            .position(|t| t.to_ascii_lowercase().ends_with(".hkx"))
        else {
            continue;
        };
        if i == 0 {
            continue;
        }
        let event = splits[i - 1];
        if event.starts_with('-') || event.len() <= 1 {
            continue;
        }
        let file = splits[i].replace('/', "\\");
        let (dir, name) = file.rsplit_once('\\').unwrap_or(("", &file));
        let stem = &name[..name.len() - ".hkx".len()];
        if stem.is_empty() {
            continue;
        }
        let options = splits[..i - 1]
            .iter()
            .filter_map(|t| t.strip_prefix('-'))
            .flat_map(|t| t.split(','))
            .filter(|o| {
                !o.is_empty()
                    && !o.eq_ignore_ascii_case("o")
                    && !o.eq_ignore_ascii_case("AVbHumanoidFootIKDisable")
            })
            .map(str::to_string)
            .collect();
        out.push(FnisAnimFile {
            event: event.to_ascii_lowercase(),
            stem: stem.to_string(),
            dir: dir.to_string(),
            options,
        });
    }
    out
}

/// `(lowercase event, file stem)` for every AnimList line, with or without AnimObjects.
pub fn parse_fnis_event_files(text: &str) -> Vec<(String, String)> {
    parse_fnis_anim_files(text)
        .into_iter()
        .map(|f| (f.event, f.stem))
        .collect()
}

/// Lowercase event names *and* file stems of every AnimList line whose option block carries
/// `AVbHumanoidFootIKDisable` (any line type, case-insensitive).
pub fn parse_fnis_footik_keys(text: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('\'') {
            continue;
        }
        let splits: Vec<&str> = line.split_whitespace().collect();
        let flagged = splits.iter().any(|t| {
            t.strip_prefix('-').is_some_and(|rest| {
                rest.split(',')
                    .any(|o| o.eq_ignore_ascii_case("AVbHumanoidFootIKDisable"))
            })
        });
        if !flagged {
            continue;
        }
        let Some(i) = splits
            .iter()
            .position(|t| t.to_ascii_lowercase().ends_with(".hkx"))
        else {
            continue;
        };
        if i == 0 {
            continue;
        }
        let event = splits[i - 1];
        if event.starts_with('-') || event.len() <= 1 {
            continue;
        }
        out.insert(event.to_ascii_lowercase());
        let file = splits[i].replace('\\', "/");
        let file = file.rsplit('/').next().unwrap_or(&file);
        let stem = &file[..file.len() - ".hkx".len()];
        if !stem.is_empty() {
            out.insert(stem.to_ascii_lowercase());
        }
    }
    out
}

pub fn parse_fnis_list_file(path: &Path) -> Result<HashMap<String, FnisAnimObjects>, String> {
    // FNIS AnimLists in the wild are often Windows-1252 / Latin-1, not strict UTF-8.
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(parse_fnis_list(&text))
}

/// Match a project event id against FNIS map keys (exact, or strip 4-char SLSB hash prefix).
/// Returns `(map_key, objects)`. Builds the lookup index per call; use
/// [`lookup_fnis_objects_in`] with one [`fnis_tail_index`] when matching many events.
pub fn lookup_fnis_objects<'a>(
    map: &'a HashMap<String, FnisAnimObjects>,
    event: &str,
) -> Option<(&'a str, &'a FnisAnimObjects)> {
    lookup_fnis_objects_in(map, &fnis_tail_index(map), event)
}

/// Map from each key minus its first 4 chars to the full key, for [`lookup_fnis_objects_in`].
pub fn fnis_tail_index(map: &HashMap<String, FnisAnimObjects>) -> HashMap<&str, &str> {
    map.keys()
        .filter_map(|k| k.get(4..).map(|tail| (tail, k.as_str())))
        .collect()
}

pub fn lookup_fnis_objects_in<'a>(
    map: &'a HashMap<String, FnisAnimObjects>,
    tails: &HashMap<&'a str, &'a str>,
    event: &str,
) -> Option<(&'a str, &'a FnisAnimObjects)> {
    let key = event.to_ascii_lowercase();
    if let Some((k, v)) = map.get_key_value(&key) {
        return Some((k.as_str(), v));
    }
    // SLSB events are often `{4-char-hash}{classicEvent}`
    if let Some((k, v)) = key.get(4..).and_then(|rest| map.get_key_value(rest)) {
        return Some((k.as_str(), v));
    }
    // Classic list event may include a hash the project event already has
    let k = tails.get(key.as_str())?;
    map.get_key_value(*k).map(|(k, v)| (k.as_str(), v))
}

pub fn anim_objs_to_csv(objs: &[String]) -> String {
    objs.iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(",")
}

/// FNIS AnimList option tokens SLSB/the SLAL importer already controls, so a pack-author's
/// own `-option,option` block never needs to repeat them. Matches the exclusion set in
/// `Parsers.parse_slal_fnislists` (`slsb-convert.py`), compared case-insensitively.
const CONTROLLED_OPTIONS: &[&str] = &["avbhumanoidfootikdisable", "tn", "o", "a", "md"];

/// Extracts each AnimList line's *extra* author-supplied options (the `-x,y,z` block minus
/// the SexLab/SLSB-controlled tokens in [`CONTROLLED_OPTIONS`]), keyed by the line's `.hkx`
/// file token exactly as written (same casing/path, since that's how the original Python
/// re-matched it against freshly generated lines for the same physical animation file).
///
/// Port of the options-extraction half of `Parsers.parse_slal_fnislists` in
/// `slsb-convert.py` (the half that fed `StoredData.unique_animlist_options`) — the
/// AnimObject/event-file half of that method is already covered natively by
/// [`parse_fnis_list`] / [`parse_fnis_event_files`], so this function only does the options
/// bookkeeping that nothing else in this crate currently does. A file with no extra options
/// (the common case) is simply absent from the returned map.
///
/// Known pragmatic deviation: the Python keys options to whatever token immediately follows
/// a `.hkx` match that is itself preceded by a non-`-` token (an event name); a `.hkx` token
/// with nothing before it is a malformed line that doesn't occur in real AnimLists, and is
/// simply skipped here rather than reproducing Python's negative-index wraparound for it.
pub fn parse_unique_anim_options(text: &str) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('\'') {
            continue;
        }
        let splits: Vec<&str> = line.split_whitespace().collect();
        let Some(first) = splits.first() else {
            continue;
        };
        // Same BOM-tolerant check `parse_fnis_list` uses elsewhere in this file (covers both
        // a clean "Version" line and one with a stray BOM/mojibake prefix still attached).
        let first_lower = first.to_ascii_lowercase();
        if first_lower == "version" || first_lower.ends_with("version") {
            continue;
        }

        let mut anim_file_name: Option<&str> = None;
        let mut has_event_name = false;
        let mut options: Vec<String> = Vec::new();

        for (i, split) in splits.iter().enumerate() {
            if split.len() <= 1 {
                continue;
            } else if let Some(rest) = split.strip_prefix('-') {
                for item in rest.split(',') {
                    if !CONTROLLED_OPTIONS
                        .iter()
                        .any(|c| c.eq_ignore_ascii_case(item))
                        && !options.iter().any(|o| o.eq_ignore_ascii_case(item))
                    {
                        options.push(item.to_string());
                    }
                }
            } else if split.to_ascii_lowercase().contains(".hkx") {
                anim_file_name = Some(split);
                // `split_whitespace()` never yields empty tokens, so `i > 0` alone is
                // enough to mean "there's a preceding (event-name) token" — matching the
                // Python's `splits[i-1]` truthiness check without its negative-index quirk
                // for `i == 0` (see the doc comment above).
                has_event_name = i > 0;
            }
        }

        if let Some(file_name) = anim_file_name {
            if has_event_name && !options.is_empty() {
                out.insert(file_name.to_string(), options);
            }
        }
    }
    out
}

/// Builds the `-option,option,...,md` option list for one generated AnimList line, carrying
/// forward a pack's extra author-supplied options (from [`parse_unique_anim_options`]) ahead
/// of the always-appended `md`. Port of the per-line option assembly in
/// `Editors.edit_output_fnis` (`options_to_add.append('md')`,
/// `','.join(options_to_add)`) — `extra` should already exclude [`CONTROLLED_OPTIONS`]
/// (true for anything [`parse_unique_anim_options`] produced), so no `md` duplicate can
/// occur here.
pub fn extra_options_with_md(extra: &[String]) -> String {
    let mut all: Vec<&str> = extra.iter().map(String::as_str).collect();
    all.push("md");
    all.join(",")
}
