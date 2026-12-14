//! Optional decompiled XML sidecar for generated Behavior.hkx files.

use std::fs;
use std::path::Path;

use log::warn;

use super::super::hkx::conv::hkx_bytes_to_xml;

/// When `true`, every generated `.hkx` also gets a decompiled `.xml` sidecar.
const KEEP_BEHAVIOR_XML: bool = false;

/// Writes the decompiled sidecar next to `out_hkx` if `KEEP_BEHAVIOR_XML` is set.
pub(super) fn write_sidecar_xml(out_hkx: &Path, bytes: &[u8]) {
    if !KEEP_BEHAVIOR_XML {
        return;
    }
    match hkx_bytes_to_xml(bytes) {
        Ok(xml) => {
            let _ = fs::write(out_hkx.with_extension("xml"), xml);
        }
        Err(e) => warn!("could not write XML sidecar for {}: {e}", out_hkx.display()),
    }
}
