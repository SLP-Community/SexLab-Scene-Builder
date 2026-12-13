use super::super::editor_states::StageEditorAction;
use crate::app_prefs::constants;
use crate::ui_base::{colors, sizing};
use crate::ui_element::chip_widgets;
use crate::ui_element::hkx_field;
use crate::ui_element::tag_card;
use crate::ui_element::widgets;
use egui::RichText;
use scene_builder_core::behavior_gen::hkx_index::HkxIndex;
use scene_builder_core::package::project::scene::position::Position;
use scene_builder_core::package::project::scene::position_info::PositionInfo;

pub(crate) fn render_position_form(
    ui: &mut egui::Ui,
    pos: &mut Position,
    info: &PositionInfo,
    tab: usize,
    custom_pos_tags: &mut Vec<String>,
    tag_state: &mut tag_card::TagCardState,
    custom_changed: &mut bool,
    hkx_index: &HkxIndex,
) -> Option<StageEditorAction> {
    let mut pick_request = None;
    widgets::assert_fill_width(ui);
    ui.spacing_mut().item_spacing.y = sizing::FORM_ROW_GAP;

    // Two columns:
    //   left  = HKX, Event Name, Anim Object, Climax, Offset
    //   right = Stripping card, Position Tags card
    // (SLAL-only per-position fields live in the SLAL Compatibility section, see slal_section.)
    let sp = ui.spacing().item_spacing.x;
    let sep = sizing::FORM_3COL_SEP_GAP;
    let avail = ui.available_width();
    let left_w = (avail * sizing::FORM_LEFT_COL_FRAC)
        .floor()
        .max(sizing::FORM_3COL_MIN_W);
    // left, 3 item spacings, 2 separator gaps, right.
    let right_w = (avail - left_w - sep * 2.0 - sp * 3.0).max(sizing::FORM_3COL_MIN_W);

    ui.horizontal_top(|ui| {
        // ---------------------------- Left column ----------------------------
        ui.allocate_ui_with_layout(
            egui::vec2(left_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(left_w);
                ui.set_max_width(left_w);

                position_info_card(ui, info);
                ui.add_space(sizing::FORM_ROW_GAP);

                // HKX filename(s). Row 0 carries the "+" (add event) button at its far
                // right; every row carries its own pick-file icon, built into the field.
                ensure_event0(pos);
                ui.horizontal(|ui| {
                    // Row as tall as the field so the buttons and the field centre together.
                    ui.set_height(hkx_field::field_height(ui));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new("+")
                                    .min_size(egui::vec2(0.0, hkx_field::field_height(ui))),
                            )
                            .on_hover_text(
                                "Chain several .hkx files in this stage for this position. \
                                Only the first event is called by SLP+; the rest follow it \
                                automatically through Havok, so the stage plays them back to \
                                back as one animation.\n\n\
                                SLSB only: every file gets its own line in the FNIS list. SLAL \
                                export keeps just the first file, since SLAL has no per-stage \
                                chaining.",
                            )
                            .clicked()
                        {
                            pos.event.push(String::new());
                        }
                        let resp = hkx_field::hkx_filename_field(
                            ui,
                            ui.scope_id().with(("hkx_field", tab, 0usize)),
                            &mut pos.event[0],
                            hkx_index,
                        );
                        hkx_field::publish_hover(ui.ctx(), tab, 0, &resp);
                        if resp.pick_clicked {
                            pick_request = Some(StageEditorAction::PickHkx { tab, event_idx: 0 });
                        }
                    });
                });

                let mut remove_at: Option<usize> = None;
                for i in 1..pos.event.len() {
                    ui.horizontal(|ui| {
                        ui.set_height(hkx_field::field_height(ui));
                        ui.label("+"); // marks this as a chained event, not the add-event button
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new("\u{2715}")
                                        .small()
                                        .min_size(egui::vec2(0.0, hkx_field::field_height(ui))),
                                )
                                .clicked()
                            {
                                remove_at = Some(i);
                            }
                            let resp = hkx_field::hkx_filename_field(
                                ui,
                                ui.scope_id().with(("hkx_field", tab, i)),
                                &mut pos.event[i],
                                hkx_index,
                            );
                            hkx_field::publish_hover(ui.ctx(), tab, i, &resp);
                            if resp.pick_clicked {
                                pick_request =
                                    Some(StageEditorAction::PickHkx { tab, event_idx: i });
                            }
                        });
                    });
                }
                if let Some(i) = remove_at {
                    pos.event.remove(i);
                }

                // Anim Object (label inline with the field)
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    widgets::info_label(
                        ui,
                        "AnimObjects",
                        "Editor ID(s) of any AnimObject(s) to attach for this position. \
                         Spaces or commas both work as separators - normalized to commas on save.",
                    );
                    widgets::styled_input(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut pos.anim_obj)
                                .hint_text(widgets::hint_text(
                                    ui,
                                    "Editor ID(s), space or comma separated",
                                ))
                                .margin(egui::Margin::symmetric(
                                    sizing::TEXT_EDIT_MARGIN_X,
                                    sizing::TEXT_EDIT_MARGIN_Y,
                                ))
                                .desired_width(ui.available_width()),
                        );
                    });
                });

                ui.horizontal(|ui| {
                    if chip_widgets::circle_chip(ui, pos.climax, "Climax", true).clicked() {
                        pos.climax = !pos.climax;
                    }
                });

                card_gap(ui);

                // Offset: its own bordered section, same slider style as the furniture offsets
                section_box(ui, "Offset", None, false, None, |ui| {
                    ui.spacing_mut().item_spacing =
                        egui::vec2(sizing::FURN_OFFSET_GRID_SPACING.0, sizing::FORM_ROW_GAP);
                    let offset = &mut pos.offset;
                    let r = constants::FURNITURE_OFFSET_RANGE;
                    let offset_field = |ui: &mut egui::Ui,
                                        label: &str,
                                        value: &mut f32,
                                        range: std::ops::RangeInclusive<f32>,
                                        clamp: bool| {
                        ui.horizontal(|ui| {
                            ui.label(label);
                            let reserve =
                                sizing::FURN_OFFSET_VALUE_BOX_W + ui.spacing().item_spacing.x;
                            ui.spacing_mut().slider_width = (ui.available_width() - reserve)
                                .max(sizing::FURN_OFFSET_SLIDER_MIN_W);
                            let mut slider = egui::Slider::new(value, range).fixed_decimals(1);
                            if !clamp {
                                slider = slider.clamping(egui::SliderClamping::Never);
                            }
                            widgets::line_slider(ui, slider);
                        });
                    };
                    // Rotation is stored as 0..360 but edited as -180..=180.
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
            },
        );

        ui.add_space(sep);
        ui.add_space(sep);

        // ---------------------------- Right column ---------------------------
        ui.allocate_ui_with_layout(
            egui::vec2(right_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(right_w);
                ui.set_max_width(right_w);

                // Stripping: its own bordered section
                section_box(ui, "Stripping", Some(STRIPPING_INFO), true, None, |ui| {
                    super::stripping::stripping_ui(ui, &mut pos.strip_data);
                });

                card_gap(ui);

                // Position Tags (InterType + Custom via unified tag card): its own section
                let clear_tags = section_box(
                    ui,
                    "Position Tags",
                    Some(
                        "This participant's role in this position (e.g. penetrating vs. \
                          penetrated). Official InterType tags and your own custom tags \
                          are managed through the tag picker below.",
                    ),
                    false,
                    Some(!pos.tags.is_empty()),
                    |ui| {
                        let result = tag_card::render_position_tags_card(
                            ui,
                            &format!("pos_tags_{tab}"),
                            tag_state,
                            &mut pos.tags,
                            custom_pos_tags,
                            &[],
                        );
                        if result.custom_changed {
                            *custom_changed = true;
                        }
                    },
                );
                if clear_tags {
                    pos.tags.clear();
                }
            },
        );
    });

    pick_request
}

