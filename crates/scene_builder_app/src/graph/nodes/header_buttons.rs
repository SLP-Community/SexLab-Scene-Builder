//! Handles drawing the custom-drawn node header icons in each node rectangle (shown on hover).

use egui::{Color32, FontFamily, FontId, Pos2, Rect, Stroke};
use scene_builder_core::project::package::scene::stage::Stage;

use crate::config::constants;
use crate::theme::{colors, fonts, sizing};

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
    is_sink: bool,
) -> Vec<(Rect, NodeHeaderButton)> {
    let mut buttons: Vec<(Rect, NodeHeaderButton)> = Vec::new();
    let header_h = (sizing::NODE_HEADER_H * z).max(1.0);
    let pad = (6.0 * z).max(1.0);
    let gap = (3.0 * z).max(1.0);
    let mut btn_size = (sizing::NODE_ICON_HIT * z).min(header_h - 2.0).max(4.0);
    let mut edit_font_sz = (12.0 * z).max(4.0);
    let bold = FontFamily::Name(fonts::BOLD_FAMILY.into());
    let mut edit_font = FontId::new(edit_font_sz, bold.clone());
    let mut edit_w = painter
        .layout_no_wrap("EDIT".to_string(), edit_font.clone(), Color32::BLACK)
        .size()
        .x
        + (6.0 * z).max(2.0);
    edit_w = edit_w.max(btn_size);

    let strip_w = btn_size * 5.0 + edit_w + gap * 5.0;
    let max_strip = (node_rect.width() * 0.62).max(btn_size);
    // Too small for every button: keep only Edit, shrunk to fit.
    let compact = strip_w > max_strip;
    if compact && edit_w > max_strip {
        let s = max_strip / edit_w;
        btn_size = (btn_size * s).max(3.0);
        edit_w = (edit_w * s).max(btn_size);
        edit_font_sz = (edit_font_sz * s).max(3.0);
        edit_font = FontId::new(edit_font_sz, bold);
    }

    let entries: [(NodeHeaderButton, &str, Color32); 6] = [
        (NodeHeaderButton::Edit, "Edit", colors::GRAPH_NODE_TEXT),
        (
            NodeHeaderButton::Clone,
            if is_sink { "Add stage" } else { "Add branch" },
            colors::GRAPH_NODE_TEXT,
        ),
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
            "Remove links",
            colors::GRAPH_NODE_TEXT,
        ),
        (NodeHeaderButton::Delete, "Delete", colors::BTN_DANGER),
    ];

    let mut right = node_rect.right() - pad;
    for (btn, tip, color) in entries
        .iter()
        .rev()
        .filter(|(b, ..)| !compact || *b == NodeHeaderButton::Edit)
    {
        let w = if *btn == NodeHeaderButton::Edit {
            edit_w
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
            NodeHeaderButton::Edit => {
                painter.text(
                    btn_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "EDIT",
                    edit_font.clone(),
                    *color,
                );
            }
            other => draw_node_header_icon(
                painter,
                *other,
                btn_rect.shrink(2.0_f32.min(h * 0.15)),
                *color,
            ),
        }
        buttons.push((btn_rect, *btn));
        right -= w + gap;
    }

    buttons
}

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
    let p = |x: f32, y: f32| Pos2::new(c.x + x * s, c.y + y * s);
    match btn {
        NodeHeaderButton::Clone => {
            // Git-style branch with a plus
            painter.line_segment([p(-0.45, -0.55), p(-0.45, 0.55)], stroke);
            painter.circle_filled(p(-0.45, -0.55), s * 0.19, color);
            painter.circle_filled(p(-0.45, 0.55), s * 0.19, color);
            painter.add(egui::Shape::line(
                vec![p(-0.45, 0.2), p(0.0, 0.2), p(0.35, -0.15)],
                stroke,
            ));
            painter.line_segment([p(0.08, -0.4), p(0.68, -0.4)], stroke);
            painter.line_segment([p(0.38, -0.7), p(0.38, -0.1)], stroke);
        }
        NodeHeaderButton::CloneTo => {
            // Arrow leaving a box (clone to another scene or pack)
            painter.add(egui::Shape::line(
                vec![
                    p(-0.1, -0.5),
                    p(-0.6, -0.5),
                    p(-0.6, 0.6),
                    p(0.5, 0.6),
                    p(0.5, 0.1),
                ],
                stroke,
            ));
            painter.line_segment([p(-0.1, 0.1), p(0.6, -0.6)], stroke);
            painter.add(egui::Shape::line(
                vec![p(0.1, -0.6), p(0.6, -0.6), p(0.6, -0.1)],
                stroke,
            ));
        }
        NodeHeaderButton::Unlink => {
            // Two interlocked rings cut by a slash
            let r = s * 0.35;
            painter.circle_stroke(p(-0.28, 0.0), r, stroke);
            painter.circle_stroke(p(0.28, 0.0), r, stroke);
            let a = p(-0.39, 0.56);
            let b = p(0.39, -0.56);
            painter.line_segment(
                [a, b],
                Stroke::new(stroke.width * 3.0, colors::GRAPH_NODE_BG),
            );
            painter.line_segment([a, b], stroke);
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
            // Flag marking the start stage
            painter.line_segment([p(-0.4, -0.6), p(-0.4, 0.65)], stroke);
            painter.add(egui::Shape::convex_polygon(
                vec![p(-0.4, -0.6), p(0.6, -0.3), p(-0.4, 0.05)],
                color,
                Stroke::NONE,
            ));
        }
        NodeHeaderButton::Edit => {
            // Drawn as text by the caller
        }
    }
}
