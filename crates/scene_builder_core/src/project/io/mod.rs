//! Package I/O: SLSB [`export`], the `.slr` [`binary`] registry, YAML [`offset_yml`] import, and
//! FNIS/SLAnim [`enrich`]ment of a [`Package`](super::package::Package).

pub mod binary;
pub mod enrich;
pub mod export;
pub mod offset_yml;

pub use enrich::EnrichSummary;
pub use export::{ExportKind, dir_nonempty};
