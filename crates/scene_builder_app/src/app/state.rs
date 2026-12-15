use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, mpsc};

use scene_builder_core::behavior_gen::hkx::index::HkxIndex;
use scene_builder_core::definitions::{NanoID, racekeys};
use scene_builder_core::project::ExportKind;
use scene_builder_core::project::package::Package;

use super::history::PackHistory;
use crate::config::constants;
use crate::config::prefs::Prefs;
use crate::graph::structs::GraphView;
use crate::preferences::viewport::PrefsBridge;
use crate::stage_editor::preview::snapshot::StageSnapshot;
use crate::stage_editor::preview::state::HkxPreview;
use crate::stage_editor::state::StageEditorState;
use crate::stage_editor::viewport::StageEditorBridge;
use crate::theme::sizing;
use crate::widgets::progress_track::{JobEvent, JobUi};
use crate::widgets::tag_card::TagCardState;
use crate::widgets::toasts::Toasts;

pub(crate) enum DialogResult {
    Open(PathBuf),
    OpenSLALPath(PathBuf),
    SaveAs(PathBuf),
    ExportDir {
        path: PathBuf,
        kind: ExportKind,
    },
    EnrichFNIS(Vec<PathBuf>),
    PickSkeleton(PathBuf),
    PickSlateDir(PathBuf),
    PickPositionHkx {
        tab: usize,
        event_idx: usize,
        path: PathBuf,
    },
    Cancelled,
}

pub(crate) enum PendingAction {
    New,
    Open,
    ImportSLAL,
    Quit,
}

pub(crate) enum ExportConfirm {
    // Pandora clip tip
    Tip {
        kind: ExportKind,
        dont_show: bool,
    },
    // Merge overwrite warning
    Merge {
        path: PathBuf,
        kind: ExportKind,
        dont_show: bool,
    },
}

pub struct SceneBuilderApp {
    pub(crate) package: Package,
    pub(crate) dirty: bool,
    saved: Package, // Package as last saved/loaded; dirty means the content differs from it.
    pub(crate) history: PackHistory, // Top-bar undo/redo; the canvas has its own in each `GraphView`.
    pub(crate) selected_scene: Option<NanoID>,
    pub(crate) selected_stage: Option<NanoID>,
    pub(crate) prefs: Prefs,
    /// Custom tags created this session; not persisted.
    pub(crate) custom_tags: Vec<String>,
    pub(crate) custom_position_tags: Vec<String>,
    /// Window-size auto-collapse state (not persisted): whether the window was small last frame, and whether
    /// auto-collapse (not the user) closed the panel.
    pub(crate) left_small: bool,
    pub(crate) right_small: bool,
    pub(crate) bottom_small: bool,
    pub(crate) left_auto_collapsed: bool,
    /// Last width each side panel was drawn at while open; a collapse animation starts from it.
    pub(crate) left_last_w: f32,
    pub(crate) right_last_w: f32,
    /// Last height the bottom panel was drawn at while open (collapse animation starts from it).
    pub(crate) bottom_last_h: f32,
    pub(crate) right_auto_collapsed: bool,
    pub(crate) bottom_auto_collapsed: bool,
    pub(crate) graph_views: HashMap<NanoID, GraphView>,
    pub(crate) stage_editor: Option<StageEditorState>,
    pub(crate) stage_editor_viewport_id: Option<egui::ViewportId>,
    pub(crate) stage_editor_bridge: Option<Arc<Mutex<StageEditorBridge>>>,
    pub(crate) stage_editor_close_signal: Option<Arc<AtomicBool>>,
    pub(crate) prefs_viewport_id: Option<egui::ViewportId>,
    pub(crate) prefs_bridge: Option<Arc<Mutex<PrefsBridge>>>,
    pub(crate) prefs_close_signal: Option<Arc<AtomicBool>>,
    pub(crate) hkx_preview: Option<HkxPreview>,
    /// Where animation .hkx files can be found by name (feeds the preview).
    pub(crate) hkx_index: HkxIndex,
    /// What the stage editor currently contains, for the preview to follow.
    pub(crate) stage_snapshot: Arc<Mutex<StageSnapshot>>,
    pub(crate) job: JobUi,
    pub(crate) job_rx: Receiver<JobEvent>,
    pub(crate) job_tx: Sender<JobEvent>,
    pub(crate) dialog_rx: Receiver<DialogResult>,
    pub(crate) dialog_tx: Sender<DialogResult>,
    pub(crate) show_close_confirm: bool,
    pub(crate) show_about: bool,
    pub(crate) pending_after_confirm: Option<PendingAction>,
    pub(crate) status: String,
    pub(crate) clone_to: Option<NanoID>,
    pub(crate) clone_to_search: String,
    pub(crate) scene_search: String,
    /// "Clone to…" target project: index into `slal_candidates`, or `None` = current project.
    pub(crate) clone_to_pack: Option<usize>,
    /// Target project's package once loaded (scenes listed as clone targets).
    pub(crate) clone_to_loaded: Option<(usize, scene_builder_core::project::package::Package)>,
    /// In-flight background load of the target project.
    pub(crate) clone_to_loading: Option<(
        usize,
        std::sync::mpsc::Receiver<Result<scene_builder_core::project::package::Package, String>>,
    )>,
    pub(crate) confirm_clear_canvas: bool,
    pub(crate) confirm_discard: bool,
    pub(crate) confirm_delete_scene: Option<NanoID>,
    pub(crate) confirm_delete_position: Option<(NanoID, usize)>,
    pub(crate) export_confirm: Option<ExportConfirm>,
    pub(crate) tag_tree_state: TagCardState,
    pub(crate) race_keys: Vec<String>,
    pub(crate) toasts: Toasts,
    pub(crate) status_bar_dismissed: bool,
    /// Other SLAL packs found in a folder import.
    pub(crate) slal_candidates: Vec<(PathBuf, String)>,
    /// Index into `slal_candidates` of the currently loaded pack.
    pub(crate) slal_candidate_idx: usize,
}

