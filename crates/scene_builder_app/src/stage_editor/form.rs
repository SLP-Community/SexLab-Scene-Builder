//! Stage editor form: header, stage, and positions sections.

use egui::Key;
use scene_builder_core::behavior_gen::hkx::index::HkxIndex;

use super::positions::{section, slal};
use super::state::{StageEditorAction, StageEditorState};
use super::{header, tags_section, validation};
use crate::theme::{colors, sizing};
use crate::widgets::{common, hkx_field};

/// Renders the stage editor form. Call inside a `CentralPanel` of the editor's own viewport.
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

    // Ctrl/Cmd+Enter always updates; plain Enter updates unless a multiline has focus.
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
            // Pin the content column to the viewport width: nothing inside may be wider than this.
            let content_w = (body_w - sizing::SE_SCROLLBAR_ALLOWANCE).max(1.0);
            // Pin horizontally only; vertical clipping would cut off scrolled content.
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

                    // // "Stage" section, open by default.
                    let pal = colors::palette(dark);
                    let section_color = pal.text_strong;
                    let card_fill = pal.panel_alt;
                    common::draw_section_card(
                        ui,
                        "Stage",
                        section_color,
                        card_fill,
                        dark,
                        true,
                        |ui| {
                            // Both boxes share one height: the Stage Tags box sets it.
                            let ctx = ui.ctx().clone();
                            let h_id = egui::Id::unique("stage_boxes_h");
                            let (target_h, left_content_h) = ctx
                                .data(|d| d.get_temp::<egui::Vec2>(h_id))
                                .map(|v| (v.x, v.y))
                                .unwrap_or((0.0, 0.0));
                            let mut right_h = target_h;
                            let mut left_h = left_content_h;
                            common::columns_with_gap(ui, sizing::SE_STAGE_COL_GAP, |cols| {
                                left_h = header::stage_fields(
                                    &mut cols[0],
                                    state,
                                    target_h,
                                    left_content_h,
                                );
                                right_h = cols[1]
                                    .scope(|ui| {
                                        tags_section::render_stage_tags(ui, state, custom_tags)
                                    })
                                    .response
                                    .rect
                                    .height();
                            });
                            if (right_h - target_h).abs() > 0.5
                                || (left_h - left_content_h).abs() > 0.5
                            {
                                ctx.data_mut(|d| d.insert_temp(h_id, egui::vec2(right_h, left_h)));
                                ctx.request_repaint();
                            }
                        },
                    );
                    ui.add_space(sizing::SE_SECTION_GAP);
                    common::draw_section_card(
                        ui,
                        "Positions",
                        section_color,
                        card_fill,
                        dark,
                        true,
                        |ui| {
                            pick_request = section::render_positions_section(
                                ui,
                                state,
                                custom_position_tags,
                                hkx_index,
                            );
                        },
                    );

                    // SLAL-only settings are collapsed by default; each new stage starts collapsed.
                    ui.add_space(sizing::SE_SECTION_GAP);
                    ui.push_id(state.draft.id.0.clone(), |ui| {
                        common::draw_section_card(
                            ui,
                            "SLAL Specific",
                            section_color,
                            card_fill,
                            dark,
                            false,
                            |ui| {
                                slal::render_slal_section(ui, state);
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
        && state.is_dirty()
        && (ctrl_enter || (plain_enter && !enter_in_hkx_field))
    {
        action = validation::try_validate(state);
    }

    // Nav text / imported HKX drive the stage name (before the undo snapshot below).
    state.sync_auto_name();

    // Coalesce rapid edits into one undo snapshot, pushed after an idle pause.
    if matches!(action, StageEditorAction::None) {
        if state.draft != prev_draft {
            let now = ui.input(|i| i.time);
            state.record_change_if_idle(prev_draft, now);
        }
    }

    action
}
