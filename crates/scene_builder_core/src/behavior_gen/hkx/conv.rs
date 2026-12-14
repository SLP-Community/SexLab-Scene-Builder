//! Havok XML <-> HKX conversion, in memory and on disk.

use havok_serde::HavokClass;
use serde_hkx::bytes::serde::hkx_header::HkxHeader;
use serde_hkx::HavokSort as _;
use serde_hkx_features::ClassMap;
use std::{collections::HashSet, fs, io, path::Path};

use super::super::error::{HkxFileError, HkxPackError};

/// Parses Havok XML into a class map. Pointer checks are in [`check_no_dangling_pointers`].
fn parse_xml(xml: &str) -> Result<ClassMap<'_>, HkxPackError> {
    serde_hkx::from_str(xml).map_err(|e| HkxPackError::Parse(e.to_string()))
}

/// Every non-null dependency pointer must resolve to an object in the map.
/// The checked sort does not catch this case.
fn check_no_dangling_pointers(classes: &ClassMap<'_>) -> Result<(), HkxPackError> {
    for (key, class) in classes {
        for dep in class.deps_indexes() {
            if dep != 0 && !classes.contains_key(&dep) {
                return Err(HkxPackError::GraphInvalid(format!(
                    "object #{key} ({}) points at #{dep}, which does not exist",
                    class.name()
                )));
            }
        }
    }
    Ok(())
}

/// Every object must be reachable from `hkRootLevelContainer`. Unreachable objects would still be written.
/// With no root container this returns `Ok`; the checked sort reports that.
fn check_no_orphans(classes: &ClassMap<'_>) -> Result<(), HkxPackError> {
    let Some(root) = classes
        .iter()
        .find(|(_, class)| class.name() == "hkRootLevelContainer")
        .map(|(key, _)| *key)
    else {
        return Ok(());
    };

    let mut reached = HashSet::new();
    let mut stack = vec![root];
    while let Some(key) = stack.pop() {
        if !reached.insert(key) {
            continue;
        }
        if let Some(class) = classes.get(&key) {
            for dep in class.deps_indexes() {
                if dep != 0 && classes.contains_key(&dep) {
                    stack.push(dep);
                }
            }
        }
    }

    let mut orphans: Vec<usize> = classes
        .keys()
        .copied()
        .filter(|key| !reached.contains(key))
        .collect();
    if orphans.is_empty() {
        return Ok(());
    }
    orphans.sort_unstable();

    let shown: Vec<String> = orphans
        .iter()
        .take(10)
        .map(|key| format!("#{key} ({})", classes[key].name()))
        .collect();
    let more = if orphans.len() > 10 { ", ..." } else { "" };
    Err(HkxPackError::GraphInvalid(format!(
        "{} object(s) not reachable from hkRootLevelContainer: {}{more}",
        orphans.len(),
        shown.join(", ")
    )))
}

/// Converts Havok XML to SSE (amd64) HKX bytes, running graph checks first.
pub fn xml_to_hkx_bytes(xml: &str) -> Result<Vec<u8>, HkxPackError> {
    let mut classes = parse_xml(xml)?;
    check_no_dangling_pointers(&classes)?;
    check_no_orphans(&classes)?;
    classes
        .checked_sort_for_bytes()
        .map_err(|e| HkxPackError::GraphInvalid(e.to_string()))?;
    serde_hkx::to_bytes(&classes, &HkxHeader::new_skyrim_se())
        .map_err(|e| HkxPackError::Serialize(e.to_string()))
}

/// Unpack HKX bytes (SE or LE) into Havok XML text.
pub fn hkx_bytes_to_xml(bytes: &[u8]) -> Result<String, HkxPackError> {
    let mut classes: ClassMap<'_> =
        serde_hkx::from_bytes(bytes).map_err(|e| HkxPackError::Unpack(e.to_string()))?;
    let top_ptr = classes
        .sort_for_xml()
        .map_err(|e| HkxPackError::Unpack(e.to_string()))?;
    serde_hkx::to_string(&classes, top_ptr).map_err(|e| HkxPackError::Unpack(e.to_string()))
}

/// Write `bytes` to `out` via a sibling temp file + rename, so a failed write
/// never truncates an existing file.
pub(crate) fn write_atomic(out: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let mut tmp_name = out.as_os_str().to_owned();
    tmp_name.push(".slsb-tmp");
    let tmp = std::path::PathBuf::from(tmp_name);
    if let Err(e) = fs::write(&tmp, bytes).and_then(|_| fs::rename(&tmp, out)) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

/// Convert a Havok XML file to an SSE `.hkx` file.
pub fn xml_file_to_hkx(in_xml: &Path, out_hkx: &Path) -> Result<(), HkxFileError> {
    let xml = fs::read_to_string(in_xml)?;
    let bytes = xml_to_hkx_bytes(&xml)?;
    write_atomic(out_hkx, &bytes)?;
    Ok(())
}

/// Convert an `.hkx` file (SE or LE) to Havok XML.
pub fn hkx_file_to_xml(in_hkx: &Path, out_xml: &Path) -> Result<(), HkxFileError> {
    let bytes = fs::read(in_hkx)?;
    let xml = hkx_bytes_to_xml(&bytes)?;
    write_atomic(out_xml, xml.as_bytes())?;
    Ok(())
}
