//! Preview window state: the actors of the stage, the skeleton, playback and camera.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use scene_builder_core::behavior_gen::hkx::index::HkxIndex;

use super::snapshot::StageSnapshot;
use super::view::camera::Camera;
use super::view::fit::Fit;
use crate::stage_editor::preview::hkx::decode::clip::Clip;
use crate::stage_editor::preview::hkx::pose::Skeleton;

pub(crate) enum ActorState {
    /// Named, but no file with that name is known. See [`HkxIndex`].
    Missing,
    Loading,
    Failed(String),
    Ready(Box<Clip>),
}

/// One animation file of an actor.
pub(crate) struct Part {
    pub event: String,
    pub path: Option<PathBuf>,
    pub state: ActorState,
}

/// One actor (position) of the stage. A position can chain several events; the game
/// plays them back to back as one animation, so the actor is a sequence of parts.
/// No parts at all means the position has no `.hkx` yet.
#[derive(Default)]
pub(crate) struct Actor {
    pub parts: Vec<Part>,
}

impl Actor {
    /// `(event, clip)` of every part that is ready and fits a skeleton of `bones` bones,
    /// in playing order. Everything else is skipped when playing.
    pub fn playable(&self, bones: usize) -> Vec<(&str, &Clip)> {
        self.parts
            .iter()
            .filter_map(|p| match &p.state {
                ActorState::Ready(c) if c.fits(bones) => Some((p.event.as_str(), &**c)),
                _ => None,
            })
            .collect()
    }

    /// Length of the whole sequence, if any part is playable.
    pub fn duration(&self, bones: usize) -> Option<f32> {
        let parts = self.playable(bones);
        if parts.is_empty() {
            None
        } else {
            Some(parts.iter().map(|(_, c)| c.duration).sum())
        }
    }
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
    pub(super) cache: Vec<Part>,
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

    /// Bone count of the loaded skeleton (unbounded while there is none).
    pub fn bones(&self) -> usize {
        match &self.skel {
            SkelPhase::Ready(s) => s.names.len(),
            _ => usize::MAX,
        }
    }

    /// Length of the timeline: the active position's whole sequence, else the longest loaded one.
    pub fn duration(&self) -> f32 {
        let bones = self.bones();
        let of = |a: &Actor| a.duration(bones);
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
