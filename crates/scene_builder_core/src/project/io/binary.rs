use std::fs;
use std::io::Write;
use std::mem::size_of;
use std::path::Path;

use super::super::constants::SLR_REGISTRY_DIR;
use super::super::package::Package;
use crate::encode_binary::EncodeBinary;

impl Package {
    /// Write the `.slr` binary registry file.
    pub fn write_binary_file(&self, root_dir: &Path) -> Result<(), std::io::Error> {
        let target_dir = root_dir.join(SLR_REGISTRY_DIR);
        let project_name = format!("{}.slr", self.slr_file_stem());
        let mut buf: Vec<u8> = Vec::new();
        buf.reserve(self.get_byte_size());
        log::info!(
            "Writing binary file for project {} with size {} at {}",
            project_name,
            buf.capacity(),
            target_dir.to_str().unwrap_or("Unknown path")
        );
        self.write_byte(&mut buf);
        fs::create_dir_all(&target_dir)?;
        fs::File::create(target_dir.join(project_name))?.write_all(&buf)?;
        Ok(())
    }
}

impl EncodeBinary for Package {
    fn get_byte_size(&self) -> usize {
        self.version.get_byte_size()
            + self.pack_name.get_byte_size()
            + self.pack_author.get_byte_size()
            + self.prefix_hash.get_byte_size()
            + self
                .scenes
                .iter()
                .filter(|(_, scene)| !scene.has_warnings && !scene.stages.is_empty())
                .fold(size_of::<u64>(), |acc, (_, scene)| {
                    acc + scene.get_byte_size()
                })
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        self.version.write_byte(buf);
        self.pack_name.write_byte(buf);
        self.pack_author.write_byte(buf);
        self.prefix_hash.write_byte(buf);
        let valid_scenes: Vec<_> = self
            .scenes
            .values()
            .filter(|scene| !scene.has_warnings && !scene.stages.is_empty())
            .collect();
        (valid_scenes.len() as u64).write_byte(buf);
        for scene in valid_scenes {
            scene.write_byte(buf);
        }
    }
}
