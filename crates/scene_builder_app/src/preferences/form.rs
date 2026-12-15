//! Preferences form: a sidebar of pages, plus the Apply / Cancel / OK footer.

use egui::{Color32, Key, RichText};

use super::state::{PrefsAction, PrefsEditorState, PrefsPage};
use crate::config::constants;
use crate::config::prefs::{ExportScope, Prefs};
use crate::theme::mode::ThemePref;
use crate::theme::{colors, sizing};

/// Renders the form. Call inside a `CentralPanel` of the Preferences window's own viewport.
pub(crate) fn prefs_form(ui: &mut egui::Ui, state: &mut PrefsEditorState) -> PrefsAction {
    let mut action = PrefsAction::None;

    if !state.confirm_close && !state.confirm_reset && ui.input(|i| i.key_pressed(Key::Escape)) {
        return PrefsAction::Cancel;
    }

    egui::Panel::left("prefs_sidebar")
        .resizable(false)
        .exact_size(sizing::PREFERENCES_SIDEBAR_W)
        .show(ui, |ui| {
            ui.spacing_mut().button_padding.y = sizing::PREFERENCES_NAV_PAD_Y;
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                for page in PrefsPage::ALL {
                    ui.selectable_value(&mut state.page, page, page.title());
                }
            });
        });

    let dirty = state.is_dirty();
    egui::Panel::bottom("prefs_footer")
        .resizable(false)
        .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 8)))
        .show(ui, |ui| footer(ui, dirty, &mut action));

    egui::CentralPanel::default().show(ui, |ui| {
        ui.heading(state.page.title());
        ui.add_space(sizing::PREFERENCES_ROW_GAP);
        egui::ScrollArea::vertical()
            .id_salt(("preferences_scroll", state.page.title()))
            .auto_shrink([false, false])
            .show(ui, |ui| match state.page {
                PrefsPage::General => general(ui, state),
                PrefsPage::Import => import(ui, state, &mut action),
                PrefsPage::Export => export(ui, state),
                PrefsPage::StageEditor => stage_editor(ui, state, &mut action),
                PrefsPage::Advanced => advanced(ui, state, &mut action),
                PrefsPage::About => about(ui),
            });
    });

    action
}

fn footer(ui: &mut egui::Ui, dirty: bool, action: &mut PrefsAction) {
    let accent = colors::palette(ui.visuals().dark_mode).accent;
    let size = egui::vec2(sizing::PREFERENCES_BUTTON_W, ui.spacing().interact_size.y);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let ok = egui::Button::new(RichText::new("OK").color(Color32::WHITE))
                .fill(accent)
                .min_size(size);
            if ui.add(ok).clicked() {
                *action = PrefsAction::ApplyAndClose;
            }
            if ui.add(egui::Button::new("Cancel").min_size(size)).clicked() {
                *action = PrefsAction::Cancel;
            }
            let apply = egui::Button::new("Apply").min_size(size);
            if ui.add_enabled(dirty, apply).clicked() {
                *action = PrefsAction::Apply;
            }
            if dirty {
                ui.label(RichText::new("Unsaved changes").small().weak());
            }
        });
    });
}

/// A setting: title and explanation on the left, its control on the right.
fn row(ui: &mut egui::Ui, title: &str, description: &str, add_control: impl FnOnce(&mut egui::Ui)) {
    let muted = colors::palette(ui.visuals().dark_mode).text_muted;
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
        add_control(ui);
        ui.add_space(sizing::PREFERENCES_ROW_GAP);
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add(egui::Label::new(title).wrap());
            ui.add(egui::Label::new(RichText::new(description).small().color(muted)).wrap());
        });
    });
    ui.add_space(sizing::PREFERENCES_ROW_GAP / 2.0);
    ui.separator();
    ui.add_space(sizing::PREFERENCES_ROW_GAP / 2.0);
}

