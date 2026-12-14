use crate::catalog::furniture::{furniture_label, FURNITURE_GROUPS};
use crate::app::state::SceneBuilderApp;
use crate::config::constants;
use crate::theme::sizing;
use crate::widgets::chips::chip;
use crate::widgets::panel_collapse::{self, Chevron};
use crate::widgets::tag_card;
use crate::widgets::toasts::ToastKind;
use crate::widgets::common;
use egui::RichText;
use scene_builder_core::definitions::NanoID;

impl SceneBuilderApp {
    /// Right column: Scene Tags (content only — the furniture sub-panel
    /// is created in the `update()` orchestration).
    pub(crate) fn tags_furniture_panel(&mut self, ui: &mut egui::Ui) {
        let Some(scene_id) = self.selected_scene.clone() else {
            return;
        };
        let panel_w = ui.available_width();
        ui.set_max_width(panel_w);
        ui.set_clip_rect(ui.clip_rect().intersect(ui.max_rect()));

        // Whole header row is the collapse target, drawn like the bottom panel's header
        // (chevron at the left edge, title, hover highlight). Info / Clear all sit on top.
        let header_h = ui.spacing().interact_size.y;
        let header_rect = egui::Rect::from_min_size(
            ui.available_rect_before_wrap().min,
            egui::vec2(ui.available_width(), header_h),
        );
        let header_resp = ui
            .interact(
                header_rect,
                ui.scope_id().with("scene_tags_header"),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let title_right = panel_collapse::paint_rail_header(
            ui,
            header_rect,
            "Scene Tags",
            None,
            Chevron::Right,
            header_resp.hovered(),
        );
        let collapse_clicked = header_resp.clicked();
        ui.horizontal(|ui| {
            ui.add_space((title_right + 8.0 - ui.next_widget_position().x).max(0.0));
            common::draw_info_button(
                ui,
                "Tags that describe the scene as a whole (author, general nature, and \
                 an interaction name if it stays the same across every stage). These \
                 stay constant for all stages and are kept separate from Stage Tags \
                 and Position Tags \u{2014} the same tag can't be used in more than one \
                 of the three.\n\n\
                 Custom tags: type a name in the picker and press Enter or comma to \
                 create one. Right-click a custom tag in the picker to delete it, or \
                 use \"Purge all\" next to the Custom heading to delete every custom \
                 tag. Deleting a custom tag also removes it from this list.\n\n\
                 \"Clear all\" (top right) removes every tag applied to this scene.",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let has_tags = self
                    .package
                    .get_scene_mut(&scene_id)
                    .is_some_and(|scene| !scene.tags.is_empty());
                let btn = ui.add_enabled(
                    has_tags,
                    egui::Button::new(RichText::new("Clear all").small()).small(),
                );
                if btn
                    .on_hover_text("Remove every tag applied to this scene")
                    .clicked()
                {
                    if let Some(scene) = self.package.get_scene_mut(&scene_id) {
                        scene.tags.clear();
                    }
                    self.mark_dirty();
                }
            });
        });

        if collapse_clicked {
            self.set_right_panel_collapsed(true);
            return;
        }

        egui::ScrollArea::vertical()
            .id_salt("scene_tags_scroll")
            .auto_shrink([false, false])
            .hscroll(false)
            .max_width(panel_w)
            .show(ui, |ui| {
                ui.set_max_width(panel_w);
                ui.set_min_width(0.0);

                let mut tags_changed = false;
                let mut custom_changed = false;
                let mut blocked = None;
                if let Some(scene) = self.package.get_scene_mut(&scene_id) {
                    let excluded: Vec<String> = scene
                        .stages
                        .iter()
                        .flat_map(|s| s.tags.iter().cloned())
                        .collect();
                    let result = tag_card::render_scene_tags_card(
                        ui,
                        "scene_tags",
                        &mut self.tag_tree_state,
                        &mut scene.tags,
                        &mut self.prefs.custom_tags,
                        &excluded,
                    );
                    tags_changed = result.tags_changed;
                    custom_changed = result.custom_changed;
                    blocked = result.blocked;
                }
                if tags_changed {
                    self.mark_dirty();
                }
                if custom_changed {
                    self.prefs.save();
                }
                if let Some(tag) = blocked {
                    self.toasts.push(
                        ui.ctx(),
                        ToastKind::Warning,
                        "Tag already in use",
                        &format!(
                            "\"{tag}\" is already used as a stage tag in this scene, \
                             so it can't also be a scene tag."
                        ),
                    );
                }
            });
    }

