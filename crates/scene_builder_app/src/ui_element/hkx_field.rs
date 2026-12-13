//! Editable `.hkx` filename field: free-text entry for an event's stem, with a
//! muted/green/red "HKX" indicator glued to its right edge, a "browse for file" icon
//! button glued to its left edge, and a live autocomplete dropdown of known animation
//! names (from [`HkxIndex`]) as the user types.

use crate::ui_base::{colors, sizing};
use crate::ui_element::widgets;
use egui::RichText;
use scene_builder_core::behavior_gen::hkx_index::HkxIndex;

/// What happened on this frame's draw of the field, beyond the text edit itself.
pub(crate) struct HkxFieldResponse {
    /// The "browse for file" icon button was clicked; the caller owns the actual
    /// file-picker (it knows which `event_idx`/tab this field belongs to).
    pub pick_clicked: bool,
    /// Suggestion the pointer has rested on for a moment (without it being picked), so
    /// the caller can preview it. `None` when nothing is hovered or the dropdown is closed.
    pub hovered: Option<String>,
}

/// How long the pointer must rest on a suggestion before it is reported as hovered, so
/// sweeping the mouse down the list does not start a clip load for every row passed.
const HOVER_DWELL_S: f64 = 0.12;

/// The suggestion currently hovered in some field of the stage editor, for the preview.
#[derive(Clone)]
pub(crate) struct HkxHover {
    pub tab: usize,
    /// Which of the position's chained events the field edits (0 = the first).
    pub slot: usize,
    pub stem: String,
}

fn hover_key() -> egui::Id {
    egui::Id::unique("hkx_field_hovered_suggestion")
}

fn enter_key() -> egui::Id {
    egui::Id::unique("hkx_field_enter_pressed")
}

/// Call once per frame *before* drawing the fields: forgets last frame's hover and Enter.
pub(crate) fn begin_hover_frame(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        d.remove::<HkxHover>(hover_key());
        d.remove::<bool>(enter_key());
    });
}

/// True if Enter was pressed in an HKX field this frame (it confirms the typed name, so
/// the stage editor must not treat it as "save and close"). Call after drawing the fields.
pub(crate) fn enter_pressed_in_field(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(enter_key())).unwrap_or(false)
}

/// Call after each field with its response: records the hovered suggestion (if any).
pub(crate) fn publish_hover(
    ctx: &egui::Context,
    tab: usize,
    slot: usize,
    resp: &HkxFieldResponse,
) {
    if let Some(stem) = &resp.hovered {
        let hover = HkxHover {
            tab,
            slot,
            stem: stem.clone(),
        };
        ctx.data_mut(|d| d.insert_temp(hover_key(), hover));
    }
}

/// Call once per frame *after* drawing the fields: the suggestion hovered this frame.
pub(crate) fn take_hover(ctx: &egui::Context) -> Option<HkxHover> {
    ctx.data(|d| d.get_temp::<HkxHover>(hover_key()))
}

/// Debounce for the hovered row: `Some(row)` once the pointer has stayed on it for
/// [`HOVER_DWELL_S`]; asks for a repaint when the wait is not over yet.
fn settle_hover(ui: &egui::Ui, id: egui::Id, row: Option<&str>) -> Option<String> {
    let key = id.with("hover_dwell");
    let Some(row) = row else {
        ui.ctx().data_mut(|d| d.remove::<(String, f64, f64)>(key));
        return None;
    };
    let now = ui.input(|i| i.time);
    let prev = ui.ctx().data(|d| d.get_temp::<(String, f64, f64)>(key));
    // Same row seen on a recent frame: keep its start time, otherwise start over.
    let since = match prev {
        Some((r, since, last)) if r == row && now - last < 0.5 => since,
        _ => now,
    };
    ui.ctx()
        .data_mut(|d| d.insert_temp(key, (row.to_string(), since, now)));
    let waited = now - since;
    if waited >= HOVER_DWELL_S {
        Some(row.to_string())
    } else {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(HOVER_DWELL_S - waited));
        None
    }
}

