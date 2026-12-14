use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use egui::{Context, ViewportBuilder, ViewportCommand, ViewportId};

use super::form;
use super::state::{PrefsAction, PrefsDraft, PrefsEditorState};
use crate::app::state::SceneBuilderApp;
use crate::theme::sizing;
use crate::widgets::toasts::ToastKind;

/// Shared state between the main viewport and the Preferences child viewport.
pub(crate) struct PrefsBridge {
    pub editor: PrefsEditorState,
    pub pending_action: Option<PrefsAction>,
}

impl SceneBuilderApp {
    pub(crate) fn open_preferences(&mut self) {
        // One child window at a time (the stage editor is modal too).
        if self.prefs_bridge.is_some() || self.stage_editor_bridge.is_some() {
            return;
        }
        self.prefs_viewport_id = Some(ViewportId::from_hash_of("preferences"));
        self.prefs_close_signal = Some(Arc::new(AtomicBool::new(false)));
        self.prefs_bridge = Some(Arc::new(Mutex::new(PrefsBridge {
            editor: PrefsEditorState::new(&self.prefs),
            pending_action: None,
        })));
    }

    /// Register the child viewport's render callback (called every frame from the main viewport).
    pub(crate) fn maybe_render_preferences_viewport(&mut self, ctx: &Context) {
        let Some(vp_id) = self.prefs_viewport_id else {
            return;
        };

        // A close signalled last frame has already been sent; clean up now.
        if self
            .prefs_close_signal
            .as_ref()
            .is_some_and(|s| s.load(Ordering::Relaxed))
        {
            self.prefs_viewport_id = None;
            self.prefs_bridge = None;
            self.prefs_close_signal = None;
            return;
        }

        let Some(bridge) = self.prefs_bridge.clone() else {
            return;
        };
        let Some(close_signal) = self.prefs_close_signal.clone() else {
            return;
        };
        let size = sizing::preferences_window_size();
        ctx.show_viewport_deferred(
            vp_id,
            ViewportBuilder::default()
                .with_title("Preferences")
                .with_inner_size(size)
                .with_min_inner_size(size)
                .with_max_inner_size(size)
                .with_resizable(false)
                .with_maximize_button(false)
                .with_always_on_top(),
            move |ui, _class| {
                let ctx = ui.ctx().clone();
                if close_signal.load(Ordering::Relaxed) {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    return;
                }
                let mut b = bridge.lock().unwrap();
                // User pressed X on the OS window.
                if ctx.input(|i| i.viewport().close_requested()) {
                    if b.editor.is_dirty() {
                        ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                        b.editor.confirm_close = true;
                    } else {
                        b.pending_action = Some(PrefsAction::Cancel);
                        ctx.request_repaint_of(ViewportId::ROOT);
                    }
                    return;
                }
                let prompt_was_open = b.editor.confirm_close || b.editor.confirm_reset;
                egui::CentralPanel::default().show(ui, |ui| {
                    let PrefsBridge {
                        editor,
                        pending_action,
                    } = &mut *b;
                    let action = form::prefs_form(ui, editor);
                    if !editor.confirm_close && !editor.confirm_reset {
                        if action == PrefsAction::Cancel && editor.is_dirty() {
                            editor.confirm_close = true;
                        } else if action != PrefsAction::None {
                            *pending_action = Some(action);
                        }
                    }
                });
                if b.editor.confirm_close {
                    unsaved_prompt(&ctx, &mut b, prompt_was_open);
                } else if b.editor.confirm_reset {
                    reset_prompt(&ctx, &mut b, prompt_was_open);
                }
                // Actions are carried out by the main window, which sleeps until woken.
                if b.pending_action.is_some() {
                    ctx.request_repaint_of(ViewportId::ROOT);
                }
            },
        );
    }

    /// Polls the bridge for actions from the child viewport's callback. Called from the main
    /// update, after `maybe_render_preferences_viewport`.
    pub(crate) fn poll_preferences_actions(&mut self, ctx: &Context) {
        let Some(bridge) = self.prefs_bridge.clone() else {
            return;
        };
        let mut b = bridge.lock().unwrap();
        let Some(action) = b.pending_action.take() else {
            return;
        };
        match action {
            PrefsAction::None => {}
            PrefsAction::Apply => {
                let draft = b.editor.draft.clone();
                self.apply_prefs_draft(ctx, &draft);
                b.editor.mark_applied();
            }
            PrefsAction::ApplyAndClose => {
                let draft = b.editor.draft.clone();
                self.apply_prefs_draft(ctx, &draft);
                self.close_preferences();
            }
            PrefsAction::Cancel => self.close_preferences(),
            PrefsAction::ResetAll => {
                self.close_preferences();
                self.reset_settings(ctx);
            }
            PrefsAction::PickSkeleton => self.spawn_skeleton_dialog(ctx),
            PrefsAction::PickSlateDir => self.spawn_slate_dir_dialog(ctx),
            PrefsAction::OpenDataDir => {
                if let Some(dir) = crate::config::prefs::Prefs::data_dir() {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = open::that(dir);
                }
            }
            PrefsAction::OpenLogFile => {
                if let Some(path) = crate::log_file_path().filter(|p| p.is_file()) {
                    let _ = open::that(path);
                } else {
                    self.toasts.push(
                        ctx,
                        ToastKind::Warning,
                        "No log file yet",
                        "Nothing has been logged to disk so far.",
                    );
                }
            }
        }
        drop(b);
        if let Some(vp) = self.prefs_viewport_id {
            ctx.request_repaint_of(vp);
        }
    }

