//! Everything about a project file: the [`package`] data model, loading/saving and
//! export ([`io`]), legacy SLAL import/export ([`slal`]), and FNIS AnimList text files
//! ([`fnis`]).

pub mod constants;
pub mod fnis;
pub mod io;
pub mod package;
pub mod slal;

pub use constants::VERSION;
pub use io::{EnrichSummary, ExportKind, dir_nonempty};
