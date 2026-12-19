//! "Insert Stage" "+" buttons drawn on the graph canvas, one at the middle of every link.
//! Start and sink nodes get no extra buttons of their own.

use egui::{Color32, Pos2, Stroke, Vec2};
use scene_builder_core::definitions::NanoID;

use super::super::structs::GraphAction;
use super::edges::polyline_point_at;
use crate::theme::colors;

/// Button radius in screen px at 100% zoom.
const BTN_RADIUS: f32 = 9.0;

/// One "+" button: where it sits on screen and what clicking it does.
pub(crate) struct AddStageButton {
    pub center: Pos2,
    pub radius: f32,
    pub action: GraphAction,
}

impl AddStageButton {
    pub(crate) fn contains(&self, p: Pos2) -> bool {
        self.center.distance(p) <= self.radius + 1.5
    }
}

/// Work out one button per link, at the middle of its drawn path (screen space).
/// `edge_paths` are the links as drawn this frame: (source, destination, screen path).
pub(crate) fn compute_add_stage_buttons(
    zoom: f32,
    rect: egui::Rect,
    edge_paths: &[(NanoID, NanoID, Vec<Pos2>)],
) -> Vec<AddStageButton> {
    let radius = BTN_RADIUS * zoom.clamp(0.7, 1.3);
    let mut out: Vec<AddStageButton> = Vec::new();
    for (from, to, path) in edge_paths {
        // Two-way links are drawn on top of each other: nudge each button toward its own
        // source so the pair doesn't stack on the same spot.
        let two_way = edge_paths.iter().any(|(f, t, _)| f == to && t == from);
        let t = if two_way { 0.38 } else { 0.5 };
        let Some(center) = polyline_point_at(path, t) else {
            continue;
        };
        out.push(AddStageButton {
            center,
            radius,
            action: GraphAction::InsertStage {
                from: from.clone(),
                via: to.clone(),
            },
        });
    }
    out.retain(|b| rect.expand(b.radius).contains(b.center));
    out
}

/// Draw the buttons: muted until hovered, then highlighted with an "Insert Stage" tooltip.
pub(crate) fn draw_add_stage_buttons(
    ui: &egui::Ui,
    painter: &egui::Painter,
    palette: &colors::Palette,
    buttons: &[AddStageButton],
    hovered: Option<usize>,
) {
    for (i, b) in buttons.iter().enumerate() {
        let is_hot = hovered == Some(i);
        let (fill, ring, plus) = if is_hot {
            (palette.accent, palette.accent, Color32::WHITE)
        } else {
            (
                palette.graph.bg,
                palette.text_muted.gamma_multiply(0.55),
                palette.text_muted.gamma_multiply(0.8),
            )
        };
        painter.circle_filled(b.center, b.radius, fill);
        painter.circle_stroke(b.center, b.radius, Stroke::new(1.2, ring));
        let arm = b.radius * 0.5;
        let stroke = Stroke::new(1.6, plus);
        painter.line_segment(
            [
                b.center - Vec2::new(arm, 0.0),
                b.center + Vec2::new(arm, 0.0),
            ],
            stroke,
        );
        painter.line_segment(
            [
                b.center - Vec2::new(0.0, arm),
                b.center + Vec2::new(0.0, arm),
            ],
            stroke,
        );
        if is_hot {
            egui::Tooltip::always_open(
                ui.ctx().clone(),
                ui.layer_id(),
                egui::Id::unique(("insert_stage_tip", i)),
                egui::PopupAnchor::Pointer,
            )
            .show(|ui| {
                ui.label("Insert Stage");
            });
        }
    }
}
