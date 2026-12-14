use super::editor_form;
use super::editor_states::{StageEditorAction, StageEditorState};
use super::validation::try_validate;
use crate::app_main::app_base::SceneBuilderApp;
use crate::ui_base::{colors, sizing};
use crate::ui_element::{hkx_field, panel_collapse};
use crate::window_graph::nodes_layout;
use crate::window_stage::preview::{state::Shared, view::panel as preview_panel};
use egui::{Context, ViewportBuilder, ViewportCommand, ViewportId};
use scene_builder_core::definitions::NanoID;
use scene_builder_core::package::project::scene::stage::Stage;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    {Arc, Mutex},
};

/// Shared state between the main viewport and the stage editor child viewport.
pub(crate) struct StageEditorBridge {
    pub editor: StageEditorState,
    pub custom_tags: Vec<String>,
    pub custom_position_tags: Vec<String>,
    pub pending_action: Option<StageEditorAction>,
    /// HKX preview panel expanded (collapsed by default).
    pub preview_open: bool,
    /// What the OS window is currently sized for (`preview_open` as of the last resize).
    sized_for_preview: bool,
}

impl SceneBuilderApp {
    /// Editor state for `stage_id`, built from the package as it is now.
    fn build_stage_editor(&self, scene_id: &NanoID, stage_id: &NanoID) -> Option<StageEditorState> {
        let scene = self.package.get_scene(scene_id)?;
        let stage = scene.get_stage(stage_id)?;
        let is_branch_target = scene
            .graph
            .values()
            .any(|n| n.dest.len() > 1 && n.dest.contains(stage_id));
        let stage_list = scene
            .stages
            .iter()
            .map(|s| (s.id.clone(), s.name.clone()))
            .collect();
        Some(StageEditorState::new(
            scene_id.clone(),
            stage.clone(),
            scene.positions.clone(),
            scene.tags.clone(),
            is_branch_target,
            stage_list,
        ))
    }

    /// Write the editor's draft back into the package. Returns the stage and the scene's tags
    /// as the package now holds them (shared stage tags are promoted to the scene).
    fn commit_stage_editor(&mut self, editor: &StageEditorState) -> Option<(Stage, Vec<String>)> {
        let stage = editor.draft.clone();
        let stage_id = stage.id.clone();
        let edited;
        let scene = self.package.get_scene_mut(&editor.scene_id)?;
        let before = (scene.tags.clone(), scene.stages.clone());
        if let Some(existing) = scene.get_stage_mut(&stage.id) {
            // Updating without changing anything doesn't count as editing a copied stage.
            edited = serde_json::to_string(&*existing).ok() != serde_json::to_string(&stage).ok();
            *existing = stage.clone();
        } else {
            edited = true;
            let idx = scene.stages.len();
            nodes_layout::ensure_graph_node(scene, &stage.id, idx);
            scene.stages.push(stage);
        }
        scene.positions = editor.positions_info.clone();
        scene.promote_universal_stage_tags();
        let committed = scene.get_stage(&stage_id).cloned();
        let tags = scene.tags.clone();
        let changed = scene.tags != before.0 || scene.stages != before.1;
        if changed {
            self.history
                .record_stage_update(editor.scene_id.clone(), before.0, before.1, &self.package);
        }
        self.mark_dirty();
        self.status = "Stage updated".into();
        if edited {
            Self::graph_view(&mut self.graph_views, &editor.scene_id)
                .unedited
                .remove(&stage_id);
        }
        committed.map(|stage| (stage, tags))
    }

    pub(crate) fn open_stage_editor(
        &mut self,
        ctx: &Context,
        scene_id: &NanoID,
        stage_id: &NanoID,
    ) {
        let Some(editor) = self.build_stage_editor(scene_id, stage_id) else {
            return;
        };
        self.stage_editor = Some(editor.clone());
        let vp_id = ViewportId::from_hash_of(("stage_editor", stage_id.0.as_str()));
        self.stage_editor_viewport_id = Some(vp_id);
        self.stage_editor_close_signal = Some(Arc::new(AtomicBool::new(false)));
        self.stage_editor_bridge = Some(Arc::new(Mutex::new(StageEditorBridge {
            editor,
            custom_tags: self.prefs.custom_tags.clone(),
            custom_position_tags: self.prefs.custom_position_tags.clone(),
            pending_action: None,
            preview_open: self.prefs.hkx_preview_open,
            sized_for_preview: self.prefs.hkx_preview_open,
        })));
        // Remembered from a previous session: bring the preview panel back up already expanded.
        if self.prefs.hkx_preview_open {
            self.open_hkx_preview(ctx, 0);
        }
    }

