use crate::app_prefs::constants;
use scene_builder_core::definitions::{FurnitureData, NanoID};
use scene_builder_core::package::project::scene::position_info::PositionInfo;
use scene_builder_core::package::project::scene::stage::Stage;
use scene_builder_core::package::project::Package;
use std::time::Instant;

#[derive(Clone, PartialEq)]
struct SceneMeta {
    name: String,
    tags: Vec<String>,
    furniture: FurnitureData,
    private: bool,
    positions: Vec<PositionInfo>,
}

/// The fields the top-bar history covers; everything on the canvas (stages, links, root, node
/// positions) belongs to the canvas history instead.
#[derive(Clone, PartialEq)]
struct PackMeta {
    pack_name: String,
    anim_dir_name: String,
    pack_author: String,
    pack_version: String,
    scenes: Vec<(NanoID, SceneMeta)>,
}

impl PackMeta {
    fn of(pack: &Package) -> Self {
        Self {
            pack_name: pack.pack_name.clone(),
            anim_dir_name: pack.anim_dir_name.clone(),
            pack_author: pack.pack_author.clone(),
            pack_version: pack.pack_version.clone(),
            scenes: pack
                .scenes
                .iter()
                .map(|(id, s)| {
                    (
                        id.clone(),
                        SceneMeta {
                            name: s.name.clone(),
                            tags: s.tags.clone(),
                            furniture: s.furniture.clone(),
                            private: s.private,
                            positions: s.positions.clone(),
                        },
                    )
                })
                .collect(),
        }
    }

    fn same_scenes(&self, other: &Self) -> bool {
        self.scenes.len() == other.scenes.len()
            && self.scenes.iter().zip(&other.scenes).all(|(a, b)| a.0 == b.0)
    }

    fn apply(&self, pack: &mut Package) {
        pack.pack_name.clone_from(&self.pack_name);
        pack.anim_dir_name.clone_from(&self.anim_dir_name);
        pack.pack_author.clone_from(&self.pack_author);
        pack.pack_version.clone_from(&self.pack_version);
        for (id, meta) in &self.scenes {
            if let Some(scene) = pack.get_scene_mut(id) {
                scene.name.clone_from(&meta.name);
                scene.tags.clone_from(&meta.tags);
                scene.furniture = meta.furniture.clone();
                scene.private = meta.private;
                scene.positions.clone_from(&meta.positions);
            }
        }
    }
}

enum PackEdit {
    Meta(PackMeta),
    /// A stage Update: the scene's tags and stage content as they were before it.
    StageUpdate {
        scene_id: NanoID,
        tags: Vec<String>,
        stages: Vec<Stage>,
    },
}

impl PackEdit {
    /// Put this state back and return the state it replaced, or `None` when the scene is gone.
    fn apply(self, pack: &mut Package) -> Option<PackEdit> {
        match self {
            PackEdit::Meta(meta) => {
                let replaced = PackMeta::of(pack);
                meta.apply(pack);
                Some(PackEdit::Meta(replaced))
            }
            PackEdit::StageUpdate {
                scene_id,
                tags,
                stages,
            } => {
                let scene = pack.get_scene_mut(&scene_id)?;
                let replaced = PackEdit::StageUpdate {
                    scene_id,
                    tags: std::mem::replace(&mut scene.tags, tags),
                    stages: scene.stages.clone(),
                };
                for stage in stages {
                    if let Some(live) = scene.get_stage_mut(&stage.id) {
                        *live = stage;
                    }
                }
                Some(replaced)
            }
        }
    }
}

/// Undo/redo for the top bar: pack name, AnimDir name, author and version, each scene's name,
/// tags, furniture, private flag and actor info, and stage Updates from the stage editor.
pub(crate) struct PackHistory {
    undo: Vec<PackEdit>,
    redo: Vec<PackEdit>,
    meta: PackMeta,
    last_change: Option<Instant>,
}

impl PackHistory {
    pub(crate) fn new(pack: &Package) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            meta: PackMeta::of(pack),
            last_change: None,
        }
    }

    pub(crate) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub(crate) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Forget all history and take `pack` as the new starting point.
    pub(crate) fn clear(&mut self, pack: &Package) {
        self.undo.clear();
        self.redo.clear();
        self.sync(pack);
    }

    /// Take `pack`'s current fields as the baseline for the next change without recording one.
    pub(crate) fn sync(&mut self, pack: &Package) {
        self.meta = PackMeta::of(pack);
        self.last_change = None;
    }

    /// Call after any edit. Records the covered fields' previous state when they changed;
    /// a burst of rapid edits becomes one step. Adding or deleting scenes is not recorded.
    pub(crate) fn record(&mut self, pack: &Package) {
        let now = PackMeta::of(pack);
        if now == self.meta {
            return;
        }
        if !now.same_scenes(&self.meta) {
            self.sync(pack);
            return;
        }
        let prev = std::mem::replace(&mut self.meta, now);
        let idle = self
            .last_change
            .map_or(true, |t| t.elapsed().as_secs_f64() > constants::UNDO_COALESCE_IDLE_S);
        if idle {
            self.push_undo(PackEdit::Meta(prev));
        }
        self.last_change = Some(Instant::now());
    }

    pub(crate) fn record_stage_update(
        &mut self,
        scene_id: NanoID,
        tags: Vec<String>,
        stages: Vec<Stage>,
        pack: &Package,
    ) {
        self.push_undo(PackEdit::StageUpdate {
            scene_id,
            tags,
            stages,
        });
        self.sync(pack);
    }

    pub(crate) fn undo(&mut self, pack: &mut Package) -> bool {
        while let Some(edit) = self.undo.pop() {
            if let Some(replaced) = edit.apply(pack) {
                self.redo.push(replaced);
                self.sync(pack);
                return true;
            }
        }
        false
    }

    pub(crate) fn redo(&mut self, pack: &mut Package) -> bool {
        while let Some(edit) = self.redo.pop() {
            if let Some(replaced) = edit.apply(pack) {
                self.undo.push(replaced);
                self.sync(pack);
                return true;
            }
        }
        false
    }

    fn push_undo(&mut self, edit: PackEdit) {
        self.undo.push(edit);
        self.redo.clear();
        if self.undo.len() > constants::PACK_UNDO_DEPTH {
            self.undo.remove(0);
        }
    }
}
