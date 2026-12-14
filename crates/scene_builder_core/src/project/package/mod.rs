//! The `Package` model: a project made of scenes (see [`scene`]), each made of stages and positions.

pub mod scene;

use std::fs;
use std::io::{BufReader, BufWriter};
use std::path::PathBuf;

use indexmap::IndexMap;
use scene::Scene;
use scene::stage::Stage;
use serde::{Deserialize, Serialize};

use super::constants::VERSION;
use crate::definitions::NanoID;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Package {
    #[serde(default)]
    pub version: u8,
    #[serde(skip)]
    pub pack_path: PathBuf,

    pub pack_name: String,
    pub pack_author: String,
    #[serde(default)]
    pub pack_version: String,
    /// FNIS folder and file name for the pack. Separate from the display name, and imports lock it.
    #[serde(default)]
    pub anim_dir_name: String,
    pub prefix_hash: NanoID,
    /// Lowercase `.hkx` stem -> folder relative to the pack's animation folder.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub hkx_dirs: IndexMap<String, String>,
    pub scenes: IndexMap<NanoID, Scene>,
}

impl Package {
    pub fn new() -> Self {
        Self {
            version: VERSION,
            pack_path: Default::default(),
            pack_name: Default::default(),
            pack_author: Default::default(),
            pack_version: Default::default(),
            anim_dir_name: Default::default(),
            prefix_hash: NanoID::new_prefix(),
            hkx_dirs: IndexMap::new(),
            scenes: IndexMap::new(),
        }
    }

    pub fn from_file(file: std::fs::File) -> Result<Package, String> {
        serde_json::from_reader(BufReader::new(file))
            .map_err(|e| e.to_string())
            .and_then(|mut package: Package| {
                if package.version < VERSION {
                    package.update_to_latest_version()?;
                }
                log::info!("Loaded project {}", package.pack_name);
                Ok(package)
            })
    }

    pub(crate) fn update_to_latest_version(&mut self) -> Result<(), String> {
        for (_, scene) in &mut self.scenes {
            if let Err(e) = scene.update_to_latest_version(self.version) {
                return Err(format!("Failed to update scene {}: {}", scene.id.0, e));
            }
        }
        self.version = VERSION;
        Ok(())
    }

    pub fn reset(&mut self) -> &Self {
        *self = Self::new();
        self
    }

    pub fn save_scene(&mut self, scene: Scene) -> &Scene {
        let id = scene.id.clone();
        log::info!("Saving or inserting Scene: {} / {}", id.0, scene.name);
        self.scenes.insert(id.clone(), scene);
        self.scenes.get(&id).unwrap()
    }

    pub fn discard_scene(&mut self, id: &NanoID) -> Option<Scene> {
        self.scenes.shift_remove(id).map(|s| {
            log::info!("Deleting Scene: {} / {}", id.0, s.name);
            s
        })
    }

    pub fn get_scene(&self, id: &NanoID) -> Option<&Scene> {
        self.scenes.get(id)
    }

    pub fn get_scene_mut(&mut self, id: &NanoID) -> Option<&mut Scene> {
        self.scenes.get_mut(id)
    }

    /// Find a stage by id across every scene in the package.
    pub fn get_stage(&self, id: &NanoID) -> Option<&Stage> {
        self.scenes.values().find_map(|scene| scene.get_stage(id))
    }

    pub fn load_from_path(path: PathBuf) -> Result<Package, String> {
        let mut pack = Package::from_file(fs::File::open(&path).map_err(|e| e.to_string())?)?;
        pack.pack_path = path;
        Ok(pack)
    }

    pub fn write(&mut self, path: PathBuf) -> Result<(), String> {
        let file = fs::File::create(&path).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(BufWriter::new(file), self).map_err(|e| e.to_string())?;
        self.pack_path = path;
        log::info!("Saved project {}", self.pack_name);
        Ok(())
    }

    /// The AnimDirName used for paths. Falls back to `pack_name` for never-imported packs.
    pub fn fnis_mod_name(&self) -> String {
        let anim_dir = self.anim_dir_name.trim();
        if !anim_dir.is_empty() {
            return anim_dir.to_string();
        }
        let trimmed = self.pack_name.trim();
        if trimmed.is_empty() {
            self.prefix_hash.0.clone()
        } else {
            trimmed.to_string()
        }
    }

    /// Display name for the pack's JSON `"name"` field. Can differ from the AnimDirName.
    pub fn display_pack_name(&self) -> String {
        let trimmed = self.pack_name.trim();
        if trimmed.is_empty() {
            self.fnis_mod_name()
        } else {
            trimmed.to_string()
        }
    }

    /// AnimList file reference for `stem`, without the extension.
    pub fn hkx_path(&self, stem: &str) -> String {
        match self.hkx_dirs.get(&stem.to_ascii_lowercase()) {
            Some(dir) => format!("{dir}\\{stem}"),
            None => stem.to_string(),
        }
    }

    /// `.slr` stem: `PackName` or `PackName_Version`.
    pub fn slr_file_stem(&self) -> String {
        let base = self.fnis_mod_name();
        let ver = super::io::export::sanitize_slr_version(&self.pack_version);
        if ver.is_empty() {
            base
        } else {
            format!("{base}_{ver}")
        }
    }

    /// Returns names of scenes that have branching (non-linear) stage graphs.
    pub fn branching_scene_names(&self) -> Vec<String> {
        self.scenes
            .values()
            .filter(|scene| scene.graph.values().any(|node| node.dest.len() > 1))
            .map(|scene| {
                if scene.name.is_empty() {
                    scene.id.0.clone()
                } else {
                    scene.name.clone()
                }
            })
            .collect()
    }
}

impl Default for Package {
    fn default() -> Self {
        Self::new()
    }
}