impl SceneBuilderApp {
    pub const APP_NAME: &'static str = constants::APP_TITLE;

    pub(crate) fn graph_view<'a>(
        views: &'a mut HashMap<NanoID, GraphView>,
        id: &NanoID,
    ) -> &'a mut GraphView {
        views.entry(id.clone()).or_insert_with(GraphView::default)
    }

    pub fn new(prefs: Prefs) -> Self {
        let (job_tx, job_rx) = mpsc::channel();
        let (dialog_tx, dialog_rx) = mpsc::channel();
        let package = Package::new();
        scene_builder_core::behavior_gen::set_keep_behavior_xml(prefs.keep_behavior_xml);
        Self {
            saved: package.clone(),
            history: PackHistory::new(&package),
            package,
            dirty: false,
            selected_scene: None,
            selected_stage: None,
            prefs,
            custom_tags: Vec::new(),
            custom_position_tags: Vec::new(),
            left_small: false,
            right_small: false,
            bottom_small: false,
            left_auto_collapsed: false,
            left_last_w: sizing::DEFAULT_LEFT_PANEL_W,
            right_last_w: sizing::DEFAULT_RIGHT_PANEL_W,
            bottom_last_h: sizing::BOTTOM_PANEL_H,
            right_auto_collapsed: false,
            bottom_auto_collapsed: false,
            graph_views: HashMap::new(),
            stage_editor: None,
            stage_editor_viewport_id: None,
            stage_editor_bridge: None,
            stage_editor_close_signal: None,
            prefs_viewport_id: None,
            prefs_bridge: None,
            prefs_close_signal: None,
            hkx_preview: None,
            hkx_index: HkxIndex::new(),
            stage_snapshot: Arc::new(Mutex::new(StageSnapshot::default())),
            job: JobUi::default(),
            job_rx,
            job_tx,
            dialog_rx,
            dialog_tx,
            show_close_confirm: false,
            show_about: false,
            pending_after_confirm: None,
            status: String::new(),
            clone_to: None,
            clone_to_search: String::new(),
            scene_search: String::new(),
            clone_to_pack: None,
            clone_to_loaded: None,
            clone_to_loading: None,
            confirm_clear_canvas: false,
            confirm_discard: false,
            confirm_delete_scene: None,
            confirm_delete_position: None,
            export_confirm: None,
            tag_tree_state: TagCardState::default(),
            race_keys: racekeys::get_race_keys_sorted(),
            toasts: Toasts::default(),
            status_bar_dismissed: false,
            slal_candidates: Vec::new(),
            slal_candidate_idx: 0,
        }
    }

    /// Extra inputs for a SLAL import, from the saved preferences.
    pub(crate) fn slal_import_options(
        &self,
    ) -> scene_builder_core::project::slal::import::SlalImportOptions {
        scene_builder_core::project::slal::import::SlalImportOptions {
            extra_slate_dirs: self.prefs.slate_log_dirs.iter().map(PathBuf::from).collect(),
            enforce_official_tags: self.prefs.enforce_official_tags,
            apply_slate: self.prefs.apply_slate_tags,
            improve_action_tags: self.prefs.improve_action_tags,
        }
    }

    pub(crate) fn set_bottom_panel_collapsed(&mut self, collapsed: bool) {
        if set_collapse_state(
            &mut self.bottom_auto_collapsed,
            &mut self.prefs.bottom_panel_collapsed,
            collapsed,
        ) {
            self.prefs.save();
        }
    }

    pub(crate) fn set_left_panel_collapsed(&mut self, collapsed: bool) {
        if set_collapse_state(
            &mut self.left_auto_collapsed,
            &mut self.prefs.left_panel_collapsed,
            collapsed,
        ) {
            self.prefs.save();
        }
    }

    pub(crate) fn set_right_panel_collapsed(&mut self, collapsed: bool) {
        if set_collapse_state(
            &mut self.right_auto_collapsed,
            &mut self.prefs.right_panel_collapsed,
            collapsed,
        ) {
            self.prefs.save();
        }
    }

    pub(crate) fn window_title(&self) -> String {
        let name = if self.package.pack_name.is_empty() {
            "Untitled"
        } else {
            self.package.pack_name.as_str()
        };
        if self.dirty {
            format!("* {} - {}", name, Self::APP_NAME)
        } else if self.package.pack_name.is_empty() && self.package.pack_path.as_os_str().is_empty()
        {
            Self::APP_NAME.to_string()
        } else {
            format!("{} - {}", name, Self::APP_NAME)
        }
    }

    pub(crate) fn mark_dirty(&mut self) {
        self.history.record(&self.package);
        self.dirty = self.package != self.saved;
        self.status_bar_dismissed = false;
    }

    pub(crate) fn mark_clean(&mut self) {
        self.saved = self.package.clone();
        self.dirty = false;
    }

    pub(crate) fn can_save(&self) -> bool {
        self.dirty || self.package.pack_path.as_os_str().is_empty()
    }

    /// Clears the top-bar history and every scene's canvas undo/redo.
    pub(crate) fn reset_edit_history(&mut self) {
        self.history.clear(&self.package);
        for view in self.graph_views.values_mut() {
            view.undo_stack.clear();
            view.redo_stack.clear();
        }
    }

    /// Discards every unsaved change, restoring the project to its last saved, opened or created state.
    pub(crate) fn discard_changes(&mut self) {
        self.close_stage_editor();
        self.package = self.saved.clone();
        self.reset_edit_history();
        self.dirty = false;
        if self
            .selected_scene
            .as_ref()
            .is_some_and(|id| self.package.get_scene(id).is_none())
        {
            match self.package.scenes.keys().next().cloned() {
                Some(id) => self.select_scene(id),
                None => {
                    self.selected_scene = None;
                    self.selected_stage = None;
                }
            }
        }
        self.status = "Changes discarded".into();
        self.status_bar_dismissed = false;
    }

    pub(crate) fn request_if_clean(&mut self, action: PendingAction) {
        if self.dirty {
            self.pending_after_confirm = Some(action);
            self.show_close_confirm = true;
        } else {
            self.run_pending(action);
        }
    }

    pub(crate) fn run_pending(&mut self, action: PendingAction) {
        match action {
            PendingAction::New => {
                self.close_stage_editor();
                self.package = Package::new();
                self.mark_clean();
                self.reset_edit_history();
                self.selected_scene = None;
                self.selected_stage = None;
                self.status = "New project".into();
                self.slal_candidates.clear();
                self.slal_candidate_idx = 0;
            }
            PendingAction::Open => self.spawn_open_dialog(),
            PendingAction::ImportSLAL => self.spawn_slal_import_dialog(),
            PendingAction::Quit => {}
        }
    }
}

