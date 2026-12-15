//! Project files: the [`package`] model, load/save and export ([`io`]), legacy SLAL import/export ([`slal`]),
//! and FNIS AnimList text ([`fnis`]).

pub mod constants;
pub mod fnis;
pub mod io;
pub mod package;
pub mod slal;

pub use constants::VERSION;
pub use io::{EnrichSummary, ExportKind, ExportOptions, ExportReport, dir_nonempty};
