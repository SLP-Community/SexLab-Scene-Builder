//! Floating dock at the bottom centre of the graph canvas (undo/redo, arrange, view, lock,
//! zoom, clear).

use egui::{Button, Pos2, Rect, RichText};
use scene_builder_core::project::package::scene::Scene;

use super::super::structs::{GraphAction, GraphView};
use super::icons::{GraphToolbarIcon, toolbar_icon_button};
use crate::config::constants;
use crate::theme::{colors, sizing};

/// Canvas dock: Undo . Redo \| Arrange . Center . Fit . Lock \| ZoomIn . ZoomOut \| Clear.
/// `canvas` is the canvas rect the dock floats over.
pub(crate) fn render_graph_toolbar_ui(
    view: &mut GraphView,
    ui: &mut egui::Ui,
    scene: &mut Scene,
    canvas: Rect,
) -> GraphAction {
    let mut action = GraphAction::None;
    let mut dirty = false;

    egui::Area::new(egui::Id::unique("graph_canvas_dock"))
        .order(egui::Order::Middle)
        .pivot(egui::Align2::CENTER_BOTTOM)
        .fixed_pos(Pos2::new(
            canvas.center().x,
            canvas.bottom() - sizing::DOCK_MARGIN_BOTTOM,
        ))
        .constrain(true)
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style())
                .corner_radius(egui::CornerRadius::same(sizing::DOCK_RADIUS))
                .inner_margin(egui::Margin::symmetric(
                    sizing::DOCK_INNER_MARGIN_X,
                    sizing::DOCK_INNER_MARGIN_Y,
                ))
                .show(ui, |ui| {
                    ui.horizontal(|ui: &mut egui::Ui| {
                        ui.spacing_mut().item_spacing.x = sizing::TOOLBAR_ITEM_SPACING;
                        let btn_size = egui::vec2(sizing::TOOLBAR_BTN_W, sizing::TOOLBAR_BTN_H);

                        // Undo / Redo
                        if ui
                            .add_enabled(
                                !view.undo_stack.is_empty(),
                                Button::new("↺").small().min_size(btn_size),
                            )
                            .on_hover_text("Undo canvas change")
                            .clicked()
                        {
                            if view.undo(scene) {
                                dirty = true;
                            }
                        }
                        if ui
                            .add_enabled(
                                !view.redo_stack.is_empty(),
                                Button::new("↻").small().min_size(btn_size),
                            )
                            .on_hover_text("Redo canvas change")
                            .clicked()
                        {
                            if view.redo(scene) {
                                dirty = true;
                            }
                        }

                        ui.separator();

                        // Layout and view controls
                        if ui
                            .add_enabled_ui(!view.locked, |ui| {
                                toolbar_icon_button(
                                    ui,
                                    GraphToolbarIcon::ArrangeNodes,
                                    "Arrange nodes",
                                )
                            })
                            .inner
                            .clicked()
                        {
                            view.push_undo(scene);
                            action = GraphAction::Arrange;
                        }
                        if toolbar_icon_button(ui, GraphToolbarIcon::CenterNodes, "Center content")
                            .clicked()
                        {
                            view.center_view(scene);
                        }
                        if toolbar_icon_button(ui, GraphToolbarIcon::FitNodes, "Fit to screen")
                            .clicked()
                        {
                            if (view.last_canvas_rect.width() >= constants::TOOLBAR_FIT_MIN_CANVAS)
                                && (view.last_canvas_rect.height()
                                    >= constants::TOOLBAR_FIT_MIN_CANVAS)
                            {
                                view.fit_view(view.last_canvas_rect, scene);
                            } else {
                                view.request_fit();
                            }
                        }

                        // Lock toggle
                        let lock_tip = if view.locked {
                            "Unlock canvas"
                        } else {
                            "Lock canvas"
                        };
                        let lock_resp = toolbar_icon_button(
                            ui,
                            GraphToolbarIcon::Pin {
                                locked: view.locked,
                            },
                            lock_tip,
                        );
                        if lock_resp.clicked() {
                            view.locked = !view.locked;
                        }

                        ui.separator();

                        // Zoom buttons
                        if ui
                            .add_sized(btn_size, Button::new("+").small())
                            .on_hover_text("Zoom in")
                            .clicked()
                        {
                            view.zoom_by(constants::GRAPH_ZOOM_IN_FACTOR);
                        }
                        if ui
                            .add_sized(btn_size, Button::new("−").small())
                            .on_hover_text("Zoom out")
                            .clicked()
                        {
                            view.zoom_by(constants::GRAPH_ZOOM_OUT_FACTOR);
                        }

                        ui.separator();

                        // Clear button
                        if ui
                            .add_sized(
                                btn_size,
                                Button::new(RichText::new("✕").color(colors::BTN_DANGER)).small(),
                            )
                            .on_hover_text("Clear canvas")
                            .clicked()
                        {
                            action = GraphAction::ClearCanvas;
                        }
                    });
                });
        });

    if dirty && matches!(action, GraphAction::None) {
        action = GraphAction::Dirty;
    }

    action
}