    /// Register child viewport's render callback (called every frame from main viewport).
    pub(crate) fn maybe_render_stage_editor_viewport(&mut self, ctx: &Context) {
        let Some(vp_id) = self.stage_editor_viewport_id else {
            return;
        };

        // If the close signal was set on a previous frame, the child viewport's
        // callback has already had a chance to send ViewportCommand::Close.
        // Clean up our state now.
        if self
            .stage_editor_close_signal
            .as_ref()
            .map_or(false, |s| s.load(Ordering::Relaxed))
        {
            self.stage_editor_viewport_id = None;
            self.stage_editor_bridge = None;
            self.stage_editor_close_signal = None;
            self.hkx_preview = None;
            return;
        }

        let Some(bridge) = self.stage_editor_bridge.clone() else {
            return;
        };
        let close_signal = self
            .stage_editor_close_signal
            .as_ref()
            .expect("close_signal must exist when bridge does")
            .clone();
        let snapshot = self.stage_snapshot.clone();
        let preview = self.hkx_preview_shared();
        let hkx_index = self.hkx_index.clone();
        let preview_open_now = bridge.lock().unwrap().preview_open;
        let size = sizing::stage_editor_window_size(preview_open_now);
        ctx.show_viewport_deferred(
            vp_id,
            ViewportBuilder::default()
                .with_title("Edit Stage")
                .with_inner_size(size)
                .with_min_inner_size(size)
                .with_max_inner_size(size)
                .with_resizable(false)
                .with_maximize_button(false)
                .with_always_on_top(),
            move |ui, _class| {
                // `show_viewport_deferred` hands the callback `Deferred` (a real
                // separate OS window) or `Embedded` (fallback). Both need content
                // drawn — there is nothing to gate on here.
                let ctx = ui.ctx().clone();
                if close_signal.load(Ordering::Relaxed) {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    return;
                }
                let mut b = bridge.lock().unwrap();
                // User pressed X on the OS window.
                if ctx.input(|i| i.viewport().close_requested()) {
                    if b.editor.is_dirty() {
                        ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                        b.editor.confirm_close = true;
                    } else {
                        b.pending_action = Some(StageEditorAction::Cancel);
                        ctx.request_repaint_of(egui::ViewportId::ROOT);
                    }
                    return;
                }
                let prompt_was_open = b.editor.confirm_close;
                // Resize the fixed-size window when the preview panel is toggled.
                if b.preview_open != b.sized_for_preview {
                    b.sized_for_preview = b.preview_open;
                    let size = sizing::stage_editor_window_size(b.preview_open);
                    ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(size));
                    ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(size));
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
                    ctx.request_repaint();
                }
                let want = sizing::stage_editor_window_size(b.preview_open);
                if ctx
                    .input(|i| i.viewport().inner_rect)
                    .is_some_and(|r| (r.size() - want).abs().max_elem() > 2.0)
                {
                    ctx.request_repaint();
                }
                preview_side_panel(ui, &mut b, preview.as_ref());
                egui::CentralPanel::default().show(ui, |ui| {
                    // Destructure through a single deref of the MutexGuard so each
                    // field below is a plain `&mut T`.
                    let StageEditorBridge {
                        editor,
                        custom_tags,
                        custom_position_tags,
                        pending_action,
                        ..
                    } = &mut *b;
                    hkx_field::begin_hover_frame(ui.ctx());
                    let action = editor_form::editor_form(
                        ui,
                        editor,
                        custom_tags,
                        custom_position_tags,
                        &hkx_index,
                    );
                    if !editor.confirm_close {
                        if action == StageEditorAction::Cancel && editor.is_dirty() {
                            editor.confirm_close = true;
                        } else if action != StageEditorAction::None {
                            *pending_action = Some(action);
                        }
                    }
                    // Let the HKX preview follow what is being edited (all actors + active tab).
                    // A suggestion hovered in a field's dropdown is previewed in its place.
                    let hover = hkx_field::take_hover(ui.ctx()).map(|h| (h.tab, h.slot, h.stem));
                    let changed = snapshot.lock().map_or(false, |mut s| {
                        let stage_changed = s.update(&editor.draft, editor.active_tab);
                        let hover_changed = s.set_hover(hover);
                        stage_changed || hover_changed
                    });
                    if changed {
                        ui.ctx().request_repaint();
                    }
                });
                if b.editor.confirm_close {
                    unsaved_prompt(&ctx, &mut b, prompt_was_open);
                }
                // Actions are carried out by the main window, which sleeps until woken.
                if b.pending_action.is_some() {
                    ctx.request_repaint_of(egui::ViewportId::ROOT);
                }
            },
        );
    }

    /// The stage editor is modal: while it is open nothing in the main window may be
    /// edited. The window is drawn as usual, with an invisible layer over it that takes
    /// every click, drag and scroll. It sits below dialogs and toasts, which stay usable.
    pub(crate) fn block_input_behind_stage_editor(&mut self, ctx: &Context) {
        if self.stage_editor_bridge.is_none() {
            return;
        }
        // A text field focused before the editor opened must not keep taking keystrokes.
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("stage_editor_input_blocker"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .constrain(false)
            .interactable(true)
            .show(ctx, |ui| {
                ui.allocate_response(screen.size(), egui::Sense::click_and_drag())
                    .on_hover_cursor(egui::CursorIcon::NotAllowed);
            });
    }

    /// Poll the bridge for actions produced by the child viewport's callback.
    /// Called from the main viewport's update, **after**
    /// `maybe_render_stage_editor_viewport`.
    pub(crate) fn poll_stage_editor_actions(&mut self, ctx: &Context) {
        let bridge = match &self.stage_editor_bridge {
            Some(b) => b.clone(),
            None => return,
        };
        let mut b = bridge.lock().unwrap();
        // Sync custom tag changes back to prefs regardless of action.
        if b.editor.custom_tags_changed {
            b.editor.custom_tags_changed = false;
            self.prefs.custom_tags = b.custom_tags.clone();
            self.prefs.save();
        }
        if b.editor.custom_pos_tags_changed {
            b.editor.custom_pos_tags_changed = false;
            self.prefs.custom_position_tags = b.custom_position_tags.clone();
            self.prefs.save();
        }
        // Remember the preview panel's collapsed/expanded state for next time, regardless of action.
        if b.preview_open != self.prefs.hkx_preview_open {
            self.prefs.hkx_preview_open = b.preview_open;
            self.prefs.save();
        }
        let Some(action) = b.pending_action.take() else {
            return;
        };
        // Opening the preview locks the bridge itself, so it happens after `b` is released.
        let mut preview_request = None;
        match action {
            StageEditorAction::None => {}
            StageEditorAction::Cancel => {
                self.close_stage_editor();
            }
            StageEditorAction::Update => {
                if let Some((stage, scene_tags)) = self.commit_stage_editor(&b.editor) {
                    b.editor.mark_updated(stage, scene_tags);
                }
            }
            StageEditorAction::UpdateAndClose => {
                self.commit_stage_editor(&b.editor);
                self.close_stage_editor();
            }
            StageEditorAction::SwitchStage { index } => {
                // The switcher is disabled while the draft has pending edits, so nothing is lost here.
                let scene_id = b.editor.scene_id.clone();
                let target = b.editor.stage_list.get(index).map(|(id, _)| id.clone());
                if let Some(new) = target.and_then(|id| self.build_stage_editor(&scene_id, &id)) {
                    self.stage_editor = Some(new.clone());
                    b.editor = new;
                }
            }
            StageEditorAction::PickHkx { tab, event_idx } => {
                self.spawn_position_hkx_dialog(tab, event_idx);
            }
            StageEditorAction::PreviewHkx { tab } => {
                preview_request = Some(tab);
            }
        }
        drop(b);
        if let Some(vp) = self.stage_editor_viewport_id {
            ctx.request_repaint_of(vp);
        }
        if let Some(tab) = preview_request {
            self.open_hkx_preview(ctx, tab);
        }
    }

    /// After a close was signalled, wake the editor window (to close itself) and this one (to
    /// clean up); both would otherwise sleep until the mouse moves over them.
    pub(crate) fn wake_closing_stage_editor(&self, ctx: &Context) {
        let closing = self
            .stage_editor_close_signal
            .as_ref()
            .is_some_and(|s| s.load(Ordering::Relaxed));
        if !closing {
            return;
        }
        if let Some(vp) = self.stage_editor_viewport_id {
            ctx.request_repaint_of(vp);
        }
        ctx.request_repaint();
    }

    /// Signal the child viewport to close.
    pub(crate) fn close_stage_editor(&mut self) {
        self.stage_editor = None;
        if let Some(sig) = &self.stage_editor_close_signal {
            sig.store(true, Ordering::Relaxed);
        }
        // Cleanup happens in maybe_render_stage_editor_viewport on the next frame.
    }
}

