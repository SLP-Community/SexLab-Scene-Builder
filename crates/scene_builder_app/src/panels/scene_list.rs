use egui::RichText;
use scene_builder_core::definitions::NanoID;

use crate::app::state::SceneBuilderApp;
use crate::config::constants;
use crate::theme::{colors, sizing};
use crate::widgets::panel_collapse::{self, Chevron};

impl SceneBuilderApp {
    /// Left column: package info + scene list. The body is pinned to the panel's width so long
    /// scene names can never make the panel report (and reserve) more width than it was given.
    pub(crate) fn left_panel(&mut self, ui: &mut egui::Ui) {
        sizing::pinned_child(ui, "left_panel_body", |ui| self.left_panel_body(ui));
    }

    fn left_panel_body(&mut self, ui: &mut egui::Ui) {
        // Whole header row is the collapse target, drawn like the right and bottom panels'
        // headers (chevron at the edge, title, hover highlight).
        let header_rect = egui::Rect::from_min_size(
            ui.available_rect_before_wrap().min,
            egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
        );
        let header_resp = ui
            .interact(
                header_rect,
                ui.scope_id().with("left_panel_header"),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Hide panel");
        panel_collapse::paint_rail_header(
            ui,
            header_rect,
            "Project & Scenes",
            None,
            Chevron::Left,
            header_resp.hovered(),
        );
        ui.allocate_rect(header_rect, egui::Sense::hover());
        if header_resp.clicked() {
            self.set_left_panel_collapsed(true);
            return;
        }
        ui.add_space(ui.spacing().item_spacing.y);

        let full = ui.available_width();
        let muted = colors::text_muted(ui.visuals().dark_mode);

        if self.slal_candidates.len() > 1 {
            self.slal_candidate_dropdown(ui, full);
        }

        let mut changed = false;
        let mut fields = vec![(&mut self.package.pack_name, "Package Name")];
        if !self.slal_candidates.is_empty() {
            fields.push((&mut self.package.anim_dir_name, "AnimDir Name"));
        }
        fields.push((&mut self.package.pack_author, "Author Name"));
        fields.push((&mut self.package.pack_version, "Pack Version"));
        for (value, hint) in fields {
            if ui
                .add(
                    egui::TextEdit::singleline(value)
                        .hint_text(RichText::new(hint).color(muted).italics())
                        .desired_width(full),
                )
                .changed()
            {
                changed = true;
            }
        }
        if changed {
            self.mark_dirty();
        }

        ui.separator();

        if ui.add(egui::Button::new("+  New Scene").frame(false)).clicked() {
            self.scene_search.clear();
            self.add_blank_scene();
        }

        ui.add(
            egui::TextEdit::singleline(&mut self.scene_search)
                .hint_text(RichText::new("Search scenes").color(muted).italics())
                .desired_width(full),
        );

        let mut to_delete: Option<NanoID> = None;
        let mut to_select: Option<NanoID> = None;
        let count = self.package.scenes.len();
        let header = if count > 0 {
            format!("Scenes ({count})")
        } else {
            "Scenes".to_string()
        };
        let query = self.scene_search.to_lowercase();
        let mut scenes: Vec<_> = self
            .package
            .scenes
            .iter()
            .map(|(id, scene)| {
                let label = if scene.name.is_empty() {
                    id.0.clone()
                } else {
                    scene.name.clone()
                };
                (id, scene, label)
            })
            .filter(|(_, _, label)| label.to_lowercase().contains(&query))
            .collect();
        scenes.sort_by_cached_key(|(_, _, label)| {
            let words: Vec<_> = label.split_whitespace().collect();
            words.join(" ").to_lowercase()
        });

        let mut scroll_rect = ui.available_rect_before_wrap();
        scroll_rect.max.x += f32::from(sizing::PANEL_MARGIN);
        let mut scroll_ui =
            ui.new_child(egui::UiBuilder::new().max_rect(scroll_rect).layout(*ui.layout()));
        scroll_ui.set_clip_rect(scroll_rect);
        scroll_ui.visuals_mut().indent_has_left_vline = false;
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .show(&mut scroll_ui, |ui| {
                ui.set_max_width(ui.available_width() - f32::from(sizing::PANEL_MARGIN));
                egui::CollapsingHeader::new(RichText::new(header).strong())
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = sizing::SCENE_LIST_ROW_GAP;
                        ui.spacing_mut().button_padding.y = sizing::SCENE_LIST_PAD_Y;
                        let top = ui.cursor().top();
                        let mut row_centers = Vec::with_capacity(scenes.len());
                        for (id, scene, label) in &scenes {
                            let id = *id;
                            let selected = self.selected_scene.as_ref() == Some(id);
                            let tint_slot = ui.painter().add(egui::Shape::Noop);
                            let row = ui.horizontal(|ui| {
                                // Long scene names get an ellipsis instead of widening the panel.
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                                let resp =
                                    ui.selectable_label(selected, label).on_hover_text(label);
                                if resp.clicked() {
                                    to_select = Some(id.clone());
                                }
                                resp.context_menu(|ui| {
                                    if ui.button("Edit").clicked() {
                                        to_select = Some(id.clone());
                                        ui.close();
                                    }
                                    if ui
                                        .button(RichText::new("Delete").color(colors::BTN_DANGER))
                                        .clicked()
                                    {
                                        to_delete = Some(id.clone());
                                        ui.close();
                                    }
                                });
                            });
                            if scene.has_warnings {
                                let mut tint_rect = row.response.rect;
                                tint_rect.max.x = ui.max_rect().right();
                                ui.painter().set(
                                    tint_slot,
                                    egui::Shape::rect_filled(
                                        tint_rect,
                                        3.0,
                                        colors::STATUS_YELLOW.gamma_multiply(0.14),
                                    ),
                                );
                            }
                            row_centers.push(row.response.rect.center().y);
                        }
                        paint_branches(ui, top, &row_centers);
                    });
            });

