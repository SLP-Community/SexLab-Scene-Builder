//! "Chip" widgets: small pill/rounded-rect selectables used across the app.
//!
//! This is the **implementation layer**: every function here only knows how
//! to paint a chip given its state and report back an `[egui::Response]`. It
//! has no idea *what* the chip represents. That's the job of formation-layer,
//! which own the domain data and call into these.

use crate::catalog::tags::TagGroup;
use crate::theme::colors::structs::{SexFlagChipChildColors, SexFlagChipColors};
use crate::theme::colors;
use crate::theme::sizing;
use egui::{Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

/// A circle-style selection chip, with a dot circle glyph.
pub fn circle_chip(
    ui: &mut egui::Ui,
    selected: bool,
    label: &str,
    enabled: bool,
) -> egui::Response {
    indicator_chip(ui, selected, label, enabled)
}

/// A "remove" control chip (not toggle) representing applied tags.
/// The label isn't interactive, only the small cross is.
pub fn applied_tag_chip(
    ui: &mut egui::Ui,
    tag: &str,
    group: TagGroup,
    dark: bool,
    max_width: f32,
    info: &str,
) -> bool {
    let accent = group.accent(dark);
    let fill = group.wash(dark);
    let text_color = colors::palette(dark).tag_chip.applied_text;
    let font = FontId::new(sizing::TAG_CHIP_FONT_SIZE, egui::FontFamily::Proportional);
    const X_W: f32 = sizing::TAG_APPLIED_X_W;
    let max_width = max_width.max(sizing::TAG_APPLIED_MIN_W);
    let label_budget = (max_width - X_W - sizing::TAG_APPLIED_LABEL_PAD).max(16.0);
    let label = truncate_tag_label(ui, tag, label_budget, &font);
    let truncated = label != tag;
    let text_w = measure_text_width(ui, &label, &font);
    let chip_w =
        (text_w + X_W + sizing::TAG_APPLIED_LABEL_PAD).clamp(sizing::TAG_APPLIED_MIN_W, max_width);
    let chip_h = sizing::TAG_APPLIED_H;

    let mut remove = false;
    ui.allocate_ui_with_layout(
        Vec2::new(chip_w, chip_h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_size(Vec2::new(chip_w, chip_h));
            egui::Frame::new()
                .fill(fill)
                .stroke(Stroke::new(1.0_f32, accent))
                .corner_radius(sizing::TAG_APPLIED_RADIUS)
                .inner_margin(egui::Margin::symmetric(
                    sizing::TAG_APPLIED_MARGIN_X,
                    sizing::TAG_APPLIED_MARGIN_Y,
                ))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = sizing::TAG_APPLIED_ITEM_SPACING;
                    let label_resp = ui.add(
                        egui::Label::new(RichText::new(&label).color(text_color).font(font))
                            .sense(egui::Sense::hover()),
                    );
                    if truncated || !info.is_empty() {
                        label_resp.on_hover_text(tag_tooltip(tag, truncated, info));
                    }
                    // Small round × badge
                    let (x_rect, x_resp) = ui.allocate_exact_size(
                        Vec2::new(sizing::TAG_REMOVE_BTN_SIZE, sizing::TAG_REMOVE_BTN_SIZE),
                        egui::Sense::click(),
                    );
                    if ui.is_rect_visible(x_rect) {
                        let c = x_rect.center();
                        let r = sizing::TAG_REMOVE_BTN_RADIUS;
                        let bg = if x_resp.hovered() {
                            colors::STATUS_RED
                        } else {
                            accent
                        };
                        ui.painter().circle_filled(c, r, bg);
                        let d = sizing::TAG_REMOVE_X_HALF;
                        ui.painter().line_segment(
                            [c + Vec2::new(-d, -d), c + Vec2::new(d, d)],
                            Stroke::new(sizing::TAG_REMOVE_X_STROKE, Color32::WHITE),
                        );
                        ui.painter().line_segment(
                            [c + Vec2::new(-d, d), c + Vec2::new(d, -d)],
                            Stroke::new(sizing::TAG_REMOVE_X_STROKE, Color32::WHITE),
                        );
                    }
                    let x_resp = x_resp.on_hover_text("Remove tag");
                    if x_resp.clicked() {
                        remove = true;
                    }
                });
        },
    );
    remove
}

