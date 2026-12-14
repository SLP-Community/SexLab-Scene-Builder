use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use havok_classes::Classes;

use crate::behavior_gen::animlist::{AnimLine, parse_animlist};
use crate::behavior_gen::error::HkxPackError;
use crate::behavior_gen::generate::visit_lists;
use crate::behavior_gen::hkx::conv::{hkx_bytes_to_xml, xml_to_hkx_bytes};
use crate::behavior_gen::race_events::fixed_events_for_race;
use crate::behavior_gen::xml_graph::build_behavior_xml;
use crate::behavior_gen::{behavior_path_for_list, generate_behavior_for_list};

#[test]
fn billy_slp_corpus_byte_identical() {
    let corpus = match std::env::var("SLSB_BEHAVIOR_CORPUS") {
        Ok(p) => PathBuf::from(p),
        Err(_) => {
            eprintln!("skip: set SLSB_BEHAVIOR_CORPUS to run full corpus smoke");
            return;
        }
    };
    if !corpus.is_dir() {
        panic!(
            "SLSB_BEHAVIOR_CORPUS is not a directory: {}",
            corpus.display()
        );
    }

    let tmp = std::env::temp_dir().join(format!("slsb-beh-corpus-{}", {
        let mut h = DefaultHasher::new();
        std::time::SystemTime::now().hash(&mut h);
        h.finish()
    }));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut pairs: Vec<(PathBuf, PathBuf)> = Vec::new();
    visit_lists(&corpus, &mut |list| {
        if behavior_path_for_list(list).is_none() {
            return;
        }
        let text = match fs::read_to_string(list) {
            Ok(t) => t,
            Err(_) => return,
        };
        let Ok(lines) = parse_animlist(&text) else {
            return;
        };
        if lines.is_empty() || lines.iter().any(|l| l.anim_type != "b") {
            return;
        }
        let Some(ref_hkx) = behavior_path_for_list(list) else {
            return;
        };
        // The reference .hkx sits beside the list, in the same actors layout.
        if !ref_hkx.is_file() {
            return;
        }
        pairs.push((list.to_path_buf(), ref_hkx));
    })
    .unwrap();

    assert!(
        !pairs.is_empty(),
        "no P+ b-line list/behavior pairs under {}",
        corpus.display()
    );

    let mut failed = Vec::new();
    let mut ok = 0usize;
    for (i, (list, reference)) in pairs.iter().enumerate() {
        let rel = list.strip_prefix(&corpus).unwrap_or(list);
        let work_list = {
            // Preserve path from meshes/ so race_path_from_list works.
            let parts: Vec<_> = list.iter().filter_map(|c| c.to_str()).collect();
            let Some(mi) = parts.iter().position(|p| p.eq_ignore_ascii_case("meshes")) else {
                failed.push(format!("{}: no meshes/ in path", rel.display()));
                continue;
            };
            let dest = tmp.join(format!("case_{i}")).join(PathBuf::from_iter(
                parts[mi..].iter().map(|s| s.to_string()),
            ));
            fs::create_dir_all(dest.parent().unwrap()).unwrap();
            fs::copy(list, &dest).unwrap();
            dest
        };
        let r#gen = match generate_behavior_for_list(&work_list) {
            Ok(p) => p,
            Err(e) => {
                failed.push(format!("{}: generate error: {e}", rel.display()));
                continue;
            }
        };
        let gen_bytes = fs::read(&r#gen).unwrap();
        let ref_bytes = fs::read(reference).unwrap();
        if gen_bytes == ref_bytes {
            ok += 1;
            println!("[OK] {}", rel.display());
        } else {
            failed.push(format!(
                "{}: byte mismatch gen={}B ref={}B",
                rel.display(),
                gen_bytes.len(),
                ref_bytes.len()
            ));
            println!("[FAIL] {}", rel.display());
        }
    }

    println!(
        "Passed {}/{}  failed {}",
        ok,
        ok + failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        panic!("corpus failures:\n{}", failed.join("\n"));
    }
}

