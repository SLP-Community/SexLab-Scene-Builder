//! Havok XML generation for FNIS behavior graphs.

mod data;
mod ids;
mod primitives;
mod states;
mod transitions;
mod write_sequence;
mod write_simple;

pub use write_sequence::build_sequence_behavior_xml;
pub use write_simple::build_behavior_xml;