impl SceneBuilderApp {
    /// Collapses side or bottom panels when the window is too small, and restores them when it grows back.
    pub(crate) fn auto_collapse_panels(&mut self, screen: egui::Vec2) {
        let left_small = screen.x < sizing::left_collapse_below();
        Self::track_auto_collapse(
            left_small,
            &mut self.left_small,
            &mut self.prefs.left_panel_collapsed,
            &mut self.left_auto_collapsed,
        );
        // The right panel's threshold depends on how much room the left panel currently takes.
        let left_w = if self.prefs.left_panel_collapsed {
            sizing::RAIL_THICKNESS
        } else {
            sizing::left_sidebar_range(screen.x.max(sizing::SCREEN_W_FALLBACK))
                .clamp(self.prefs.left_panel_width)
        };
        let right_small = screen.x < sizing::right_collapse_below(left_w);
        Self::track_auto_collapse(
            right_small,
            &mut self.right_small,
            &mut self.prefs.right_panel_collapsed,
            &mut self.right_auto_collapsed,
        );
        let bottom_small = screen.y < sizing::AUTO_COLLAPSE_BOTTOM_H;
        Self::track_auto_collapse(
            bottom_small,
            &mut self.bottom_small,
            &mut self.prefs.bottom_panel_collapsed,
            &mut self.bottom_auto_collapsed,
        );
    }

