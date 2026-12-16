use scene_builder_core::definitions::Stripping;

use crate::theme::sizing;
use crate::widgets::chips::chip;

/// Default / Everything / Nothing / Custom.
/// Custom activates the Helmet / Gloves / Boots sub-checkboxes.
pub(crate) fn stripping_ui(ui: &mut egui::Ui, s: &mut Stripping) {
    let is_custom = !s.default && !s.everything && !s.nothing;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing =
            egui::vec2(sizing::FURN_CHIP_SPACING.0, sizing::FORM_ROW_GAP);
        if chip::circle_chip(ui, s.default, "Default", true).clicked() {
            s.default = true;
            s.everything = false;
            s.nothing = false;
            s.helmet = false;
            s.gloves = false;
            s.boots = false;
        }
        if chip::circle_chip(ui, s.everything, "Everything", true).clicked() {
            s.everything = true;
            s.default = false;
            s.nothing = false;
            s.helmet = false;
            s.gloves = false;
            s.boots = false;
        }
        if chip::circle_chip(ui, s.nothing, "Nothing", true).clicked() {
            s.nothing = true;
            s.default = false;
            s.everything = false;
            s.helmet = false;
            s.gloves = false;
            s.boots = false;
        }
        if chip::circle_chip(ui, is_custom, "Custom", true).clicked() {
            s.default = false;
            s.everything = false;
            s.nothing = false;
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing =
            egui::vec2(sizing::FURN_CHIP_SPACING.0, sizing::FORM_ROW_GAP);
        if chip::circle_chip(ui, s.helmet, "Helmet", is_custom).clicked() && is_custom {
            s.helmet = !s.helmet;
        }
        if chip::circle_chip(ui, s.gloves, "Gloves", is_custom).clicked() && is_custom {
            s.gloves = !s.gloves;
        }
        if chip::circle_chip(ui, s.boots, "Boots", is_custom).clicked() && is_custom {
            s.boots = !s.boots;
        }
    });
}