    /// Furniture section content (called from the furniture sub-panel in `update()`).
    pub(crate) fn furniture_panel_content(&mut self, ui: &mut egui::Ui, panel_w: f32) {
        let Some(scene_id) = self.selected_scene.clone() else {
            return;
        };
        ui.set_max_width(panel_w);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Furniture").strong());
            common::draw_info_button(ui, "Furniture settings for the scene.");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let has_offsets = self.package.get_scene_mut(&scene_id).is_some_and(|scene| {
                    let o = &scene.furniture.offset;
                    o.x != 0.0 || o.y != 0.0 || o.z != 0.0 || o.r != 0.0
                });
                let btn = ui.add_enabled(
                    has_offsets,
                    egui::Button::new(RichText::new("Reset").small()).small(),
                );
                let tip = "Reset furniture offsets: sets X, Y, Z and rotation back to 0.";
                if btn.on_hover_text(tip).on_disabled_hover_text(tip).clicked() {
                    if let Some(scene) = self.package.get_scene_mut(&scene_id) {
                        let o = &mut scene.furniture.offset;
                        o.x = 0.0;
                        o.y = 0.0;
                        o.z = 0.0;
                        o.r = 0.0;
                    }
                    self.mark_dirty();
                }
            });
        });
        ui.add_space(sizing::FURN_HEADER_SPACING);
        ui.set_max_width(panel_w);
        self.furniture_section(ui, &scene_id);
    }

    pub(crate) fn furniture_section(&mut self, ui: &mut egui::Ui, scene_id: &NanoID) {
        let mut furni_changed = false;
        if let Some(scene) = self.package.get_scene_mut(scene_id) {
            let furniture = &mut scene.furniture;
            let selected_label = {
                let names: Vec<&str> = furniture
                    .furni_types
                    .iter()
                    .map(|t| furniture_label(t))
                    .collect();
                if names.is_empty() {
                    "None".to_string()
                } else {
                    names.join(", ")
                }
            };
            egui::ComboBox::from_id_salt("furniture_select")
                .width(ui.available_width())
                .selected_text(selected_label)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show_ui(ui, |ui| {
                    let none_on = furniture.furni_types.iter().any(|t| t == "None");
                    if chip::circle_chip(ui, none_on, "None", true).clicked() {
                        furniture.furni_types = vec!["None".into()];
                        furni_changed = true;
                    }
                    for group in FURNITURE_GROUPS {
                        ui.add_space(sizing::FURN_GROUP_LABEL_SPACING);
                        ui.label(
                            RichText::new(group.label)
                                .strong()
                                .size(sizing::FURN_GROUP_HEADING_FONT_SIZE),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(
                                sizing::FURN_CHIP_SPACING.0,
                                sizing::FURN_CHIP_SPACING.1,
                            );
                            for (label, value) in group.options {
                                let mut on = furniture.furni_types.iter().any(|t| t == value);
                                if chip::circle_chip(ui, on, *label, true).clicked() {
                                    on = !on;
                                    if on {
                                        furniture.furni_types.retain(|t| t != "None");
                                        furniture.furni_types.push((*value).to_string());
                                        furniture.allow_bed = false;
                                    } else {
                                        furniture.furni_types.retain(|t| t != value);
                                        if furniture.furni_types.is_empty() {
                                            furniture.furni_types = vec!["None".into()];
                                        }
                                    }
                                    furni_changed = true;
                                }
                            }
                        });
                    }
                });

            let none_selected = furniture.furni_types.iter().any(|t| t == "None");

            ui.add_space(sizing::FURN_OFFSET_SPACING);
            // Two rows of two fields (X | Y, Z | °). `ui.columns` gives every cell its real
            // column width, so nothing can stretch past the sidebar's right edge. Each field
            // uses the same slider style as the position Scale control.
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(
                    sizing::FURN_OFFSET_GRID_SPACING.0,
                    sizing::FURN_OFFSET_GRID_SPACING.1,
                );
                let offset = &mut furniture.offset;
                let r = constants::FURNITURE_OFFSET_RANGE;
                let mut offset_field = |ui: &mut egui::Ui,
                                        label: &str,
                                        value: &mut f32,
                                        range: std::ops::RangeInclusive<f32>,
                                        clamp: bool| {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        let reserve = sizing::FURN_OFFSET_VALUE_BOX_W + ui.spacing().item_spacing.x;
                        ui.spacing_mut().slider_width =
                            (ui.available_width() - reserve).max(sizing::FURN_OFFSET_SLIDER_MIN_W);
                        let mut slider = egui::Slider::new(value, range).fixed_decimals(1);
                        if !clamp {
                            // The rail covers a typical span; typed values may go beyond it.
                            slider = slider.clamping(egui::SliderClamping::Never);
                        }
                        if common::line_slider(ui, slider).changed() {
                            furni_changed = true;
                        }
                    });
                };
                // Rotation is stored as 0..360 but edited as -180..=180 (shortest direction).
                let mut rot = if offset.r > 180.0 {
                    offset.r - 360.0
                } else {
                    offset.r
                };
                let mut rot_changed = false;
                ui.columns(2, |cols| {
                    offset_field(&mut cols[0], "X", &mut offset.x, -r..=r, false);
                    offset_field(&mut cols[1], "Y", &mut offset.y, -r..=r, false);
                });
                ui.columns(2, |cols| {
                    offset_field(&mut cols[0], "Z", &mut offset.z, -r..=r, false);
                    let before = rot;
                    offset_field(&mut cols[1], "\u{00b0}", &mut rot, -180.0..=180.0_f32, true);
                    rot_changed = rot != before;
                });
                if rot_changed {
                    offset.r = rot.rem_euclid(360.0);
                }
            });

            ui.add_space(sizing::FURN_FLAGS_SPACING);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(
                    sizing::FURN_FLAGS_ITEM_SPACING.0,
                    sizing::FURN_FLAGS_ITEM_SPACING.1,
                );
                let mut allow_bed = furniture.allow_bed;
                if chip::circle_chip(ui, allow_bed, "Allow Bed", none_selected).clicked()
                    && none_selected
                {
                    allow_bed = !allow_bed;
                    furniture.allow_bed = allow_bed;
                    furni_changed = true;
                }
                let mut private = scene.private;
                if chip::circle_chip(ui, private, "Private", true).clicked() {
                    private = !private;
                    scene.private = private;
                    furni_changed = true;
                }
            });
        }
        if furni_changed {
            self.mark_dirty();
        }
    }
}