/// Explanation shown by the Stripping info button. Mirrors how the choice is encoded on export
/// (one byte per position: Default = 0x80, Everything = 0xFF, Nothing = 0x00, otherwise a
/// Helmet=1 / Gloves=2 / Boots=4 bit mask).
const STRIPPING_INFO: &str =
    "Which of the actors' worn items are removed while this position plays.\n\
\n\
Default: no override - SexLab's normal stripping rules/settings apply.\n\
Everything: strip all worn items.\n\
Nothing: strip nothing, everything stays on.\n\
Custom: choose exactly which pieces to strip with Helmet / Gloves / Boots \
(these toggles are only enabled while Custom is active).\n\
\n\
Only one of Default / Everything / Nothing / Custom applies at a time; picking one \
clears the others and the Helmet / Gloves / Boots toggles.";

/// Centred one-line summary of this position, read-only here (edited in the Positions panel):
/// `Race | Gender | Flag · Flag · Scale`. Sits above the HKX filename.
fn position_info_card(ui: &mut egui::Ui, info: &PositionInfo) {
    let dark = ui.visuals().dark_mode;
    egui::Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .corner_radius(sizing::SECTION_CARD_RADIUS)
        .inner_margin(egui::Margin::symmetric(
            sizing::SECTION_CARD_MARGIN,
            sizing::SECTION_CARD_MARGIN / 2,
        ))
        .show(ui, |ui| {
            widgets::assert_fill_width(ui);
            let job = position_info_text(ui, info, dark);
            ui.vertical_centered(|ui| ui.label(job));
        });
}

