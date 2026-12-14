//! Rendering and routing utils for edge-to-edge links in the graph canvas.

use crate::app_prefs::constants;
use crate::ui_base::sizing;
use egui::{Pos2, Stroke, Vec2};

/// The sides of a node rectangle eligible as port for edge-to-edge links.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    /// Returns the outward-pointing normal vector for this side.
    pub(crate) fn normal(self) -> Vec2 {
        match self {
            Side::Right => Vec2::new(1.0, 0.0),
            Side::Left => Vec2::new(-1.0, 0.0),
            Side::Top => Vec2::new(0.0, -1.0),
            Side::Bottom => Vec2::new(0.0, 1.0),
        }
    }

    /// Returns true if this is a horizontal side (left or right).
    pub(crate) fn is_horizontal(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }
}

/// Computes a suitable orthogonal path between two node positions in screen space.
///
/// # Arguments
/// * `world_to_screen` - Function to transform world coordinates to screen coordinates
/// * `from` - Source node top-left position in world coordinates
/// * `to` - Target node top-left position in world coordinates
/// * `fan_offset` - Perpendicular offset for fanning out sibling edges (world units)
///
/// # Returns
/// A vector of screen-space points forming the edge-to-edge path with rounded corners.
pub(crate) fn compute_edge_path<F>(
    world_to_screen: F,
    rect: egui::Rect,
    from: Pos2,
    to: Pos2,
    fan_offset: f32,
) -> Vec<Pos2>
where
    F: Fn(egui::Rect, Pos2) -> Pos2,
{
    let from_center = from + Vec2::new(sizing::NODE_CARD_W * 0.5, sizing::NODE_CARD_H * 0.5);
    let to_center = to + Vec2::new(sizing::NODE_CARD_W * 0.5, sizing::NODE_CARD_H * 0.5);
    let (start, from_side) = best_port(from, to_center);
    let (end, to_side) = best_port(to, from_center);
    let pad = sizing::EDGE_STUB_LEN;
    let perp = Vec2::new(-from_side.normal().y, from_side.normal().x);
    let s_stub = start + from_side.normal() * pad + perp * fan_offset;
    let e_stub = end + to_side.normal() * pad;

    let same_axis = from_side.is_horizontal() == to_side.is_horizontal();
    let world: Vec<Pos2> = if same_axis {
        // Square elbow between the stubs; siblings share their first stretch like a tree bus.
        let s_stub = start + from_side.normal() * pad;
        if from_side.is_horizontal() {
            let mid_x = (s_stub.x + e_stub.x) * 0.5;
            vec![
                start,
                s_stub,
                Pos2::new(mid_x, s_stub.y),
                Pos2::new(mid_x, e_stub.y),
                e_stub,
                end,
            ]
        } else {
            let mid_y = (s_stub.y + e_stub.y) * 0.5;
            vec![
                start,
                s_stub,
                Pos2::new(s_stub.x, mid_y),
                Pos2::new(e_stub.x, mid_y),
                e_stub,
                end,
            ]
        }
    } else {
        vec![start, s_stub, Pos2::new(e_stub.x, s_stub.y), e_stub, end]
    };

    rounded_polyline(&world, sizing::LINK_CORNER_RADIUS)
        .into_iter()
        .map(|p| world_to_screen(rect, p))
        .collect()
}

/// Zoom factor applied to the arrowhead size, clamped for a consistent appearance.
fn arrow_zoom(zoom: f32) -> f32 {
    zoom.clamp(
        constants::EDGE_STROKE_ZOOM_MIN,
        constants::EDGE_STROKE_ZOOM_MAX,
    )
}

/// Draw an edge-to-edge link with an arrowhead at the end.
pub(crate) fn draw_edge_path(painter: &egui::Painter, path: &[Pos2], stroke: Stroke, zoom: f32) {
    if path.len() < 2 {
        return;
    }
    painter.add(egui::Shape::line(path.to_vec(), stroke));

    let tip = *path.last().unwrap();
    let prev = path[path.len() - 2];
    let dir = tip - prev;
    if dir.length_sq() > 0.0 {
        let dir = dir.normalized();
        let side = Vec2::new(-dir.y, dir.x);
        // The arrowhead size scales with zoom level for consistent appearance.
        let len = sizing::EDGE_ARROW_LEN * arrow_zoom(zoom);
        let half_h = sizing::EDGE_ARROW_HALF_H * arrow_zoom(zoom);
        let p1 = tip - dir * len + side * half_h;
        let p2 = tip - dir * len - side * half_h;
        painter.add(egui::Shape::convex_polygon(
            vec![tip, p1, p2],
            stroke.color,
            Stroke::NONE,
        ));
    }
}

