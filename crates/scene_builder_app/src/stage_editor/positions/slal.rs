//! SLAL Compatibility section: everything that only matters when exporting to SLAL, kept out of
//! the main Positions card.
//!
//! Holds the stage-level Sound row at the top, then a "Positions" card with the same tab strip as the main Positions card (they share
//! `state.active_tab`) and the SLAL-only variables of the selected position.

use scene_builder_core::project::package::scene::position::Position;

use super::super::header;
use super::super::state::StageEditorState;
use super::form::section_box;
use super::section::tabbed_positions;
use crate::theme::sizing;
use crate::widgets::chips::chip;
use crate::widgets::common;

/// Body of the collapsible "SLAL Compatibility" card.
pub(crate) fn render_slal_section(ui: &mut egui::Ui, state: &mut StageEditorState) {
    // Stage-level SLAL setting first, in the left half so it lines up with the grid below.
    common::columns_with_gap(ui, sizing::COL_PAIR_GAP, |cols| {
        header::sound_row(&mut cols[0], state)
    });
    ui.add_space(sizing::FORM_CARD_GAP);

    section_box(ui, "Positions", Some(POSITIONS_INFO), false, None, |ui| {
        tabbed_positions(ui, state, |ui, state, tab| {
            let pos = &mut state.draft.positions[tab];
            slal_position_form(ui, pos, tab);
        });
    });
}

const POSITIONS_INFO: &str = "Variables that only SLAL understands, set per position. Pick the \
position with the tabs, same as in the Positions card above.";

/// Two aligned rows of two columns:
///   row 1: Event Name | Add Cum
///   row 2: SOS Angle slider | Open Mouth / Strap-on / Silent toggles
fn slal_position_form(ui: &mut egui::Ui, pos: &mut Position, tab: usize) {
    common::assert_fill_width(ui);
    ui.spacing_mut().item_spacing.y = sizing::FORM_ROW_GAP;

    // Label columns hug their text (no fixed-width gap before the field); the left column uses the
    // wider of its two labels so Event Name and SOS Angle fields still line up.
    let left_w = label_width(ui, &["Event Name", "SOS Angle"]);
    let right_w = label_width(ui, &["Add Cum"]);

    // ---------------------------------- Row 1 ----------------------------------
    common::columns_with_gap(ui, sizing::COL_PAIR_GAP, |cols| {
        // Event Name
        cols[0].horizontal(|ui| {
            slal_label(
                ui,
                left_w,
                "Event Name",
                "Only used for SLAL export/import. If every position in \
                 the scene has a unique Event Name, SLAL export uses these as the stage ids \
                 instead of the .hkx filename; leave it blank otherwise. Not read by the native \
                 SLSB/FNIS writer or the behavior generator.",
            );
            common::styled_input(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut pos.event_name)
                        .hint_text(common::hint_text(ui, "e.g. MyPack_Vaginal_A1"))
                        .margin(egui::Margin::symmetric(
                            sizing::TEXT_EDIT_MARGIN_X,
                            sizing::TEXT_EDIT_MARGIN_Y,
                        ))
                        .desired_width(ui.available_width()),
                );
            });
        });
        // Add Cum
        cols[1].horizontal(|ui| {
            slal_label(
                ui,
                right_w,
                "Add Cum",
                "Which acts this position should be treated as having \
                 received cum from, for packs that infer this from tags on \
                 import/export.",
            );
            const ADD_CUM_OPTIONS: [(i32, &str); 8] = [
                (0, "None"),
                (1, "Vaginal"),
                (2, "Oral"),
                (4, "Anal"),
                (3, "VaginalOral"),
                (5, "VaginalAnal"),
                (6, "OralAnal"),
                (7, "VaginalOralAnal"),
            ];
            let current_label = ADD_CUM_OPTIONS
                .iter()
                .find(|(v, _)| *v == pos.add_cum)
                .map(|(_, l)| *l)
                .unwrap_or("None");
            egui::ComboBox::from_id_salt(("add_cum", tab))
                .width(ui.available_width())
                .selected_text(current_label)
                .show_ui(ui, |ui| {
                    for (value, label) in ADD_CUM_OPTIONS {
                        ui.selectable_value(&mut pos.add_cum, value, label);
                    }
                });
        });
    });

    // ---------------------------------- Row 2 ----------------------------------
    common::columns_with_gap(ui, sizing::COL_PAIR_GAP, |cols| {
        // SOS Angle (same slider style as the offsets)
        cols[0].horizontal(|ui| {
            slal_label(
                ui,
                left_w,
                "SOS Angle",
                "Schlong (SOS) angle for this position, from -9 to 9.",
            );
            // Value is a single digit (-9..9): reserve a narrow number box; the rail fills the rest.
            let reserve = sizing::SOS_VALUE_BOX_W + ui.spacing().item_spacing.x;
            ui.spacing_mut().slider_width =
                (ui.available_width() - reserve).max(sizing::FURN_OFFSET_SLIDER_MIN_W);
            let mut schlong: i32 = pos.schlong as i32;
            if common::line_slider(ui, egui::Slider::new(&mut schlong, -9..=9)).changed() {
                pos.schlong = schlong.clamp(-9, 9) as i8;
            }
        });
        // Open Mouth / Strap-on / Silent
        cols[1].horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing =
                egui::vec2(sizing::FURN_FLAGS_ITEM_SPACING.0, sizing::FORM_ROW_GAP);
            if chip::circle_chip(ui, pos.open_mouth, "Open Mouth", true).clicked() {
                pos.open_mouth = !pos.open_mouth;
            }
            if chip::circle_chip(ui, pos.strap_on, "Strap-on", true).clicked() {
                pos.strap_on = !pos.strap_on;
            }
            if chip::circle_chip(ui, pos.silent, "Silent", true).clicked() {
                pos.silent = !pos.silent;
            }
        });
    });
}

/// Width of the widest of `texts` in the body font, rounded up so the label never wraps.
fn label_width(ui: &egui::Ui, texts: &[&str]) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());

    let w = texts
        .iter()
        .map(|t| {
            ui.painter()
                .layout_no_wrap((*t).to_owned(), font.clone(), egui::Color32::WHITE)
                .size()
                .x
        })
        .fold(0.0_f32, f32::max);

    w.ceil() + 1.0
}

/// Label cell of width `w` (from [`label_width`]), vertically centred, with a hover tooltip.
fn slal_label(ui: &mut egui::Ui, w: f32, text: &str, tip: &str) {
    let h = ui.spacing().interact_size.y;
    ui.allocate_ui_with_layout(
        egui::vec2(w, h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(w);
            common::info_label(ui, text, tip);
        },
    );
}
