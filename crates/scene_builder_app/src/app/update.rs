use eframe::App;
use egui::{Key, KeyboardShortcut, Modifiers};
use scene_builder_core::project::ExportKind;

use crate::app::state::{PendingAction, SceneBuilderApp};
use crate::theme::{colors, sizing};
use crate::widgets::panel_collapse;

impl App for SceneBuilderApp {
    // Panel strokes and separators blend over this, so it must match the theme.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        self.poll_channels(ctx);

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.stage_editor_bridge.is_some() || self.prefs_bridge.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            } else if self.dirty {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending_after_confirm = Some(PendingAction::Quit);
                self.show_close_confirm = true;
            }
        }

        let title = self.window_title();
        let title_changed = ctx.data_mut(|d| {
            let last = d.get_temp_mut_or_default::<String>(egui::Id::unique("window_title"));
            if *last == title {
                false
            } else {
                last.clone_from(&title);
                true
            }
        });
        if title_changed {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        }

        if self.stage_editor_bridge.is_none() && self.prefs_bridge.is_none() {
            const SAVE_AS: KeyboardShortcut =
                KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S);
            const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
            const NEW: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
            const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
            const EXPORT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::B);
            const PREFERENCES: KeyboardShortcut =
                KeyboardShortcut::new(Modifiers::COMMAND, Key::Comma);
            if ctx.input_mut(|i| i.consume_shortcut(&SAVE_AS)) {
                self.save_project(ctx, true);
            } else if ctx.input_mut(|i| i.consume_shortcut(&SAVE)) && self.can_save() {
                self.save_project(ctx, false);
            }
            if ctx.input_mut(|i| i.consume_shortcut(&NEW)) {
                self.request_if_clean(PendingAction::New);
            }
            if ctx.input_mut(|i| i.consume_shortcut(&OPEN)) {
                self.request_if_clean(PendingAction::Open);
            }
            if ctx.input_mut(|i| i.consume_shortcut(&EXPORT)) {
                self.request_export(ExportKind::Both);
            }
            if ctx.input_mut(|i| i.consume_shortcut(&PREFERENCES)) {
                self.open_preferences();
            }
        }

        egui::Panel::top("menu").show(ui, |ui| {
            self.menu_bar(ui, ctx);
        });

        if !self.status_bar_dismissed {
            egui::Panel::bottom("status").resizable(false).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&self.status);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("\u{2715}")
                            .on_hover_text("Hide this bar (reappears on the next change)")
                            .clicked()
                        {
                            self.status_bar_dismissed = true;
                        }
                        ui.add_space(sizing::STATUS_BAR_SPACING);
                        ui.label(if self.dirty { "Modified" } else { "Saved" });
                    });
                });
            });
        }

        let dark = ctx.theme() == egui::Theme::Dark;
        let panel_stroke = egui::Stroke::new(sizing::PANEL_STROKE, colors::border(dark));
        let panel_fill = colors::palette(dark).panel_alt;
        self.auto_collapse_panels(ctx.content_rect().size());
        let screen_w = ctx.content_rect().width().max(sizing::SCREEN_W_FALLBACK);
        let left_range = sizing::left_sidebar_range(screen_w);
        let left_frame = egui::Frame::side_top_panel(&ctx.global_style())
            .fill(panel_fill)
            .inner_margin(egui::Margin::same(sizing::PANEL_MARGIN));
        let left_open = ctx.animate_bool_with_time(
            egui::Id::unique("left_panel_open"),
            !self.prefs.left_panel_collapsed,
            sizing::PANEL_ANIM_SECS,
        );
        if left_open <= 0.0 {
            let mut expand = false;
            egui::Panel::left("left_rail")
                .resizable(false)
                .exact_size(sizing::RAIL_THICKNESS)
                .frame(
                    egui::Frame::side_top_panel(&ctx.global_style())
                        .fill(panel_fill)
                        .inner_margin(egui::Margin::same(3)),
                )
                .show(ui, |ui| {
                    expand = panel_collapse::left_rail(ui, "Project & Scenes");
                });
            if expand {
                self.set_left_panel_collapsed(false);
            }
        } else if left_open < 1.0 {
            // Collapsing: start from the width the panel actually had (so a drag-collapse doesn't
            // pop back open first). Expanding: open to the saved width.
            let full_w = if self.prefs.left_panel_collapsed {
                self.left_last_w.max(sizing::RAIL_THICKNESS)
            } else {
                left_range.clamp(self.prefs.left_panel_width)
            };
            let w = egui::lerp(
                sizing::RAIL_THICKNESS..=full_w,
                sizing::ease_out_cubic(left_open),
            );
            egui::Panel::left("left")
                .resizable(false)
                .exact_size(w)
                .frame(left_frame)
                .show(ui, |ui| {
                    let inner_w =
                        full_w - f32::from(sizing::PANEL_MARGIN) * 2.0 - sizing::PANEL_STROKE * 2.0;
                    let full = egui::vec2(inner_w, ui.available_height());
                    sizing::reveal_child(ui, full, |ui| self.left_panel(ui));
                });
        } else {
            let left_resp = egui::Panel::left("left")
                .resizable(true)
                .default_size(left_range.clamp(self.prefs.left_panel_width))
                .size_range(left_range.drag_range())
                .frame(left_frame)
                .show(ui, |ui| {
                    self.left_panel(ui);
                });
            let w = left_resp.response.rect.width();
            self.left_last_w = w;
            if left_range.is_below_min(w) {
                // Dragged narrower than the minimum width: collapse instead.
                self.set_left_panel_collapsed(true);
            } else if let Some(new_w) =
                sizing::changed_enough_to_save(w, self.prefs.left_panel_width, left_range)
            {
                self.prefs.left_panel_width = new_w;
                self.prefs.save();
            }
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.global_style())
                    .fill(colors::shell_bg(dark))
                    .inner_margin(egui::Margin::same(sizing::CENTRAL_MARGIN)),
            )
            .show(ui, |ui| {
                if self.selected_scene.is_some() {
                    let inner_w = ui.available_width().max(sizing::MIN_INNER_DIM);

                    let panel_frame = egui::Frame::side_top_panel(&ctx.global_style())
                        .fill(panel_fill)
                        .stroke(panel_stroke)
                        .inner_margin(egui::Margin::same(sizing::PANEL_MARGIN));
                    let rail_frame_bottom = egui::Frame::side_top_panel(&ctx.global_style())
                        .fill(panel_fill)
                        .stroke(panel_stroke)
                        .inner_margin(egui::Margin::symmetric(6, 3));
                    let rail_frame_right = egui::Frame::side_top_panel(&ctx.global_style())
                        .fill(panel_fill)
                        .stroke(panel_stroke)
                        .inner_margin(egui::Margin::same(3));

                    // Bottom: Scene Positions panel (drag its top edge to resize or collapse)
                    let bottom_open = ctx.animate_bool_with_time(
                        egui::Id::unique("scene_positions_open"),
                        !self.prefs.bottom_panel_collapsed,
                        sizing::PANEL_ANIM_SECS,
                    );
                    if bottom_open <= 0.0 {
                        let count = self
                            .selected_scene
                            .as_ref()
                            .and_then(|id| self.package.get_scene(id))
                            .map_or(0, |s| s.positions.len());
                        let mut expand = false;
                        egui::Panel::bottom("scene_positions_rail")
                            .resizable(false)
                            .exact_size(sizing::RAIL_THICKNESS)
                            .frame(rail_frame_bottom)
                            .show(ui, |ui| {
                                expand = panel_collapse::bottom_rail(ui, "Scene Positions", count);
                            });
                        if expand {
                            self.set_bottom_panel_collapsed(false);
                        }
                    } else {
                        let bottom_range = sizing::bottom_panel_range(ui.available_height());
                        let animating = bottom_open < 1.0;
                        if animating {
                            // Collapse from the current height so a drag-collapse does not pop back open.
                            let full_h = if self.prefs.bottom_panel_collapsed {
                                self.bottom_last_h.max(sizing::RAIL_THICKNESS)
                            } else {
                                bottom_range.clamp(self.prefs.bottom_panel_height)
                            };
                            let h = egui::lerp(
                                sizing::RAIL_THICKNESS..=full_h,
                                sizing::ease_out_cubic(bottom_open),
                            );
                            egui::Panel::bottom("scene_positions_panel")
                                .resizable(false)
                                .exact_size(h)
                                .frame(panel_frame.clone())
                                .show(ui, |ui| {
                                    let inner_h = full_h
                                        - f32::from(sizing::PANEL_MARGIN) * 2.0
                                        - sizing::PANEL_STROKE * 2.0;
                                    let full = egui::vec2(ui.available_width(), inner_h);
                                    sizing::reveal_child(ui, full, |ui| self.positions_panel(ui));
                                });
                        } else {
                            let bottom_resp = egui::Panel::bottom("scene_positions_panel")
                                .resizable(true)
                                .default_size(bottom_range.clamp(self.prefs.bottom_panel_height))
                                .size_range(bottom_range.drag_range())
                                .frame(panel_frame.clone())
                                .show(ui, |ui| {
                                    // Pinned so the content can never make the panel grow by itself.
                                    sizing::pinned_child(ui, "scene_positions_body", |ui| {
                                        self.positions_panel(ui);
                                    });
                                });
                            let bh = bottom_resp.response.rect.height();
                            self.bottom_last_h = bh;
                            if bottom_range.is_below_min(bh) {
                                // Dragged lower than the minimum height: collapse instead.
                                self.set_bottom_panel_collapsed(true);
                            } else if let Some(new_h) = sizing::changed_enough_to_save(
                                bh,
                                self.prefs.bottom_panel_height,
                                bottom_range,
                            ) {
                                self.prefs.bottom_panel_height = new_h;
                                self.prefs.save();
                            }
                        }
                    }

                    // Right: Tags + Furniture panel (collapsible)
                    let right_open = ctx.animate_bool_with_time(
                        egui::Id::unique("tags_furniture_open"),
                        !self.prefs.right_panel_collapsed,
                        sizing::PANEL_ANIM_SECS,
                    );
                    let right_range = sizing::right_sidebar_range(inner_w);
                    if right_open <= 0.0 {
                        let mut expand = false;
                        egui::Panel::right("tags_furniture_rail")
                            .resizable(false)
                            .exact_size(sizing::RAIL_THICKNESS)
                            .frame(rail_frame_right)
                            .show(ui, |ui| {
                                expand = panel_collapse::right_rail(ui, "Tags & Furniture");
                            });
                        if expand {
                            self.set_right_panel_collapsed(false);
                        }
                    } else if right_open < 1.0 {
                        let full_w = if self.prefs.right_panel_collapsed {
                            self.right_last_w.max(sizing::RAIL_THICKNESS)
                        } else {
                            right_range.clamp(self.prefs.right_panel_width)
                        };
                        let w = egui::lerp(
                            sizing::RAIL_THICKNESS..=full_w,
                            sizing::ease_out_cubic(right_open),
                        );
                        egui::Panel::right("tags_furniture_panel")
                            .resizable(false)
                            .exact_size(w)
                            .frame(panel_frame.clone())
                            .show(ui, |ui| {
                                let inner_w = full_w
                                    - f32::from(sizing::PANEL_MARGIN) * 2.0
                                    - sizing::PANEL_STROKE * 2.0;
                                let full = egui::vec2(inner_w, ui.available_height());
                                sizing::reveal_child(ui, full, |ui| self.right_panel_body(ui));
                            });
                    } else {
                        let tags_panel = egui::Panel::right("tags_furniture_panel")
                            .resizable(true)
                            .default_size(right_range.clamp(self.prefs.right_panel_width))
                            .size_range(right_range.drag_range())
                            .frame(panel_frame.clone())
                            .show(ui, |ui| {
                                self.right_panel_body(ui);
                            });
                        let right_w = tags_panel.response.rect.width();
                        self.right_last_w = right_w;
                        if right_range.is_below_min(right_w) {
                            // Dragged narrower than the minimum width: collapse instead.
                            self.set_right_panel_collapsed(true);
                        } else if let Some(new_w) = sizing::changed_enough_to_save(
                            right_w,
                            self.prefs.right_panel_width,
                            right_range,
                        ) {
                            self.prefs.right_panel_width = new_w;
                            self.prefs.save();
                        }
                    }
                }

                // Center: scene graph / "no scene" placeholder
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .inner_margin(egui::Margin::same(sizing::GRAPH_CANVAS_MARGIN)),
                    )
                    .show(ui, |ui| {
                        sizing::clamp_ui_to_available(ui);
                        self.center_panel(ui);
                    });
            });

        self.poll_stage_editor_actions(ctx);
        self.maybe_render_stage_editor_viewport(ctx);
        self.maybe_render_preferences_viewport(ctx);
        self.block_input_behind_child_windows(ctx);
        self.poll_preferences_actions(ctx);
        self.poll_hkx_preview();
        self.modals(ctx);
        self.toasts.ui(ctx);
        self.wake_closing_stage_editor(ctx);
        self.wake_closing_preferences(ctx);

        // Persist the OS window geometry (size, position, maximized state).
        if self.prefs.capture_viewport(ctx) {
            self.prefs.save();
        }
    }
}

impl SceneBuilderApp {
    /// Scene Tags + nested Furniture sub-panel (shared by the settled and animating right panel).
    fn right_panel_body(&mut self, ui: &mut egui::Ui) {
        sizing::pinned_child(ui, "tags_furniture_body", |ui| {
            let w = ui.available_width().max(0.0);
            sizing::clamp_ui_to_available(ui);

            egui::Panel::bottom("furniture_section")
                .resizable(false)
                .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(
                    sizing::FURNITURE_MARGIN_H,
                    sizing::FURNITURE_MARGIN_V,
                )))
                .show(ui, |ui| {
                    self.furniture_panel_content(ui, w);
                });

            let tags_h = ui.available_height().max(0.0);
            ui.allocate_ui_with_layout(
                egui::vec2(w, tags_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_size(egui::vec2(w, tags_h));
                    ui.set_clip_rect(ui.max_rect());
                    self.tags_furniture_panel(ui);
                },
            );
        });
    }
}