/// A row with an on/off switch.
fn switch(ui: &mut egui::Ui, title: &str, description: &str, on: &mut bool) {
    row(ui, title, description, |ui| {
        let size = egui::vec2(sizing::PREFERENCES_TOGGLE_W, sizing::PREFERENCES_TOGGLE_H);
        let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
        if response.clicked() {
            *on = !*on;
            response.mark_changed();
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *on, title)
        });
        let p = colors::palette(ui.visuals().dark_mode);
        let t = ui.ctx().animate_bool(response.id, *on);
        let radius = rect.height() / 2.0;
        let track = p.border_strong.lerp_to_gamma(p.accent, t);
        ui.painter().rect_filled(rect, radius, track);
        if response.has_focus() || response.hovered() {
            let stroke = egui::Stroke::new(1.0_f32, p.accent_hover);
            ui.painter()
                .rect_stroke(rect, radius, stroke, egui::StrokeKind::Outside);
        }
        let x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), t);
        ui.painter()
            .circle_filled(egui::pos2(x, rect.center().y), radius - 3.0, Color32::WHITE);
    });
}

/// A dropdown over a fixed set of labelled values.
fn dropdown<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut T,
    choices: &[(T, &str)],
) {
    let selected = choices
        .iter()
        .find(|(v, _)| v == value)
        .map_or("", |(_, label)| *label);
    egui::ComboBox::from_id_salt(id)
        .width(sizing::PREFERENCES_DROPDOWN_W)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for &(choice, label) in choices {
                ui.selectable_value(value, choice, label);
            }
        });
}

fn general(ui: &mut egui::Ui, state: &mut PrefsEditorState) {
    row(
        ui,
        "Theme",
        "System follows your OS light/dark setting.",
        |ui| {
            let choices = ThemePref::ALL.map(|pref| (pref, pref.label()));
            dropdown(ui, "pref_theme", &mut state.draft.theme, &choices);
        },
    );
}

fn import(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    switch(
        ui,
        "Enforce official tags",
        "Renames and corrects tags to the official standards with built-in heuristics. May change tags the pack author chose. Doesn't rely on SLATE logs.",
        &mut state.draft.enforce_official_tags,
    );
    switch(
        ui,
        "Improve action tags",
        "Update action/interaction tags for a stage/position based on HentaiRim/ASL tags, when present.",
        &mut state.draft.improve_action_tags,
    );
    switch(
        ui,
        "Insert SLATE tags",
        "Adds and removes the tags listed in SLATE action logs on matching scenes. Logs are read from the directories added below.",
        &mut state.draft.apply_slate_tags,
    );
    ui.add_enabled_ui(state.draft.apply_slate_tags, |ui| {
        folder_list(
            ui,
            "SLATE log folders",
            "Folders to read SLATE action logs from when importing an SLAL pack.",
            &mut state.draft.slate_log_dirs,
            action,
        );
    });
}

/// A path; shown in the warning colour when it no longer exists.
fn path_label(ui: &mut egui::Ui, path: &str, exists: bool) {
    let mut text = RichText::new(path).small();
    if !exists {
        text = text.color(colors::STATUS_YELLOW);
    }
    let resp = ui.add(egui::Label::new(text).truncate());
    if exists {
        resp.on_hover_text(path);
    } else {
        resp.on_hover_text(format!("Not found: {path}"));
    }
}

/// A removable list of folders with an "Add folder…" button.
fn folder_list(
    ui: &mut egui::Ui,
    title: &str,
    tip: &str,
    dirs: &mut Vec<String>,
    action: &mut PrefsAction,
) {
    ui.horizontal(|ui| {
        ui.label(title).on_hover_text(tip);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Add folder…").clicked() {
                *action = PrefsAction::PickSlateDir;
            }
        });
    });
    if dirs.is_empty() {
        ui.label(RichText::new("None added.").small().weak());
        return;
    }
    let mut remove = None;
    for (i, dir) in dirs.iter().enumerate() {
        ui.horizontal(|ui| {
            if ui.small_button("\u{2715}").on_hover_text("Remove").clicked() {
                remove = Some(i);
            }
            path_label(ui, dir, std::path::Path::new(dir).is_dir());
        });
    }
    if let Some(i) = remove {
        dirs.remove(i);
    }
}

