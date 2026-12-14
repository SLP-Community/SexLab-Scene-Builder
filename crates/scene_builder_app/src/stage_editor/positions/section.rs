use super::super::state::{StageEditorAction, StageEditorState};
use crate::theme::colors;
use crate::theme::sizing;
use crate::widgets::tag_card;
use crate::widgets::common;
use egui::{pos2, vec2, CornerRadius, Rect, Sense, Stroke, StrokeKind};
use scene_builder_core::behavior_gen::hkx::index::HkxIndex;

pub(crate) fn render_positions_section(
    ui: &mut egui::Ui,
    state: &mut StageEditorState,
    custom_pos_tags: &mut Vec<String>,
    hkx_index: &HkxIndex,
) -> Option<StageEditorAction> {
    tabbed_positions(ui, state, |ui, state, tab| {
        // Ensure we have a tag card state for this tab.
        while state.position_tag_states.len() < state.draft.positions.len() {
            state
                .position_tag_states
                .push(tag_card::TagCardState::default());
        }
        let pos = &mut state.draft.positions[tab];
        let info = &state.positions_info[tab];
        let mut custom_changed = false;
        let pick_request = super::form::render_position_form(
            ui,
            pos,
            info,
            tab,
            custom_pos_tags,
            &mut state.position_tag_states[tab],
            &mut custom_changed,
            hkx_index,
        );
        if custom_changed {
            state.custom_pos_tags_changed = true;
        }
        pick_request
    })
}

/// Browser-style "Position N" tab strip plus the framed content under it. `body` draws the
/// content for the active tab. The active tab lives in `state.active_tab`, so every tab strip
/// built with this (the Positions card and the SLAL Compatibility one) stays in step.
pub(crate) fn tabbed_positions<R>(
    ui: &mut egui::Ui,
    state: &mut StageEditorState,
    body: impl FnOnce(&mut egui::Ui, &mut StageEditorState, usize) -> R,
) -> R {
    common::assert_fill_width(ui);
    state.sync_lengths();
    let is_dark = ui.visuals().dark_mode;
    let n = state.draft.positions.len();

    // Browser-style tabs: the active tab is open at the bottom and merges into the content
    // frame below it; inactive tabs sit slightly lower and dimmed.
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let panel_bg = ui.visuals().panel_fill;
        let line = ui.visuals().widgets.noninteractive.bg_stroke.color;
        let accent = colors::accent(is_dark);
        let r = sizing::POS_TAB_CONTENT_RADIUS as u8;
        let tab_radius = CornerRadius {
            nw: r,
            ne: r,
            sw: 0,
            se: 0,
        };

        let mut select_tab: Option<usize> = None;
        let mut active_rect: Option<Rect> = None;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = sizing::POS_TAB_GAP;
            for i in 0..n {
                let active = state.active_tab == i;
                let font = egui::TextStyle::Button.resolve(ui.style());
                let text_col = if active {
                    ui.visuals().strong_text_color()
                } else {
                    ui.visuals().weak_text_color()
                };
                let galley =
                    ui.painter()
                        .layout_no_wrap(format!("Position {}", i + 1), font, text_col);
                let w = galley.size().x + 2.0 * sizing::POS_TAB_PAD_X;
                let (rect, resp) =
                    ui.allocate_exact_size(vec2(w, sizing::POS_TAB_H), Sense::click());

                let drop = if active {
                    0.0
                } else {
                    sizing::POS_TAB_INACTIVE_DROP
                };
                // +1 so the tab's bottom edge overlaps the content frame's top border row.
                let body = Rect::from_min_max(
                    pos2(rect.left(), rect.top() + drop),
                    pos2(rect.right(), rect.bottom() + 1.0),
                );
                let fill = if active {
                    panel_bg
                } else if resp.hovered() {
                    ui.visuals().widgets.hovered.weak_bg_fill
                } else {
                    ui.visuals().widgets.inactive.weak_bg_fill
                };
                let stroke_col = if active { accent } else { line };
                ui.painter().rect(
                    body,
                    tab_radius,
                    fill,
                    Stroke::new(1.0_f32, stroke_col),
                    StrokeKind::Inside,
                );
                if active {
                    active_rect = Some(body);
                }

                let cy = rect.top() + drop + (sizing::POS_TAB_H - drop) * 0.5;
                ui.painter().galley(
                    pos2(
                        rect.left() + sizing::POS_TAB_PAD_X,
                        cy - galley.size().y * 0.5,
                    ),
                    galley,
                    text_col,
                );

                if resp.clicked() {
                    select_tab = Some(i);
                }
            }
        });
        if let Some(i) = select_tab {
            state.active_tab = i;
            active_rect = None; // repaint next frame with the new active tab
        }
        state.sync_lengths();
        let tab = state
            .active_tab
            .min(state.draft.positions.len().saturating_sub(1));
        state.active_tab = tab;

        let content_radius = CornerRadius {
            nw: 0,
            ne: sizing::POS_TAB_CONTENT_RADIUS as u8,
            sw: sizing::POS_TAB_CONTENT_RADIUS as u8,
            se: sizing::POS_TAB_CONTENT_RADIUS as u8,
        };
        let out = egui::Frame::new()
            .fill(egui::Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0_f32, line)) // neutral border; the blue accent stays on the active tab only
            .corner_radius(content_radius)
            .inner_margin(egui::Margin::same(sizing::POS_TAB_CONTENT_MARGIN))
            .show(ui, |ui| {
                common::assert_fill_width(ui);
                body(ui, state, tab)
            });

        // Open the content frame's top border under the active tab.
        if let Some(a) = active_rect {
            let top = out.response.rect.top();
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(a.left() + 1.0, top), pos2(a.right() - 1.0, top + 1.0)),
                0.0,
                panel_bg,
            );
        }
        out.inner
    })
    .inner
}
