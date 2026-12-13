//! Stage editor form: header, tags, and positions sections.

use egui::Key;

use crate::ui_base::sizing;
use crate::ui_element::{hkx_field, widgets};

use super::editor_states::{StageEditorAction, StageEditorState};
use super::header;
use super::positions::{positions_section, slal_section};
use super::stage_tag_card;
use super::validation;
use scene_builder_core::behavior_gen::hkx_index::HkxIndex;

/// Render the stage editor form content. Call this inside a `CentralPanel` of the
/// stage editor viewport — do NOT wrap in `egui::Window` (the editor now runs in
/// its own OS-level viewport so it can be dragged outside the main window).
pub(crate) fn editor_form(
    ui: &mut egui::Ui,
    state: &mut StageEditorState,
    custom_tags: &mut Vec<String>,
    custom_position_tags: &mut Vec<String>,
    hkx_index: &HkxIndex,
) -> StageEditorAction {
    let mut action = StageEditorAction::None;
    let mut pick_request: Option<StageEditorAction> = None;
    let prev_draft = state.draft.clone();

    if ui.input(|i| i.key_pressed(Key::Escape)) {
        return StageEditorAction::Cancel;
    }

    // Ctrl/Cmd+Enter always saves; plain Enter saves unless a multiline has focus.
    let ctrl_enter =
        ui.input(|i| i.key_pressed(Key::Enter) && (i.modifiers.command || i.modifiers.ctrl));
    let plain_enter = ui.input(|i| {
        i.key_pressed(Key::Enter)
            && !i.modifiers.shift
            && !i.modifiers.command
            && !i.modifiers.ctrl
            && !i.modifiers.alt
    });

    let header_action = header::header_row(ui, state);
    if header_action != StageEditorAction::None {
        action = header_action;
    }

    ui.separator();

    let body_w = ui.available_width().max(1.0);
    egui::ScrollArea::vertical()
        .id_salt("stage_editor_scroll")
        .auto_shrink([false, false])
        .hscroll(false)
        .max_width(body_w)
        .show(ui, |ui| {
            // Hard-pin the content column to the known-good viewport width. Whatever the
            // scroll area reports as "available", nothing inside may be wider than this.
            let content_w = (body_w - sizing::SE_SCROLLBAR_ALLOWANCE).max(1.0);
            // Pin horizontally only. (egui 0.31 gives the scroll content a max_rect one viewport
            // tall; clipping to it vertically cuts off everything beyond that once scrolled.)
            let mut clip = ui.clip_rect();
            clip.min.x = clip.min.x.max(ui.max_rect().min.x);
            clip.max.x = clip.max.x.min(ui.max_rect().max.x);
            ui.set_clip_rect(clip);
            ui.allocate_ui_with_layout(
                egui::vec2(content_w, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(content_w);
                    ui.set_max_width(content_w);
                    let dark = ui.visuals().dark_mode;

                    // Navigation Text and Fixed Length share one row; Stage Tags is a full-width
                    // card under it.
                    header::stage_fields(ui, state);
                    ui.add_space(sizing::SE_SECTION_GAP);
                    let accent = ui.visuals().text_color();
                    stage_tag_card::render_stage_tags_card(
                        ui,
                        state,
                        custom_tags,
                        accent,
                        egui::Color32::TRANSPARENT,
                    );
                    ui.add_space(sizing::SE_SECTION_GAP);
                    let pos_accent = ui.visuals().text_color();
                    widgets::draw_section_card(
                        ui,
                        "Positions",
                        pos_accent,
                        egui::Color32::TRANSPARENT,
                        dark,
                        true,
                        |ui| {
                            pick_request = positions_section::render_positions_section(
                                ui,
                                state,
                                custom_position_tags,
                                hkx_index,
                            );
                        },
                    );

                    // SLAL-only settings live at the bottom, collapsed until asked for. The stage id
                    // is mixed into the collapse state so every newly opened stage starts collapsed.
                    ui.add_space(sizing::SE_SECTION_GAP);
                    ui.push_id(state.draft.id.0.clone(), |ui| {
                        widgets::draw_section_card(
                            ui,
                            "SLAL Specific",
                            pos_accent,
                            egui::Color32::TRANSPARENT,
                            dark,
                            false,
                            |ui| {
                                slal_section::render_slal_section(ui, state);
                            },
                        );
                    });
                },
            );
        });

    if matches!(action, StageEditorAction::None) {
        if let Some(req) = pick_request {
            action = req;
        }
    }

    // Enter inside an HKX field only confirms that field's name.
    let enter_in_hkx_field = hkx_field::enter_pressed_in_field(ui.ctx());
    if matches!(action, StageEditorAction::None)
        && (ctrl_enter || (plain_enter && !enter_in_hkx_field))
    {
        action = validation::try_validate_and_save(state);
    }

    // Nav text / imported HKX drive the stage name (before the undo snapshot below).
    state.sync_auto_name();

    // Local undo/redo: coalesce a burst of rapid edits (typing, dragging a value)
    // into a single snapshot rather than pushing on every keystroke/tick, by only
    // pushing a new "before" snapshot once enough idle time has passed since the
    // last recorded change.
    if matches!(action, StageEditorAction::None) {
        let changed =
            serde_json::to_string(&state.draft).ok() != serde_json::to_string(&prev_draft).ok();
        if changed {
            let now = ui.input(|i| i.time);
            state.record_change_if_idle(prev_draft, now);
        }
    }

    action
}
