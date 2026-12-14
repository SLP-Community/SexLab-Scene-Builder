//! Rendering and routing utils for edge-to-edge links in the graph canvas.

use egui::{Pos2, Stroke, Vec2};

use crate::config::constants;
use crate::theme::sizing;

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
/// * `obstacles` - World rects of every *other* node. A link never runs behind them: when
///   the plain route would, it is re-routed through a free channel around them.
///
/// # Returns
/// A vector of screen-space points forming the edge-to-edge path with rounded corners.
pub(crate) fn compute_edge_path<F>(
    world_to_screen: F,
    rect: egui::Rect,
    from: Pos2,
    to: Pos2,
    fan_offset: f32,
    obstacles: &[egui::Rect],
) -> Vec<Pos2>
where
    F: Fn(egui::Rect, Pos2) -> Pos2,
{
    let world = route_world_path(from, to, fan_offset, obstacles);
    rounded_polyline(&world, sizing::LINK_CORNER_RADIUS)
        .into_iter()
        .map(|p| world_to_screen(rect, p))
        .collect()
}

/// World-space bounding box of a link's routed path (including any detour around nodes in
/// `obstacles`), so fit / centre can include links that run outside the nodes' own bounds.
pub(crate) fn edge_world_bounds(from: Pos2, to: Pos2, obstacles: &[egui::Rect]) -> egui::Rect {
    egui::Rect::from_points(&route_world_path(from, to, 0.0, obstacles))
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
    let side = if dx >= dy || d.x.abs() >= sizing::NODE_CARD_W {
        if d.x >= 0.0 { Side::Right } else { Side::Left }
    } else if d.y >= 0.0 {
        Side::Bottom
    } else {
        Side::Top
    };
    (port_point(pos, side), side)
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

const ALL_SIDES: [Side; 4] = [Side::Right, Side::Left, Side::Bottom, Side::Top];

/// The middle of `side` of the node card whose top-left is `pos`.
fn port_point(pos: Pos2, side: Side) -> Pos2 {
    let (w, h) = (sizing::NODE_CARD_W, sizing::NODE_CARD_H);
    match side {
        Side::Right => pos + Vec2::new(w, h * 0.5),
        Side::Left => pos + Vec2::new(0.0, h * 0.5),
        Side::Bottom => pos + Vec2::new(w * 0.5, h),
        Side::Top => pos + Vec2::new(w * 0.5, 0.0),
    }
}

fn card_rect(pos: Pos2) -> egui::Rect {
    egui::Rect::from_min_size(pos, Vec2::new(sizing::NODE_CARD_W, sizing::NODE_CARD_H))
}

/// Orthogonal world-space route for one link, avoiding every node in `obstacles`.
///
/// The usual smart-port route is used whenever it is clear. Otherwise every combination of
/// ports is tried (this is what takes a link from the first to the last card of a row
/// underneath/above the cards in between instead of straight through them, where it would be
/// hidden behind the nodes and on top of the neighbouring links) and the cheapest clear one wins.
fn route_world_path(from: Pos2, to: Pos2, fan_offset: f32, obstacles: &[egui::Rect]) -> Vec<Pos2> {
    let from_r = card_rect(from);
    let to_r = card_rect(to);
    let (_, from_side) = best_port(from, to_r.center());
    let (_, to_side) = best_port(to, from_r.center());
    let default = build_route(from, to, from_side, to_side, fan_offset, obstacles);
    if route_hits(&default, from_r, to_r, obstacles) == 0 {
        return default;
    }
    let mut best_cost = route_cost(&default, from_r, to_r, obstacles);
    let mut best = default;
    for fs in ALL_SIDES {
        for ts in ALL_SIDES {
            if fs == from_side && ts == to_side {
                continue;
            }
            let cand = build_route(from, to, fs, ts, 0.0, obstacles);
            let mut cost = route_cost(&cand, from_r, to_r, obstacles);
            // Prefer clean same-axis routes over ones that turn into the target's flank.
            if fs.is_horizontal() != ts.is_horizontal() {
                cost += 120.0;
            }
            if cost < best_cost {
                best_cost = cost;
                best = cand;
            }
        }
    }
    best
}

/// Build the orthogonal route leaving `from` by `fs` and entering `to` by `ts`.
fn build_route(
    from: Pos2,
    to: Pos2,
    fs: Side,
    ts: Side,
    fan_offset: f32,
    obstacles: &[egui::Rect],
) -> Vec<Pos2> {
    let pad = sizing::EDGE_STUB_LEN;
    let start = port_point(from, fs);
    let end = port_point(to, ts);
    let s_stub = start + fs.normal() * pad;
    let e_stub = end + ts.normal() * pad;

    let pts = if fs.is_horizontal() != ts.is_horizontal() {
        // One bend: fan sibling links apart on their way out.
        let perp = Vec2::new(-fs.normal().y, fs.normal().x);
        let s_stub = s_stub + perp * fan_offset;
        vec![start, s_stub, Pos2::new(e_stub.x, s_stub.y), e_stub, end]
    } else if fs.is_horizontal() {
        let x = if fs != ts {
            (s_stub.x + e_stub.x) * 0.5
        } else {
            // Both ports face the same way: run a vertical channel beyond both stubs and
            // beyond any node standing in that band.
            let (lo, hi) = (s_stub.y.min(e_stub.y), s_stub.y.max(e_stub.y));
            let band = obstacles.iter().filter(|o| o.min.y <= hi && o.max.y >= lo);
            if fs == Side::Right {
                band.fold(s_stub.x.max(e_stub.x), |m, o| m.max(o.max.x + pad))
            } else {
                band.fold(s_stub.x.min(e_stub.x), |m, o| m.min(o.min.x - pad))
            }
        };
        vec![
            start,
            s_stub,
            Pos2::new(x, s_stub.y),
            Pos2::new(x, e_stub.y),
            e_stub,
            end,
        ]
    } else {
        let y = if fs != ts {
            (s_stub.y + e_stub.y) * 0.5
        } else {
            // Same-facing vertical ports: a horizontal channel below (or above) everything
            // standing between the two cards.
            let (lo, hi) = (s_stub.x.min(e_stub.x), s_stub.x.max(e_stub.x));
            let band = obstacles.iter().filter(|o| o.min.x <= hi && o.max.x >= lo);
            if fs == Side::Bottom {
                band.fold(s_stub.y.max(e_stub.y), |m, o| m.max(o.max.y + pad))
            } else {
                band.fold(s_stub.y.min(e_stub.y), |m, o| m.min(o.min.y - pad))
            }
        };
        vec![
            start,
            s_stub,
            Pos2::new(s_stub.x, y),
            Pos2::new(e_stub.x, y),
            e_stub,
            end,
        ]
    };
    dedup_points(pts)
}

/// Drop consecutive duplicate points (zero-length segments).
fn dedup_points(pts: Vec<Pos2>) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = Vec::with_capacity(pts.len());
    for p in pts {
        if out.last().map_or(true, |l| l.distance(p) > 0.01) {
            out.push(p);
        }
    }
    out
}

