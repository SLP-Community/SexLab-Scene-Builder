//! Preferences form: one card per topic, plus the Reset / Apply / Cancel / OK footer.

use egui::{Key, RichText};

use super::state::{PrefsAction, PrefsEditorState};
use crate::config::constants;
use crate::config::prefs::{ExportScope, Prefs};
use crate::theme::mode::ThemePref;
use crate::theme::{colors, sizing};
use crate::widgets::common;

/// Renders the form. Call inside a `CentralPanel` of the Preferences window's own viewport.
pub(crate) fn prefs_form(ui: &mut egui::Ui, state: &mut PrefsEditorState) -> PrefsAction {
    let mut action = PrefsAction::None;

    if !state.confirm_close && !state.confirm_reset && ui.input(|i| i.key_pressed(Key::Escape)) {
        return PrefsAction::Cancel;
    }

    // Footer first, so the scroll area takes the space that is left.
    let dirty = state.is_dirty();
    egui::Panel::bottom("prefs_footer")
        .resizable(false)
        .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 8)))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .button(RichText::new("Reset all settings…").color(colors::BTN_DANGER))
                    .on_hover_text(
                        "Delete saved preferences and restore every default, including panel \
                         and window sizes. Your project files are not touched.",
                    )
                    .clicked()
                {
                    state.confirm_reset = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("OK").clicked() {
                        action = PrefsAction::ApplyAndClose;
                    }
                    if ui.button("Cancel").clicked() {
                        action = PrefsAction::Cancel;
                    }
                    if ui.add_enabled(dirty, egui::Button::new("Apply")).clicked() {
                        action = PrefsAction::Apply;
                    }
                });
            });
        });
    ui.separator();

    let body_w = ui.available_width().max(1.0);
    egui::ScrollArea::vertical()
        .id_salt("preferences_scroll")
        .auto_shrink([false, false])
        .hscroll(false)
        .max_width(body_w)
        .show(ui, |ui| {
            let content_w = (body_w - sizing::SE_SCROLLBAR_ALLOWANCE).max(1.0);
            let mut clip = ui.clip_rect();
            clip.min.x = clip.min.x.max(ui.max_rect().min.x);
            clip.max.x = clip.max.x.min(ui.max_rect().max.x);
            ui.set_clip_rect(clip);
            ui.allocate_ui_with_layout(
                egui::vec2(content_w, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(content_w);
                    ui.set_max_width(content_w);
                    let dark = ui.visuals().dark_mode;
                    let accent = ui.visuals().text_color();
                    card(ui, "Appearance", true, accent, dark, |ui| {
                        appearance(ui, state)
                    });
                    card(ui, "Tags Fixing", true, accent, dark, |ui| {
                        tags_fixing(ui, state, &mut action)
                    });
                    card(ui, "Export", true, accent, dark, |ui| export(ui, state));
                    card(ui, "Stage Editor", true, accent, dark, |ui| {
                        stage_editor(ui, state, &mut action)
                    });
                    card(ui, "Logs & Debug", false, accent, dark, |ui| {
                        logs_debug(ui, state, &mut action)
                    });
                    card(ui, "About", false, accent, dark, about);
                },
            );
        });

    action
}

/// One collapsible section card followed by the standard gap.
fn card(
    ui: &mut egui::Ui,
    title: &str,
    default_open: bool,
    accent: egui::Color32,
    dark: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    common::draw_section_card(
        ui,
        title,
        accent,
        egui::Color32::TRANSPARENT,
        dark,
        default_open,
        add_contents,
    );
    ui.add_space(sizing::SE_SECTION_GAP);
}

