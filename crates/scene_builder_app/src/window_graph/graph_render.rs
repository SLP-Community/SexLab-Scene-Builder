//! Houses the main UI util and render functions for the GraphView.

use super::canvas_render;
use super::graph_structs::{backup_graph_snapshot, restore_graph_snapshot, GraphAction, GraphView};
use super::nodes_layout::{get_content_bound_rect, get_nodes_layout_hashmap};
use crate::app_prefs::constants;
use egui::{Pos2, Rect, Vec2};
use scene_builder_core::package::project::scene::Scene;

impl GraphView {
    /// Push current state onto the undo stack (clears redo).
    pub fn push_undo(&mut self, scene: &Scene) {
        self.undo_stack.push(backup_graph_snapshot(scene));
        self.redo_stack.clear();
        if self.undo_stack.len() > constants::GRAPH_UNDO_DEPTH {
            self.undo_stack.remove(0);
        }
    }

    /// Undo last graph change. Returns true if an action was undone.
    pub fn undo(&mut self, scene: &mut Scene) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(backup_graph_snapshot(scene));
        restore_graph_snapshot(scene, &prev);
        true
    }

    /// Redo last undone change. Returns true if an action was redone.
    pub fn redo(&mut self, scene: &mut Scene) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(backup_graph_snapshot(scene));
        restore_graph_snapshot(scene, &next);
        true
    }

    /// Request a view fit on the next frame (e.g., after switching scenes).
    pub fn request_fit(&mut self) {
        self.needs_fit = true;
    }

    /// Multiply current zoom by a factor (clamped to valid range).
    pub fn zoom_by(&mut self, factor: f32) {
        self.zoom = (self.zoom * factor).clamp(constants::ZOOM_MIN, constants::ZOOM_MAX);
    }

    /// Zoom keeping the world point under `screen_pos` fixed.
    pub fn zoom_at(&mut self, rect: Rect, screen_pos: Pos2, factor: f32) {
        let world = self.screen_to_world(rect, screen_pos);
        self.zoom = (self.zoom * factor).clamp(constants::ZOOM_MIN, constants::ZOOM_MAX);
        self.pan = (screen_pos - rect.center()) / self.zoom - world.to_vec2();
    }

    /// Center the view on the content without changing zoom.
    pub fn center_view(&mut self, scene: &Scene) {
        let nodes_pos = get_nodes_layout_hashmap(scene);
        if nodes_pos.is_empty() {
            self.pan = Vec2::ZERO;
            return;
        }
        let Some(bounds) = get_content_bound_rect(scene, &nodes_pos) else {
            return;
        };
        self.pan = -bounds.center().to_vec2();
    }

    /// Fit the view to show all content with padding.
    pub fn fit_view(&mut self, rect: Rect, scene: &Scene) {
        let nodes_pos = get_nodes_layout_hashmap(scene);
        if nodes_pos.is_empty() {
            self.pan = Vec2::ZERO;
            self.zoom = 1.0;
            return;
        }
        let Some(bounds) = get_content_bound_rect(scene, &nodes_pos) else {
            return;
        };
        let content_w = bounds.width().max(1.0);
        let content_h = bounds.height().max(1.0);
        let pad = constants::FIT_VIEW_PADDING;
        let avail_w = (rect.width() - pad * 2.0).max(1.0);
        let avail_h = (rect.height() - pad * 2.0).max(1.0);
        // Zoom so content fills the canvas.
        self.zoom = (avail_w / content_w).min(avail_h / content_h).clamp(
            constants::ZOOM_MIN,
            constants::ZOOM_MAX.min(constants::FIT_VIEW_MAX_ZOOM),
        );
        self.pan = -bounds.center().to_vec2();
    }

    /// Transform world coordinates to screen coordinates.
    pub fn world_to_screen(&self, rect: Rect, world: Pos2) -> Pos2 {
        rect.center() + (world.to_vec2() + self.pan) * self.zoom
    }

    /// Transform screen coordinates to world coordinates.
    pub fn screen_to_world(&self, rect: Rect, screen: Pos2) -> Pos2 {
        let v = (screen - rect.center()) / self.zoom - self.pan;
        Pos2::new(v.x, v.y)
    }

    /// Run the graph canvas UI (dock included) and return the resulting action.
    pub fn render_canvas_ui(&mut self, ui: &mut egui::Ui, scene: &mut Scene) -> GraphAction {
        canvas_render::render_graph_canvas_ui(self, ui, scene)
    }
}