/// How many (segment, node) pairs of `path` overlap: other nodes (with a little clearance)
/// and the link's own two cards (their interior; touching the border to attach is fine).
fn route_hits(
    path: &[Pos2],
    from_r: egui::Rect,
    to_r: egui::Rect,
    obstacles: &[egui::Rect],
) -> usize {
    let mut hits = 0;
    for w in path.windows(2) {
        let seg = egui::Rect::from_two_pos(w[0], w[1]);
        hits += obstacles.iter().filter(|o| o.expand(6.0).intersects(seg)).count();
        hits += [from_r, to_r]
            .iter()
            .filter(|o| o.shrink(3.0).intersects(seg))
            .count();
    }
    hits
}

/// Lower is better: any overlap dominates, then length, then number of bends.
fn route_cost(
    path: &[Pos2],
    from_r: egui::Rect,
    to_r: egui::Rect,
    obstacles: &[egui::Rect],
) -> f32 {
    let len: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let bends = path
        .windows(3)
        .filter(|w| {
            let (a, b) = (w[1] - w[0], w[2] - w[1]);
            (a.x * b.y - a.y * b.x).abs() > 0.01
        })
        .count() as f32;
    route_hits(path, from_r, to_r, obstacles) as f32 * 100_000.0 + len + bends * 30.0
}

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
