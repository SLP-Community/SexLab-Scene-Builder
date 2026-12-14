//! HKX animation preview: a collapsible panel docked to the right of the stage editor
//! window (collapsed by default) that plays the animations of the stage being edited on
//! the human skeleton (stick figures, orbit camera).
//! Every actor of the stage is drawn; the one whose tab is open is highlighted.
//!
//! - [`snapshot`] — what the stage editor tells us (events per position, active tab).
//! - [`state`] — actors, skeleton phase, playback and camera state.
//! - [`loader`] — background loading and syncing with the editor / file index.
//! - [`dialogs`] — the skeleton dialog.
//! - [`app_glue`] — `SceneBuilderApp` methods (open, persist prefs).
//! - [`repaint`] — a repaint helper for background threads.
//! - [`view`] — camera, drawing, playback controls and the panel itself.
//! - [`hkx`] — no rendering: decodes `.hkx` skeletons/clips into joint positions.

pub mod app_glue;
pub mod dialogs;
pub mod hkx;
pub mod loader;
pub mod repaint;
pub mod snapshot;
pub mod state;
pub mod view;
