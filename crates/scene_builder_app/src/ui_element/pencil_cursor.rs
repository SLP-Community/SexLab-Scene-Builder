//! Pencil pointer drawn on the graph canvas while linking stages (the OS has no pencil cursor).

use egui::{Color32, Painter, Pos2, Shape, Stroke, Vec2};

/// Draw a pencil whose tip is at `tip`, leaning up and to the right.
pub(crate) fn draw_pencil_cursor(painter: &Painter, tip: Pos2) {
    let d = Vec2::new(0.7071, -0.7071);
    let n = Vec2::new(0.7071, 0.7071);
    let half_w = 2.8;
    let outline = Stroke::new(1.0, Color32::from_rgb(25, 25, 30));
    let at = |along: f32, across: f32| tip + d * along + n * across;

    let quad = |a: f32, b: f32, fill: Color32| {
        Shape::convex_polygon(
            vec![at(a, -half_w), at(a, half_w), at(b, half_w), at(b, -half_w)],
            fill,
            outline,
        )
    };
    painter.add(quad(7.0, 19.0, Color32::from_rgb(250, 204, 60)));
    painter.add(quad(19.0, 23.0, Color32::from_rgb(240, 130, 150)));
    painter.add(Shape::convex_polygon(
        vec![tip, at(7.0, -half_w), at(7.0, half_w)],
        Color32::from_rgb(235, 196, 148),
        outline,
    ));
    painter.add(Shape::convex_polygon(
        vec![tip, at(2.4, -0.9), at(2.4, 0.9)],
        Color32::from_rgb(25, 25, 30),
        Stroke::NONE,
    ));
}
