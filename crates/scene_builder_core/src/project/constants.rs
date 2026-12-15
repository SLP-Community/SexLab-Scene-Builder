//! Format constants shared across more than one package submodule.

/// Current package serialization version.
pub const VERSION: u8 = 4;

/// SLSB stores stage timers in milliseconds; SLAL JSON uses seconds.
pub const MS_PER_SECOND: f32 = 1000.0;

/// `.slr` registry folder under the export root.
pub const SLR_REGISTRY_DIR: &str = "SKSE/SexLab/Registry";

/// Project JSON folder under the export root.
pub const SLSB_SOURCE_DIR: &str = "SKSE/SexLab/Registry/Source";

/// SLAL animation JSON folder under the export root.
pub const SLAL_JSON_DIR: &str = "SLAnims/json";

/// SLAL import: how aggressively to add `futa` to human positions (0 = off, 3 = all humans).
pub const FLEXIBILITY_LVL_FUTA: i32 = 2;
