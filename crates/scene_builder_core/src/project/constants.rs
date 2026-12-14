//! Format constants shared across more than one package submodule.

/// Current package serialization version.
pub const VERSION: u8 = 4;

/// SLSB stores fixed-length stage timers in milliseconds; SLAL JSON uses seconds.
pub const MS_PER_SECOND: f32 = 1000.0;

/// `.slr` registry folder under the export root.
pub const SLR_REGISTRY_DIR: &str = "SKSE/SexLab/Registry";

/// SLAL animation JSON folder under the export root.
pub const SLAL_JSON_DIR: &str = "SLAnims/json";

/// How aggressively SLAL import adds `futa` to a human position's allowed sexes.
/// Tiers are cumulative; scenes tagged `futa` are never touched.
/// - `0`: off.
/// - `1`: creature scenes whose only human actors are male (no human female).
/// - `2`: plus Human positions that carry `strap_on` in the SLAL source.
/// - `3`: plus every Human position.
pub const FLEXIBILITY_LVL_FUTA: i32 = 2;
