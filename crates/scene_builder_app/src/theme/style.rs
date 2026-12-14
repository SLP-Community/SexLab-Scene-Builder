//! egui Style and Visuals configuration and apply-ing for the theme.

use super::colors;
use super::mode::{self, ThemePref};
use super::sizing;
use crate::config::constants;
use egui::style::WidgetVisuals;
use egui::{Color32, CornerRadius, FontFamily, FontId, Shadow, Stroke, Style, TextStyle, Visuals};

// Apply the theme to the given egui context.
//
// egui keeps one `Style` per theme (dark and light) and picks the active one from its own
// theme preference. Both slots are styled here so the active one is always fully themed, and
// egui itself decides which slot is active, so the app never needs its own dark/light flag.
pub(crate) fn apply_styling(ctx: &egui::Context, pref: ThemePref) {
    ctx.set_style_of(egui::Theme::Dark, style(true));
    ctx.set_style_of(egui::Theme::Light, style(false));

    let fallback = if mode::system_is_dark() {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.options_mut(|o| o.fallback_theme = fallback);

    let preference = match pref {
        ThemePref::System => egui::ThemePreference::System,
        ThemePref::Light => egui::ThemePreference::Light,
        ThemePref::Dark => egui::ThemePreference::Dark,
    };
    ctx.set_theme(preference);
}

/// Build the full [`egui::Style`] for the given mode (spacing, interaction, text styles).
fn style(dark: bool) -> Style {
    let mut style = Style {
        visuals: visuals(dark),
        ..Default::default()
    };

    style.spacing.item_spacing = egui::vec2(sizing::ITEM_SPACING_X, sizing::ITEM_SPACING_Y);
    style.spacing.button_padding = egui::vec2(sizing::BUTTON_PAD_X, sizing::BUTTON_PAD_Y);
    style.spacing.indent = sizing::INDENT;
    style.spacing.window_margin = egui::Margin::same(sizing::WINDOW_MARGIN);
    style.spacing.menu_margin = egui::Margin::same(sizing::MENU_MARGIN);
    style.interaction.selectable_labels = false;
    style.spacing.scroll.foreground_color = false;

    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(sizing::TEXT_SIZE_SMALL, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(sizing::TEXT_SIZE_BODY, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(sizing::TEXT_SIZE_BODY, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(sizing::TEXT_SIZE_HEADING, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(sizing::TEXT_SIZE_MONO, FontFamily::Monospace),
    );

    style
}

/// Build the [`egui::Visuals`] for the given mode (fills, strokes, shadows, widget states).
fn visuals(dark: bool) -> Visuals {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    let p = colors::palette(dark);

    v.dark_mode = dark;
    v.override_text_color = Some(p.text_strong);
    v.hyperlink_color = p.hyperlink;
    v.warn_fg_color = colors::STATUS_YELLOW;
    v.error_fg_color = colors::STATUS_RED;
    v.window_fill = p.panel_alt;
    v.panel_fill = p.panel_bg;
    v.extreme_bg_color = p.shell_bg;
    v.faint_bg_color = p.faint_bg;
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_corner_radius = CornerRadius::same(sizing::WIDGET_RADIUS);
    v.menu_corner_radius = CornerRadius::same(sizing::WIDGET_RADIUS);
    v.window_shadow = if dark {
        Shadow {
            offset: [0, sizing::SHADOW_DARK_OFFSET_Y],
            blur: constants::SHADOW_DARK_BLUR,
            spread: 0,
            color: p.window_shadow,
        }
    } else {
        Shadow {
            offset: [0, sizing::SHADOW_LIGHT_OFFSET_Y],
            blur: constants::SHADOW_LIGHT_BLUR,
            spread: 0,
            color: p.window_shadow,
        }
    };
    v.popup_shadow = v.window_shadow;
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(
        p.accent.r(),
        p.accent.g(),
        p.accent.b(),
        constants::SELECTION_ALPHA,
    );
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);

    v.widgets.noninteractive = widget(p.panel_bg, p.shell_bg, p.border, p.text_muted);
    v.widgets.inactive = widget(p.input_bg, p.panel_bg, p.border, p.text_strong);
    v.widgets.hovered = widget(p.hover_fill, p.hover_fill, p.accent_hover, p.text_strong);
    v.widgets.active = widget(
        Color32::from_rgba_unmultiplied(
            p.accent.r(),
            p.accent.g(),
            p.accent.b(),
            constants::ACTIVE_WIDGET_ALPHA,
        ),
        p.hover_fill,
        p.accent,
        p.text_strong,
    );
    v.widgets.open = widget(p.panel_alt, p.panel_alt, p.accent, p.text_strong);

    v.text_cursor.stroke = Stroke::new(sizing::TEXT_CURSOR_STROKE, p.accent);
    v
}

/// Used when constructing egui::Visuals
fn widget(bg: Color32, weak_bg: Color32, stroke: Color32, fg: Color32) -> WidgetVisuals {
    WidgetVisuals {
        bg_fill: bg,
        weak_bg_fill: weak_bg,
        bg_stroke: Stroke::new(1.0_f32, stroke),
        corner_radius: CornerRadius::same(sizing::WIDGET_RADIUS),
        fg_stroke: Stroke::new(1.0_f32, fg),
        expansion: 0.0,
    }
}
