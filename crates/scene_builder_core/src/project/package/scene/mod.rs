pub mod position;
pub mod position_info;
pub mod stage;

use log::warn;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::definitions::{
    tags::{contains_tag, normalize_tag, reject_if_reserved, tags_equal},
    FurnitureData, NanoID, Node,
};
use crate::encode_binary::EncodeBinary;
use position_info::PositionInfo;
use stage::Stage;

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

    pub fn import_offset(&mut self, yaml_obj: &serde_yaml::Mapping) -> Result<(), String> {
        let self_id = self.id.0.clone();
        for (scene_id_v, scene_obj) in yaml_obj {
            let scene_id = scene_id_v
                .as_str()
                .ok_or(format!("Expected Stage id for Scene {}", self.id.0))?
                .to_string();
            let stage = self.get_stage_mut(&NanoID(scene_id.clone()));
            if stage.is_none() {
                warn!("Scene {} has no stage with id {}", self.id.0, scene_id);
                continue;
            }
            stage
                .unwrap()
                .import_offset(scene_obj.as_sequence().ok_or(format!(
                    "Expecting sequence in scene {} for stage {}",
                    self_id, scene_id
                ))?)?;
        }
        Ok(())
    }

    pub fn update_to_latest_version(&mut self, old_version: u8) -> Result<&mut Self, String> {
        for stage in &mut self.stages {
            stage.update_to_latest_version(old_version)?;
        }
        if old_version <= 3 {
            // Addition 2.0 (v4): PositionInfo are explicitly stored in Scene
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

    /// Add a scene tag. Reserved position-tag names and tags already used by a stage in
    /// this scene are rejected.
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
        // The .slr v4 binary format stores tags per-stage (there is no scene-level tags field),
        // so merge scene.tags into every stage's serialized tag list.
        (self.stages.len() as u64).write_byte(buf);
        for stage in &self.stages {
            stage.write_byte_with_scene_tags(&self.tags, buf);
        }
        self.graph.write_byte(buf);
        self.furniture.write_byte(buf);
        self.private.write_byte(buf);
    }
}