/// A toggleable tag chip; the whole chip is clickable.
pub fn picker_tag_chip(
    ui: &mut egui::Ui,
    tag: &str,
    selected: bool,
    group: TagGroup,
    dark: bool,
    max_width: f32,
    info: &str,
) -> egui::Response {
    let accent = group.accent(dark);
    let tc = colors::palette(dark).tag_chip;
    let (base_fill, base_text, base_stroke) = if selected {
        (accent, Color32::WHITE, accent)
    } else {
        (
            tc.picker_unselected_fill,
            tc.picker_unselected_text,
            accent.gamma_multiply(tc.picker_unselected_stroke_alpha),
        )
    };
    let max_width = max_width.max(sizing::TAG_PICKER_MIN_W);
    let label_max = (max_width - sizing::TAG_PICKER_LABEL_PAD).max(12.0);
    let font = FontId::new(sizing::TAG_CHIP_FONT_SIZE, egui::FontFamily::Proportional);
    let label = truncate_tag_label(ui, tag, label_max, &font);
    let truncated = label != tag;
    let text_w = measure_text_width(ui, &label, &font);
    let chip_w = (text_w + sizing::TAG_PICKER_LABEL_PAD).clamp(sizing::TAG_PICKER_MIN_W, max_width);
    let chip_h = sizing::TAG_PICKER_H;
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(chip_w, chip_h), egui::Sense::click());
    resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    // Hover: tint the fill toward the group accent and use a full-strength border.
    let hovered = resp.hovered();
    let (fill, text, stroke) = if hovered {
        if selected {
            (
                accent.lerp_to_gamma(Color32::WHITE, 0.18),
                base_text,
                accent.lerp_to_gamma(Color32::WHITE, 0.18),
            )
        } else {
            (base_fill.lerp_to_gamma(accent, 0.22), base_text, accent)
        }
    } else {
        (base_fill, base_text, base_stroke)
    };

    if ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            sizing::TAG_PICKER_RADIUS,
            fill,
            Stroke::new(1.0_f32, stroke),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            &label,
            font,
            text,
        );
    }
    if truncated || !info.is_empty() {
        resp = resp.on_hover_text(tag_tooltip(tag, truncated, info));
    }
    resp
}

/// Tooltip for a tag chip: its description, prefixed with the full name when the label is
/// truncated (or just the name when there is no description).
fn tag_tooltip(tag: &str, truncated: bool, info: &str) -> String {
    match (truncated, info.is_empty()) {
        (true, false) => format!("{tag}\n{info}"),
        (false, false) => info.to_string(),
        _ => tag.to_string(),
    }
}

// ─── Internal helpers ───────────────────────────────────────────────

/// Layout + paint logic for `circle_chip()`.
fn indicator_chip(ui: &mut egui::Ui, selected: bool, label: &str, enabled: bool) -> egui::Response {
    let dark = ui.visuals().dark_mode;
    let p = colors::palette(dark);
    let c = chip_state(&p.sex_flag_chip, enabled, selected);
    let (fill, text, ring, mark) = (c.fill, c.text, c.ring, c.mark);
    let font = FontId::new(sizing::CHIP_FONT_SIZE, egui::FontFamily::Proportional);
    let text_w = measure_text_width(ui, label, &font);
    let h = sizing::CHIP_H;
    let pad_x = sizing::CHIP_PAD_X;
    let ind_r = sizing::CHIP_CIRCLE_RADIUS;
    let gap = sizing::CHIP_INDICATOR_GAP;
    let w = pad_x + ind_r * 2.0 + gap + text_w + pad_x;

    // Disabled chips still occupy space and can be hovered (for tooltips),
    // they just don't register clicks or show the pointer cursor.
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    if enabled {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        paint_chip_shell(
            painter,
            rect,
            fill,
            ring,
            p.accent_hover,
            selected,
            resp.hovered(),
            enabled,
        );
        // Indicator dot sits at a fixed offset from the left edge.
        let ind_c = Pos2::new(rect.left() + pad_x + ind_r, rect.center().y);
        painter.circle_stroke(ind_c, ind_r, Stroke::new(sizing::CHIP_STROKE_ACTIVE, ring));
        if selected {
            painter.circle_filled(ind_c, ind_r * sizing::CHIP_CIRCLE_DOT_FRACTION, mark);
        }
        painter.text(
            Pos2::new(ind_c.x + ind_r + gap, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            text,
        );
    }
    resp
}

/// Resolve a chip's current state down to the single color set it should draw with.
fn chip_state<'a>(
    colors: &'a SexFlagChipColors,
    enabled: bool,
    selected: bool,
) -> &'a SexFlagChipChildColors {
    if !enabled {
        &colors.disabled
    } else if selected {
        &colors.selected
    } else {
        &colors.unselected
    }
}

/// Paint the rounded background + border common to every chip variant.
fn paint_chip_shell(
    painter: &egui::Painter,
    rect: Rect,
    fill: Color32,
    ring: Color32,
    accent_hover: Color32,
    selected: bool,
    hovered: bool,
    enabled: bool,
) {
    let stroke_w = if selected || hovered {
        sizing::CHIP_STROKE_ACTIVE
    } else {
        sizing::CHIP_STROKE_NORMAL
    };
    let stroke_color = if hovered && enabled {
        accent_hover
    } else if selected {
        ring
    } else {
        ring.gamma_multiply(sizing::CHIP_BORDER_SOFTEN)
    };
    painter.rect(
        rect,
        sizing::CHIP_RADIUS,
        fill,
        Stroke::new(stroke_w, stroke_color),
        egui::StrokeKind::Inside,
    );
}

/// Used anywhere a chip needs to size itself to fit its label.
fn measure_text_width(ui: &egui::Ui, text: &str, font: &FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x
}

/// Shorten `tag` with a trailing "…" so it fits within `max_width`.
fn truncate_tag_label(ui: &egui::Ui, tag: &str, max_width: f32, font_id: &FontId) -> String {
    let max_width = max_width.max(12.0);
    if measure_text_width(ui, tag, font_id) <= max_width {
        return tag.to_owned();
    }
    let chars: Vec<char> = tag.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    let mut best = String::from("…");
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        if measure_text_width(ui, &candidate, font_id) <= max_width {
            best = candidate;
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    best
}
