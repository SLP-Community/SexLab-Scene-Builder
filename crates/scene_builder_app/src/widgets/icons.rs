//! Vector-painted icon widgets for the theme.
//!
//! All icons are drawn with egui shapes (no font glyph dependency) to avoid
//! tofu fallback on fonts that lack the Unicode glyphs.
//!
//! ## Available Icons
//!
//! - [`scene_status_icon()`] — Diamond (OK) or warning triangle for scene list entries
//! - [`dirty_icon()`] — Document with save-status badge (checkmark or X)

use egui::{Color32, Pos2, Rect, Stroke, Vec2};

use crate::theme::colors;

// ─── Scene status icon ─────────────────────────────────────────────

/// Small vector-painted status dot for scene-list entries: a filled diamond for "OK",
/// or a filled triangle with an exclamation mark for "has warnings". Painted directly
/// with the `Painter` rather than relying on a Unicode glyph (like `◆` / `⚠`), which can
/// silently fall back to an empty tofu box on fonts that lack the glyph. Deliberately
/// the same warning/ok colors in both modes (status colors, not surface colors).
pub fn scene_status_icon(ui: &mut egui::Ui, warning: bool, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let c = rect.center();
        let r = size * 0.42;
        if warning {
            // Warning triangle with exclamation mark
            let col = colors::STATUS_YELLOW;
            let top = c + Vec2::new(0.0, -r);
            let bl = c + Vec2::new(-r * 0.95, r * 0.75);
            let br = c + Vec2::new(r * 0.95, r * 0.75);
            painter.add(egui::Shape::convex_polygon(
                vec![top, br, bl],
                col,
                Stroke::NONE,
            ));
            painter.line_segment(
                [c + Vec2::new(0.0, -r * 0.15), c + Vec2::new(0.0, r * 0.2)],
                Stroke::new(1.4_f32, Color32::WHITE),
            );
            painter.circle_filled(c + Vec2::new(0.0, r * 0.48), 1.1, Color32::WHITE);
        } else {
            // OK diamond
            let col = colors::EXTRA_DARK_GREEN;
            let pts = vec![
                c + Vec2::new(0.0, -r),
                c + Vec2::new(r, 0.0),
                c + Vec2::new(0.0, r),
                c + Vec2::new(-r, 0.0),
            ];
            painter.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
        }
    }
    response.on_hover_text(if warning {
        "This scene has warnings"
    } else {
        "No warnings"
    })
}

// ─── Dirty/saved icon ──────────────────────────────────────────────

/// Small "document with a status badge" icon for the unsaved-changes indicator: a pen
/// crossing a sheet of paper, with a red X badge when there are unsaved changes or a
/// green check badge when everything is saved. Fully vector-painted (no font glyph
/// dependency).
pub fn dirty_icon(ui: &mut egui::Ui, dirty: bool, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let dark = ui.visuals().dark_mode;
        let paper_col = colors::text_muted(dark);

        let doc_w = size * 0.58;
        let doc_h = size * 0.8;
        let doc_min = Pos2::new(rect.min.x + 1.0, rect.min.y + (size - doc_h) * 0.5);
        let doc_rect = Rect::from_min_size(doc_min, Vec2::new(doc_w, doc_h));
        painter.rect_stroke(
            doc_rect,
            1.5,
            Stroke::new(1.3_f32, paper_col),
            egui::StrokeKind::Inside,
        );
        // Document lines
        for i in 0..2 {
            let y = doc_rect.min.y + doc_rect.height() * (0.32 + i as f32 * 0.26);
            painter.line_segment(
                [
                    Pos2::new(doc_rect.min.x + 3.0, y),
                    Pos2::new(doc_rect.max.x - 3.0, y),
                ],
                Stroke::new(1.0_f32, paper_col.gamma_multiply(0.7)),
            );
        }
        // Pen laid diagonally across the bottom-right corner of the paper.
        let pen_from = doc_rect.center() + Vec2::new(doc_w * 0.05, doc_h * 0.15);
        let pen_to = doc_rect.max + Vec2::new(doc_w * 0.28, -doc_h * 0.1);
        painter.line_segment([pen_from, pen_to], Stroke::new(1.6_f32, paper_col));

        // Status badge
        let badge_c = Pos2::new(rect.max.x - size * 0.2, rect.min.y + size * 0.2);
        let badge_r = size * 0.24;
        if dirty {
            // Red X badge
            painter.circle_filled(badge_c, badge_r, colors::STATUS_RED);
            let d = badge_r * 0.5;
            painter.line_segment(
                [badge_c + Vec2::new(-d, -d), badge_c + Vec2::new(d, d)],
                Stroke::new(1.4_f32, Color32::WHITE),
            );
            painter.line_segment(
                [badge_c + Vec2::new(-d, d), badge_c + Vec2::new(d, -d)],
                Stroke::new(1.4_f32, Color32::WHITE),
            );
        } else {
            // Green check badge
            painter.circle_filled(badge_c, badge_r, colors::STATUS_GREEN);
            let a = badge_c + Vec2::new(-badge_r * 0.5, 0.0);
            let b = badge_c + Vec2::new(-badge_r * 0.05, badge_r * 0.45);
            let c2 = badge_c + Vec2::new(badge_r * 0.55, -badge_r * 0.4);
            painter.line_segment([a, b], Stroke::new(1.4_f32, Color32::WHITE));
            painter.line_segment([b, c2], Stroke::new(1.4_f32, Color32::WHITE));
        }
    }
    response.on_hover_text(if dirty {
        "Unsaved changes"
    } else {
        "All changes saved"
    })
}
