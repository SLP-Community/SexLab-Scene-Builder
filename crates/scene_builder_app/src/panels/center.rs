use egui::RichText;
use scene_builder_core::definitions::NanoID;

use crate::app::state::{PendingAction, SceneBuilderApp};
use crate::config::constants;
use crate::graph::nodes::layout::arrange_all_graph_nodes;
use crate::graph::structs::GraphAction;
use crate::theme::{colors, sizing};
use crate::widgets::common;
use crate::widgets::icons::dirty_icon;

const UNDO_SCOPE_TIP: &str = "Project, scene and stage-update changes \
                              (canvas changes are undone from the canvas dock)";

impl SceneBuilderApp {
    pub(crate) fn center_panel(&mut self, ui: &mut egui::Ui) {
        let Some(scene_id) = self.selected_scene.clone() else {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * sizing::NO_SCENE_CENTER_FRACTION);
                    ui.label(RichText::new("No scene loaded :(").weak());
                    ui.add_space(sizing::NO_SCENE_BTN_SPACING);
                    let dark = ui.visuals().dark_mode;
                    let size = egui::vec2(sizing::NO_SCENE_BTN_W, sizing::NO_SCENE_BTN_H);
                    let radius = egui::CornerRadius::same(sizing::NO_SCENE_BTN_RADIUS);
                    let new_scene = egui::Button::new("New Scene")
                        .stroke(egui::Stroke::new(
                            sizing::PANEL_STROKE,
                            colors::border(dark),
                        ))
                        .corner_radius(radius)
                        .min_size(size);
                    if ui.add(new_scene).clicked() {
                        self.add_blank_scene();
                    }
                    ui.add_space(sizing::NO_SCENE_BTN_GAP);
                    let import_slal = egui::Button::new("Import SLAL Dir")
                        .stroke(egui::Stroke::new(
                            sizing::PANEL_STROKE,
                            colors::border(dark),
                        ))
                        .corner_radius(radius)
                        .min_size(size);
                    if ui.add(import_slal).clicked() {
                        self.request_if_clean(PendingAction::ImportSLAL);
                    }
                });
            });
            return;
        };

        let can_save = self.can_save();
        let dirty = self.dirty;
        let can_undo = self.history.can_undo();
        let can_redo = self.history.can_redo();
        let mut open_editor: Option<NanoID> = None;
        let mut save = false;
        let mut undo = false;
        let mut redo = false;
        let mut discard = false;
        let mut rename: Option<String> = None;

        {
            let Some(scene) = self.package.get_scene_mut(&scene_id) else {
                ui.label("Scene missing");
                return;
            };

            // Two fixed strips: name | project actions (wrapping to two rows when the canvas is
            // narrow), each in an explicit rect so the actions can't push the name field around.
            let full = ui.available_rect_before_wrap();
            let row_h = ui.spacing().interact_size.y.max(sizing::TOOLBAR_ROW_H_MIN);
            let bar = sizing::top_bar_rects(full, row_h, ui.spacing().item_spacing.y);
            let (left_rect, right_rect) = (bar.left, bar.right);

            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(left_rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    ui.set_clip_rect(left_rect);
                    dirty_icon(ui, self.dirty, sizing::DIRTY_ICON_SIZE);
                    ui.add_space(sizing::DIRTY_ICON_SPACING);
                    let mut name = scene.name.clone();
                    let name_edit = egui::TextEdit::singleline(&mut name)
                        .frame(egui::Frame::NONE)
                        .char_limit(constants::SCENE_NAME_CHAR_LIMIT)
                        .hint_text("Scene Name")
                        .font(egui::FontId::proportional(sizing::SCENE_NAME_FONT_SIZE))
                        .desired_width(
                            (ui.available_width() - sizing::SCENE_NAME_WIDTH_PAD)
                                .max(sizing::SCENE_NAME_MIN_W),
                        );
                    let output = name_edit.show(ui);
                    if output.response.changed() {
                        rename = Some(name.clone());
                    }
                    common::select_all_on_focus(ui.ctx(), &output.response, &name);
                },
            );

            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(right_rect)
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
                |ui| {
                    ui.set_clip_rect(right_rect);
                    let accent = colors::accent(ui.visuals().dark_mode);
                    if ui
                        .add_enabled(
                            can_save,
                            egui::Button::new(RichText::new("Save").color(egui::Color32::WHITE))
                                .fill(accent),
                        )
                        .clicked()
                    {
                        save = true;
                    }
                    if ui
                        .add_enabled(dirty, egui::Button::new("Discard"))
                        .on_hover_text(
                            "Throw away every unsaved change and go back to the last saved state",
                        )
                        .clicked()
                    {
                        discard = true;
                    }
                    ui.separator();
                    if ui
                        .add_enabled(can_redo, egui::Button::new("\u{27f3} Redo"))
                        .on_hover_text(UNDO_SCOPE_TIP)
                        .clicked()
                    {
                        redo = true;
                    }
                    if ui
                        .add_enabled(can_undo, egui::Button::new("\u{27f2} Undo"))
                        .on_hover_text(UNDO_SCOPE_TIP)
                        .clicked()
                    {
                        undo = true;
                    }
                },
            );

            // Reserve the row; strip UIs are clipped so they must not expand width.
            let _ = ui.allocate_rect(
                egui::Rect::from_min_size(full.min, egui::vec2(full.width(), bar.height)),
                egui::Sense::hover(),
            );

            ui.separator();
        }

        if let Some(name) = rename {
            if let Some(scene) = self.package.get_scene_mut(&scene_id) {
                scene.name = name;
                self.mark_dirty();
            }
        }
        if save {
            self.save_project(ui.ctx(), false);
        }
        if undo && self.history.undo(&mut self.package) {
            self.mark_dirty();
        }
        if redo && self.history.redo(&mut self.package) {
            self.mark_dirty();
        }
        if discard {
            self.confirm_discard = true;
        }

        let action = {
            let Some(scene) = self.package.get_scene_mut(&scene_id) else {
                return;
            };
            let gv = Self::graph_view(&mut self.graph_views, &scene_id);
            egui::Frame::canvas(ui.style())
                .show(ui, |ui| gv.render_canvas_ui(ui, scene))
                .inner
        };

        match action {
            GraphAction::None => {}
            GraphAction::Select(id) => {
                self.selected_stage = Some(id.clone());
                Self::graph_view(&mut self.graph_views, &scene_id).selected = Some(id);
            }
            GraphAction::OpenEditor(id) => {
                open_editor = Some(id);
            }
            GraphAction::CloneStage(id) => {
                self.clone_stage_in_scene(&scene_id, &id);
            }
            GraphAction::CloneStageTo(id) => {
                self.clone_to = Some(id);
                self.clone_to_search.clear();
                self.reset_clone_to_state();
            }
            GraphAction::ClearCanvas => {
                self.confirm_clear_canvas = true;
            }
            GraphAction::SetRoot(id) => {
                self.set_scene_root(&scene_id, &id);
            }
            GraphAction::DeleteStage(id) => {
                self.delete_stage_from_scene(&scene_id, &id);
            }
            GraphAction::Arrange => {
                // Use the actual live canvas width so the layout reflows to fit what's
                // currently visible, instead of always wrapping at a fixed stage count.
                let canvas_w = Self::graph_view(&mut self.graph_views, &scene_id)
                    .last_canvas_rect
                    .width();
                let canvas_w = (canvas_w > sizing::REAL_CANVAS_MIN_W).then_some(canvas_w);
                // Node positions are view layout, not content: arranging is not an unsaved change.
                if let Some(scene) = self.package.get_scene_mut(&scene_id) {
                    arrange_all_graph_nodes(scene, canvas_w);
                }
                Self::graph_view(&mut self.graph_views, &scene_id).request_fit();
            }
            GraphAction::AddStage => {
                open_editor = self.add_stage_to_scene(&scene_id);
            }
            GraphAction::InsertStage { from, via } => {
                self.insert_stage_linked(&scene_id, &from, &via);
            }
            GraphAction::Dirty => {
                if let Some(id) =
                    Self::graph_view(&mut self.graph_views, &scene_id).selected.clone()
                {
                    self.selected_stage = Some(id);
                }
                self.mark_dirty();
            }
        }

        if let Some(stage_id) = open_editor {
            self.open_stage_editor(ui.ctx(), &scene_id, &stage_id);
        }
    }
}