        if let Some(id) = to_select {
            self.select_scene(id);
        }
        if let Some(id) = to_delete {
            self.confirm_delete_scene = Some(id);
        }
    }

    /// Dropdown to switch between SLAL packs found in the same folder import. Disabled while
    /// there are unsaved changes (save first), same pattern as the stage editor's stage switcher.
    fn slal_candidate_dropdown(&mut self, ui: &mut egui::Ui, width: f32) {
        const DIRTY_TIP: &str = "Save your changes before switching packs";
        let shown = self
            .slal_candidates
            .get(self.slal_candidate_idx)
            .map(|(_, name)| name.clone())
            .unwrap_or_default();
        let dirty = self.dirty;
        let dark = ui.visuals().dark_mode;
        let mut picked = None;
        ui.add_enabled_ui(!dirty, |ui| {
            // Give the switcher a fill darker than the text fields below it and a darker outline so
            // it reads as a dropdown rather than another plain text field.
            ui.scope(|ui| {
                let p = colors::palette(dark);
                let fill = p.shell_bg.lerp_to_gamma(
                    egui::Color32::BLACK,
                    if dark {
                        constants::SLAL_SWITCHER_DARKEN_DARK
                    } else {
                        constants::SLAL_SWITCHER_DARKEN_LIGHT
                    },
                );
                let v = ui.visuals_mut();
                v.widgets.inactive.bg_fill = fill;
                v.widgets.inactive.weak_bg_fill = fill;
                v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, p.border_strong);
                ui.spacing_mut().interact_size.y = sizing::SLAL_SWITCHER_HEIGHT;

                let shown_text = egui::RichText::new(shown).size(sizing::TEXT_SIZE_HEADING - 2.0);
                let combo = egui::ComboBox::from_id_salt("slal_candidate_switcher")
                    .selected_text(shown_text)
                    .width(width)
                    .show_ui(ui, |ui| {
                        for (i, (_, name)) in self.slal_candidates.iter().enumerate() {
                            if ui.selectable_label(self.slal_candidate_idx == i, name).clicked()
                                && self.slal_candidate_idx != i
                            {
                                picked = Some(i);
                            }
                        }
                    });
                if dirty {
                    combo.response.on_disabled_hover_text(DIRTY_TIP);
                }
            });
        });
        if let Some(idx) = picked {
            self.switch_slal_candidate(idx);
        }
        ui.add_space(ui.spacing().item_spacing.y);
    }
}

/// Draws the tree's vertical guide at the indent position plus a curved branch into each row.
fn paint_branches(ui: &egui::Ui, top: f32, row_centers: &[f32]) {
    let Some(&last) = row_centers.last() else {
        return;
    };
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    let content_left = ui.max_rect().left();
    let x = ui
        .painter()
        .round_to_pixel_center(content_left - ui.spacing().indent * 0.5);
    let end_x = content_left - 1.0;
    let radius = (end_x - x).max(2.0);
    let painter = ui.painter();

    painter.line_segment([egui::pos2(x, top), egui::pos2(x, last - radius)], stroke);
    for &y in row_centers {
        let start = egui::pos2(x, y - radius);
        let ctrl = egui::pos2(x, y);
        let end = egui::pos2(x + radius, y);
        let mut points: Vec<egui::Pos2> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                let u = 1.0 - t;
                egui::pos2(
                    u * u * start.x + 2.0 * u * t * ctrl.x + t * t * end.x,
                    u * u * start.y + 2.0 * u * t * ctrl.y + t * t * end.y,
                )
            })
            .collect();
        points.push(egui::pos2(end_x, y));
        painter.add(egui::Shape::line(points, stroke));
    }
}
