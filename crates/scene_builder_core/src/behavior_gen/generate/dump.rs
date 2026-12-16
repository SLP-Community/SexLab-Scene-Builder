//! Optional decompiled XML sidecar for generated Behavior.hkx files.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use log::warn;

use super::super::hkx::conv::hkx_bytes_to_xml;

/// When set, every generated `.hkx` also gets a decompiled `.xml` sidecar. Off by default.
static KEEP_BEHAVIOR_XML: AtomicBool = AtomicBool::new(false);

/// Turns the decompiled XML sidecar on or off for every behavior generated afterwards.
pub fn set_keep_behavior_xml(on: bool) {
    KEEP_BEHAVIOR_XML.store(on, Ordering::Relaxed);
}

/// Whether generated behaviors currently get a decompiled XML sidecar.
pub fn keep_behavior_xml() -> bool {
    KEEP_BEHAVIOR_XML.load(Ordering::Relaxed)
}

/// Writes the decompiled sidecar next to `out_hkx` if the sidecar option is on.
pub(super) fn write_sidecar_xml(out_hkx: &Path, bytes: &[u8]) {
    if !keep_behavior_xml() {
        return;
    }
    match hkx_bytes_to_xml(bytes) {
        Ok(xml) => {
            let _ = fs::write(out_hkx.with_extension("xml"), xml);
        }
        Err(e) => warn!("could not write XML sidecar for {}: {e}", out_hkx.display()),
    }
}
