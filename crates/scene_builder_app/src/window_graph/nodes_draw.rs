//! Node card rendering for the graph canvas.

use super::node_header_buttons::{draw_node_header_buttons, NodeHeaderButton};
use super::node_status_icons::{draw_node_status_icon, NodeStatusIcon};
use crate::ui_base::colors;
use crate::ui_base::sizing;
use egui::{Color32, FontId, Pos2, Rect, Stroke, Vec2};
use scene_builder_core::package::project::scene::stage::Stage;

/// Draw a stage node card and return header button rects.
///
/// # Some Arguments
/// * `ui` - Egui UI context (for fonts and pointer state)
/// * `painter` - Painter for the graph canvas
/// * `node_rect` - Screen-space rectangle for the node
/// * `connect_src` - Whether this node is the source of an active connect-drag
/// * `unedited` - Copied/inserted stage the user hasn't edited yet (tinted, hover hint)
/// * `few_links` - Fewer than two links attached (its clone button adds a stage, not a branch)
///
/// # Returns
/// A vector of (rect, button_type) pairs for clickable header buttons.
pub(crate) fn draw_graph_node(
    ui: &egui::Ui,
    painter: &egui::Painter,
    palette: &colors::Palette,
    stage: &Stage,
    node_rect: Rect,
    is_root: bool,
    is_sink: bool,
    is_branch_target: bool,
    hovered: bool,
    selected: bool,
    _connect_src: bool,
    unedited: bool,
    few_links: bool,
    zoom: f32,
) -> Vec<(Rect, NodeHeaderButton)> {
    let z = zoom;
    let has_climax = stage.positions.iter().any(|p| p.climax);
    let fixed_len = stage.extra.fixed_len;
    let missing_nav = is_branch_target && stage.extra.nav_text.trim().is_empty();

    // Copied / inserted stages keep a distinct fill until the user edits them.
    let fill = if unedited {
        colors::GRAPH_NODE_BG_UNEDITED
    } else {
        colors::GRAPH_NODE_BG
    };

    // Draw node background with double border
    let border_color = if is_root {
        colors::ROOT_BORDER
    } else if is_sink {
        colors::END_BORDER
    } else {
        palette.border_strong
    };
    let rounding = 6.0 * z.clamp(0.5, 1.5);
    painter.rect_filled(node_rect, rounding, fill);
    let line_w = 2.0 * z.clamp(0.5, 1.5);
    painter.rect_stroke(
        node_rect,
        rounding,
        Stroke::new(line_w, border_color),
        egui::StrokeKind::Inside,
    );
    painter.rect_stroke(
        node_rect.shrink(2.0 * line_w),
        (rounding - 2.0 * line_w).max(0.0),
        Stroke::new(line_w, border_color),
        egui::StrokeKind::Inside,
    );

    // Selection highlight
    if selected {
        painter.rect_stroke(
            node_rect.expand(2.0),
            rounding,
            Stroke::new(1.5_f32, palette.accent),
            egui::StrokeKind::Outside,
        );
    }

    // Header separator line
    let header_bottom = node_rect.top() + sizing::NODE_HEADER_H * z;
    painter.line_segment(
        [
            Pos2::new(node_rect.left() + 3.0 * line_w, header_bottom),
            Pos2::new(node_rect.right() - 3.0 * line_w, header_bottom),
        ],
        Stroke::new(2.0 * z.clamp(0.5, 1.2), Color32::BLACK),
    );

    // Status icons in header
    let mut status: Vec<(NodeStatusIcon, Color32, &str)> = Vec::new();
    if is_root {
        status.push((
            NodeStatusIcon::Start,
            colors::EXTRA_DARK_GREEN,
            "Root/Start Stage",
        ));
    }
    if is_sink {
        status.push((
            NodeStatusIcon::End,
            colors::EXTRA_DARK_PURPLE,
            "Sink/End Stage",
        ));
    }
    if missing_nav {
        status.push((
            NodeStatusIcon::Warn,
            colors::EXTRA_PURE_RED,
            "Missing navigation text",
        ));
    }
    if has_climax {
        status.push((
            NodeStatusIcon::Orgasm,
            colors::EXTRA_DEEP_PINK,
            "Orgasm Stage",
        ));
    }
    if fixed_len > 0.0 {
        status.push((
            NodeStatusIcon::Fixed,
            colors::EXTRA_CYAN_BLUE,
            "Fixed Length Stage",
        ));
    }
    let icon_draw = (sizing::NODE_ICON_HIT * z.max(0.55)).max(14.0);
    let icon_y = node_rect.top() + sizing::NODE_HEADER_H * 0.5 * z;
    let mut icon_x = node_rect.left() + 10.0 * z;
    for (kind, color, tip) in &status {
        let icon_rect = Rect::from_center_size(
            Pos2::new(icon_x + icon_draw * 0.5, icon_y),
            Vec2::splat(icon_draw),
        );
        draw_node_status_icon(painter, *kind, icon_rect, *color);
        if let Some(p) = ui.ctx().pointer_hover_pos() {
            if icon_rect.expand(2.0).contains(p) {
                egui::Tooltip::always_open(
                    ui.ctx().clone(),
                    ui.layer_id(),
                    egui::Id::unique(("node_status_tip", stage.id.0.as_str(), *tip)),
                    egui::PopupAnchor::Pointer,
                )
                .show(|ui| {
                    ui.label(*tip);
                });
            }
        }
        icon_x = icon_rect.right() + 6.0 * z.max(0.5);
    }

    // Unedited copy: nudge the user toward editing it. Only over the card body, so it never
    // competes with the header's status-icon / button tooltips, and not mid-drag.
    if unedited && hovered && !ui.input(|i| i.pointer.any_down()) {
        if let Some(p) = ui.ctx().pointer_hover_pos() {
            if node_rect.contains(p) && p.y > header_bottom {
                egui::Tooltip::always_open(
                    ui.ctx().clone(),
                    ui.layer_id(),
                    egui::Id::unique(("node_unedited_tip", stage.id.0.as_str())),
                    egui::PopupAnchor::Pointer,
                )
                .show(|ui| {
                    ui.label("Copied stage \u{2014} not edited yet");
                    ui.label("Double-click it (or use Edit) to make it your own.");
                });
            }
        }
    }

    // Header buttons (visible on hover)
    let mut buttons: Vec<(Rect, NodeHeaderButton)> = Vec::new();
    if hovered {
        buttons = draw_node_header_buttons(ui, painter, stage, node_rect, icon_y, z, few_links);
    }

    // Stage name label
    let label = if stage.name.is_empty() {
        "Untitled".to_string()
    } else {
        stage.name.clone()
    };
    let base_px = (sizing::NODE_NAME_FONT_PX * z.max(0.7)).max(11.0);
    let max_w = node_rect.width() - sizing::NODE_NAME_TEXT_MARGIN * z;
    // Shrink the font to fit the card first; only truncate with "…" if even the
    // smallest allowed size can't fit the whole name.
    let (name_font, text) = fit_name_font(painter, &label, base_px, max_w);
    let name_area_center = Pos2::new(
        node_rect.center().x,
        header_bottom + (node_rect.bottom() - header_bottom) * 0.5,
    );
    painter.text(
        name_area_center,
        egui::Align2::CENTER_CENTER,
        text,
        name_font,
        colors::GRAPH_NODE_TEXT,
    );

    buttons
}

