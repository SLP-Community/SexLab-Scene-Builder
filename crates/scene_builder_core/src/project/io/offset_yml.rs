use std::fs;
use std::io::BufReader;
use std::path::PathBuf;

use super::super::package::Package;

impl Package {
    /// Import position offsets from a YAML file.
    pub fn import_offset_from_path(&mut self, path: PathBuf) -> Result<(), String> {
        let file = fs::File::open(&path).map_err(|e| e.to_string())?;
        let offsetfile: serde_yaml::Mapping =
            serde_yaml::from_reader(BufReader::new(file)).map_err(|e| e.to_string())?;

        for (scene_id_v, stages_v) in offsetfile {
            if !stages_v.is_mapping() {
                continue;
            }
            let scene_id = scene_id_v
                .as_str()
                .ok_or("Not a valid offset file, expected string for scene id".to_string())?
                .to_string();
            if let Some(scene) = self.get_scene_mut(&crate::definitions::NanoID(scene_id.clone())) {
                scene.import_offset(
                    stages_v
                        .as_mapping()
                        .ok_or(format!("Expected mapping in scene {}", scene_id))?,
                )?;
            }
        }
        Ok(())
    }
}
