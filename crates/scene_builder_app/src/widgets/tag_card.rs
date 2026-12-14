//! Generic tag editor rendering.

use crate::catalog::tags::{TagDef, TagGroup, OFFICIAL_TAGS};
use crate::theme::sizing;
use crate::widgets::chips::chip;
use egui::{RichText, TextEdit, Vec2};

// ─── Structs ──────────────────────────────────────────────────────

/// Mutable UI state for the tag card UI widget.
#[derive(Debug, Clone, Default)]
pub struct TagCardState {
    pub search: String,
    pub flyout_open: bool,
    pub confirm_purge: bool,
}

/// Result of a tag card UI interaction.
#[derive(Debug, Clone, Default)]
pub struct TagCardResult {
    pub tags_changed: bool,
    pub custom_changed: bool,
    pub blocked: Option<String>, // When tag is in use by a sibling tag list.
}

pub struct TagSection {
    pub group: TagGroup,
    pub tags: Vec<TagDef>,
}

// ─── Tag Card Render ──────────────────────────────────────────────

pub fn render_scene_tags_card(
    ui: &mut egui::Ui,
    id_salt: &str,
    state: &mut TagCardState,
    tags: &mut Vec<String>,
    custom_tags: &mut Vec<String>,
    excluded: &[String],
) -> TagCardResult {
    let sections = [
        TagSection {
            group: TagGroup::Pose,
            tags: collect_tags_of_group(TagGroup::Pose),
        },
        TagSection {
            group: TagGroup::Context,
            tags: collect_tags_of_group(TagGroup::Context),
        },
        TagSection {
            group: TagGroup::Foreplay,
            tags: collect_tags_of_group(TagGroup::Foreplay),
        },
        TagSection {
            group: TagGroup::Stimulation,
            tags: collect_tags_of_group(TagGroup::Stimulation),
        },
        TagSection {
            group: TagGroup::Penetration,
            tags: collect_tags_of_group(TagGroup::Penetration),
        },
    ];
    draw_tags_card(
        ui,
        id_salt,
        "Add Tags",
        &sections,
        TagGroup::Custom,
        state,
        tags,
        custom_tags,
        excluded,
    )
}

pub fn render_position_tags_card(
    ui: &mut egui::Ui,
    id_salt: &str,
    state: &mut TagCardState,
    tags: &mut Vec<String>,
    custom_tags: &mut Vec<String>,
    excluded: &[String],
) -> TagCardResult {
    let sections = [
        TagSection {
            group: TagGroup::InterMutual,
            tags: collect_tags_of_group(TagGroup::InterMutual),
        },
        TagSection {
            group: TagGroup::InterActive,
            tags: collect_tags_of_group(TagGroup::InterActive),
        },
        TagSection {
            group: TagGroup::InterPassive,
            tags: collect_tags_of_group(TagGroup::InterPassive),
        },
    ];
    draw_tags_card(
        ui,
        id_salt,
        "Add Position Tags",
        &sections,
        TagGroup::PosCustom,
        state,
        tags,
        custom_tags,
        excluded,
    )
}

// ─── Private Helpers ──────────────────────────────────────────────

