//! Preview window state: the actors of the stage, the skeleton, playback and camera.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::window_stage::hkx_preview::{decode::clip::Clip, pose::Skeleton};
use scene_builder_core::behavior_gen::hkx_index::HkxIndex;

use super::snapshot::StageSnapshot;
use super::view::{camera::Camera, fit::Fit};

pub(crate) enum ActorState {
    /// The position has no hkx chosen yet.
    Empty,
    /// Named, but no file with that name is known. See [`HkxIndex`].
    Missing,
    Loading,
    Failed(String),
    Ready(Box<Clip>),
}

/// One actor (position) of the stage.
pub(crate) struct Actor {
    pub event: String,
    pub path: Option<PathBuf>,
    pub state: ActorState,
}

pub(crate) enum SkelPhase {
    Loading,
    /// No skeleton chosen yet; the user has to pick one.
    Need,
    Failed(String),
    Ready(Skeleton),
}

pub(crate) struct PreviewState {
    pub skel: SkelPhase,
    pub(super) skel_gen: u64,
    pub actors: Vec<Actor>,
    /// Decoded clips of recently shown actors, so hovering back and forth over the
    /// dropdown's suggestions does not re-read and re-decode the same files.
    pub(super) cache: Vec<Actor>,
    pub active: usize,
    pub playing: bool,
    pub looping: bool,
    pub time: f32,
    pub cam: Camera,
    /// Camera framing, with the number of drawn actors it was computed for.
    pub fit: Option<(usize, Fit)>,
    /// Skeleton picked by the user; the main window moves it into the prefs.
    pub chosen_skeleton: Option<PathBuf>,
    pub(super) seen_snapshot: u64,
    pub(super) seen_index: u64,
}

impl PreviewState {
    pub(super) fn new() -> Self {
        Self {
            skel: SkelPhase::Need,
            skel_gen: 0,
            actors: Vec::new(),
            cache: Vec::new(),
            active: 0,
            playing: true,
            looping: true,
            time: 0.0,
            cam: Camera::default(),
            fit: None,
            chosen_skeleton: None,
            // Force a first sync.
            seen_snapshot: u64::MAX,
            seen_index: u64::MAX,
        }
    }

    /// Length of the timeline: the active animation, else the longest loaded one.
    pub fn duration(&self) -> f32 {
        let of = |a: &Actor| match &a.state {
            ActorState::Ready(c) => Some(c.duration),
            _ => None,
        };
        self.actors
            .get(self.active)
            .and_then(of)
            .or_else(|| {
                self.actors
                    .iter()
                    .filter_map(of)
                    .fold(None, |m: Option<f32>, d| Some(m.map_or(d, |m| m.max(d))))
            })
            .unwrap_or(0.0)
    }
}

/// Everything the preview panel and its background threads share.
#[derive(Clone)]
pub(crate) struct Shared {
    /// The stage editor window that hosts the preview (woken by background threads).
    pub(super) viewport: egui::ViewportId,
    pub(super) index: HkxIndex,
    pub(super) snapshot: Arc<Mutex<StageSnapshot>>,
    pub(super) state: Arc<Mutex<PreviewState>>,
}

pub(crate) struct HkxPreview {
    pub(super) shared: Shared,
}
