use super::positions::form::section_box_filled;
use super::state::StageEditorState;
use crate::theme::{colors, sizing};
use crate::widgets::tag_card;

/// Stage Tags box: outlined like the Position Tags box (heading, "Clear all" at the top right,
/// then the tag picker). Lives in the second column of the Stage section.
pub(crate) fn render_stage_tags(
    ui: &mut egui::Ui,
    state: &mut StageEditorState,
    custom_tags: &mut Vec<String>,
) {
    let has_tags = !state.draft.tags.is_empty();
    let fill = colors::palette(ui.visuals().dark_mode).tag_group.section_inner.wash;
    let clear = section_box_filled(
        ui,
        fill,
        "Stage Tags",
        None,
        false,
        Some((has_tags, "Remove every tag applied to this stage")),
        |ui| {
            let result = egui::ScrollArea::vertical()
                .id_salt("stage_tags_scroll")
                .max_height(sizing::SE_TAGS_MAX_H)
                .min_scrolled_height(sizing::SE_TAGS_MAX_H)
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
        },
    );
    if clear {
        state.draft.tags.clear();
    }
}