/// Generic tag card UI widget
fn draw_tags_card(
    ui: &mut egui::Ui,
    id_salt: &str,
    button_label: &str,
    sections: &[TagSection],
    custom_group: TagGroup,
    state: &mut TagCardState,
    tags: &mut Vec<String>,
    custom_tags: &mut Vec<String>,
    excluded: &[String],
) -> TagCardResult {
    let dark = ui.visuals().dark_mode;
    let mut result = TagCardResult::default();
    let panel_w = ui.available_width().max(0.0).min(ui.max_rect().width());

    ui.allocate_ui_with_layout(
        egui::vec2(panel_w, 0.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_max_width(panel_w);
            ui.set_min_width(0.0);

            // Single button that opens this card's picker flyout.
            let add_btn = ui.add_sized(
                [panel_w, sizing::TAG_ADD_BTN_H],
                egui::Button::new(format!("+  {button_label}")),
            );
            if add_btn.clicked() {
                state.flyout_open = !state.flyout_open;
            }

            ui.add_space(sizing::TAG_ADD_BTN_SPACING);

            // Applied tags — the only thing shown until "Add Tags" is opened.
            if tags.is_empty() {
                ui.label(
                    RichText::new(format!("No tags yet — use \"{button_label}\" above."))
                        .weak()
                        .small(),
                );
            } else {
                let mut sorted: Vec<String> = tags.clone();
                sorted.sort_by(|a, b| {
                    find_tag_group_by_name(a, custom_group)
                        .rank()
                        .cmp(&find_tag_group_by_name(b, custom_group).rank())
                        .then_with(|| a.to_lowercase().cmp(&b.to_lowercase()))
                });
                let mut to_remove: Option<String> = None;
                wrap_tags_row(ui, panel_w, sizing::TAG_WRAP_ROW_SPACING, |ui| {
                    for tag in &sorted {
                        let grp = find_tag_group_by_name(tag, custom_group);
                        let chip_max = ui.available_width().clamp(sizing::TAG_CHIP_MIN_W, panel_w);
                        if chip::applied_tag_chip(ui, tag, grp, dark, chip_max, tag_info(tag)) {
                            to_remove = Some(tag.clone());
                        }
                    }
                });
                if let Some(tag) = to_remove {
                    let key = normalize_tag_key(&tag);
                    tags.retain(|t| normalize_tag_key(t) != key);
                    result.tags_changed = true;
                }
            }

            // Custom-tag deletions requested from the flyout; applied after it is drawn.
            let mut delete_custom: Option<String> = None;
            let mut purge_custom = false;

            // The flyout itself, anchored just below the button.
            if state.flyout_open {
                let area_id = egui::Id::unique((id_salt, "tag_flyout"));
                // Track the sidebar width exactly (no upper cap) so the flyout grows with it.
                let flyout_outer_w = panel_w.max(sizing::TAG_FLYOUT_MIN_W);
                let popup_frame = egui::Frame::popup(ui.style());
                let flyout_w = (flyout_outer_w - popup_frame.total_margin().sum().x).max(sizing::TAG_FLYOUT_INNER_MIN_W);

                // Placement: below the button when the flyout fits there, otherwise on
                // whichever side has more room (above = anchored by its bottom edge).
                // The picker body scrolls to fit the space available on that side.
                let screen = ui.ctx().content_rect();
                let edge_margin = 8.0;
                let off = sizing::TAG_FLYOUT_ANCHOR_OFFSET;
                let space_below = (screen.bottom() - add_btn.rect.bottom() - off - edge_margin).max(0.0);
                let space_above = (add_btn.rect.top() - off - screen.top() - edge_margin).max(0.0);
                // Full (unscrolled) height measured last frame; a guess on the first one.
                let natural_key = area_id.with("natural_h");
                let natural_h = ui.ctx().data(|d| d.get_temp::<f32>(natural_key)).unwrap_or(240.0);
                let below = space_below >= natural_h || space_below >= space_above;
                let (pos, pivot, avail_h) = if below {
                    (add_btn.rect.left_bottom() + egui::vec2(0.0, off), egui::Align2::LEFT_TOP, space_below)
                } else {
                    (add_btn.rect.left_top() - egui::vec2(0.0, off), egui::Align2::LEFT_BOTTOM, space_above)
                };

                let area_resp = egui::Area::new(area_id)
                    .order(egui::Order::Foreground)
                    .pivot(pivot)
                    .fixed_pos(pos)
                    .constrain(true)
                    .show(ui.ctx(), |ui| {
                        popup_frame.show(ui, |ui| {
                            ui.set_max_width(flyout_w);
                            ui.set_min_width(flyout_w);
                            let top0 = ui.cursor().top();

                            let search_w = ui.available_width();
                            // Taller, larger-font field: shaded inset background, accent border
                            // (stronger on hover/focus) and a muted hint so it stands out.
                            let search_resp = ui
                                .scope(|ui| {
                                    let accent = ui.visuals().selection.stroke.color; // opaque accent
                                    let text_col = ui.visuals().text_color();
                                    let fill = if dark {
                                        egui::Color32::from_black_alpha(sizing::TAG_SEARCH_FILL_DARK_ALPHA)
                                    } else {
                                        egui::Color32::WHITE
                                    };
                                    let v = ui.visuals_mut();
                                    v.widgets.inactive.bg_stroke =
                                        egui::Stroke::new(sizing::TAG_SEARCH_STROKE_W, accent.gamma_multiply(0.75));
                                    v.widgets.hovered.bg_stroke =
                                        egui::Stroke::new(sizing::TAG_SEARCH_STROKE_W, accent);
                                    v.selection.stroke =
                                        egui::Stroke::new(sizing::TAG_SEARCH_FOCUS_STROKE_W, accent);
                                    ui.add(
                                        TextEdit::singleline(&mut state.search)
                                            .hint_text(
                                                RichText::new("Search or create a tag")
                                                    .color(text_col.gamma_multiply(sizing::TAG_SEARCH_HINT_FADE)),
                                            )
                                            .background_color(fill)
                                            .font(egui::FontId::proportional(sizing::TAG_SEARCH_FONT_SIZE))
                                            .margin(egui::Margin::symmetric(
                                                sizing::TAG_SEARCH_MARGIN_X,
                                                sizing::TAG_SEARCH_MARGIN_Y,
                                            ))
                                            .desired_width(search_w)
                                            .id_salt((id_salt, "tag_search")),
                                    )
                                })
                                .inner;
                            let mut commit = false;
                            if state.search.contains(',') {
                                commit = true;
                                state.search.retain(|c| c != ',');
                            }
                            if search_resp.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                commit = true;
                            }
                            if commit && !state.search.trim().is_empty() {
                                let r = add_typed_tag(
                                    tags,
                                    custom_tags,
                                    excluded,
                                    &state.search.clone(),
                                );
                                result.tags_changed |= r.tags_changed;
                                result.custom_changed |= r.custom_changed;
                                if r.blocked.is_some() {
                                    result.blocked = r.blocked;
                                }
                                state.search.clear();
                                search_resp.request_focus();
                            }

                            ui.add_space(sizing::TAG_FLYOUT_SEARCH_SPACING);

                            // Everything between the search box and the "Done" footer scrolls.
                            let frame_h = popup_frame.total_margin().sum().y;
                            let used_h = ui.cursor().top() - top0;
                            let footer_h = ui.spacing().item_spacing.y * 2.0 + 6.0 + ui.spacing().interact_size.y;
                            let scroll_max_h = (avail_h - frame_h - used_h - footer_h).max(60.0);
                            // Keep chips clear of the scrollbar.
                            let sb = &ui.spacing().scroll;
                            let content_w = flyout_w - sb.allocated_width().max(sb.bar_width + sb.bar_inner_margin);

                            let scroll_out = egui::ScrollArea::vertical()
                                .id_salt((id_salt, "tag_flyout_scroll"))
                                .max_height(scroll_max_h)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                            let filter = state.search.trim().to_lowercase();
                            let matches =
                                |tag: &str| filter.is_empty() || tag.to_lowercase().contains(&filter);

                            // One picker section per official group this card offers.
                            for section in sections {
                                let mut visible: Vec<&str> = section
                                    .tags
                                    .iter()
                                    .map(|t| t.name)
                                    .filter(|t| matches(t))
                                    .collect();
                                if visible.is_empty() {
                                    continue;
                                }
                                // Stable alphabetical order; selecting a chip must not move it.
                                visible.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
                                ui.label(
                                    RichText::new(section.group.label())
                                        .color(section.group.accent(dark))
                                        .size(sizing::TAG_GROUP_HEADING_FONT_SIZE));
                                wrap_tags_row(ui, content_w, sizing::TAG_PICKER_WRAP_SPACING, |ui| {
                                    for tag in visible {
                                        let on = contains_tag_key(tags, tag);
                                        let chip_max = ui.available_width().clamp(sizing::TAG_CHIP_MIN_W, content_w);
                                        if chip::picker_tag_chip(ui, tag, on, section.group, dark, chip_max, tag_info(tag)).clicked() {
                                            let r = toggle_tag(tags, custom_tags, excluded, tag);
                                            result.tags_changed |= r.tags_changed;
                                            result.custom_changed |= r.custom_changed;
                                            if r.blocked.is_some() {
                                                result.blocked = r.blocked;
                                            }
                                        }
                                    }
                                });
                                ui.add_space(sizing::TAG_POST_GROUP_SPACING);
                            }

                            // Persisted custom tags (covers legacy/imported data too).
                            let mut custom_display: Vec<String> =
                                custom_tags.iter().filter(|t| matches(t)).cloned().collect();
                            for t in tags.iter() {
                                if get_tag_by_name(t).is_none() && matches(t) && !contains_tag_key(&custom_display, t) {
                                    custom_display.push(t.clone());
                                }
                            }
                            if !custom_display.is_empty() {
                                custom_display.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(custom_group.label())
                                            .color(custom_group.accent(dark))
                                            .size(sizing::TAG_GROUP_HEADING_FONT_SIZE),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let label = if state.confirm_purge { "Click again to confirm" } else { "Purge all" };
                                        let btn = ui.add(egui::Button::new(RichText::new(label).small()).small());
                                        let btn = btn.on_hover_text("Delete every custom tag (also removes them from this list)");
                                        if btn.clicked() {
                                            if state.confirm_purge {
                                                purge_custom = true;
                                                state.confirm_purge = false;
                                            } else {
                                                state.confirm_purge = true;
                                            }
                                        } else if btn.clicked_elsewhere() {
                                            state.confirm_purge = false;
                                        }
                                    });
                                });
                                wrap_tags_row(ui, content_w, sizing::TAG_PICKER_WRAP_SPACING, |ui|
                                {
                                    for tag in &custom_display {
                                        let on = contains_tag_key(tags, tag);
                                        let chip_max = ui.available_width().clamp(sizing::TAG_CHIP_MIN_W, content_w);
                                        let chip = chip::picker_tag_chip(ui, tag, on, custom_group, dark, chip_max, "");
                                        if chip.clicked() {
                                            let r = toggle_tag(tags, custom_tags, excluded, tag);
                                            result.tags_changed |= r.tags_changed;
                                            result.custom_changed |= r.custom_changed;
                                            if r.blocked.is_some() {
                                                result.blocked = r.blocked;
                                            }
                                        }
                                        chip.context_menu(|ui| {
                                            if ui.button("Delete tag").clicked() {
                                                delete_custom = Some(tag.clone());
                                                ui.close();
                                            }
                                        });
                                    }
                                });
                                ui.add_space(sizing::TAG_POST_GROUP_SPACING);
                            }

                                });
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(natural_key, used_h + scroll_out.content_size.y + footer_h + frame_h)
                            });

                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("Done").clicked() {
                                        state.flyout_open = false;
                                        state.confirm_purge = false;
                                    }
                                });
                            });
                        });
                    });

                // Close when clicking anywhere outside the flyout.
                // Clicks on other foreground layers (e.g. the right-click menu) don't count.
                // Read the pointer first and query layers *outside* `ui.input`: calling
                // `layer_id_at` inside that closure re-locks the context and deadlocks.
                let (any_click, click_pos) =
                    ui.input(|i| (i.pointer.any_click(), i.pointer.interact_pos()));
                let clicked_outside = any_click
                    && click_pos.is_some_and(|p| {
                        !area_resp.response.rect.contains(p)
                            && !add_btn.rect.contains(p)
                            && ui
                                .ctx()
                                .layer_id_at(p)
                                .map_or(true, |l| l.order != egui::Order::Foreground)
                    });
                if clicked_outside {
                    state.flyout_open = false;
                    state.confirm_purge = false;
                }
            }

            // --- Apply custom-tag deletions requested above.
            if let Some(tag) = delete_custom {
                let key = normalize_tag_key(&tag);
                custom_tags.retain(|t| normalize_tag_key(t) != key);
                let before = tags.len();
                tags.retain(|t| normalize_tag_key(t) != key);
                result.tags_changed |= tags.len() != before;
                result.custom_changed = true;
            }
            if purge_custom {
                custom_tags.clear();
                let before = tags.len();
                tags.retain(|t| get_tag_by_name(t).is_some());
                result.tags_changed |= tags.len() != before;
                result.custom_changed = true;
            }
        },
    );
    result
}

