use crate::app_main::app_base::SceneBuilderApp;
use crate::app_prefs::constants;
use crate::ui_base::colors;
use crate::ui_base::sizing;
use crate::ui_element::chip_sex_flags;
use crate::ui_element::panel_collapse;
use crate::ui_element::widgets;
use egui::RichText;
use scene_builder_core::package::project::scene::position::Position;
use scene_builder_core::package::project::scene::position_info::PositionInfo;

impl SceneBuilderApp {
    /// Bottom panel: actor slots shared by every stage in the scene.
    pub(crate) fn positions_panel(&mut self, ui: &mut egui::Ui) {
        let Some(scene_id) = self.selected_scene.clone() else {
            return;
        };
        // The whole header row is one big click target, drawn exactly like the collapsed rail
        // (chevron, accent title, count badge, hover highlight): a click on any empty part
        // collapses the panel. Widgets added after it (Info, Add Position) sit on top and keep
        // their own behaviour.
        let header_h = ui.spacing().interact_size.y;
        let header_rect = egui::Rect::from_min_size(
            ui.available_rect_before_wrap().min,
            egui::vec2(ui.available_width(), header_h),
        );
        let header_resp = ui
            .interact(
                header_rect,
                ui.scope_id().with("scene_positions_header"),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let count = self
            .package
            .get_scene(&scene_id)
            .map_or(0, |s| s.positions.len());
        // Highlight only while the pointer is on the header itself, not over Info / Add Position.
        let hot = header_resp.hovered();
        let title_right = panel_collapse::paint_rail_header(
            ui,
            header_rect,
            "Scene Positions",
            Some(count),
            panel_collapse::Chevron::Down,
            hot,
        );
        let collapse_clicked = header_resp.clicked();
        ui.horizontal(|ui| {
            ui.add_space((title_right + 8.0 - ui.next_widget_position().x).max(0.0));
            widgets::draw_info_button(
                ui,
                "Scene-level data for each position: race, sex, and other flags that \
                 stay constant for that position across every stage in the scene \
                 (as opposed to Stage/Position tags, which can differ per stage).",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let at_max = self.package.get_scene(&scene_id).map_or(true, |s| {
                    s.positions.len() >= constants::MAX_SCENE_POSITIONS
                });
                let editor_open = self.stage_editor.is_some();
                let tip = if editor_open {
                    "Close the stage editor to add a position."
                } else if at_max {
                    "Maximum number of positions reached."
                } else {
                    "Add a position to every stage in this scene."
                };
                if ui
                    .add_enabled(
                        !at_max && !editor_open,
                        egui::Button::new("+ Add Position").small(),
                    )
                    .on_hover_text(tip)
                    .on_disabled_hover_text(tip)
                    .clicked()
                {
                    if let Some(scene) = self.package.get_scene_mut(&scene_id) {
                        scene.positions.push(PositionInfo::default());
                        for stage in &mut scene.stages {
                            stage.positions.push(Position::new(None));
                        }
                        self.clear_position_history(&scene_id);
                        self.mark_dirty();
                    }
                }
            });
        });
        if collapse_clicked {
            self.set_bottom_panel_collapsed(true);
            return;
        }

        let mut changed = false;
        let mut remove_request: Option<usize> = None;
        let editor_open = self.stage_editor.is_some();
        let pal = colors::palette(ui.visuals().dark_mode);
        let panel_w = ui.available_width().max(0.0);
        ui.set_max_width(panel_w);

        let _ = egui::ScrollArea::both()
            .id_salt("scene_positions_scroll")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
            .max_width(panel_w)
            .show(ui, |ui| {
                ui.set_max_width(panel_w);
                let Some(scene) = self.package.get_scene_mut(&scene_id) else {
                    return;
                };
                if scene.positions.is_empty() {
                    ui.label(RichText::new(
                        "No positions yet \u{2014} use \"+ Add Position\" above.",
                    ).weak());
                    return;
                }

                let total = scene.positions.len();
                let can_remove = total > 1;
                let n = total.clamp(1, constants::MAX_POSITION_CARDS);
                let gap = if n <= 2 {
                    sizing::POS_GAP_FEW
                } else if n <= 3 {
                    sizing::POS_GAP_MEDIUM
                } else {
                    sizing::POS_GAP_MANY
                };
                let budget = (panel_w - sizing::POS_BUDGET_PAD).max(0.0);
                let card_w = ((budget - gap * (n.saturating_sub(1) as f32)) / n as f32)
                    .floor()
                    .clamp(sizing::POS_CARD_MIN_W, sizing::POS_CARD_MAX_W);
                let roomy = card_w >= sizing::POS_ROOMY_THRESHOLD;
                let pad = if card_w >= sizing::POS_PAD_LARGE_THRESHOLD {
                    sizing::POS_PAD_LARGE
                } else if card_w >= sizing::POS_MEDIUM_THRESHOLD {
                    sizing::POS_PAD_MEDIUM
                } else {
                    sizing::POS_PAD_SMALL
                };

                // Cards hug their content: top-aligned row, one plain vertical column per card.
                ui.horizontal_top(|ui| {
                        for idx in 0..n {
                            let info = &mut scene.positions[idx];
                            ui.vertical(
                                |ui| {
                                    ui.set_width(card_w);
                                    let stroke_w = ui.visuals().widgets.noninteractive.bg_stroke.width;
                                    let card = egui::Frame::group(ui.style())
                                        .inner_margin(egui::Margin::same(pad as i8))
                                        .show(ui, |ui| {
                                            let inner_w = (card_w - pad * 2.0 - stroke_w * 2.0).max(1.0);
                                            ui.set_width(inner_w);

                                            let is_human = info.race == "Human";

                                            // Title and race selector share one row. Leave room at the
                                            // right for the hover-delete cross when it can appear.
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!("Position {}", idx + 1))
                                                        .size(sizing::POS_TITLE_FONT_SIZE)
                                                        .color(pal.text_muted),
                                                );
                                                let reserve = if can_remove {
                                                    (sizing::POS_DELETE_INSET + sizing::POS_DELETE_BTN / 2.0 - pad + 2.0).max(0.0)
                                                } else {
                                                    0.0
                                                };
                                                let combo_w = (ui.available_width() - reserve).max(sizing::RACE_COMBO_MIN_W);
                                                egui::ComboBox::from_id_salt(("position_race", idx))
                                                    .width(combo_w)
                                                    .selected_text(info.race.clone())
                                                    .show_ui(ui, |ui| {
                                                        for key in &self.race_keys {
                                                            if ui
                                                                .selectable_label(&info.race == key, key)
                                                                .clicked()
                                                            {
                                                                info.race = key.clone();
                                                                if key != "Human" {
                                                                    info.sex.futa = false;
                                                                    info.vampire = false;
                                                                }
                                                                changed = true;
                                                            }
                                                        }
                                                    });
                                            });

                                            ui.add_space(sizing::FORM_SECTION_SPACING);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing =
                                                    egui::vec2(sizing::ITEM_SPACING_CHIP.0, sizing::ITEM_SPACING_CHIP.1);
                                                changed |= chip_sex_flags::sex_checkboxes(
                                                    ui,
                                                    &mut info.sex,
                                                    is_human,
                                                );
                                            });

                                            ui.add_space(sizing::FORM_SECTION_SPACING);
                                            ui.separator();
                                            ui.add_space(sizing::FORM_SECTION_SPACING);

                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing =
                                                    egui::vec2(sizing::ITEM_SPACING_CHIP.0, sizing::ITEM_SPACING_CHIP.1);
                                                changed |= chip_sex_flags::state_flags(
                                                    ui,
                                                    &mut info.submissive,
                                                    &mut info.vampire,
                                                    &mut info.dead,
                                                    is_human,
                                                    roomy,
                                                );
                                            });

                                            ui.add_space(sizing::FORM_SECTION_SPACING);
                                            ui.horizontal(|ui| {
                                                ui.label("Scale").on_hover_text(
                                                    "Actor scale factor used by SexLab for this position (typically 1.0).",
                                                );
                                                let reserve = ui.spacing().interact_size.x + ui.spacing().item_spacing.x;
                                                ui.spacing_mut().slider_width =
                                                    (ui.available_width() - reserve).max(sizing::SCALE_SLIDER_MIN_W);
                                                let resp = widgets::line_slider(
                                                    ui,
                                                    egui::Slider::new(
                                                        &mut info.scale,
                                                        constants::SCALE_RANGE_MIN..=constants::SCALE_RANGE_MAX,
                                                    )
                                                    .fixed_decimals(2)
                                                    // The rail only spans the typical range; typed
                                                    // values may be anything above the minimum.
                                                    .clamping(egui::SliderClamping::Never),
                                                );
                                                if resp.changed() {
                                                    info.scale = info.scale.max(constants::SCALE_RANGE_MIN);
                                                }
                                                changed |= resp.changed();
                                            });
                                        });

