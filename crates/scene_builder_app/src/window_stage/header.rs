use egui::{Color32, RichText, TextEdit};

use crate::app_prefs::constants;
use crate::ui_base::colors;
use crate::ui_base::sizing;
use crate::ui_element::panel_collapse::{chevron_button, Chevron};
use crate::ui_element::widgets;

use super::editor_states::{StageEditorAction, StageEditorState};
use super::validation::try_validate;

/// SLAL sound categories offered in the Sound dropdown (empty = inherit/none).
const SLAL_SOUNDS: &[&str] = &["", "Squishing", "Sucking", "SexMix", "none", "NoSound"];

/// Top bar: Undo / Redo on the left, Clean Stage / Update / Close on the right. Returns `Update`/`Cancel`
/// if either button was clicked this frame, `None` otherwise.
pub(crate) fn header_row(ui: &mut egui::Ui, state: &mut StageEditorState) -> StageEditorAction {
    let mut action = StageEditorAction::None;
    let mut switch_to = None;
    let dirty = state.is_dirty();
    ui.horizontal(|ui| {
        let row = ui.available_rect_before_wrap();
        if ui
            .add_enabled(state.can_undo(), egui::Button::new("\u{27f2} Undo"))
            .clicked()
        {
            state.undo();
        }
        if ui
            .add_enabled(state.can_redo(), egui::Button::new("\u{27f3} Redo"))
            .clicked()
        {
            state.redo();
        }
        // Stage switcher centered in the row, independent of the left / right button widths.
        let side = ui.spacing().interact_size.y;
        let w = sizing::SE_STAGE_SWITCHER_W + 2.0 * (side + ui.spacing().item_spacing.x);
        let rect = egui::Rect::from_min_size(
            egui::pos2(row.center().x - w / 2.0, row.top()),
            egui::vec2(w, side),
        );
        switch_to = ui
            .scope_builder(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| stage_switcher(ui, state, dirty),
            )
            .inner;
        // right_to_left: first added = rightmost, so this reads "Update  Close".
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Close").clicked() {
                action = StageEditorAction::Cancel;
            }
            let accent = colors::accent(ui.visuals().dark_mode);
            if ui
                .add_enabled(
                    dirty,
                    egui::Button::new(RichText::new("Update").color(Color32::WHITE)).fill(accent),
                )
                .clicked()
            {
                action = try_validate(state);
            }
            if ui
                .button("Clean Stage")
                .on_hover_text(
                    "Reset this stage: clears navigation text, fixed length and stage tags, and \
                     removes every position's animation and tags (actor setup and offsets stay). \
                     Nothing is applied until you press Update; Undo brings it back.",
                )
                .clicked()
            {
                state.clean_stage();
            }
        });
    });
    if let Some(index) = switch_to {
        action = StageEditorAction::SwitchStage { index };
    }
    if let Some(err) = &state.error {
        ui.add_space(sizing::SE_BEFORE_ERROR);
        ui.colored_label(colors::ERROR_LABEL, err);
    }
    action
}

/// Previous / next buttons around a dropdown to edit another stage of the scene in this window.
/// Disabled while the draft has pending changes (update or discard first). Returns the picked index.
fn stage_switcher(ui: &mut egui::Ui, state: &StageEditorState, dirty: bool) -> Option<usize> {
    const DIRTY_TIP: &str = "Update or close (discard) your changes before switching stages";
    let n = state.stage_list.len();
    let label = |i: usize, name: &str| {
        format!(
            "{}. {}",
            i + 1,
            if name.is_empty() { "(unnamed)" } else { name }
        )
    };
    let current = state
        .stage_list
        .iter()
        .position(|(id, _)| *id == state.draft.id);
    let shown = label(current.unwrap_or(0), &state.draft.name);
    let tip = |r: egui::Response| {
        if dirty {
            r.on_disabled_hover_text(DIRTY_TIP)
        } else {
            r
        }
    };
    let mut picked = None;
    ui.add_enabled_ui(n > 1 && !dirty, |ui| {
        let prev = chevron_button(ui, Chevron::Left);
        if tip(prev).on_hover_text("Previous stage").clicked() {
            picked = current.and_then(|c| c.checked_sub(1));
        }
        let combo = egui::ComboBox::from_id_salt("stage_switcher")
            .selected_text(shown)
            .width(sizing::SE_STAGE_SWITCHER_W)
            .show_ui(ui, |ui| {
                for (i, (_, name)) in state.stage_list.iter().enumerate() {
                    if ui
                        .selectable_label(current == Some(i), label(i, name))
                        .clicked()
                        && current != Some(i)
                    {
                        picked = Some(i);
                    }
                }
            });
        tip(combo.response);
        let next = chevron_button(ui, Chevron::Right);
        if tip(next).on_hover_text("Next stage").clicked() {
            picked = current.map(|c| c + 1).filter(|&i| i < n);
        }
    });
    picked
}

/// Fixed-width label cell so the inputs of the stacked rows line up. Hover shows `tip`.
fn row_label(ui: &mut egui::Ui, text: &str, tip: &str, required: bool) {
    let h = ui.spacing().interact_size.y;
    ui.allocate_ui_with_layout(
        egui::vec2(sizing::SE_LABEL_COL_W, h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(sizing::SE_LABEL_COL_W);
            widgets::info_label(ui, text, tip);
            if required {
                ui.label(RichText::new("*").color(colors::ERROR_LABEL))
                    .on_hover_text(
                        "Required: this stage branches into more than one \
                         path, so the player needs something to read when \
                         choosing between them.",
                    );
            }
        },
    );
}