/// Wrapping row with a real wrap width for laying out chips horizontally.
fn wrap_tags_row(
    ui: &mut egui::Ui,
    inner_w: f32,
    spacing: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    ui.allocate_ui_with_layout(
        Vec2::new(inner_w.max(1.0), 0.0),
        egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true),
        |ui| {
            ui.set_max_width(inner_w);
            ui.spacing_mut().item_spacing = Vec2::new(spacing, spacing);
            add_contents(ui);
        },
    );
}

/// Toggle tag on/off. Toggling on a custom tag also registers it in scene's
/// persistent custom tags pool so it can be re-selected for other stages.
fn toggle_tag(
    tags: &mut Vec<String>,
    custom: &mut Vec<String>,
    excluded: &[String],
    tag: &str,
) -> TagCardResult {
    let mut result = TagCardResult::default();
    if contains_tag_key(tags, tag) {
        let key = normalize_tag_key(tag);
        tags.retain(|t| normalize_tag_key(t) != key);
        result.tags_changed = true;
    } else if contains_tag_key(excluded, tag) {
        result.blocked = Some(tag.to_string());
    } else {
        tags.push(tag.to_string());
        result.tags_changed = true;
        if get_tag_by_name(tag).is_none() && !contains_tag_key(custom, tag) {
            custom.push(tag.to_string());
            custom.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
            result.custom_changed = true;
        }
    }
    result
}

