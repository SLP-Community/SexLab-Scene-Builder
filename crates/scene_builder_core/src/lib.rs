//! Domain library for SexLab Scene Builder packs.
//!
//! - [`project`] — everything about a project file: the [`project::package`] data model
//!   (scenes, each made of stages and positions) plus [`project::io`] load/save/export,
//!   [`project::slal`] import/export and [`project::fnis`] AnimList generation for it.
//! - [`definitions`] — shared value types and lookup tables used across the model.
//! - [`encode_binary`] — the `.slr` binary encoding trait.
//! - [`behavior_gen`] — clean-room Behavior.hkx generation.

pub mod behavior_gen;
pub mod definitions;
pub mod encode_binary;
pub mod progress;
pub mod project;

pub use progress::{NullProgress, Progress};
