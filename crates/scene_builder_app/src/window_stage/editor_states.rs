use crate::app_prefs::constants;
use crate::ui_element::tag_card::TagCardState;
use scene_builder_core::definitions::NanoID;
use scene_builder_core::package::project::scene::position::Position;
use scene_builder_core::package::project::scene::position_info::PositionInfo;
use scene_builder_core::package::project::scene::stage::Stage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageEditorAction {
    None,
    /// Commit the draft into the project; the editor stays open.
    Update,
    /// Commit the draft, then close the editor (from the pending-changes prompt).
    UpdateAndClose,
    Cancel,
    PickHkx {
        tab: usize,
        event_idx: usize,
    },
    PreviewHkx {
        tab: usize,
    },
    /// Edit another stage of the scene in this window (`index` into [`StageEditorState::stage_list`]).
    SwitchStage {
        index: usize,
    },
}

#[derive(Debug, Clone)]
pub struct StageEditorState {
    pub scene_id: NanoID,
    pub draft: Stage,
    pub positions_info: Vec<PositionInfo>,
    pub active_tab: usize,
    pub error: Option<String>,
    pub tag_state: TagCardState,
    pub scene_tags: Vec<String>, // Snapshot of scene's tags, taken when the editor is opened.
    pub custom_tags_changed: bool,
    pub custom_pos_tags_changed: bool,
    pub position_tag_states: Vec<TagCardState>, // Per-position tag card UI state.
    pub is_branch_target: bool,
    pub stage_list: Vec<(NanoID, String)>, // Every stage of the scene (id, name), for the stage switcher.
    pub confirm_close: bool,
    baseline: Stage, // Draft as opened or last updated; pending changes means differing from this.
    initial_name: String, // Name when the editor opened (fallback when nav text is cleared).
    undo_stack: Vec<Stage>, // Local undo/redo for this stage editor session
    redo_stack: Vec<Stage>,
    last_change_time: f64,
}

impl StageEditorState {
    /// What the stage will be called when nav text is empty (shown as the muted hint).
    pub fn fallback_name(&self) -> String {
        let hkx = self.draft.name_from_first_hkx();
        if hkx.is_empty() {
            self.initial_name.clone()
        } else {
            hkx
        }
    }

    /// Name and nav text are one thing: the stage is named after its nav text. Only while
    /// the nav text is empty does the name fall back to the imported HKX (or the original
    /// name). Anything the user typed always wins; HKX imports never override it.
    pub fn sync_auto_name(&mut self) {
        let nav = self.draft.extra.nav_text.trim();
        let name = if nav.is_empty() {
            self.fallback_name()
        } else {
            nav.to_string()
        };
        if self.draft.name != name {
            self.draft.name = name;
        }
    }

    pub fn new(
        scene_id: NanoID,
        stage: Stage,
        positions_info: Vec<PositionInfo>,
        scene_tags: Vec<String>,
        is_branch_target: bool,
        stage_list: Vec<(NanoID, String)>,
    ) -> Self {
        let n = stage.positions.len().max(positions_info.len()).max(1);
        let mut infos = positions_info;
        while infos.len() < n {
            infos.push(PositionInfo::default());
        }
        infos.truncate(n);
        let mut draft = stage;
        while draft.positions.len() < n {
            draft.positions.push(Position::new(None));
        }
        draft.positions.truncate(n);

        // Only a real auto name is worth falling back to; a name that was just the nav text isn't.
        let initial_name = if draft.extra.nav_text.trim().is_empty() {
            draft.name.clone()
        } else {
            "Stage".to_string()
        };
        let baseline = draft.clone();
        let mut state = Self {
            scene_id,
            draft,
            positions_info: infos,
            active_tab: 0,
            error: None,
            tag_state: TagCardState::default(),
            scene_tags,
            custom_tags_changed: false,
            custom_pos_tags_changed: false,
            position_tag_states: vec![TagCardState::default(); n],
            is_branch_target,
            stage_list,
            initial_name,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_change_time: 0.0,
            confirm_close: false,
            baseline,
        };
        state.sync_auto_name();
        state.baseline = state.draft.clone();
        state
    }

    pub(crate) fn is_dirty(&self) -> bool {
        self.draft != self.baseline
    }

    /// The draft was committed into the project as `committed` (which may differ from the
    /// draft where the project normalises it): it becomes the new baseline and this editor's
    /// undo history starts over.
    pub(crate) fn mark_updated(&mut self, committed: Stage, scene_tags: Vec<String>) {
        self.draft = committed.clone();
        self.baseline = committed;
        self.scene_tags = scene_tags;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_change_time = 0.0;
        self.error = None;
        if let Some(entry) = self.stage_list.iter_mut().find(|(id, _)| *id == self.draft.id) {
            entry.1 = self.draft.name.clone();
        }
    }

    pub(crate) fn sync_lengths(&mut self) {
        let n = self
            .draft
            .positions
            .len()
            .max(self.positions_info.len())
            .max(1);
        while self.draft.positions.len() < n {
            self.draft.positions.push(Position::new(None));
        }
        while self.positions_info.len() < n {
            self.positions_info.push(PositionInfo::default());
        }
        self.draft.positions.truncate(n);
        self.positions_info.truncate(n);
        if self.active_tab >= n {
            self.active_tab = n.saturating_sub(1);
        }
    }

    pub(crate) fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub(crate) fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub(crate) fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.draft.clone());
            self.draft = prev;
            self.sync_lengths();
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.draft.clone());
            self.draft = next;
            self.sync_lengths();
        }
    }

    /// Reset the draft to blank defaults: stage-level data (nav text, fixed length, tags, SLAL
    /// sound) and every position (events, offsets, anim object, stripping, tags, SLAL fields)
    /// are cleared. The number of positions and the scene-level actor info are kept. Nothing is
    /// committed until Update, and the change is undoable.
    pub(crate) fn clean_stage(&mut self) {
        // Make sure the form's change tracking records this as its own undo step instead of
        // coalescing it into whatever was being typed just before.
        self.last_change_time = f64::NEG_INFINITY;
        self.draft.extra = Default::default();
        self.draft.tags.clear();
        for pos in &mut self.draft.positions {
            *pos = Position::new(None);
        }
        self.tag_state = TagCardState::default();
        self.position_tag_states = vec![TagCardState::default(); self.draft.positions.len()];
        self.error = None;
    }

    pub(crate) fn record_change_if_idle(&mut self, prev: Stage, now: f64) {
        if now - self.last_change_time > constants::UNDO_COALESCE_IDLE_S {
            self.undo_stack.push(prev);
            if self.undo_stack.len() > constants::LOCAL_UNDO_DEPTH {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
        }
        self.last_change_time = now;
    }
}
