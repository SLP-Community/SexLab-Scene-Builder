//! Handles drawing the custom-drawn toolbar icons (CenterNodes, FitNodes, ArrangeNodes, Pin) for the graph canvas.

use egui::{Color32, Pos2, Rect, Stroke};

use crate::theme::{colors, sizing};

/// Icon types for the graph toolbar buttons.
#[derive(Clone, Copy)]
pub(crate) enum GraphToolbarIcon {
    CenterNodes,
    FitNodes,
    ArrangeNodes,
    Pin { locked: bool },
}

/// Draw a toolbar-style icon button with hover feedback.
pub(crate) fn toolbar_icon_button(
    ui: &mut egui::Ui,
    icon: GraphToolbarIcon,
    tip: &str,
) -> egui::Response {
    let size = egui::vec2(sizing::TOOLBAR_BTN_W, sizing::TOOLBAR_BTN_H);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let visuals = ui.style().interact(&resp);
    ui.painter().rect(
        rect,
        sizing::TOOLBAR_BTN_RADIUS,
        visuals.weak_bg_fill,
        visuals.bg_stroke,
        egui::StrokeKind::Inside,
    );
    let dark = ui.visuals().dark_mode;
    let color = match icon {
        GraphToolbarIcon::Pin { locked: true } => colors::accent(dark),
        GraphToolbarIcon::Pin { locked: false } => colors::text_muted(dark),
        _ => visuals.fg_stroke.color,
    };
    draw_toolbar_icon(ui.painter(), icon, rect.shrink(3.0), color);
    resp.on_hover_text(tip)
}

// ─── Private Helpers ──────────────────────────────────────────────

/// Draw a toolbar icon within the given rectangle.
fn draw_toolbar_icon(painter: &egui::Painter, icon: GraphToolbarIcon, rect: Rect, color: Color32) {
    let c: Pos2 = rect.center();
    let s: f32 = rect.width().min(rect.height()) * 0.5;
    let stroke: Stroke = Stroke::new((s * 0.22).max(1.1), color);
    match icon {
        GraphToolbarIcon::CenterNodes => {
            // Crosshair icon (compress nodes to center)
            painter.line_segment(
                [Pos2::new(c.x - s, c.y), Pos2::new(c.x - s * 0.25, c.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.25, c.y), Pos2::new(c.x + s, c.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y - s), Pos2::new(c.x, c.y - s * 0.25)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y + s * 0.25), Pos2::new(c.x, c.y + s)],
                stroke,
            );
            painter.circle_stroke(c, s * 0.28, stroke);
        }
        GraphToolbarIcon::FitNodes => {
            // Bounding box with corner ticks (make nodes fit-to-view)
            let r = Rect::from_center_size(c, egui::vec2(s * 1.6, s * 1.2));
            painter.rect_stroke(r, 1.0, stroke, egui::StrokeKind::Middle);
            let t = s * 0.35;
            for (x, y, dx, dy) in [
                (r.left(), r.top(), 1.0, 1.0),
                (r.right(), r.top(), -1.0, 1.0),
                (r.left(), r.bottom(), 1.0, -1.0),
                (r.right(), r.bottom(), -1.0, -1.0),
            ] {
                painter.line_segment([Pos2::new(x, y), Pos2::new(x + dx * t, y)], stroke);
                painter.line_segment([Pos2::new(x, y), Pos2::new(x, y + dy * t)], stroke);
            }
        }
        GraphToolbarIcon::ArrangeNodes => {
            // Three stacked rectangles (auto arrange nodes in hierarchy)
            let w = s * 1.1;
            let h = s * 0.45;
            let gap = s * 0.22;
            for i in 0..3 {
                let y = c.y - (h + gap) + i as f32 * (h + gap);
                let node = Rect::from_center_size(Pos2::new(c.x, y), egui::vec2(w, h));
                painter.rect_stroke(node, 1.0, stroke, egui::StrokeKind::Middle);
            }
        }
        GraphToolbarIcon::Pin { locked } => {
            // Push pin: filled head when locked, outline when unlocked
            let head = Pos2::new(c.x, c.y - s * 0.4);
            if locked {
                painter.circle_filled(head, s * 0.42, color);
            } else {
                painter.circle_stroke(head, s * 0.42, stroke);
            }
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.45, c.y + s * 0.1),
                    Pos2::new(c.x + s * 0.45, c.y + s * 0.1),
                ],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y + s * 0.1), Pos2::new(c.x, c.y + s)],
                stroke,
            );
        }
    }
}
