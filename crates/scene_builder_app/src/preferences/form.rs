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
                    card(ui, "SLATE", true, accent, dark, |ui| {
                        paths(ui, state, &mut action)
                    });
                    card(ui, "Export", true, accent, dark, |ui| export(ui, state));
                    card(ui, "Stage Editor", true, accent, dark, |ui| {
                        stage_editor(ui, state, &mut action)
                    });
                    card(ui, "Custom Tags", false, accent, dark, |ui| {
                        custom_tags(ui, state)
                    });
                    card(ui, "Advanced", false, accent, dark, |ui| {
                        advanced(ui, state, &mut action)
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

/// A checkbox with a muted explanation underneath.
fn option(ui: &mut egui::Ui, value: &mut bool, label: &str, desc: &str) {
    ui.checkbox(value, label);
    ui.indent(label, |ui| {
        ui.label(RichText::new(desc).small().weak());
    });
    ui.add_space(2.0);
}

fn appearance(ui: &mut egui::Ui, state: &mut PrefsEditorState) {
    ui.horizontal(|ui| {
        common::info_label(ui, "Theme", "System follows your OS light/dark setting.");
        egui::ComboBox::from_id_salt("pref_theme")
            .selected_text(state.draft.theme.label())
            .show_ui(ui, |ui| {
                for pref in ThemePref::ALL {
                    ui.selectable_value(&mut state.draft.theme, pref, pref.label());
                }
            });
    });
}

fn paths(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    folder_list(
        ui,
        "SLATE action-log folders",
        "Extra places to look for SLATE / HentaiRim action logs when importing a SLAL pack, \
         besides the pack's own folder. Logs are applied as tag additions and removals to the \
         matching scenes.",
        &mut state.draft.slate_log_dirs,
        action,
    );
}

/// A path; shown in the warning colour when the folder no longer exists.
fn path_label(ui: &mut egui::Ui, dir: &str) {
    let missing = !std::path::Path::new(dir).is_dir();
    let mut text = RichText::new(dir).small();
    if missing {
        text = text.color(colors::STATUS_YELLOW);
    }
    let resp = ui.add(egui::Label::new(text).truncate());
    if missing {
        resp.on_hover_text("This folder was not found");
    } else {
        resp.on_hover_text(dir);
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
            path_label(ui, dir);
        });
    }
    if let Some(i) = remove {
        dirs.remove(i);
    }
}

fn export(ui: &mut egui::Ui, state: &mut PrefsEditorState) {
    ui.label(RichText::new("Export scope").strong());
    ui.radio_value(
        &mut state.draft.export_scope,
        ExportScope::Selected,
        "Only the selected project",
    );
    ui.radio_value(
        &mut state.draft.export_scope,
        ExportScope::All,
        "All projects",
    );
    ui.label(
        RichText::new(
            "Applies when a folder import found several projects (the dropdown in the left \
             panel). Selected exports the open project with your edits; All also exports the \
             others, each as imported from its SLAL files.",
        )
        .small()
        .weak(),
    );
    ui.add_space(6.0);
    option(
        ui,
        &mut state.draft.show_export_clip_tip,
        "Show the animation-clips tip before exporting",
        "Reminds you that export writes AnimLists and behaviors, not your .hkx clips.",
    );
    option(
        ui,
        &mut state.draft.warn_export_merge,
        "Warn before merging into a non-empty folder",
        "Export soft-merges with what is already there and overwrites matching files.",
    );
    option(
        ui,
        &mut state.draft.keep_behavior_xml,
        "Keep decompiled Behavior XML next to generated .hkx",
        "Debug aid: writes a readable .xml beside every Behavior .hkx the export generates.",
    );
}

fn stage_editor(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    option(
        ui,
        &mut state.draft.hkx_preview_open,
        "Open the HKX preview expanded",
        "Otherwise the preview starts as a slim rail on the side of the stage editor.",
    );
    ui.horizontal(|ui| {
        common::info_label(
            ui,
            "Skeleton",
            "Human skeleton.hkx used by the HKX preview. Auto-detect looks for one in the indexed folders.",
        );
        let shown = state.draft.skeleton_hkx.as_deref().unwrap_or("Auto-detect");
        ui.add(egui::Label::new(shown).truncate());
    });
    ui.horizontal(|ui| {
        if ui.button("Browse…").clicked() {
            *action = PrefsAction::PickSkeleton;
        }
        if ui
            .add_enabled(
                state.draft.skeleton_hkx.is_some(),
                egui::Button::new("Clear"),
            )
            .clicked()
        {
            state.draft.skeleton_hkx = None;
        }
    });
}

fn custom_tags(ui: &mut egui::Ui, state: &mut PrefsEditorState) {
    ui.label(
        RichText::new(
            "Tags you added in the stage editor. Remove the ones you no longer want suggested.",
        )
        .small()
        .weak(),
    );
    ui.add_space(4.0);
    tag_list(ui, "Stage tags", &mut state.draft.custom_tags);
    ui.add_space(6.0);
    tag_list(ui, "Position tags", &mut state.draft.custom_position_tags);
}

fn tag_list(ui: &mut egui::Ui, title: &str, tags: &mut Vec<String>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong());
        ui.label(RichText::new(format!("({})", tags.len())).small().weak());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(!tags.is_empty(), egui::Button::new("Clear all").small())
                .clicked()
            {
                tags.clear();
            }
        });
    });
    if tags.is_empty() {
        ui.label(RichText::new("None yet.").small().weak());
        return;
    }
    let mut remove = None;
    ui.horizontal_wrapped(|ui| {
        for (i, tag) in tags.iter().enumerate() {
            if ui
                .small_button(format!("{tag}  \u{2715}"))
                .on_hover_text("Remove from your custom tags")
                .clicked()
            {
                remove = Some(i);
            }
        }
    });
    if let Some(i) = remove {
        tags.remove(i);
    }
}

fn advanced(ui: &mut egui::Ui, state: &mut PrefsEditorState, action: &mut PrefsAction) {
    #[cfg(windows)]
    option(
        ui,
        &mut state.draft.show_console,
        "Show console window",
        "Attaches a console for log output (also available as the --console flag).",
    );
    #[cfg(not(windows))]
    let _ = &state;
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
