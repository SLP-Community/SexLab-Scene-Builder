//! Package I/O: SLSB [`export`], the `.slr` [`binary`] registry, and FNIS/SLAnim
//! [`enrich`]ment of a [`Package`](super::package::Package).

pub mod binary;
pub mod enrich;
pub mod export;

pub use enrich::EnrichSummary;
pub use export::{ExportKind, ExportOptions, ExportReport, dir_nonempty};