/// Parse+commit whatever's typed in the flyout's search/create field as a new tag.
pub fn add_typed_tag(
    tags: &mut Vec<String>,
    custom: &mut Vec<String>,
    excluded: &[String],
    raw: &str,
) -> TagCardResult {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return TagCardResult::default();
    }
    let tag = get_tag_by_name(trimmed)
        .map(str::to_string)
        .unwrap_or_else(|| trimmed.to_string());
    allow_tag_if_unique(tags, custom, excluded, &tag)
}

/// Typing an already-applied tag's name again is a no-op rather than removing it.
fn allow_tag_if_unique(
    tags: &mut Vec<String>,
    custom: &mut Vec<String>,
    excluded: &[String],
    tag: &str,
) -> TagCardResult {
    let mut result = TagCardResult::default();
    if contains_tag_key(tags, tag) {
        return result;
    }
    if contains_tag_key(excluded, tag) {
        result.blocked = Some(tag.to_string());
        return result;
    }
    tags.push(tag.to_string());
    result.tags_changed = true;
    if get_tag_by_name(tag).is_none() && !contains_tag_key(custom, tag) {
        custom.push(tag.to_string());
        custom.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
        result.custom_changed = true;
    }
    result
}

/// Generate a normalized (lowecase + whitespace-stripped) key for a tag string.
fn normalize_tag_key(tag: &str) -> String {
    tag.to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// Check if a tag list contains a tag (by normalized key).
fn contains_tag_key(list: &[String], tag: &str) -> bool {
    let key = normalize_tag_key(tag);
    list.iter().any(|t| normalize_tag_key(t) == key)
}

/// Find the canonical (correctly-cased) form of a tag; `None` for custom tags.
fn get_tag_by_name(tag: &str) -> Option<&'static str> {
    OFFICIAL_TAGS
        .iter()
        .find(|t| normalize_tag_key(t.name) == normalize_tag_key(tag))
        .map(|t| t.name)
}

/// Hover description for an official tag ("" for custom tags or tags without one).
fn tag_info(tag: &str) -> &'static str {
    OFFICIAL_TAGS
        .iter()
        .find(|t| normalize_tag_key(t.name) == normalize_tag_key(tag))
        .map(|t| t.info)
        .unwrap_or("")
}

/// Determine which group `tag` belongs to.
fn find_tag_group_by_name(tag: &str, custom_group: TagGroup) -> TagGroup {
    OFFICIAL_TAGS
        .iter()
        .find(|t| normalize_tag_key(t.name) == normalize_tag_key(tag))
        .map(|t| t.group)
        .unwrap_or(custom_group)
}

/// All tags belonging to group, materialized into an owned Vec.
fn collect_tags_of_group(group: TagGroup) -> Vec<TagDef> {
    OFFICIAL_TAGS
        .iter()
        .filter(move |t| t.group == group)
        .copied()
        .collect()
}
