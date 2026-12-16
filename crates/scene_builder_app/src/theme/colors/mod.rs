//! Color tokens and palette access for the theme system.

pub mod dark;
pub mod light;
pub mod structs;

use egui::Color32;

pub use self::structs::Palette;

// Main palette accessor — returns the full [`Palette`] for the given mode.
pub fn palette(dark: bool) -> Palette {
    if dark {
        crate::theme::colors::dark::palette()
    } else {
        crate::theme::colors::light::palette()
    }
}

// Get a single palette field; Prefer [`palette()`] when you need more than one field.
#[inline]
pub fn accent(dark: bool) -> Color32 {
    palette(dark).accent
}
#[inline]
pub fn shell_bg(dark: bool) -> Color32 {
    palette(dark).shell_bg
}
#[inline]
pub fn panel_bg(dark: bool) -> Color32 {
    palette(dark).panel_bg
}
#[inline]
pub fn text_muted(dark: bool) -> Color32 {
    palette(dark).text_muted
}
#[inline]
pub fn border(dark: bool) -> Color32 {
    palette(dark).border
}

// Status colours
pub const STATUS_GREEN: Color32 = Color32::from_rgb(0x52, 0xc4, 0x1a);
pub const STATUS_RED: Color32 = Color32::from_rgb(0xff, 0x4d, 0x4f);
pub const STATUS_YELLOW: Color32 = Color32::from_rgb(0xfa, 0xad, 0x14);

// Scene node colours
pub const GRAPH_NODE_BG: Color32 = Color32::from_rgb(221, 235, 217);
pub const NODE_BORDER: Color32 = Color32::from_rgb(33, 35, 48); // Border of regular stage nodes.
pub const GRAPH_NODE_TEXT: Color32 = Color32::from_rgb(0, 0, 0);
pub const GRAPH_NODE_BG_UNEDITED: Color32 = Color32::from_rgb(240, 202, 207); // Pink-red fill for copied stages the user hasn't edited yet.

// Graph node state colours
pub const EXTRA_DARK_GREEN: Color32 = Color32::from_rgb(17, 175, 17); // Vibrant, medium-dark shade of green
pub const EXTRA_DARK_PURPLE: Color32 = Color32::from_rgb(70, 55, 150); // Dark, muted shade of purple
pub const EXTRA_DEEP_PINK: Color32 = Color32::from_rgb(255, 20, 147); // Deep pink, magenta
pub const EXTRA_PURE_RED: Color32 = Color32::from_rgb(255, 0, 0); // Pure, saturated red
pub const EXTRA_CYAN_BLUE: Color32 = Color32::from_rgb(0, 191, 255); // Deep sky blue, or a bright azure/cyan-blue
pub const ROOT_BORDER: Color32 = Color32::from_rgb(0, 88, 0); // Dark green border for root/start nodes.
pub const END_BORDER: Color32 = Color32::from_rgb(70, 55, 150); // Purple border for end/sink nodes.
pub const BTN_DANGER: Color32 = Color32::from_rgb(0xcf, 0x13, 0x22); // Red for destructive action buttons.
pub const ERROR_LABEL: Color32 = Color32::from_rgb(200, 60, 60); // Error label colour in the stage editor header.