                                    // Hover highlight + delete cross (top-right of the card).
                                    let card_rect = card.response.rect;
                                    let hovered = ui.rect_contains_pointer(card_rect);
                                    let t = ui.ctx().animate_bool_with_time(
                                        egui::Id::unique(("scene_position_hover", idx)),
                                        hovered,
                                        sizing::POS_HOVER_ANIM_SECS,
                                    );
                                    if t > 0.0 {
                                        let radius = ui.visuals().widgets.noninteractive.corner_radius;
                                        ui.painter().rect_stroke(
                                            card_rect,
                                            radius,
                                            egui::Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.55 * t)),
                                            egui::StrokeKind::Inside,
                                        );
                                        if can_remove {
                                            let center = egui::pos2(
                                                card_rect.right() - sizing::POS_DELETE_INSET,
                                                card_rect.top() + sizing::POS_DELETE_INSET,
                                            );
                                            let hit = egui::Rect::from_center_size(
                                                center,
                                                egui::Vec2::splat(sizing::POS_DELETE_BTN),
                                            );
                                            let sense = if editor_open {
                                                egui::Sense::hover()
                                            } else {
                                                egui::Sense::click()
                                            };
                                            let resp = ui.interact(
                                                hit,
                                                egui::Id::unique(("scene_position_delete", idx)),
                                                sense,
                                            );
                                            let hot = resp.hovered() && !editor_open;
                                            let painter = ui.painter();
                                            let r = sizing::POS_DELETE_BTN / 2.0 - 2.0;
                                            let (bg, ring, mark) = if hot {
                                                (colors::BTN_DANGER, colors::BTN_DANGER, egui::Color32::WHITE)
                                            } else {
                                                (pal.panel_alt, pal.border_strong, pal.text_muted)
                                            };
                                            painter.circle_filled(center, r, bg.gamma_multiply(t));
                                            painter.circle_stroke(
                                                center,
                                                r,
                                                egui::Stroke::new(1.0_f32, ring.gamma_multiply(t)),
                                            );
                                            let a = sizing::POS_DELETE_X_HALF;
                                            let x_stroke = egui::Stroke::new(1.5_f32, mark.gamma_multiply(t));
                                            painter.line_segment(
                                                [center + egui::vec2(-a, -a), center + egui::vec2(a, a)],
                                                x_stroke,
                                            );
                                            painter.line_segment(
                                                [center + egui::vec2(-a, a), center + egui::vec2(a, -a)],
                                                x_stroke,
                                            );
                                            let tip = if editor_open {
                                                "Close the stage editor to remove a position.".to_string()
                                            } else {
                                                format!("Remove Position {} from every stage", idx + 1)
                                            };
                                            if resp
                                                .on_hover_cursor(if editor_open {
                                                    egui::CursorIcon::NotAllowed
                                                } else {
                                                    egui::CursorIcon::PointingHand
                                                })
                                                .on_hover_text(tip)
                                                .clicked()
                                                && !editor_open
                                            {
                                                remove_request = Some(idx);
                                            }
                                        }
                                    }
                                },
                            );
                            if idx + 1 < n {
                                ui.add_space(gap);
                            }
                        }
                });
            });
        if let Some(idx) = remove_request {
            self.confirm_delete_position = Some((scene_id.clone(), idx));
        }
        if changed {
            self.mark_dirty();
        }
    }
}