fn unsaved_prompt(ctx: &Context, b: &mut StageEditorBridge, dismissable_with_esc: bool) {
    egui::Window::new("Pending changes")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label("Update the stage with your changes before closing?");
            ui.horizontal(|ui| {
                if ui.button("Update").clicked() {
                    b.editor.confirm_close = false;
                    if try_validate(&mut b.editor) != StageEditorAction::None {
                        b.pending_action = Some(StageEditorAction::UpdateAndClose);
                    }
                }
                if ui.button("Discard").clicked() {
                    b.editor.confirm_close = false;
                    b.pending_action = Some(StageEditorAction::Cancel);
                }
                if ui.button("Keep editing").clicked() {
                    b.editor.confirm_close = false;
                }
            });
        });
    if dismissable_with_esc && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        b.editor.confirm_close = false;
    }
}

/// Right-docked HKX preview: a slim rail when collapsed, the live panel when expanded.
fn preview_side_panel(ui: &mut egui::Ui, b: &mut StageEditorBridge, preview: Option<&Shared>) {
    let ctx = ui.ctx().clone();
    let dark = ctx.global_style().visuals.dark_mode;
    let gap = sizing::STAGE_EDITOR_PANEL_GAP as i8;
    // The panel itself paints the window background (so the inset gap is not left unpainted);
    // the visible card is a nested frame inset like the form (top/bottom/right).
    let outer = || {
        egui::Frame::new()
            .fill(ctx.global_style().visuals.panel_fill)
            .inner_margin(egui::Margin {
                left: 0,
                right: gap,
                top: gap,
                bottom: gap,
            })
    };
    let card = |margin: i8| {
        egui::Frame::side_top_panel(&ctx.global_style())
            .fill(colors::panel_bg(dark))
            .stroke(egui::Stroke::new(
                sizing::PANEL_STROKE,
                colors::border(dark),
            ))
            .inner_margin(egui::Margin::same(margin))
    };
    match preview.filter(|_| b.preview_open) {
        Some(sh) => {
            let collapse = egui::Panel::right("stage_hkx_preview")
                .resizable(false)
                .exact_size(sizing::stage_editor_preview_w())
                .frame(outer())
                .show_separator_line(false)
                .show(ui, |ui| {
                    card(sizing::PANEL_MARGIN)
                        .show(ui, |ui| {
                            ui.set_min_size(ui.available_size());
                            preview_panel::show(ui, sh)
                        })
                        .inner
                })
                .inner;
            if collapse {
                b.preview_open = false;
            }
        }
        None => {
            let expand = egui::Panel::right("stage_hkx_rail")
                .resizable(false)
                .exact_size(sizing::stage_editor_rail_w())
                .frame(outer())
                .show_separator_line(false)
                .show(ui, |ui| {
                    card(3)
                        .show(ui, |ui| {
                            ui.set_min_size(ui.available_size());
                            panel_collapse::left_rail(ui, "HKX Preview")
                        })
                        .inner
                })
                .inner;
            // The preview is created on first open (needs the main app), so ask for it.
            if expand {
                let tab = b.editor.active_tab;
                b.pending_action = Some(StageEditorAction::PreviewHkx { tab });
            }
        }
    }
}