    fn track_auto_collapse(small: bool, was_small: &mut bool, pref: &mut bool, auto: &mut bool) {
        if small != *was_small {
            *was_small = small;
            if small && !*pref {
                *pref = true;
                *auto = true;
            } else if !small && *auto {
                *pref = false;
                *auto = false;
            }
        }
    }
}

/// Clear the auto-collapse flag and apply a manual collapse state; true when the state changed.
fn set_collapse_state(auto: &mut bool, pref: &mut bool, collapsed: bool) -> bool {
    *auto = false;
    if *pref != collapsed {
        *pref = collapsed;
        true
    } else {
        false
    }
}

impl SceneBuilderApp {
    /// Delete the saved prefs file and reset every setting, panel size and window size to defaults.
    pub(crate) fn reset_settings(&mut self, ctx: &egui::Context) {
        #[cfg(windows)]
        if self.prefs.show_console {
            super::console_win::hide();
        }
        self.prefs = Prefs::purge();
        self.prefs.theme.apply_theme(ctx);
        scene_builder_core::behavior_gen::set_keep_behavior_xml(self.prefs.keep_behavior_xml);
        // Forget egui's remembered panel widths so the default widths apply again.
        ctx.memory_mut(|m| m.data.clear());
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            sizing::MAIN_WINDOW_W,
            sizing::MAIN_WINDOW_H,
        )));
        self.left_small = false;
        self.right_small = false;
        self.bottom_small = false;
        self.left_auto_collapsed = false;
        self.right_auto_collapsed = false;
        self.bottom_auto_collapsed = false;
        self.toasts.push(
            ctx,
            crate::widgets::toasts::ToastKind::Success,
            "Settings reset",
            "Saved preferences were deleted and defaults restored.",
        );
    }
}
