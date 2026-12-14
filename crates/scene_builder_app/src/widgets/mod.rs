//! Reusable egui widgets, independent of any one window.
//!
//! - [`common`] — layout helpers, inputs, info buttons.
//! - [`chips`] — pill selectables and the sex/state flag groups built on them.
//! - [`tag_card`] — the tag editor card.
//! - [`hkx_field`] — `.hkx` filename field with autocomplete.
//! - [`icons`], [`panel_collapse`] — vector-painted icons and panel collapse rails.
//! - [`toasts`], [`progress_track`] — notifications and background-job progress.

pub mod chips;
pub mod common;
pub mod hkx_field;
pub mod icons;
pub mod panel_collapse;
pub mod progress_track;
pub mod tag_card;
pub mod toasts;
