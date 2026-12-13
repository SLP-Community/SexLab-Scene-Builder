//! Handles drawing the custom-drawn node header icons in each node rectangle (shown on hover).

use crate::app_prefs::constants;
use crate::ui_base::colors;
use crate::ui_base::sizing;
use egui::{Color32, FontId, Pos2, Rect, Stroke};
use scene_builder_core::package::project::scene::stage::Stage;

/// Button types in the node card header.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeHeaderButton {
    Edit,
    Clone,
    CloneTo,
    Root,
    Unlink,
    Delete,
}

/// Draw the hover-revealed action buttons in the node header.
pub(crate) fn draw_node_header_buttons(
    ui: &egui::Ui,
    painter: &egui::Painter,
    stage: &Stage,
    node_rect: Rect,
    icon_y: f32,
    z: f32,
) -> Vec<(Rect, NodeHeaderButton)> {
    let mut buttons: Vec<(Rect, NodeHeaderButton)> = Vec::new();
    let header_h = (sizing::NODE_HEADER_H * z).max(1.0);
    let pad = (6.0 * z).max(2.0);
    let gap = (3.0 * z).clamp(1.0, 3.0);
    let mut btn_size = (sizing::NODE_ICON_HIT * z)
        .clamp(7.0, sizing::NODE_ICON_HIT)
        .min(header_h - 2.0)
        .max(6.0);
    let mut root_font_sz = (12.0 * z).clamp(8.0, 12.0);
    let mut root_font = FontId::proportional(root_font_sz);
    let mut root_w = painter
        .layout_no_wrap("Root".to_string(), root_font.clone(), Color32::BLACK)
        .size()
        .x
        + (6.0 * z).max(4.0);
    root_w = root_w.max(btn_size);

    let strip_w = btn_size * 5.0 + root_w + gap * 5.0;
    let max_strip = (node_rect.width() * 0.62).max(btn_size);
    if strip_w > max_strip {
        let s = max_strip / strip_w;
        btn_size = (btn_size * s).max(6.0);
        root_w = (root_w * s).max(btn_size);
        root_font_sz = (root_font_sz * s).max(7.0);
        root_font = FontId::proportional(root_font_sz);
    }

    let entries: [(NodeHeaderButton, &str, Color32); 6] = [
        (NodeHeaderButton::Edit, "Edit", colors::GRAPH_NODE_TEXT),
        (NodeHeaderButton::Clone, "Add branch", colors::GRAPH_NODE_TEXT),
        (
            NodeHeaderButton::CloneTo,
            "Clone to…",
            colors::GRAPH_NODE_TEXT,
        ),
        (
            NodeHeaderButton::Root,
            constants::INFO_MARK_AS_ROOT,
            colors::GRAPH_NODE_TEXT,
        ),
        (
            NodeHeaderButton::Unlink,
            "Remove connections",
            colors::GRAPH_NODE_TEXT,
        ),
        (NodeHeaderButton::Delete, "Delete", colors::BTN_DANGER),
    ];

    let mut right = node_rect.right() - pad;
    for (btn, tip, color) in entries.iter().rev() {
        let w = if *btn == NodeHeaderButton::Root {
            root_w
        } else {
            btn_size
        };
        let h = btn_size;
        let btn_rect = Rect::from_min_max(
            Pos2::new(right - w, icon_y - h * 0.5),
            Pos2::new(right, icon_y + h * 0.5),
        );
        let over = ui
            .ctx()
            .pointer_hover_pos()
            .map(|p| btn_rect.contains(p))
            .unwrap_or(false);
        if over {
            painter.rect_filled(btn_rect, 4.0, Color32::from_rgba_unmultiplied(0, 0, 0, 20));
            let tip_text: std::borrow::Cow<'static, str> = std::borrow::Cow::Borrowed(*tip);
            egui::Tooltip::always_open(
                ui.ctx().clone(),
                ui.layer_id(),
                egui::Id::unique(("node_btn_tip", stage.id.0.as_str(), *tip)),
                egui::PopupAnchor::Pointer,
            )
            .show(|ui| {
                ui.label(tip_text.as_ref());
            });
        }
        match btn {
            NodeHeaderButton::Root => {
                painter.text(
                    btn_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Root",
                    root_font.clone(),
                    *color,
                );
            }
            other => draw_node_header_icon(painter, *other, btn_rect.shrink(2.0), *color),
        }
        buttons.push((btn_rect, *btn));
        right -= w + gap;
    }

    buttons
}

