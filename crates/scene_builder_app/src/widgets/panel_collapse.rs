//! Collapse / expand controls for the dockable panels.
//!
//! Everything is vector-painted (no font glyphs) so nothing can fall back to a tofu box.
//!
//! - [`bottom_rail()`] — slim strip shown in place of a collapsed bottom panel
//! - [`right_rail()`] — slim vertical strip shown in place of a collapsed right panel
//! - [`left_rail()`] — slim vertical strip shown in place of a collapsed left panel
//! - [`chevron_button()`] — small square prev/next style button

use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::theme::{colors, sizing};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Chevron {
    Up,
    Down,
    Left,
    Right,
}

fn paint_chevron(painter: &egui::Painter, c: Pos2, dir: Chevron, color: Color32) {
    let h = sizing::CHEVRON_HALF;
    let s = h * 0.55;
    let (a, b, d) = match dir {
        Chevron::Down => (Vec2::new(-h, -s), Vec2::new(0.0, s), Vec2::new(h, -s)),
        Chevron::Up => (Vec2::new(-h, s), Vec2::new(0.0, -s), Vec2::new(h, s)),
        Chevron::Right => (Vec2::new(-s, -h), Vec2::new(s, 0.0), Vec2::new(-s, h)),
        Chevron::Left => (Vec2::new(s, -h), Vec2::new(-s, 0.0), Vec2::new(s, h)),
    };
    painter.add(Shape::line(
        vec![c + a, c + b, c + d],
        Stroke::new(sizing::CHEVRON_STROKE, color),
    ));
}

/// Hover highlight, chevron, title and optional count badge of a bottom panel's header. Shared by
/// the collapsed rail ([`bottom_rail`], chevron up) and the expanded panel's header row (chevron
/// down) so collapsing and expanding look and feel the same. Returns the x of the right edge of
/// what was painted, so a caller can place its own widgets after it.
pub fn paint_rail_header(
    ui: &egui::Ui,
    rect: Rect,
    title: &str,
    count: Option<usize>,
    dir: Chevron,
    hot: bool,
) -> f32 {
    let pal = colors::palette(ui.visuals().dark_mode);
    let painter = ui.painter();
    if hot {
        painter.rect_filled(rect, sizing::RAIL_RADIUS, pal.hover_fill);
    }
    let mid_y = rect.center().y;
    let accent_or = |normal: Color32| if hot { pal.accent } else { normal };
    paint_chevron(
        painter,
        Pos2::new(rect.left() + sizing::RAIL_CHEVRON_OFFSET, mid_y),
        dir,
        accent_or(pal.text_muted),
    );
    let text_rect = painter.text(
        Pos2::new(rect.left() + sizing::RAIL_TITLE_X, mid_y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(sizing::RAIL_TITLE_FONT_SIZE),
        accent_or(pal.text_strong),
    );
    let mut right = text_rect.right();
    if let Some(count) = count {
        let galley = painter.layout_no_wrap(
            count.to_string(),
            FontId::proportional(sizing::RAIL_BADGE_FONT_SIZE),
            pal.accent,
        );
        let pad = Vec2::new(sizing::RAIL_BADGE_PAD_X, sizing::RAIL_BADGE_PAD_Y);
        let badge = Rect::from_min_size(
            Pos2::new(
                text_rect.right() + sizing::RAIL_BADGE_GAP,
                mid_y - (galley.size().y + pad.y * 2.0) / 2.0,
            ),
            galley.size() + pad * 2.0,
        );
        painter.rect_filled(badge, badge.height() / 2.0, pal.accent.gamma_multiply(0.22));
        right = badge.right();
        painter.galley(badge.min + pad, galley, pal.accent);
    }
    right
}

/// Collapsed bottom panel: chevron, title and a count badge. Returns true when clicked.
pub fn bottom_rail(ui: &mut egui::Ui, title: &str, count: usize) -> bool {
    let size = Vec2::new(
        ui.available_width(),
        ui.available_height().max(sizing::COLLAPSE_BTN_H),
    );
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        paint_rail_header(ui, rect, title, Some(count), Chevron::Up, resp.hovered());
    }
    resp.clicked()
}

/// Collapsed right panel: chevron on top, title rotated to read downward. Returns true when clicked.
pub fn right_rail(ui: &mut egui::Ui, title: &str) -> bool {
    side_rail(ui, title, Chevron::Left)
}

/// Collapsed left panel: same strip as [`right_rail`] with the chevron pointing inward (right).
pub fn left_rail(ui: &mut egui::Ui, title: &str) -> bool {
    side_rail(ui, title, Chevron::Right)
}

fn side_rail(ui: &mut egui::Ui, title: &str, chevron: Chevron) -> bool {
    let size = Vec2::new(ui.available_width(), ui.available_height());
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(format!("Show {title}"));
    if ui.is_rect_visible(rect) {
        let pal = colors::palette(ui.visuals().dark_mode);
        let hot = resp.hovered();
        let painter = ui.painter();
        if hot {
            painter.rect_filled(rect, sizing::RAIL_RADIUS, pal.hover_fill);
        }
        let col = if hot { pal.accent } else { pal.text_strong };
        let cx = rect.center().x;
        paint_chevron(
            painter,
            Pos2::new(cx, rect.top() + sizing::RAIL_CHEVRON_OFFSET),
            chevron,
            if hot { pal.accent } else { pal.text_muted },
        );
        let galley = painter.layout_no_wrap(
            title.to_owned(),
            FontId::proportional(sizing::RAIL_TITLE_FONT_SIZE),
            col,
        );
        // Rotating 90° clockwise about the galley's top-left: text runs down, its height extends left.
        let pos = Pos2::new(
            cx + galley.size().y / 2.0,
            rect.top() + sizing::RAIL_SIDE_TITLE_Y,
        );
        painter.add(
            egui::epaint::TextShape::new(pos, galley, col).with_angle(std::f32::consts::FRAC_PI_2),
        );
    }
    resp.clicked()
}

/// Small square button with a vector chevron (prev / next). Greys out inside a disabled `Ui`.
pub fn chevron_button(ui: &mut egui::Ui, dir: Chevron) -> egui::Response {
    let side = ui.spacing().interact_size.y;
    let sense = if ui.is_enabled() {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), sense);
    if ui.is_rect_visible(rect) {
        let v = ui.style().interact(&resp);
        ui.painter().rect(
            rect,
            v.corner_radius,
            v.weak_bg_fill,
            v.bg_stroke,
            egui::StrokeKind::Inside,
        );
        paint_chevron(ui.painter(), rect.center(), dir, v.fg_stroke.color);
    }
    resp
}
