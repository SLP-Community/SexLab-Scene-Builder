//! The stage editor: name/update/cancel, local undo/redo, the Position stepper,
//! Navigation/Fixed-Duration/Sound, Stage Tags, and per-position fields.
//!
//! Split into focused submodules rather than one large file:
//! - [`form`] — top-level form orchestrator.
//! - [`state`] — `StageEditorState`, `StageEditorAction`, undo/redo behavior.
//! - [`validation`] — update-time validation.
//! - [`header`] — name/update/cancel row, undo/redo buttons, Position stepper,
//!   Navigation/Fixed-Duration/Sound column.
//! - [`tags_section`] — the Stage Tags card.
//! - [`positions`] — the Positions card: tab bar plus the per-position form.
//! - [`preview`] — the collapsible HKX animation preview docked to the right of the form
//!   (including the `.hkx` decoding it needs, under `preview::hkx`).
//! - [`viewport`] — child viewport creation, bridge, and close handling.

pub mod form;
pub mod header;
pub mod positions;
pub mod preview;
pub mod state;
pub mod tags_section;
pub mod validation;
pub mod viewport;
