//! `SceneBuilderApp` integration: opening the preview panel of the stage editor and
//! persisting what the user picks inside it.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui::Context;

use super::loader::start_skeleton_load;
use super::state::{HkxPreview, PreviewState, Shared};
use crate::app::state::SceneBuilderApp;

impl SceneBuilderApp {
    /// Expand the preview panel of the open stage editor, creating the preview on first use.
    /// `tab` is the position the user asked about.
    pub(crate) fn open_hkx_preview(&mut self, ctx: &Context, tab: usize) {
        let Some(viewport) = self.stage_editor_viewport_id else {
            return;
        };
        {
            let mut snap = self.stage_snapshot.lock().unwrap();
            if let Some(bridge) = &self.stage_editor_bridge {
                if let Ok(mut b) = bridge.lock() {
                    snap.update(
                        &b.editor.draft,
                        &b.editor.positions_info,
                        b.editor.active_tab,
                    );
                    b.preview_open = true;
                }
            }
            snap.active_tab = tab;
            snap.version += 1;
        }

        if self.hkx_preview.is_none() {
            let shared = Shared {
                viewport,
                index: self.hkx_index.clone(),
                snapshot: self.stage_snapshot.clone(),
                state: Arc::new(Mutex::new(PreviewState::new())),
            };
            let preferred = self
                .prefs
                .skeleton_hkx
                .as_ref()
                .map(PathBuf::from)
                .filter(|p| p.is_file());
            if let Some(path) = preferred {
                let mut st = shared.state.lock().unwrap();
                start_skeleton_load(&shared, ctx, path, &mut st);
            }
            self.hkx_preview = Some(HkxPreview { shared });
        }
        ctx.request_repaint_of(viewport);
    }

    /// The preview's shared state, for the stage editor window that hosts it.
    pub(crate) fn hkx_preview_shared(&self) -> Option<Shared> {
        self.hkx_preview.as_ref().map(|p| p.shared.clone())
    }

    /// Move the skeleton the user picked inside the preview into the prefs.
    pub(crate) fn poll_hkx_preview(&mut self) {
        let Some(p) = &self.hkx_preview else { return };
        let chosen = p.shared.state.lock().unwrap().chosen_skeleton.take();
        if let Some(path) = chosen {
            self.prefs.skeleton_hkx = Some(path.to_string_lossy().into_owned());
            self.prefs.save();
        }
    }
}