/// The grab handle of a link's arrowhead in screen space: its centre and hit radius.
/// Used to select an arrowhead or drag it onto another node to re-route the link.
pub(crate) fn arrowhead_handle(path: &[Pos2], zoom: f32) -> Option<(Pos2, f32)> {
    if path.len() < 2 {
        return None;
    }
    let tip = *path.last().unwrap();
    let dir = tip - path[path.len() - 2];
    if dir.length_sq() <= 0.0 {
        return None;
    }
    let len = sizing::EDGE_ARROW_LEN * arrow_zoom(zoom);
    let center = tip - dir.normalized() * len * 0.5;
    // Slightly larger than the drawn triangle so it is easy to grab.
    Some((center, (len * 0.75).max(8.0)))
}

/// Edge-to-edge paths/links use a "smart port" system where the connection point
/// on each node is dynamically chosen based on the relative position of other
/// node. This is called fresh every frame on live nodes layout coords.
pub(crate) fn best_port(pos: Pos2, target_center: Pos2) -> (Pos2, Side) {
    let center = pos + Vec2::new(sizing::NODE_CARD_W * 0.5, sizing::NODE_CARD_H * 0.5);
    let d = target_center - center;
    let dx = d.x.abs() / (sizing::NODE_CARD_W * 0.5).max(0.001);
    let dy = d.y.abs() / (sizing::NODE_CARD_H * 0.5).max(0.001);
    // Cards a full width apart side by side always link left/right, however far up or down.
    if dx >= dy || d.x.abs() >= sizing::NODE_CARD_W {
        if d.x >= 0.0 {
            (
                pos + Vec2::new(sizing::NODE_CARD_W, sizing::NODE_CARD_H * 0.5),
                Side::Right,
            )
        } else {
            (pos + Vec2::new(0.0, sizing::NODE_CARD_H * 0.5), Side::Left)
        }
    } else if d.y >= 0.0 {
        (
            pos + Vec2::new(sizing::NODE_CARD_W * 0.5, sizing::NODE_CARD_H),
            Side::Bottom,
        )
    } else {
        (pos + Vec2::new(sizing::NODE_CARD_W * 0.5, 0.0), Side::Top)
    }
}

/// Compute the minimum distance from point `p` to any segment of the polyline `path`.
/// This is used for edge hit-testing (e.g., right-click to delete an edge).
pub(crate) fn dist_to_polyline(p: Pos2, path: &[Pos2]) -> f32 {
    let mut best = f32::MAX;
    for w in path.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let len2 = ab.length_sq();
        let t = if len2 > 0.0 {
            ((p - a).dot(ab) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let proj = a + ab * t;
        best = best.min((p - proj).length());
    }
    best
}

/// The point a fraction `t` (0..=1) of the way along the polyline `path`, measured by length.
/// Used to put per-link controls (the Insert Stage "+") at the middle of a link.
pub(crate) fn polyline_point_at(path: &[Pos2], t: f32) -> Option<Pos2> {
    let total: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    if path.len() < 2 || total <= 0.0 {
        return path.first().copied();
    }
    let mut remaining = total * t.clamp(0.0, 1.0);
    for w in path.windows(2) {
        let seg = (w[1] - w[0]).length();
        if remaining <= seg && seg > 0.0 {
            return Some(w[0] + (w[1] - w[0]) * (remaining / seg));
        }
        remaining -= seg;
    }
    path.last().copied()
}

// ─── Private Helpers ──────────────────────────────────────────────

/// Make round the corners of a connecting line to avoid overlap.
fn rounded_polyline(points: &[Pos2], radius: f32) -> Vec<Pos2> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity(points.len() * 4);
    out.push(points[0]);
    for i in 1..points.len() - 1 {
        let prev = points[i - 1];
        let p = points[i];
        let next = points[i + 1];
        let in_len = (p - prev).length();
        let out_len = (next - p).length();
        let r = radius.min(in_len * 0.5).min(out_len * 0.5);
        if r < 0.5 {
            out.push(p);
            continue;
        }
        let dir_in = (p - prev) / in_len;
        let dir_out = (next - p) / out_len;
        let a = p - dir_in * r;
        let b = p + dir_out * r;
        const STEPS: usize = 6;
        for s in 0..=STEPS {
            let t = s as f32 / STEPS as f32;
            let q1 = a + (p - a) * t;
            let q2 = p + (b - p) * t;
            out.push(q1 + (q2 - q1) * t);
        }
    }
    out.push(*points.last().unwrap());
    out
}
