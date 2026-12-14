//! The application shell: `SceneBuilderApp` ([`state`]) and everything that acts on it
//! as a whole, rather than on one window.
//!
//! - [`state`] — the app struct, its dialogs/pending-action enums, construction.
//! - [`update`] — the per-frame `eframe::App` loop.
//! - [`menu_bar`], [`modals`] — top bar and popup dialogs.
//! - [`file_dialogs`] — spawning native open/save/export pickers.
//! - [`project_io`] — save, export, SLAL import, FNIS enrich, and polling their jobs.
//! - [`scene_ops`] — scene/stage create, clone, delete.
//! - [`history`] — undo/redo for the top bar.
//! - [`hkx_roots`] — folders searched for animation `.hkx` files.

pub mod state;

mod file_dialogs;
pub(crate) mod history;
mod hkx_roots;
mod menu_bar;
mod modals;
mod project_io;
mod scene_ops;
mod update;

#[cfg(windows)]
pub mod console_win;
