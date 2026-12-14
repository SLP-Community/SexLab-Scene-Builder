//! Preferences window state: the editable draft and what the window asks the app to do.

use crate::config::prefs::{ExportScope, Prefs};
use crate::theme::mode::ThemePref;

/// The settings the window edits. Deliberately a subset of [`Prefs`]: window geometry and panel
/// sizes keep changing in the main window while this one is open, so applying copies only these.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PrefsDraft {
    pub theme: ThemePref,
    pub show_console: bool,
    pub keep_behavior_xml: bool,
    pub export_scope: ExportScope,
    pub show_export_clip_tip: bool,
    pub warn_export_merge: bool,
    pub hkx_preview_open: bool,
    pub skeleton_hkx: Option<String>,
    pub slate_log_dirs: Vec<String>,
    pub custom_tags: Vec<String>,
    pub custom_position_tags: Vec<String>,
}

impl PrefsDraft {
    pub fn from_prefs(p: &Prefs) -> Self {
        Self {
            theme: p.theme,
            show_console: p.show_console,
            keep_behavior_xml: p.keep_behavior_xml,
            export_scope: p.export_scope,
            show_export_clip_tip: !p.hide_export_clip_tip,
            warn_export_merge: !p.hide_export_merge_warn,
            hkx_preview_open: p.hkx_preview_open,
            skeleton_hkx: p.skeleton_hkx.clone(),
            slate_log_dirs: p.slate_log_dirs.clone(),
            custom_tags: p.custom_tags.clone(),
            custom_position_tags: p.custom_position_tags.clone(),
        }
    }

    /// Copy the draft's settings into `p`, leaving everything else (window, panels) alone.
    pub fn apply_to(&self, p: &mut Prefs) {
        p.theme = self.theme;
        p.show_console = self.show_console;
        p.keep_behavior_xml = self.keep_behavior_xml;
        p.export_scope = self.export_scope;
        p.hide_export_clip_tip = !self.show_export_clip_tip;
        p.hide_export_merge_warn = !self.warn_export_merge;
        p.hkx_preview_open = self.hkx_preview_open;
        p.skeleton_hkx = self.skeleton_hkx.clone();
        p.slate_log_dirs = self.slate_log_dirs.clone();
        p.custom_tags = self.custom_tags.clone();
        p.custom_position_tags = self.custom_position_tags.clone();
    }
}

impl PrefsDraft {
    pub fn add_slate_dir(&mut self, dir: String) {
        if !self.slate_log_dirs.contains(&dir) {
            self.slate_log_dirs.push(dir);
        }
    }
}

/// What the Preferences window asks the main window to do. Carried out by the app, which owns the prefs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PrefsAction {
    None,
    /// Save the draft and keep the window open.
    Apply,
    /// Save the draft and close.
    ApplyAndClose,
    /// Close without saving the draft.
    Cancel,
    /// Delete the saved prefs, restore every default and close.
    ResetAll,
    PickSkeleton,
    PickSlateDir,
    OpenDataDir,
    OpenLogFile,
}

#[derive(Clone)]
pub(crate) struct PrefsEditorState {
    /// The settings as last applied; the draft is "dirty" when it differs.
    original: PrefsDraft,
    pub draft: PrefsDraft,
    /// "Apply your changes before closing?" prompt is showing.
    pub confirm_close: bool,
    /// "Reset all settings?" prompt is showing.
    pub confirm_reset: bool,
}

impl PrefsEditorState {
    pub fn new(prefs: &Prefs) -> Self {
        let draft = PrefsDraft::from_prefs(prefs);
        Self {
            original: draft.clone(),
            draft,
            confirm_close: false,
            confirm_reset: false,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.draft != self.original
    }

    pub fn mark_applied(&mut self) {
        self.original = self.draft.clone();
    }
}