fn export(ui: &mut egui::Ui, state: &mut PrefsEditorState) {
    row(
        ui,
        "Packs to export",
        "For folder imports with several packs. All packs puts each in its own folder; unified puts them in one, installed once.",
        |ui| {
            dropdown(
                ui,
                "pref_export_scope",
                &mut state.draft.export_scope,
                &[
                    (ExportScope::Selected, "Selected pack"),
                    (ExportScope::All, "All packs (separate)"),
                    (ExportScope::AllUnified, "All packs (unified)"),
                ],
            );
        },
    );
    switch(
        ui,
        "Include animation .hkx files",
        "Makes a standalone pack by copying each event’s animation next to its AnimList. Files come from the HKX folders you imported or browsed to; missing ones are skipped and reported.",
        &mut state.draft.include_hkx,
    );
    switch(
        ui,
        "Include project .json",
        "Writes SKSE/SexLab/Registry/Source/{PackName}.slsb.json inside SLSB exports.",
        &mut state.draft.include_slsb_json,
    );
    switch(
        ui,
        "Show the animation-clips tip",
        "Before exporting, reminds you that .hkx clips aren’t written. Not shown when they are included.",
        &mut state.draft.show_export_clip_tip,
    );
    switch(
        ui,
        "Warn before merging",
        "Ask before exporting into a non-empty folder. Matching files are overwritten.",
        &mut state.draft.warn_export_merge,
    );
}

fn stage_editor(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    row(
        ui,
        "HKX preview",
        "How the preview starts in the stage editor.",
        |ui| {
            dropdown(
                ui,
                "pref_hkx_preview",
                &mut state.draft.hkx_preview_open,
                &[(false, "Collapsed"), (true, "Expanded")],
            );
        },
    );
    row(
        ui,
        "Skeleton",
        "Human skeleton.hkx used by the HKX preview.",
        |ui| {
            let chosen = state.draft.skeleton_hkx.is_some();
            if ui.add_enabled(chosen, egui::Button::new("Clear")).clicked() {
                state.draft.skeleton_hkx = None;
            }
            if ui.button("Browse…").clicked() {
                *action = PrefsAction::PickSkeleton;
            }
        },
    );
    match &state.draft.skeleton_hkx {
        Some(path) => path_label(ui, path, std::path::Path::new(path).is_file()),
        None => {
            ui.label(RichText::new("No skeleton selected.").small().weak());
        }
    }
}

fn advanced(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    #[cfg(windows)]
    switch(
        ui,
        "Show console window",
        "Attaches a console for log output (also available as the --console flag).",
        &mut state.draft.show_console,
    );
    switch(
        ui,
        "Keep decompiled Behavior XML",
        "Writes a readable .xml beside every Behavior .hkx the export generates.",
        &mut state.draft.keep_behavior_xml,
    );
    let data_dir = Prefs::data_dir().map(|d| d.display().to_string());
    row(
        ui,
        "Files",
        data_dir.as_deref().unwrap_or("Settings and logs."),
        |ui| {
            if ui.button("Open log file").clicked() {
                *action = PrefsAction::OpenLogFile;
            }
            if ui.button("Open folder").clicked() {
                *action = PrefsAction::OpenDataDir;
            }
        },
    );
    row(
        ui,
        "Reset all settings",
        "Restores every default, including panel and window sizes. Project files are not touched.",
        |ui| {
            if ui.button(RichText::new("Reset…").color(colors::BTN_DANGER)).clicked() {
                state.confirm_reset = true;
            }
        },
    );
}

fn about(ui: &mut egui::Ui) {
    ui.label(format!(
        "{} {}",
        constants::APP_TITLE,
        env!("CARGO_PKG_VERSION")
    ));
    ui.label("Apache-2.0 — Scrab and contributors");
    ui.horizontal(|ui| {
        for (label, url) in [
            ("GitHub", constants::REPO_URL),
            ("Wiki", constants::WIKI_URL),
            ("Discord", constants::DISCORD_URL),
        ] {
            if ui.link(label).clicked() {
                let _ = open::that(url);
            }
        }
    });
}