#[test]
fn anpack_user_list_regenerates_byte_identical_behavior() {
    let research = Path::new(env!("CARGO_MANIFEST_DIR")).join("../research");
    let list_src = research.join("FNIS_AnPack_List.txt");
    let ref_hkx = research.join("FNIS_AnPack_Behavior.hkx");
    if !list_src.is_file() || !ref_hkx.is_file() {
        eprintln!("skip: research/FNIS_AnPack_* missing");
        return;
    }

    let tmp = std::env::temp_dir().join(format!("slsb_anpack_smoke_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let pack_dir = tmp
        .join("meshes")
        .join("actors")
        .join("character")
        .join("animations")
        .join("AnPack");
    fs::create_dir_all(&pack_dir).unwrap();
    let list_path = pack_dir.join("FNIS_AnPack_List.txt");
    fs::copy(&list_src, &list_path).unwrap();

    let out = generate_behavior_for_list(&list_path).expect("generate AnPack behavior");
    let r#gen = fs::read(&out).unwrap();
    let reference = fs::read(&ref_hkx).unwrap();
    assert_eq!(
        r#gen,
        reference,
        "AnPack Behavior must be byte-identical to user/reference output (gen={}B ref={}B)",
        r#gen.len(),
        reference.len()
    );
    let _ = fs::remove_dir_all(&tmp);
}

const INLINE_LIST: &str = "Version V1.0\n\
b -md ev_a_s1 anim_a_s1.hkx\n\
b -a,Tn ev_b_s1 anim_b_s1.hkx\n\
b -md ev_c_s2 anim_c_s2.hkx\n";

fn inline_xml() -> (String, Vec<AnimLine>) {
    let lines = parse_animlist(INLINE_LIST).unwrap();
    let fixed = fixed_events_for_race("character");
    (build_behavior_xml("TestPack", &lines, &fixed), lines)
}

/// Template/pointer mistakes fail here instead of at pack time (or silently).
#[test]
fn generated_xml_parses_and_graph_validates() {
    let (xml, _) = inline_xml();
    // Packing parses the XML and runs the checked sort, so it validates the graph.
    let bytes = xml_to_hkx_bytes(&xml).unwrap_or_else(|e| panic!("{e}"));
    assert!(!bytes.is_empty());
}

/// Assert on typed classes rather than string-matching the XML.
#[test]
fn generated_graph_has_expected_clips_and_state_machines() {
    let (xml, lines) = inline_xml();
    let classes: serde_hkx_features::ClassMap = serde_hkx::from_str(&xml).expect("parse");

    let clip_paths: Vec<String> = classes
        .values()
        .filter_map(|c| match c {
            Classes::hkbClipGenerator(g) => Some(g.m_animationName.to_string()),
            _ => None,
        })
        .collect();
    for l in &lines {
        let want = format!(r"Animations\TestPack\{}", l.file);
        assert!(
            clip_paths.iter().any(|p| p == &want),
            "no hkbClipGenerator for {want}; have {clip_paths:?}"
        );
    }

    assert!(
        classes.values().any(|c| matches!(c, Classes::hkbStateMachine(_))),
        "no hkbStateMachine"
    );
    assert!(
        classes
            .values()
            .any(|c| matches!(c, Classes::hkbStateMachineStateInfo(_))),
        "no hkbStateMachineStateInfo"
    );
}

/// Pack in memory, parse the bytes back, expect the same class count; packing
/// must be deterministic.
#[test]
fn packed_hkx_round_trips() {
    let (xml, _) = inline_xml();
    let expected = serde_hkx::from_str::<serde_hkx_features::ClassMap>(&xml)
        .expect("parse xml")
        .len();
    let bytes = xml_to_hkx_bytes(&xml).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(&bytes[4..8], &[0x10, 0xC0, 0xC0, 0x10], "HKX magic");
    let back: serde_hkx_features::ClassMap = serde_hkx::from_bytes(&bytes).expect("reparse hkx");
    assert_eq!(back.len(), expected);
    assert_eq!(bytes, xml_to_hkx_bytes(&xml).unwrap());
}

#[test]
fn dangling_pointer_is_rejected() {
    let (xml, _) = inline_xml();
    // Point the first hkbClipGenerator's triggers at an object that does not exist.
    let broken = xml.replacen(
        "<hkparam name=\"triggers\">#",
        "<hkparam name=\"triggers\">#9999",
        1,
    );
    assert!(matches!(
        xml_to_hkx_bytes(&broken),
        Err(HkxPackError::Parse(_) | HkxPackError::GraphInvalid(_))
    ));
}

/// Line diff against a reference XML. Skips when the reference is absent.
#[test]
fn lesbiandd_xml_diff_against_reference() {
    let samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../research/behavior_samples");
    let (Ok(list), Ok(ref_xml)) = (
        fs::read_to_string(samples.join("pplus_lesbiandd_List.txt")),
        fs::read_to_string(samples.join("pplus_lesbiandd_Behavior.xml")),
    ) else {
        eprintln!("skip: research/behavior_samples missing");
        return;
    };
    let lines = parse_animlist(&list).unwrap();
    let r#gen = build_behavior_xml(
        "Billyy_HumanLesbianDD",
        &lines,
        &fixed_events_for_race("character"),
    );
    let d = serde_hkx_features::diff::diff(&ref_xml, &r#gen, false);
    let changed: Vec<&str> = d
        .lines()
        .filter(|l| l.starts_with('+') || l.starts_with('-'))
        .take(40)
        .collect();
    assert!(
        changed.is_empty(),
        "XML differs from reference:\n{}",
        changed.join("\n")
    );
}

// ---------------------------------------------------------------------------
// Semantic XML comparison against reference output.
//
// hkxconv (HKX2Library) and serde-hkx write the same object graph with
// different object numbering and order, line endings, indentation, comment
// spacing, bit-flag order, and zero-flag spelling (`FLAG_NONE` vs `0`). This
// compares graphs with those differences removed: an object's class, its
// fields, and what each pointer targets (by class and name) must all match.
// ---------------------------------------------------------------------------

/// A top-level `<hkobject name="#id">` and its raw trimmed lines.
struct XmlObject {
    id: String,
    class: String,
    lines: Vec<String>,
}

/// Value of `key="..."` in a line, if present.
fn xml_attr(line: &str, key: &str) -> Option<String> {
    let pat = format!("{key}=\"");
    let start = line.find(&pat)? + pat.len();
    let end = line[start..].find('"')? + start;
    Some(line[start..end].to_string())
}

/// Top-level objects only. Inline `<hkobject>` (no name) stays inside its parent.
fn top_level_objects(xml: &str) -> Vec<XmlObject> {
    let mut out = Vec::new();
    let mut current: Option<XmlObject> = None;
    let mut depth: i32 = 0;
    for raw in xml.lines() {
        let line = raw.trim().to_string();
        let opens = line.matches("<hkobject").count() as i32;
        let closes = line.matches("</hkobject>").count() as i32;
        if depth == 0 && opens > 0 {
            current = Some(XmlObject {
                id: xml_attr(&line, "name").unwrap_or_default(),
                class: xml_attr(&line, "class").unwrap_or_default(),
                lines: Vec::new(),
            });
        }
        if let Some(obj) = current.as_mut() {
            obj.lines.push(line);
        }
        depth += opens - closes;
        if depth == 0 && closes > 0 {
            if let Some(obj) = current.take() {
                out.push(obj);
            }
        }
    }
    out
}

/// Stable, id-free name for an object: its class plus its `name` or `memberPath`.
fn object_label(obj: &XmlObject) -> String {
    for line in &obj.lines {
        for key in ["name=\"name\">", "name=\"memberPath\">"] {
            if let Some(pos) = line.find(key) {
                let value = line[pos + key.len()..].split('<').next().unwrap_or("");
                return format!("{}:{}", obj.class, value);
            }
        }
    }
    obj.class.clone()
}

/// Sort `|`-separated flag names and drop the zero spellings, so `FLAG_NONE`,
/// `0`, and reordered flags all compare equal. Only touches `*flags` elements.
fn normalize_flags(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let Some(pos) = lower.find("flags\"") else {
        return line.to_string();
    };
    let Some(gt) = line[pos..].find('>') else {
        return line.to_string();
    };
    let vstart = pos + gt + 1;
    let vend = line[vstart..].find('<').map(|i| vstart + i).unwrap_or(line.len());
    let value = &line[vstart..vend];
    if !value.contains("FLAG_") && !value.contains('|') && value.trim() != "0" {
        return line.to_string();
    }
    let mut parts: Vec<&str> = value
        .split('|')
        .map(str::trim)
        .filter(|p| !p.is_empty() && *p != "FLAG_NONE" && *p != "0")
        .collect();
    parts.sort_unstable();
    format!("{}{}{}", &line[..vstart], parts.join("|"), &line[vend..])
}

/// Canonical text for one object: tokens in order, with pointers replaced by
/// the target's label, ids and comments dropped, and flags normalized.
fn canonical_object(obj: &XmlObject, ids: &HashMap<String, String>) -> String {
    let mut tokens: Vec<String> = Vec::new();
    for raw in &obj.lines {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("<!--") {
            continue;
        }
        let line = normalize_flags(trimmed);
        for tok in line.split(|c: char| c == ' ' || c == '<' || c == '>' || c == '\t') {
            if tok.is_empty() || tok.starts_with("name=\"#") {
                continue;
            }
            let is_ref = tok.len() >= 5
                && tok.starts_with('#')
                && tok[1..].chars().all(|c| c.is_ascii_digit());
            if is_ref {
                match ids.get(tok) {
                    Some(label) => tokens.push(format!("REF[{label}]")),
                    None => tokens.push(format!("DANGLING[{tok}]")),
                }
            } else {
                tokens.push(tok.to_string());
            }
        }
    }
    tokens.join("\u{1f}")
}

/// Multiset of `(class, canonical body)` for every top-level object.
fn semantic_multiset(xml: &str) -> HashMap<String, usize> {
    let objs = top_level_objects(xml);
    let ids: HashMap<String, String> = objs
        .iter()
        .filter(|o| !o.id.is_empty())
        .map(|o| (o.id.clone(), object_label(o)))
        .collect();
    let mut out: HashMap<String, usize> = HashMap::new();
    for obj in &objs {
        let key = format!("{}\u{1e}{}", obj.class, canonical_object(obj, &ids));
        *out.entry(key).or_insert(0) += 1;
    }
    out
}

fn preview(key: &str) -> String {
    key.replace('\u{1f}', " ")
        .replace('\u{1e}', " ")
        .chars()
        .take(300)
        .collect()
}

fn assert_semantically_equal(reference: &str, actual: &str) {
    let want = semantic_multiset(reference);
    let got = semantic_multiset(actual);
    let want_total: usize = want.values().sum();
    let got_total: usize = got.values().sum();

    let mut diffs: Vec<String> = Vec::new();
    for (key, n) in &want {
        let m = got.get(key).copied().unwrap_or(0);
        if m != *n {
            diffs.push(format!(
                "reference has {n}, actual has {m}: {}",
                preview(key)
            ));
        }
    }
    for (key, m) in &got {
        if !want.contains_key(key) {
            diffs.push(format!("actual only ({m}): {}", preview(key)));
        }
    }

    assert!(
        diffs.is_empty() && want_total == got_total,
        "graphs differ (reference {want_total} objects, actual {got_total}); {} mismatched shape(s):\n{}",
        diffs.len(),
        diffs.iter().take(10).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// Reads a file relative to the crate, or returns None when absent.
fn read_sample(rel: &str) -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(_) => {
            eprintln!("skip: {} missing", path.display());
            None
        }
    }
}

/// Reference decompile used by the comparison test.
const HKXCONV_REFERENCE: &str = "../research/behavior_samples/hkxconv/FNIS_NCK30_Behavior.xml";
/// serde-hkx's decompile of the same .hkx (the `OWN - ...` file).
const SERDE_DECOMPILE: &str = "../research/behavior_samples/serde/FNIS_NCK30_Behavior.xml";

/// Our decompiler should agree with hkxconv on the same binary.
#[test]
fn serde_hkx_decompile_matches_hkxconv_reference() {
    let (Some(reference), Some(own)) =
        (read_sample(HKXCONV_REFERENCE), read_sample(SERDE_DECOMPILE))
    else {
        return;
    };
    assert_semantically_equal(&reference, &own);
}

/// Packing the reference XML and decompiling it again must not change meaning.
#[test]
fn pack_then_unpack_matches_hkxconv_reference() {
    let Some(reference) = read_sample(HKXCONV_REFERENCE) else {
        return;
    };
    let bytes = xml_to_hkx_bytes(&reference).unwrap_or_else(|e| panic!("{e}"));
    let roundtrip = hkx_bytes_to_xml(&bytes).unwrap_or_else(|e| panic!("{e}"));
    assert_semantically_equal(&reference, &roundtrip);
}

/// An object nothing points at must be rejected, not silently packed.
#[test]
fn orphan_object_is_rejected() {
    let (xml, _) = inline_xml();
    assert!(
        xml.contains("</hksection>"),
        "generated XML has no </hksection>"
    );
    let orphan = "<hkobject name=\"#9999\" class=\"hkbVariableBindingSet\" signature=\"0x338ad4ff\">\
<hkparam name=\"bindings\" numelements=\"0\"></hkparam></hkobject>\n";
    let broken = xml.replacen("</hksection>", &format!("{orphan}</hksection>"), 1);
    match xml_to_hkx_bytes(&broken) {
        Err(HkxPackError::GraphInvalid(msg)) => {
            assert!(msg.contains("not reachable"), "unexpected message: {msg}");
            assert!(
                msg.contains("#9999"),
                "orphan id missing from message: {msg}"
            );
        }
        other => panic!(
            "expected GraphInvalid for orphan, got {:?}",
            other.map(|b| b.len())
        ),
    }
}