// ─── Private Helpers ──────────────────────────────────────────────

/// Draw a hover-control icon for node header buttons.
fn draw_node_header_icon(
    painter: &egui::Painter,
    btn: NodeHeaderButton,
    rect: Rect,
    color: Color32,
) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new((s * 0.18).max(1.25), color);
    match btn {
        NodeHeaderButton::Edit => {
            // Pencil icon
            let a = Pos2::new(c.x - s * 0.55, c.y + s * 0.55);
            let b = Pos2::new(c.x + s * 0.25, c.y - s * 0.25);
            painter.line_segment([a, b], stroke);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    a,
                    Pos2::new(a.x + s * 0.22, a.y - s * 0.08),
                    Pos2::new(a.x + s * 0.08, a.y - s * 0.22),
                ],
                color,
                Stroke::NONE,
            ));
            let e0 = Pos2::new(c.x + s * 0.15, c.y - s * 0.55);
            let e1 = Pos2::new(c.x + s * 0.55, c.y - s * 0.15);
            painter.line_segment([e0, e1], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.05, c.y - s * 0.35), e0], stroke);
            painter.line_segment([Pos2::new(c.x + s * 0.35, c.y - s * 0.05), e1], stroke);
        }
        NodeHeaderButton::Clone => {
            // Two overlapping squares
            let back = Rect::from_min_max(
                Pos2::new(c.x - s * 0.15, c.y - s * 0.55),
                Pos2::new(c.x + s * 0.55, c.y + s * 0.15),
            );
            let front = Rect::from_min_max(
                Pos2::new(c.x - s * 0.55, c.y - s * 0.15),
                Pos2::new(c.x + s * 0.15, c.y + s * 0.55),
            );
            painter.rect_stroke(back, 2.0, stroke, egui::StrokeKind::Middle);
            painter.rect_filled(front, 2.0, colors::GRAPH_NODE_BG);
            painter.rect_stroke(front, 2.0, stroke, egui::StrokeKind::Middle);
        }
        NodeHeaderButton::CloneTo => {
            // Two squares with arrow (clone to another scene)
            let back = Rect::from_min_max(
                Pos2::new(c.x - s * 0.55, c.y - s * 0.45),
                Pos2::new(c.x + s * 0.05, c.y + s * 0.15),
            );
            let front = Rect::from_min_max(
                Pos2::new(c.x - s * 0.35, c.y - s * 0.2),
                Pos2::new(c.x + s * 0.25, c.y + s * 0.4),
            );
            painter.rect_stroke(back, 1.5, stroke, egui::StrokeKind::Middle);
            painter.rect_filled(front, 1.5, colors::GRAPH_NODE_BG);
            painter.rect_stroke(front, 1.5, stroke, egui::StrokeKind::Middle);
            let tip = Pos2::new(c.x + s * 0.65, c.y + s * 0.05);
            painter.line_segment([Pos2::new(c.x + s * 0.2, c.y + s * 0.05), tip], stroke);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    tip,
                    Pos2::new(tip.x - s * 0.28, tip.y - s * 0.22),
                    Pos2::new(tip.x - s * 0.28, tip.y + s * 0.22),
                ],
                color,
                Stroke::NONE,
            ));
        }
        NodeHeaderButton::Unlink => {
            // Two chain halves pulled apart, with a slash
            let h = s * 0.32;
            let left = Rect::from_min_max(
                Pos2::new(c.x - s * 0.95, c.y - h),
                Pos2::new(c.x - s * 0.15, c.y + h),
            );
            let right = Rect::from_min_max(
                Pos2::new(c.x + s * 0.15, c.y - h),
                Pos2::new(c.x + s * 0.95, c.y + h),
            );
            painter.rect_stroke(left, h, stroke, egui::StrokeKind::Middle);
            painter.rect_stroke(right, h, stroke, egui::StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.3, c.y + s * 0.7), Pos2::new(c.x + s * 0.3, c.y - s * 0.7)],
                stroke,
            );
        }
        NodeHeaderButton::Delete => {
            // X mark
            let o = s * 0.45;
            painter.line_segment(
                [Pos2::new(c.x - o, c.y - o), Pos2::new(c.x + o, c.y + o)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + o, c.y - o), Pos2::new(c.x - o, c.y + o)],
                stroke,
            );
        }
        NodeHeaderButton::Root => {
            // Root is drawn as text by the caller
        }
    }
}
