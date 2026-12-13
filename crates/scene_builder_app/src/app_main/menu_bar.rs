use super::app_base::{PendingAction, SceneBuilderApp};
use crate::app_prefs::constants;
use crate::ui_base::theme::ThemePref;
use egui::{Button, Context};
use scene_builder_core::package::ExportKind;

impl SceneBuilderApp {
    pub(crate) fn menu_bar(&mut self, ui: &mut egui::Ui, ctx: &Context) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.add(Button::new("New").shortcut_text("Ctrl+N")).clicked() {
                    self.request_if_clean(PendingAction::New);
                    ui.close();
                }
                if ui
                    .add(Button::new("Open…").shortcut_text("Ctrl+O"))
                    .clicked()
                {
                    self.request_if_clean(PendingAction::Open);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.can_save(),
                        Button::new("Save").shortcut_text("Ctrl+S"),
                    )
                    .clicked()
                {
                    self.save_project(ctx, false);
                    ui.close();
                }
                if ui
                    .add(Button::new("Save As…").shortcut_text("Ctrl+Shift+S"))
                    .clicked()
                {
                    self.save_project(ctx, true);
                    ui.close();
                }
                ui.separator();
                if ui.button("Import SLAL…").clicked() {
                    self.request_if_clean(PendingAction::ImportSLAL);
                    ui.close();
                }
                if ui.button("Import Offset…").clicked() {
                    self.spawn_offset_dialog();
                    ui.close();
                }
                ui.separator();
                if ui.button("Export SLSB…").clicked() {
                    self.request_export(ExportKind::SLSB);
                    ui.close();
                }
                if ui.button("Export SLAL…").clicked() {
                    self.request_export(ExportKind::SLAL);
                    ui.close();
                }
                if ui
                    .add(Button::new("Export Both…").shortcut_text("Ctrl+B"))
                    .clicked()
                {
                    self.request_export(ExportKind::Both);
                    ui.close();
                }
                ui.separator();
                if ui.button("Quit").clicked() {
                    if self.dirty {
                        self.pending_after_confirm = Some(PendingAction::Quit);
                        self.show_close_confirm = true;
                    } else {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    ui.close();
                }
            });
            ui.menu_button("Tools", |ui| {
                if ui.button("Enrich FNIS…").clicked() {
                    self.spawn_enrich_fnis();
                    ui.close();
                }
            });
            ui.menu_button("View", |ui| {
                ui.menu_button("Theme", |ui| {
                    for (label, pref) in [
                        ("System", ThemePref::System),
                        ("Light", ThemePref::Light),
                        ("Dark", ThemePref::Dark),
                    ] {
                        if ui
                            .selectable_label(self.prefs.theme == pref, label)
                            .clicked()
                        {
                            self.prefs.theme = pref;
                            pref.apply_theme(ctx);
                            self.prefs.save();
                            ui.close();
                        }
                    }
                });
                ui.separator();
                if ui
                    .button("Reset settings…")
                    .on_hover_text("Delete saved preferences, panel sizes and window size")
                    .clicked()
                {
                    self.show_reset_confirm = true;
                    ui.close();
                }
                #[cfg(windows)]
                {
                    let mut show = self.prefs.show_console;
                    if ui
                        .checkbox(&mut show, "Show console")
                        .on_hover_text("Attach a console window for log output (also: --console)")
                        .changed()
                    {
                        self.prefs.show_console = show;
                        self.prefs.save();
                        if show {
                            let _ = super::console_win::show();
                            log::info!("Console enabled");
                        } else {
                            super::console_win::hide();
                        }
                    }
                }
            });
            ui.menu_button("Help", |ui| {
                if ui.button("Wiki").clicked() {
                    let _ = open::that(constants::WIKI_URL);
                    ui.close();
                }
                if ui.button("About").clicked() {
                    self.show_about = true;
                    ui.close();
                }
                ui.separator();
                if ui.button("Discord").clicked() {
                    let _ = open::that(constants::DISCORD_URL);
                    ui.close();
                }
                if ui.button("Patreon").clicked() {
                    let _ = open::that(constants::PATREON_URL);
                    ui.close();
                }
                if ui.button("Ko-Fi (Scrab)").clicked() {
                    let _ = open::that(constants::KOFI_URL);
                    ui.close();
                }
                if ui.button("Ko-Fi (Miss Corruption)").clicked() {
                    let _ = open::that(constants::KOFI_MISS_URL);
                    ui.close();
                }
            });
        });
    }
}