/// Key under which the field's measured outer height is stored between frames.
fn height_key() -> egui::Id {
    egui::Id::unique("hkx_field_outer_height")
}

pub(crate) fn field_height(ui: &egui::Ui) -> f32 {
    ui.ctx()
        .data(|d| d.get_temp::<f32>(height_key()))
        .unwrap_or(ui.spacing().interact_size.y)
}

/// `id` must be unique per field instance (e.g. tab + event index) so each field's
/// focus state and autocomplete popup are independent of the others.
pub(crate) fn hkx_filename_field(
    ui: &mut egui::Ui,
    id: egui::Id,
    stem: &mut String,
    index: &HkxIndex,
) -> HkxFieldResponse {
    let pick_clicked = ui
        .add(
            egui::Button::new(RichText::new("\u{1F4C2}").monospace())
                .min_size(egui::vec2(0.0, field_height(ui))),
        )
        .on_hover_text("Browse for the .hkx file\u{2026}")
        .clicked();

    let dark = ui.visuals().dark_mode;
    let trimmed = stem.trim();
    let (badge_color, badge_tip) = if trimmed.is_empty() {
        (
            colors::text_muted(dark),
            "Type a name, pick a suggestion, or use \u{1F4C2} to browse",
        )
    } else if index.lookup(trimmed).is_some() {
        (colors::STATUS_GREEN, "Found: this .HKX file exists")
    } else {
        (
            colors::STATUS_RED,
            "No .hkx with this name was found in any imported or browsed folder",
        )
    };

    let bg = ui.visuals().extreme_bg_color;
    let stroke = ui.visuals().widgets.inactive.bg_stroke;
    let corner_radius = ui.visuals().widgets.inactive.corner_radius;

    let framed = egui::Frame::new()
        .fill(bg)
        .stroke(stroke)
        .corner_radius(corner_radius)
        .inner_margin(egui::Margin::symmetric(
            sizing::TEXT_EDIT_MARGIN_X,
            sizing::TEXT_EDIT_MARGIN_Y,
        ))
        .show(ui, |ui| {
            let row_h = ui.spacing().interact_size.y;
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_height(row_h);
                ui.spacing_mut().item_spacing.x = sizing::HKX_BADGE_GAP;
                let reserve =
                    sizing::HKX_SEPARATOR_W + sizing::HKX_BADGE_W + sizing::HKX_BADGE_GAP * 2.0;
                let field_w = (ui.available_width() - reserve - 8.0).max(20.0);
                let out = egui::TextEdit::singleline(stem)
                    .id(id)
                    .frame(egui::Frame::NONE)
                    .hint_text(widgets::hint_text(ui, "Choose HKX..."))
                    .desired_width(field_w)
                    .show(ui);
                ui.add(
                    egui::Separator::default()
                        .vertical()
                        .spacing(sizing::HKX_SEPARATOR_W),
                );
                let badge = ui.add_sized(
                    egui::vec2(sizing::HKX_BADGE_W, row_h),
                    egui::Label::new(RichText::new(".HKX").small().monospace().color(badge_color))
                        .sense(egui::Sense::hover()),
                );
                if badge.contains_pointer() {
                    badge.show_tooltip_text(badge_tip);
                }
                out.response
            })
            .inner
        });
    let field_resp = framed.inner;

    let outer_h = framed.response.rect.height();
    let prev = ui.ctx().data(|d| d.get_temp::<f32>(height_key()));
    if prev.map_or(true, |p| (p - outer_h).abs() > 0.5) {
        ui.ctx().data_mut(|d| d.insert_temp(height_key(), outer_h));
        ui.ctx().request_repaint();
    }

    let popup_id = id.with("suggest");
    if field_resp.gained_focus() || field_resp.changed() {
        egui::Popup::open_id(ui.ctx(), popup_id);
    }
    // Enter in a single-line edit ends the edit (the field loses focus on that frame):
    // it confirms the name, so close the dropdown and tell the editor it was consumed.
    if field_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        egui::Popup::close_id(ui.ctx(), popup_id);
        ui.ctx().data_mut(|d| d.insert_temp(enter_key(), true));
    }
    // Checked via memory rather than `field_resp.has_focus()`: clicking a suggestion
    // below makes the field surrender focus on this very frame (the click lands
    // outside it), so gating on focus here would drop that same click.
    if !egui::Popup::is_id_open(ui.ctx(), popup_id) {
        settle_hover(ui, id, None);
        return HkxFieldResponse {
            pick_clicked,
            hovered: None,
        };
    }

    let suggestions = index.suggest(stem);
    if suggestions.is_empty() {
        egui::Popup::close_id(ui.ctx(), popup_id);
        settle_hover(ui, id, None);
        return HkxFieldResponse {
            pick_clicked,
            hovered: None,
        };
    }

    // Dropdown placement: open directly below the field when there's room, otherwise
    // directly above, and cap the list height to the space actually available so egui
    // never has to relocate the popup (it would otherwise jump to the screen's centre).
    let screen = ui.ctx().content_rect();
    // Whole framed field (text + separator + ".HKX" badge), so the dropdown spans all of it.
    let field_rect = framed.response.rect;
    let margin = 8.0;
    let space_below = (screen.bottom() - field_rect.bottom() - margin).max(0.0);
    let space_above = (field_rect.top() - screen.top() - margin).max(0.0);
    let list_h_wanted = sizing::HKX_SUGGEST_MAX_H
        .min(suggestions.len() as f32 * (ui.spacing().interact_size.y + ui.spacing().item_spacing.y) + 8.0);
    let below = space_below >= list_h_wanted.min(160.0) || space_below >= space_above;
    let (align, avail_h) = if below {
        (egui::RectAlign::BOTTOM_START, space_below)
    } else {
        (egui::RectAlign::TOP_START, space_above)
    };
    // Frame padding eats a little of the height too.
    let max_list_h = (avail_h - 12.0).clamp(40.0, sizing::HKX_SUGGEST_MAX_H);
    // The list's height is computed here instead of left to the scroll area's
    // auto-shrink: that one sizes itself from the *previous* frame's content, which
    // does not exist yet when the popup first opens (it came out two rows tall).
    let row_h = ui.spacing().interact_size.y;
    let row_gap = ui.spacing().item_spacing.y;
    let content_h = suggestions.len() as f32 * (row_h + row_gap) - row_gap;
    let list_h = content_h.min(max_list_h);
    let mut hovered_row: Option<String> = None;

    egui::Popup::from_response(&field_resp)
        .id(popup_id)
        // egui >= 0.32 auto-closes memory-tracked popups on any frame that doesn't call
        // `keep_popup_open`; `open_memory(None)` does that for us each frame.
        .open_memory(None)
        .anchor(field_rect)
        .align(align)
        .align_alternatives(&[])
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            // Exactly the field's width (not just a minimum) so the popup doesn't resize
            // with the visible rows' text, which made the scrollbar drift sideways.
            // The popup frame's own margins sit outside this width; subtract them so the
            // dropdown's outer edge lines up with the field's.
            let pad = egui::Frame::popup(ui.style()).total_margin().sum().x;
            ui.set_width((field_rect.width().max(180.0) - pad).max(0.0));
            egui::ScrollArea::vertical()
                .max_height(list_h)
                .min_scrolled_height(list_h)
                .auto_shrink([false, false])
                .show_rows(ui, row_h, suggestions.len(), |ui, range| {
                    // Justified layout: rows fill the width and keep their text left-aligned.
                    ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                        for s in &suggestions[range] {
                            let row = ui.selectable_label(false, format!("{s}.hkx"));
                            if row.hovered() {
                                hovered_row = Some(s.clone());
                            }
                            if row.clicked() {
                                *stem = s.clone();
                                egui::Popup::close_id(ui.ctx(), popup_id);
                            }
                        }
                    });
                });
        });

    HkxFieldResponse {
        pick_clicked,
        hovered: settle_hover(ui, id, hovered_row.as_deref()),
    }
}