fn position_info_text(ui: &egui::Ui, info: &PositionInfo, dark: bool) -> egui::text::LayoutJob {
    let palette = colors::palette(dark);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    let mut push = |text: &str, color: egui::Color32| {
        job.append(text, 0.0, egui::TextFormat::simple(font.clone(), color));
    };

    push(&info.race, palette.text_muted);
    push("  |  ", palette.border);

    let genders = [
        (info.sex.male, "Male", palette.tag_group.tag_pose.accent),
        (
            info.sex.female,
            "Female",
            palette.tag_group.tag_foreplay.accent,
        ),
        (info.sex.futa, "Futa", palette.tag_group.tag_context.accent),
    ];
    let mut any_gender = false;
    for (_, label, color) in genders.into_iter().filter(|g| g.0) {
        if any_gender {
            push(" / ", palette.text_muted);
        }
        push(label, color.gamma_multiply(0.85));
        any_gender = true;
    }
    if !any_gender {
        push("None", palette.text_muted);
    }

    let mut extras: Vec<String> = [
        (info.submissive, "Submissive"),
        (info.vampire, "Vampire"),
        (info.dead, "Unconscious"),
    ]
    .into_iter()
    .filter(|f| f.0)
    .map(|f| f.1.to_string())
    .collect();
    if (info.scale - 1.0).abs() > 0.001 {
        extras.push(((info.scale * 100.0).round() / 100.0).to_string());
    }
    if !extras.is_empty() {
        push("  |  ", palette.border);
        push(&extras.join("  \u{00B7}  "), palette.text_muted);
    }

    job
}

/// Bold heading label, same size as the other inside-card headings (e.g. Stage Tags).
fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .strong()
            .color(ui.visuals().strong_text_color()),
    );
}

/// Gap between two stacked cards/sections (on top of the normal row gap).
pub(super) fn card_gap(ui: &mut egui::Ui) {
    ui.add_space((sizing::FORM_CARD_GAP - ui.spacing().item_spacing.y).max(0.0));
}

/// Plain (uncoloured) bordered section with a bold heading, like the Stage Tags card.
/// `clear`: `Some(enabled)` adds a "Clear all" button at the top right of the title row; the
/// return value is true on the frame it is clicked (always false when `clear` is `None`).
pub(super) fn section_box(
    ui: &mut egui::Ui,
    title: &str,
    info: Option<&str>,
    divider: bool,
    clear: Option<bool>,
    add: impl FnOnce(&mut egui::Ui),
) -> bool {
    let w = ui.available_width().max(1.0);
    let mut clear_clicked = false;
    egui::Frame::new()
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(sizing::SECTION_CARD_RADIUS)
        .inner_margin(egui::Margin::same(sizing::SECTION_CARD_MARGIN))
        .show(ui, |ui| {
            let inner_w = (w - sizing::SECTION_CARD_CONTENT_DEDUCT - 2.0).max(1.0);
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            ui.horizontal(|ui| {
                heading(ui, title);
                if let Some(tip) = info {
                    widgets::draw_info_button(ui, tip);
                }
                if let Some(enabled) = clear {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn = ui.add_enabled(
                            enabled,
                            egui::Button::new(RichText::new("Clear all").small()).small(),
                        );
                        if btn
                            .on_hover_text("Remove every tag applied to this position")
                            .clicked()
                        {
                            clear_clicked = true;
                        }
                    });
                }
            });
            if divider {
                // Thin rule under the heading (only on the cards that ask for it, e.g. Stripping).
                let y = ui.spacing().item_spacing.y;
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.separator();
                ui.spacing_mut().item_spacing.y = y;
            }
            add(ui);
        });
    clear_clicked
}

// ─── Private Helpers ──────────────────────────────────────────────

fn ensure_event0(pos: &mut Position) {
    if pos.event.is_empty() {
        pos.event.push(String::new());
    }
}
