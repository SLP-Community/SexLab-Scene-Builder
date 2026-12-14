//! FNIS/Pandora `AnimList` text files, split by direction: [`parse`] reads one in,
//! [`write`] generates and flushes one out.

pub mod parse;
pub mod write;

pub use parse::*;
pub use write::*;
