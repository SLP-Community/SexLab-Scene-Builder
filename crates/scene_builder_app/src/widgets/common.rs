//! Utility layout and input widgets for the theme.

use egui::{Color32, RichText, Stroke};

use crate::config::constants;
use crate::theme::{colors, sizing};

/// Pin the current UI to the parent's allocated width (avoids Frame/ScrollArea shrink-wrap).
pub fn assert_fill_width(ui: &mut egui::Ui) {
    let w = ui.available_width();
    if w.is_finite() && w > 0.0 {
        ui.set_min_width(w);
        ui.set_max_width(w);
    }
}

/// Compact info button that shows instant tooltip on hover.
pub fn draw_info_button(ui: &mut egui::Ui, tip: &str) {
    let resp = ui.add(
        egui::Button::new(RichText::new("Info").small())
            .frame(true)
            .small()
            .min_size(egui::vec2(sizing::INFO_TIP_MIN_W, sizing::INFO_TIP_MIN_H)),
    );
    if resp.contains_pointer() {
        resp.show_tooltip_text(tip);
    }
}

/// Two equal columns separated by `gap`.
pub fn columns_with_gap<R>(
    ui: &mut egui::Ui,
    gap: f32,
    add: impl FnOnce(&mut [egui::Ui]) -> R,
) -> R {
    let inner = ui.spacing().item_spacing.x;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.columns(2, |cols| {
            for c in cols.iter_mut() {
                c.spacing_mut().item_spacing.x = inner;
            }
            add(cols)
        })
    })
    .inner
}

/// Slider with a thin faded rail (no fill) and a narrow vertical-rectangle handle.
/// Set `ui.spacing_mut().slider_width` before calling to control the rail length.
pub fn line_slider(ui: &mut egui::Ui, slider: egui::Slider<'_>) -> egui::Response {
    ui.scope(|ui| {
        let faded = ui.visuals().text_color().gamma_multiply(sizing::SLIDER_RAIL_FADE);
        ui.spacing_mut().slider_rail_height = sizing::SLIDER_RAIL_H;
        // The rail is drawn with `widgets.inactive.bg_fill`; only this slider is affected.
        ui.visuals_mut().widgets.inactive.bg_fill = faded;
        ui.add(
            slider
                .trailing_fill(false)
                .handle_shape(egui::style::HandleShape::Rect {
                    aspect_ratio: sizing::SLIDER_HANDLE_ASPECT,
                }),
        )
    })
    .inner
}

/// Soft hue-wash card; title uses a muted accent, body keeps theme text colors.
pub(crate) fn draw_section_card(
    ui: &mut egui::Ui,
    title: &str,
    accent: Color32,
    fill: Color32,
    is_dark: bool,
    default_open: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let w = ui.available_width().max(1.0);
    ui.set_max_width(w);
    let stroke = Stroke::new(
        1.0_f32,
        accent.gamma_multiply(if is_dark {
            constants::SECTION_CARD_GAMMA_DARK
        } else {
            constants::SECTION_CARD_GAMMA_LIGHT
        }),
    );
    // Filled cards lift off the background with a soft drop shadow; transparent ones stay flat.
    let shadow = if fill.a() > 0 {
        egui::Shadow {
            offset: [0, 2],
            blur: 6,
            spread: 0,
            color: Color32::from_black_alpha(if is_dark { 110 } else { 28 }),
        }
    } else {
        egui::Shadow::NONE
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .shadow(shadow)
        .corner_radius(sizing::SECTION_CARD_RADIUS)
        .inner_margin(egui::Margin::same(sizing::SECTION_CARD_MARGIN))
        .show(ui, |ui| {
            let inner_w = (w - sizing::SECTION_CARD_CONTENT_DEDUCT).max(1.0);
            // No indent rule down the left of the collapsible body.
            ui.visuals_mut().indent_has_left_vline = false;
            ui.set_min_width(inner_w); // keep the card full-width even when collapsed
            ui.set_max_width(inner_w);
            egui::CollapsingHeader::new(RichText::new(title).strong().color(accent))
                .id_salt(("section", title))
                .default_open(default_open)
                .show(ui, |ui| {
                    ui.set_max_width(ui.available_width());
                    add_contents(ui);
                });
        });
}

/// Input-style visuals for text fields, so they do not look disabled.
pub fn styled_input<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        let p = colors::palette(ui.visuals().dark_mode);
        let (fill, border) = (p.styled_input_bg, p.styled_input_border);
        let v = ui.visuals_mut();
        v.extreme_bg_color = fill;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, border.gamma_multiply(1.4));
        add(ui)
    })
    .inner
}

/// Fixed-width label in front of an offset slider.
pub fn offset_label(ui: &mut egui::Ui, text: &str) {
    ui.allocate_ui_with_layout(
        egui::vec2(sizing::OFFSET_LABEL_W, ui.spacing().interact_size.y),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(sizing::OFFSET_LABEL_W);
            ui.label(text);
        },
    );
}

/// Label whose explanation shows instantly on hover (no separate "Info" button).
pub fn info_label(
    ui: &mut egui::Ui,
    text: impl Into<egui::WidgetText>,
    tip: &str,
) -> egui::Response {
    let resp = ui
        .add(egui::Label::new(text).sense(egui::Sense::hover()))
        .on_hover_cursor(egui::CursorIcon::Help);
    if resp.contains_pointer() {
        resp.show_tooltip_text(tip);
    }
    resp
}

/// Muted colour for placeholder / helper text inside inputs (never looks like real input).
pub fn hint_text(ui: &egui::Ui, text: &str) -> RichText {
    RichText::new(text).color(colors::palette(ui.visuals().dark_mode).hint_text)
}

/// Selects the whole text of a `TextEdit` on the frame it gains focus, so the first keystroke replaces it.
pub fn select_all_on_focus(ctx: &egui::Context, resp: &egui::Response, text: &str) {
    if resp.gained_focus() {
        if let Some(mut state) = egui::TextEdit::load_state(ctx, resp.id) {
            let range = egui::text::CCursorRange::two(
                egui::text::CCursor::new(0),
                egui::text::CCursor::new(text.chars().count()),
            );
            state.cursor.set_char_range(Some(range));
            state.store(ctx, resp.id);
        }
    }
}
