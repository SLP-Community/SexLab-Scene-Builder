//! The stage graph canvas.
//!
//! - [`structs`], [`view`] — `GraphView` state/actions and its view helpers.
//! - [`canvas`] — the canvas itself: input, background grid, linking cursor.
//! - [`nodes`] — node cards: layout, drawing, header buttons, status icons.
//! - [`links`] — edges between nodes and the per-link "Insert Stage" buttons.
//! - [`toolbar`] — the floating dock (undo/redo, arrange, zoom ...).

pub mod canvas;
pub mod links;
pub mod nodes;
pub mod structs;
pub mod toolbar;
pub mod view;
