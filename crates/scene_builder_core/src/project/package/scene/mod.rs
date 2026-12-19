pub mod position;
pub mod position_info;
pub mod stage;

use std::collections::{HashMap, HashSet};

use position_info::PositionInfo;
use serde::{Deserialize, Serialize};
use stage::Stage;

use crate::definitions::tags::{contains_tag, normalize_tag, reject_if_reserved, tags_equal};
use crate::definitions::{FurnitureData, NanoID, Node};
use crate::encode_binary::EncodeBinary;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphIssue {
    MissingRoot,
    UnreachableStages,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Scene {
    pub id: NanoID,
    pub name: String,

    pub stages: Vec<Stage>,
    pub root: NanoID,
    pub graph: HashMap<NanoID, Node>,
    pub furniture: FurnitureData,
    pub private: bool,

    #[serde(default)] // addition 2.0
    pub tags: Vec<String>,
    #[serde(default)] // addition 2.0
    pub positions: Vec<PositionInfo>,
    #[serde(default)] // addition 1.1
    pub has_warnings: bool,
}

impl Scene {
    pub fn get_stage(&self, id: &NanoID) -> Option<&Stage> {
        self.stages.iter().find(|it| &it.id == id)
    }

    pub fn get_stage_mut(&mut self, id: &NanoID) -> Option<&mut Stage> {
        self.stages.iter_mut().find(|it| &it.id == id)
    }

    pub fn graph_issue(&self) -> Option<GraphIssue> {
        if !self.stages.iter().any(|s| s.id == self.root) {
            return Some(GraphIssue::MissingRoot);
        }
        let mut visited = HashSet::from([&self.root]);
        let mut queue = vec![&self.root];
        while let Some(id) = queue.pop() {
            let Some(node) = self.graph.get(id) else {
                continue;
            };
            for dest in &node.dest {
                if self.stages.iter().any(|s| &s.id == dest) && visited.insert(dest) {
                    queue.push(dest);
                }
            }
        }
        (visited.len() < self.stages.len()).then_some(GraphIssue::UnreachableStages)
    }

    pub fn refresh_has_warnings(&mut self) {
        self.has_warnings = self.graph_issue().is_some();
    }

    pub fn update_to_latest_version(&mut self, old_version: u8) -> Result<&mut Self, String> {
        for stage in &mut self.stages {
            stage.update_to_latest_version(old_version)?;
        }
        if old_version <= 3 {
            // v4: PositionInfo is stored explicitly on the Scene.
            self.positions = self
                .stages
                .first()
                .ok_or("No stages found in Scene")?
                .positions
                .iter()
                .map(|pos| pos.extract_position_info())
                .collect();
        }
        Ok(self)
    }

    /// Adds a scene tag. Rejects reserved position-tag names and tags already used by a stage in this scene.
    pub fn add_tag(&mut self, tag: &str) -> Result<(), String> {
        reject_if_reserved(tag)?;
        if self.stages.iter().any(|s| contains_tag(&s.tags, tag)) {
            return Err(format!(
                "\"{tag}\" is already used as a stage tag in this scene"
            ));
        }
        if !contains_tag(&self.tags, tag) {
            self.tags.push(tag.to_string());
        }
        Ok(())
    }

    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| !tags_equal(t, tag));
    }

    pub fn promote_universal_stage_tags(&mut self) {
        if self.stages.len() < 2 {
            return;
        }
        let Some(first) = self.stages.first() else {
            return;
        };
        let candidates: Vec<String> = first.tags.clone();
        for tag in candidates {
            let key = normalize_tag(&tag);
            let universal = self
                .stages
                .iter()
                .all(|s| s.tags.iter().any(|t| normalize_tag(t) == key));
            if universal {
                for stage in &mut self.stages {
                    stage.tags.retain(|t| normalize_tag(t) != key);
                }
                if !contains_tag(&self.tags, &tag) {
                    self.tags.push(tag);
                }
            }
        }
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            id: NanoID::new_nanoid(),
            name: Default::default(),
            stages: Default::default(),
            root: Default::default(),
            graph: Default::default(),
            furniture: Default::default(),
            private: Default::default(),
            tags: Default::default(),
            positions: Default::default(),
            has_warnings: false,
        }
    }
}

impl EncodeBinary for Scene {
    fn get_byte_size(&self) -> usize {
        let stages_size: usize = std::mem::size_of::<u64>()
            + self
                .stages
                .iter()
                .map(|s| s.byte_size_with_scene_tags(&self.tags))
                .sum::<usize>();
        self.id.get_byte_size()
            + self.name.get_byte_size()
            + self.positions.get_byte_size()
            + stages_size
            + self.furniture.get_byte_size()
            + self.private.get_byte_size()
            + self.graph.get_byte_size()
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        self.id.write_byte(buf);
        self.name.write_byte(buf);
        self.positions.write_byte(buf);
        // The .slr v4 format stores tags per stage, so scene tags are merged into each stage.
        (self.stages.len() as u64).write_byte(buf);
        for stage in &self.stages {
            stage.write_byte_with_scene_tags(&self.tags, buf);
        }
        self.graph.write_byte(buf);
        self.furniture.write_byte(buf);
        self.private.write_byte(buf);
    }
}
