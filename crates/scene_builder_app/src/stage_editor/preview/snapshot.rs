//! What the stage editor tells the preview about the stage being edited.

use scene_builder_core::project::package::scene::position_info::PositionInfo;
use scene_builder_core::project::package::scene::stage::Stage;

/// The stage being edited, as far as the preview cares.
#[derive(Clone, Default)]
pub(crate) struct StageSnapshot {
    /// `events[position][event slot]`; slot 0 is the animation, more are a sequence.
    pub events: Vec<Vec<String>>,
    /// Actor scale of each position.
    pub scales: Vec<f32>,
    pub active_tab: usize,
    /// A suggestion hovered in a position's HKX dropdown, previewed in place of its field.
    pub hover: Option<(usize, usize, String)>,
    pub version: u64,
}

impl StageSnapshot {
    /// Returns true if anything the preview shows has changed.
    pub fn update(&mut self, stage: &Stage, infos: &[PositionInfo], active_tab: usize) -> bool {
        let events: Vec<Vec<String>> = stage.positions.iter().map(|p| p.event.clone()).collect();
        let mut changed = false;
        if events != self.events {
            self.events = events;
            changed = true;
        }
        let scales: Vec<f32> = infos.iter().map(|i| i.scale).collect();
        if scales != self.scales {
            self.scales = scales;
            changed = true;
        }
        if active_tab != self.active_tab {
            self.active_tab = active_tab;
            changed = true;
        }
        if changed {
            self.version += 1;
        }
        changed
    }

    /// Returns true if the hovered suggestion changed.
    pub fn set_hover(&mut self, hover: Option<(usize, usize, String)>) -> bool {
        if hover == self.hover {
            return false;
        }
        self.hover = hover;
        self.version += 1;
        true
    }
}
