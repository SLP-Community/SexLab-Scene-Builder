//! Draw the background mesh grid for graph canvas; adapts to zoom level.

use crate::config::constants;
use crate::theme::colors;
use crate::theme::sizing;
use egui::{Pos2, Rect, Stroke, Vec2};

pub(crate) fn draw_canvas_bg_mesh_grid(
    painter: &egui::Painter,
    rect: Rect,
    pan: Vec2,
    zoom: f32,
    dark: bool,
) {
    let mut step_world = sizing::GRID_STEP;
    while step_world * zoom < constants::GRID_MIN_SCREEN_STEP {
        step_world *= 2.0;
        if step_world > sizing::GRID_STEP * constants::GRID_MAX_STEP_MULTIPLIER {
            break;
        }
    }
    let step = step_world * zoom;

    let dot = colors::palette(dark).graph.grid_dot;
    let major_line = colors::palette(dark).graph.grid_major_line;

    let origin = rect.center() + pan * zoom;
    let start_x = ((rect.left() - origin.x) / step).floor() as i32 - 1;
    let end_x = ((rect.right() - origin.x) / step).ceil() as i32 + 1;
    let start_y = ((rect.top() - origin.y) / step).floor() as i32 - 1;
    let end_y = ((rect.bottom() - origin.y) / step).ceil() as i32 + 1;

    for i in start_x..=end_x {
        let x = origin.x + i as f32 * step;
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0_f32, major_line),
        );
    }
    for j in start_y..=end_y {
        let y = origin.y + j as f32 * step;
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(1.0_f32, major_line),
        );
        for i in start_x..=end_x {
            let x = origin.x + i as f32 * step;
            painter.circle_filled(Pos2::new(x, y), constants::GRID_DOT_RADIUS, dot);
        }
    }
}