/// Node border hit-testing: Returns true if screen-space point `p` is
/// within the band around any edge of the node at world position `pos`.
/// This lets connect-drag be started from anywhere on node's boundary.
pub(crate) fn on_node_border(
    rect: Rect,
    pos: Pos2,
    p: Pos2,
    world_to_screen: impl Fn(Rect, Pos2) -> Pos2,
    zoom: f32,
) -> bool {
    let tl = world_to_screen(rect, pos);
    let br = world_to_screen(
        rect,
        pos + Vec2::new(sizing::NODE_CARD_W, sizing::NODE_CARD_H),
    );
    let node_rect = Rect::from_min_max(tl, br);
    // Biased outward so the grab zone is easy to hit without eating into the card body
    let outer_w = (12.0 * zoom).clamp(8.0, 24.0);
    let inner_w = (6.0 * zoom).clamp(4.0, 10.0);
    let outer = node_rect.expand(outer_w);
    let inner = node_rect.shrink(inner_w);
    outer.contains(p) && !inner.contains(p)
}

// ─── Private Helpers ──────────────────────────────────────────────

/// Smallest the stage name may shrink to, as a fraction of its normal size.
const NAME_MIN_SCALE: f32 = 0.5;
/// Absolute floor in px so the name never becomes unreadable.
const NAME_MIN_PX: f32 = 7.0;

/// Pick the largest font size (down to a minimum) at which `label` fits in `max_w`.
/// Falls back to ellipsis truncation at the minimum size when it still doesn't fit.
fn fit_name_font(
    painter: &egui::Painter,
    label: &str,
    base_px: f32,
    max_w: f32,
) -> (FontId, String) {
    let width_at = |px: f32| {
        painter
            .layout_no_wrap(label.to_string(), FontId::proportional(px), Color32::BLACK)
            .size()
            .x
    };
    let min_px = (base_px * NAME_MIN_SCALE).max(NAME_MIN_PX).min(base_px);
    let mut px = base_px;
    let full_w = width_at(px);
    if full_w > max_w && full_w > 0.0 {
        // Width is ~linear in font size: jump close, then nudge down to be safe.
        px = (base_px * max_w / full_w).clamp(min_px, base_px);
        while px > min_px && width_at(px) > max_w {
            px = (px - 0.5).max(min_px);
        }
    }
    let font = FontId::proportional(px);
    let text = truncate_to_width(painter, label, &font, max_w);
    (font, text)
}

/// Truncate text with ellipsis to fit within `max_w` pixels.
fn truncate_to_width(painter: &egui::Painter, text: &str, font: &FontId, max_w: f32) -> String {
    let full_w = painter
        .layout_no_wrap(text.to_string(), font.clone(), Color32::BLACK)
        .size()
        .x;
    if full_w <= max_w {
        return text.to_string();
    }
    let mut out: String = text.to_string();
    while !out.is_empty() {
        out.pop();
        let candidate = format!("{out}…");
        let w = painter
            .layout_no_wrap(candidate.clone(), font.clone(), Color32::BLACK)
            .size()
            .x;
        if w <= max_w {
            return candidate;
        }
    }
    "…".to_string()
}