/// A labelled setting; the fixed label width keeps the controls in one column.
fn row(ui: &mut egui::Ui, label: &str, tip: &str, add_control: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        let size = egui::vec2(sizing::PREFERENCES_LABEL_W, ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(
            size,
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(size.x);
                if !label.is_empty() {
                    common::info_label(ui, label, tip);
                }
            },
        );
        add_control(ui);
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

fn appearance(ui: &mut egui::Ui, state: &mut PrefsEditorState) {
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

fn tags_fixing(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    ui.checkbox(&mut state.draft.fix_tags_on_import, "Fix tags on import")
        .on_hover_text(
            "Runs the built-in tag-repair heuristics (submissive, vampire, futa, toys, etc.) on \
             SLAL import.",
        );
    ui.checkbox(&mut state.draft.apply_slate_tags, "Apply SLATE tags")
        .on_hover_text(
            "Applies SLATE action-log tag additions and removals to the matching scenes on \
             SLAL import. Logs are read from the pack and from the folders below.",
        );
    ui.add_enabled_ui(state.draft.apply_slate_tags, |ui| {
        ui.indent("slate_dirs", |ui| {
            folder_list(
                ui,
                "SLATE log folders",
                "Extra places to look for SLATE action logs when importing a SLAL pack.",
                &mut state.draft.slate_log_dirs,
                action,
            );
        });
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
        common::info_label(ui, RichText::new(title).strong(), tip);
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
        "Export",
        "For folder imports with several packs.\n\
         Selected: only the open pack.\n\
         All packs: each pack in its own folder.\n\
         Unified: all packs in one folder, installed once.",
        |ui| {
            dropdown(
                ui,
                "pref_export_scope",
                &mut state.draft.export_scope,
                &[
                    (ExportScope::Selected, "Selected pack only"),
                    (ExportScope::All, "All packs"),
                    (ExportScope::AllUnified, "All packs (unified)"),
                ],
            );
        },
    );
    ui.checkbox(
        &mut state.draft.include_hkx,
        "Include animation .hkx files (standalone pack)",
    )
    .on_hover_text(
        "Copies the animation .hkx file for every event the exported AnimLists use into the pack, \
         next to its list, so the pack works without the original clips. Files are found through \
         the HKX folders you imported or browsed to; events with no file are skipped and reported.",
    );
    ui.checkbox(
        &mut state.draft.include_slsb_json,
        "Include project .json",
    )
    .on_hover_text(
        "Writes the project as SKSE/SexLab/Registry/Source/{PackName}.slsb.json inside SLSB exports.",
    );
    ui.checkbox(
        &mut state.draft.show_export_clip_tip,
        "Show the animation-clips tip before exporting",
    )
    .on_hover_text(
        "Reminds you that export writes AnimLists and behaviors, not your .hkx clips. \
         Not shown when animation .hkx files are included in the export.",
    );
    ui.checkbox(
        &mut state.draft.warn_export_merge,
        "Warn before merging into a non-empty folder",
    )
    .on_hover_text("Export soft-merges with what is already there and overwrites matching files.");
}

fn stage_editor(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    row(
        ui,
        "HKX preview",
        "How the preview starts: expanded, or as a slim rail on the side of the stage editor.",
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
            if ui.button("Browse…").clicked() {
                *action = PrefsAction::PickSkeleton;
            }
            let chosen = state.draft.skeleton_hkx.is_some();
            if ui.add_enabled(chosen, egui::Button::new("Clear")).clicked() {
                state.draft.skeleton_hkx = None;
            }
        },
    );
    row(ui, "", "", |ui| match &state.draft.skeleton_hkx {
        Some(path) => path_label(ui, path, std::path::Path::new(path).is_file()),
        None => {
            ui.label(RichText::new("No skeleton selected.").small().weak());
        }
    });
}

fn logs_debug(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    #[cfg(windows)]
    ui.checkbox(&mut state.draft.show_console, "Show console window")
        .on_hover_text("Attaches a console for log output (also available as the --console flag).");
    ui.checkbox(
        &mut state.draft.keep_behavior_xml,
        "Keep decompiled Behavior XML next to generated .hkx",
    )
    .on_hover_text("Writes a readable .xml beside every Behavior .hkx the export generates.");
    if let Some(dir) = Prefs::data_dir() {
        ui.label(RichText::new(dir.display().to_string()).small().weak());
    }
    ui.horizontal(|ui| {
        if ui.button("Open settings folder").clicked() {
            *action = PrefsAction::OpenDataDir;
        }
        if ui.button("Open log file").clicked() {
            *action = PrefsAction::OpenLogFile;
        }
    });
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
