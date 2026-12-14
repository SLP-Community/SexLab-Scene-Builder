//! Handles drawing the custom-drawn status icons in the node header top left.

use egui::{Color32, Pos2, Rect, Stroke, Vec2};

/// Status icon types displayed in the node header.
#[derive(Clone, Copy)]
pub(crate) enum NodeStatusIcon {
    Start,
    End,
    Orgasm,
    Warn,
    Fixed,
}

/// Painter-drawn status glyphs in the node header.
pub(crate) fn draw_node_status_icon(
    painter: &egui::Painter,
    kind: NodeStatusIcon,
    rect: Rect,
    color: Color32,
) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    match kind {
        NodeStatusIcon::Start => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x - s * 0.45, c.y - s * 0.55),
                    Pos2::new(c.x + s * 0.55, c.y),
                    Pos2::new(c.x - s * 0.45, c.y + s * 0.55),
                ],
                color,
                Stroke::NONE,
            ));
        }
        NodeStatusIcon::End => {
            painter.rect_filled(
                Rect::from_center_size(c, Vec2::splat(s * 0.9)),
                1.0 * s.max(1.0) / 6.0,
                color,
            );
        }
        NodeStatusIcon::Orgasm => {
            draw_heart_icon(painter, c, s * 0.95, color);
        }
        NodeStatusIcon::Warn => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x, c.y - s * 0.75),
                    Pos2::new(c.x + s * 0.75, c.y + s * 0.65),
                    Pos2::new(c.x - s * 0.75, c.y + s * 0.65),
                ],
                color,
                Stroke::NONE,
            ));
            let bar = Color32::WHITE;
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(c.x, c.y + s * 0.05),
                    Vec2::new(s * 0.18, s * 0.55),
                ),
                1.0,
                bar,
            );
            painter.circle_filled(Pos2::new(c.x, c.y + s * 0.48), s * 0.1, bar);
        }
        NodeStatusIcon::Fixed => {
            let stroke = Stroke::new((s * 0.22).max(1.5), color);
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.7, c.y),
                    Pos2::new(c.x + s * 0.35, c.y),
                ],
                stroke,
            );
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x + s * 0.7, c.y),
                    Pos2::new(c.x + s * 0.15, c.y - s * 0.45),
                    Pos2::new(c.x + s * 0.15, c.y + s * 0.45),
                ],
                color,
                Stroke::NONE,
            ));
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.7, c.y - s * 0.45),
                    Pos2::new(c.x - s * 0.7, c.y + s * 0.45),
                ],
                stroke,
            );
        }
    }
}

// ─── Private Helpers ──────────────────────────────────────────────

/// Heart from two circles + a triangle (all convex)
fn draw_heart_icon(painter: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let r = s * 0.48;
    let lobe_y = c.y - r * 0.22;
    painter.circle_filled(Pos2::new(c.x - r * 0.55, lobe_y), r, color);
    painter.circle_filled(Pos2::new(c.x + r * 0.55, lobe_y), r, color);
    painter.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(c.x - r * 1.12, lobe_y + r * 0.05),
            Pos2::new(c.x + r * 1.12, lobe_y + r * 0.05),
            Pos2::new(c.x, c.y + r * 1.25),
        ],
        color,
        Stroke::NONE,
    ));
}
