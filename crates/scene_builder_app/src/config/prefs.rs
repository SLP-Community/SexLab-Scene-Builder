use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::constants;
use crate::theme::mode::ThemePref;
use crate::theme::sizing;

/// Which projects an export writes when a folder import found several (the left-panel dropdown).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ExportScope {
    #[default]
    Selected,
    All,
    AllUnified,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: ThemePref,
    pub left_panel_width: f32,
    pub right_panel_width: f32,
    pub bottom_panel_height: f32,
    pub left_panel_collapsed: bool,
    pub bottom_panel_collapsed: bool,
    pub right_panel_collapsed: bool,
    pub window_width: f32,
    pub window_height: f32,
    pub window_x: Option<f32>,
    pub window_y: Option<f32>,
    pub window_maximized: bool,
    pub hide_export_clip_tip: bool,
    pub hide_export_merge_warn: bool,
    pub export_scope: ExportScope,
    pub include_hkx: bool,
    pub include_slsb_json: bool,
    pub show_console: bool,
    pub keep_behavior_xml: bool,
    pub slate_log_dirs: Vec<String>,
    #[serde(alias = "fix_tags_on_import")]
    pub enforce_official_tags: bool,
    pub apply_slate_tags: bool,
    #[serde(alias = "expand_slate_tags")]
    pub improve_action_tags: bool,
    /// Human `skeleton.hkx` used by the HKX animation preview (None = auto-detect / ask).
    pub skeleton_hkx: Option<String>,
    /// Whether the HKX preview panel of the stage editor is expanded (collapsed by default).
    pub hkx_preview_open: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemePref::System,
            left_panel_width: sizing::DEFAULT_LEFT_PANEL_W,
            right_panel_width: sizing::DEFAULT_RIGHT_PANEL_W,
            bottom_panel_height: sizing::BOTTOM_PANEL_H,
            left_panel_collapsed: false,
            bottom_panel_collapsed: false,
            right_panel_collapsed: false,
            window_width: sizing::MAIN_WINDOW_W,
            window_height: sizing::MAIN_WINDOW_H,
            window_x: None,
            window_y: None,
            window_maximized: false,
            hide_export_clip_tip: false,
            hide_export_merge_warn: false,
            export_scope: ExportScope::Selected,
            include_hkx: false,
            include_slsb_json: false,
            show_console: false,
            keep_behavior_xml: false,
            slate_log_dirs: Vec::new(),
            enforce_official_tags: true,
            apply_slate_tags: true,
            improve_action_tags: true,
            skeleton_hkx: None,
            hkx_preview_open: false,
        }
    }
}

impl Prefs {
    /// Folder holding the prefs file and the log.
    pub fn data_dir() -> Option<PathBuf> {
        dirs::data_local_dir().map(|d| d.join(constants::LOCAL_DIR_NAME))
    }

    fn path() -> Option<PathBuf> {
        Self::data_dir().map(|d| d.join("prefs.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    /// Delete the saved prefs file and return fresh defaults.
    pub fn purge() -> Self {
        if let Some(path) = Self::path() {
            let _ = fs::remove_file(path);
        }
        Self::default()
    }

    pub fn save(&self) {
        let Some(path) = Self::path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, text);
        }
    }

    /// Apply the persisted window geometry (size, position, maximized state)
    /// to a viewport builder, clamped to the minimum window size.
    pub fn apply_viewport(&self, mut viewport: egui::ViewportBuilder) -> egui::ViewportBuilder {
        let w = self.window_width.max(sizing::MAIN_WINDOW_MIN_W);
        let h = self.window_height.max(sizing::MAIN_WINDOW_MIN_H);
        viewport = viewport
            .with_inner_size([w, h])
            .with_min_inner_size([sizing::MAIN_WINDOW_MIN_W, sizing::MAIN_WINDOW_MIN_H])
            .with_maximized(self.window_maximized);
        if let (Some(x), Some(y)) = (self.window_x, self.window_y) {
            viewport = viewport.with_position([x, y]);
        }
        viewport
    }

    /// Copy current OS window geometry into prefs. Returns true if anything changed.
    pub fn capture_viewport(&mut self, ctx: &egui::Context) -> bool {
        let vp = ctx.input(|i| i.viewport().clone());
        if vp.minimized == Some(true) {
            return false;
        }
        let mut changed = false;
        let maximized = vp.maximized.unwrap_or(false);
        if maximized != self.window_maximized {
            self.window_maximized = maximized;
            changed = true;
        }
        if maximized {
            return changed;
        }
        if let Some(inner) = vp.inner_rect {
            let w = inner.width().round();
            let h = inner.height().round();
            if w >= sizing::MAIN_WINDOW_MIN_W && h >= sizing::MAIN_WINDOW_MIN_H {
                if (w - self.window_width).abs() > 1.0 || (h - self.window_height).abs() > 1.0 {
                    self.window_width = w;
                    self.window_height = h;
                    changed = true;
                }
            }
        }
        if let Some(outer) = vp.outer_rect {
            let x = outer.min.x.round();
            let y = outer.min.y.round();
            let pos_changed = self.window_x.map(|px| (px - x).abs() > 1.0).unwrap_or(true)
                || self.window_y.map(|py| (py - y).abs() > 1.0).unwrap_or(true);
            if pos_changed {
                self.window_x = Some(x);
                self.window_y = Some(y);
                changed = true;
            }
        }
        changed
    }
}