/// Top row of the editor: Navigation Text (doubles as the stage name) on the left, Fixed Length
/// on the right, each in its own half. ("Sound" lives at the top of the SLAL Compatibility
/// section; Stage Tags is its own full-width card underneath.)
pub(crate) fn stage_fields(ui: &mut egui::Ui, state: &mut StageEditorState) {
    widgets::columns_with_gap(ui, sizing::COL_PAIR_GAP, |cols| {
        nav_row(&mut cols[0], state);
        length_row(&mut cols[1], state);
    });
}

fn nav_row(ui: &mut egui::Ui, state: &mut StageEditorState) {
    ui.horizontal(|ui| {
        row_label(
            ui,
            "Navigation Text",
            "Short text for the player to read in game when given the option to \
             branch into this stage. Only required when this stage is one of \
             several paths branching from a previous stage. This is also the stage's name; \
             when left empty the name comes from the imported HKX file, shown \
             greyed out here.",
            state.is_branch_target,
        );
        let hint_str = state.fallback_name();
        let output = widgets::styled_input(ui, |ui| {
            let hint = widgets::hint_text(ui, &hint_str);
            TextEdit::singleline(&mut state.draft.extra.nav_text)
                .id_salt(("stage_nav", state.draft.id.0.as_str()))
                .hint_text(hint)
                .margin(egui::Margin::symmetric(
                    sizing::TEXT_EDIT_MARGIN_X,
                    sizing::TEXT_EDIT_MARGIN_Y,
                ))
                .char_limit(constants::NAV_TEXT_CHAR_LIMIT)
                .desired_width(ui.available_width())
                .show(ui)
        });
        widgets::select_all_on_focus(ui.ctx(), &output.response, &state.draft.extra.nav_text);
    });
}

fn length_row(ui: &mut egui::Ui, state: &mut StageEditorState) {
    ui.horizontal(|ui| {
        row_label(
            ui,
            "Fixed Length",
            "Duration of an animation that should only play once (does not loop). The slider \
             covers 0.1\u{2013}20 s in 0.1 s steps; type a larger value for longer ones. The \
             far-left position is off (the animation loops). Stored in milliseconds internally.",
            false,
        );
        // Seconds in the UI, milliseconds in the data. Same slider style as the Scale control.
        let mut secs = (state.draft.extra.fixed_len / 1000.0) as f64;
        let reserve = sizing::FURN_OFFSET_VALUE_BOX_W + ui.spacing().item_spacing.x;
        ui.spacing_mut().slider_width =
            (ui.available_width() - reserve).max(sizing::FURN_OFFSET_SLIDER_MIN_W);
        let slider = egui::Slider::new(&mut secs, 0.0..=20.0)
            .step_by(0.1)
            .clamping(egui::SliderClamping::Never)
            .custom_formatter(|v, _| {
                if v <= 0.0 {
                    "off".to_string()
                } else {
                    format!("{v:.1} s")
                }
            })
            .custom_parser(|t| {
                let t = t.trim();
                if t.eq_ignore_ascii_case("off") {
                    return Some(0.0);
                }
                t.trim_end_matches(|c: char| c == 's' || c == 'S')
                    .trim()
                    .parse::<f64>()
                    .ok()
            });
        if widgets::line_slider(ui, slider).changed() {
            state.draft.extra.fixed_len = (secs.max(0.0) * 1000.0).round() as f32;
        }
    });
}

pub(crate) fn sound_row(ui: &mut egui::Ui, state: &mut StageEditorState) {
    ui.horizontal(|ui| {
        widgets::info_label(
            ui,
            "Sound",
            "Classic SLAL sound category for this stage (not used by \
             SLSB/.slr). First non-empty stage sets the animation \
             default; differing stages become per-stage overrides.",
        );
        // "Unset" (no value at all) and "None" (the literal SLAL sound category meaning
        // "explicitly no sound") are different things, pinned to the top; everything else
        // alphabetical below. The stored value for "None" stays "none" (lowercase) for SLAL
        // compatibility — only the displayed label is capitalized.
        let current_label = if state.draft.extra.sound.is_empty() {
            "Unset"
        } else if state.draft.extra.sound.eq_ignore_ascii_case("none") {
            "None"
        } else {
            state.draft.extra.sound.as_str()
        };
        egui::ComboBox::from_id_salt("slal_sound")
            .width(ui.available_width())
            .selected_text(current_label)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(state.draft.extra.sound.is_empty(), "Unset")
                    .clicked()
                {
                    state.draft.extra.sound.clear();
                }
                if ui
                    .selectable_label(state.draft.extra.sound.eq_ignore_ascii_case("none"), "None")
                    .clicked()
                {
                    state.draft.extra.sound = "none".to_string();
                }
                let mut rest: Vec<&str> = SLAL_SOUNDS
                    .iter()
                    .copied()
                    .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("none"))
                    .collect();
                rest.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
                for s in rest {
                    ui.selectable_value(&mut state.draft.extra.sound, s.to_string(), s);
                }
            });
    });
}
