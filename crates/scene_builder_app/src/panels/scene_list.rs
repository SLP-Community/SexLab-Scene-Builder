use egui::RichText;
use scene_builder_core::definitions::NanoID;

use crate::app::state::SceneBuilderApp;
use crate::config::constants;
use crate::theme::{colors, sizing};
use crate::widgets::icons;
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
        for (value, hint) in [
            (&mut self.package.pack_name, "Package Name"),
            (&mut self.package.anim_dir_name, "AnimDir Name"),
            (&mut self.package.pack_author, "Author Name"),
            (&mut self.package.pack_version, "Pack Version"),
        ] {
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

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::CollapsingHeader::new(RichText::new(header).strong())
                .default_open(true)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = sizing::SCENE_LIST_ROW_GAP;
                    ui.spacing_mut().button_padding.y = sizing::SCENE_LIST_PAD_Y;
                    for (id, scene, label) in &scenes {
                        let id = *id;
                        let selected = self.selected_scene.as_ref() == Some(id);
                        ui.horizontal(|ui| {
                            // Long scene names get an ellipsis instead of widening the panel.
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                            icons::scene_status_icon(
                                ui,
                                scene.has_warnings,
                                sizing::SCENE_STATUS_ICON_SIZE,
                            );
                            let resp = ui.selectable_label(selected, label).on_hover_text(label);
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
                    }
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
