//! The stage editor: name/update/cancel, local undo/redo, the Position stepper,
//! Navigation/Fixed-Duration/Sound, Stage Tags, and per-position fields.
//!
//! Split into focused submodules rather than one large file:
//! - [`editor_form`] — top-level form orchestrator.
//! - [`state`] — `StageEditorState`, `StageEditorAction`, undo/redo behavior.
//! - [`validation`] — update-time validation.
//! - [`header`] — name/update/cancel row, undo/redo buttons, Position stepper,
//!   Navigation/Fixed-Duration/Sound column.
//! - [`hkx_preview`] — decodes `.hkx` skeletons/clips to joint positions for [`preview`];
//!   no rendering lives here, only [`preview`] uses it.
//! - [`tags_section`] — the Stage Tags card.
//! - [`positions`] — the Positions card: tab bar plus the per-position form.
//! - [`preview`] — the collapsible HKX animation preview docked to the right of the form.
//! - [`viewport`] — child viewport creation, bridge, and close handling.

pub mod editor_form;
pub mod editor_states;
pub mod header;
pub mod hkx_preview;
pub mod positions;
pub mod preview;
pub mod stage_tag_card;
pub mod validation;
pub mod viewport;