    /// Copy the draft into the live prefs, apply what needs applying now, and save.
    fn apply_prefs_draft(&mut self, ctx: &Context, draft: &PrefsDraft) {
        let theme_changed = self.prefs.theme != draft.theme;
        #[cfg(windows)]
        let console_changed = self.prefs.show_console != draft.show_console;
        draft.apply_to(&mut self.prefs);
        if theme_changed {
            self.prefs.theme.apply_theme(ctx);
        }
        #[cfg(windows)]
        if console_changed {
            if self.prefs.show_console {
                let _ = crate::app::console_win::show();
                log::info!("Console enabled");
            } else {
                crate::app::console_win::hide();
            }
        }
        scene_builder_core::behavior_gen::set_keep_behavior_xml(self.prefs.keep_behavior_xml);
        self.prefs.save();
        self.status = "Preferences saved".into();
        self.status_bar_dismissed = false;
    }

    /// After a close is signalled, wakes the window (to close itself) and the main window (to clean up).
    /// Otherwise both sleep until the mouse moves over them.
    pub(crate) fn wake_closing_preferences(&self, ctx: &Context) {
        let closing = self
            .prefs_close_signal
            .as_ref()
            .is_some_and(|s| s.load(Ordering::Relaxed));
        if !closing {
            return;
        }
        if let Some(vp) = self.prefs_viewport_id {
            ctx.request_repaint_of(vp);
        }
        ctx.request_repaint();
    }

    /// Signal the child viewport to close.
    pub(crate) fn close_preferences(&mut self) {
        if let Some(sig) = &self.prefs_close_signal {
            sig.store(true, Ordering::Relaxed);
        }
        // Cleanup happens in maybe_render_preferences_viewport on the next frame.
    }

    /// Folder picker for a SLATE log folder; the result comes back as `DialogResult::PickSlateDir`.
    pub(crate) fn spawn_slate_dir_dialog(&self, ctx: &Context) {
        let tx = self.dialog_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title("Choose SLATE log folder")
                .pick_folder();
            let _ = match path {
                Some(p) => tx.send(crate::app::state::DialogResult::PickSlateDir(p)),
                None => tx.send(crate::app::state::DialogResult::Cancelled),
            };
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }

    /// A file picker for the skeleton; the result comes back as `DialogResult::PickSkeleton`.
    pub(crate) fn spawn_skeleton_dialog(&self, ctx: &Context) {
        let tx = self.dialog_tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title("Choose skeleton.hkx")
                .add_filter("Havok skeleton", &["hkx"])
                .pick_file();
            let _ = match path {
                Some(p) => tx.send(crate::app::state::DialogResult::PickSkeleton(p)),
                None => tx.send(crate::app::state::DialogResult::Cancelled),
            };
            ctx.request_repaint_of(ViewportId::ROOT);
        });
    }
}

fn unsaved_prompt(ctx: &Context, b: &mut PrefsBridge, dismissable_with_esc: bool) {
    egui::Window::new("Pending changes")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label("Apply your changes before closing?");
            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    b.editor.confirm_close = false;
                    b.pending_action = Some(PrefsAction::ApplyAndClose);
                }
                if ui.button("Discard").clicked() {
                    b.editor.confirm_close = false;
                    b.pending_action = Some(PrefsAction::Cancel);
                }
                if ui.button("Keep editing").clicked() {
                    b.editor.confirm_close = false;
                }
            });
        });
    if dismissable_with_esc && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        b.editor.confirm_close = false;
    }
}

fn reset_prompt(ctx: &Context, b: &mut PrefsBridge, dismissable_with_esc: bool) {
    egui::Window::new("Reset all settings")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(
                "Delete saved preferences and restore defaults? This resets theme, panel \
                 and window sizes and hidden tips. Your project files are not touched.",
            );
            ui.horizontal(|ui| {
                if ui
                    .button(egui::RichText::new("Reset").color(crate::theme::colors::BTN_DANGER))
                    .clicked()
                {
                    b.editor.confirm_reset = false;
                    b.pending_action = Some(PrefsAction::ResetAll);
                }
                if ui.button("Cancel").clicked() {
                    b.editor.confirm_reset = false;
                }
            });
        });
    if dismissable_with_esc && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        b.editor.confirm_reset = false;
    }
}
