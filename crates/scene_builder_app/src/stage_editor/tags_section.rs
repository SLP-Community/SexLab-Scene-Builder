use egui::{Color32, RichText, Stroke};

use crate::config::constants;
use crate::theme::sizing;
use crate::widgets::tag_card;

use super::state::StageEditorState;

/// Stage Tags card: title row with a "Clear all" button at the top right (same as the Scene
/// Tags panel), then the tag picker. Not collapsible, so there is no indent rule on the left.
pub(crate) fn render_stage_tags_card(
    ui: &mut egui::Ui,
    state: &mut StageEditorState,
    custom_tags: &mut Vec<String>,
    accent: Color32,
    fill: Color32,
) {
    let dark = ui.visuals().dark_mode;
    let w = ui.available_width().max(1.0);
    let stroke = Stroke::new(
        1.0_f32,
        accent.gamma_multiply(if dark {
            constants::SECTION_CARD_GAMMA_DARK
        } else {
            constants::SECTION_CARD_GAMMA_LIGHT
        }),
    );
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(sizing::SECTION_CARD_RADIUS)
        .inner_margin(egui::Margin::same(sizing::SECTION_CARD_MARGIN))
        .show(ui, |ui| {
            let inner_w = (w - sizing::SECTION_CARD_CONTENT_DEDUCT).max(1.0);
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Stage Tags").strong().color(accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let has_tags = !state.draft.tags.is_empty();
                    let btn = ui.add_enabled(
                        has_tags,
                        egui::Button::new(RichText::new("Clear all").small()).small(),
                    );
                    if btn
                        .on_hover_text("Remove every tag applied to this stage")
                        .clicked()
                    {
                        state.draft.tags.clear();
                    }
                });
            });
            ui.add_space(4.0);

            let result = egui::ScrollArea::vertical()
                .id_salt("stage_tags_scroll")
                .max_height(sizing::SE_TAGS_MAX_H)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    tag_card::render_scene_tags_card(
                        ui,
                        "stage_tags",
                        &mut state.tag_state,
                        &mut state.draft.tags,
                        custom_tags,
                        &state.scene_tags,
                    )
                })
                .inner;
            if result.custom_changed {
                state.custom_tags_changed = true;
            }
            if let Some(tag) = result.blocked {
                state.error = Some(format!(
                    "\"{tag}\" is already used as a scene tag, so it can't also be a stage tag."
                ));
            }
        });
}
