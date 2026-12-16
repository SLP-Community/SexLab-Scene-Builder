//! The application shell: the app struct and the app-wide logic around it.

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
