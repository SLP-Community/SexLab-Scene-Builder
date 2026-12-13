use serde::{Deserialize, Serialize};

use super::position::Position;
use super::Scene;
use crate::definitions::{
    tags::{contains_tag, reject_if_reserved, tags_equal},
    NanoID,
};
use crate::encode_binary::EncodeBinary;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Stage {
    pub id: NanoID,
    pub name: String,

    pub positions: Vec<Position>,
    pub tags: Vec<String>,
    pub extra: Extra,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct Extra {
    pub fixed_len: f32,
    pub nav_text: String,
    /// SLAL sound category (Squishing / Sucking / SexMix / none / NoSound). Project JSON only.
    #[serde(default)]
    pub sound: String,
}

impl Stage {
    pub fn new(parent_scene: &Scene) -> Self {
        let stage = parent_scene.stages.last();
        // "Stage N": one past the highest existing auto-numbered name, so numbers only ever
        // go up in order of addition (deleting a stage never causes a duplicate).
        let next = parent_scene
            .stages
            .iter()
            .filter_map(|s| {
                s.name
                    .strip_prefix("Stage ")
                    .and_then(|r| r.trim().parse::<u32>().ok())
            })
            .max()
            .unwrap_or(0)
            + 1;
        Self {
            id: NanoID::new_nanoid(),
            name: format!("Stage {next}"),
            positions: stage.map_or_else(
                || {
                    // Empty scene has no actors yet; first stage still needs one slot.
                    let n = parent_scene.positions.len().max(1);
                    vec![Position::new(None); n]
                },
                |s| s.positions.iter().map(|p| Position::new(Some(p))).collect(),
            ),
            // Stage tags are the theme(s) of *this* stage, not the scene — a new stage
            // starts out carrying forward the previous stage's tags (consistent with how
            // positions/sound are carried forward below), never the scene's own tags.
            tags: stage.map_or_else(Vec::new, |s| s.tags.clone()),
            extra: stage.map_or_else(Extra::default, |s| Extra {
                fixed_len: 0.0,
                nav_text: String::new(),
                sound: s.extra.sound.clone(),
            }),
        }
    }

    pub fn import_offset(&mut self, yaml_obj: &serde_yaml::Sequence) -> Result<(), String> {
        let list: Vec<_> = yaml_obj
            .iter()
            .map_while(|obj| {
                obj.as_mapping().and_then(|mapping| {
                    mapping
                        .get(&"transform".into())
                        .and_then(|obj| obj.as_mapping())
                })
            })
            .collect();
        if list.len() != self.positions.len() {
            return Err(format!(
                "Invalid position length, got {} but expected {}",
                list.len(),
                self.positions.len(),
            ));
        }
        for (i, pos_obj) in list.iter().enumerate() {
            self.positions[i].import_offset(*pos_obj)?;
        }

        Ok(())
    }

    pub fn update_to_latest_version(&mut self, old_version: u8) -> Result<(), String> {
        for pos in &mut self.positions {
            pos.update_to_latest_version(old_version)?;
        }
        Ok(())
    }

    /// Add a stage tag. Reserved position-tag names and tags already used by the parent
    /// scene are rejected.
    pub fn add_tag(&mut self, parent_scene: &Scene, tag: &str) -> Result<(), String> {
        reject_if_reserved(tag)?;
        if contains_tag(&parent_scene.tags, tag) {
            return Err(format!("\"{tag}\" is already used as a scene tag"));
        }
        if !contains_tag(&self.tags, tag) {
            self.tags.push(tag.to_string());
        }
        Ok(())
    }

    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| !tags_equal(t, tag));
    }
}

impl Stage {
    /// Merged, normalized (whitespace-stripped, lowercased, deduplicated) tags written to
    /// `.slr` for this stage: `scene_tags` followed by `self.tags`.
    pub(crate) fn merged_binary_tags(&self, scene_tags: &[String]) -> Vec<String> {
        let mut out = Vec::with_capacity(scene_tags.len() + self.tags.len());
        for tag in scene_tags.iter().chain(self.tags.iter()) {
            let norm: String = tag
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .to_lowercase();
            if !norm.is_empty() && !out.contains(&norm) {
                out.push(norm);
            }
        }
        out
    }

    pub(crate) fn byte_size_with_scene_tags(&self, scene_tags: &[String]) -> usize {
        self.id.get_byte_size()
            + self.positions.get_byte_size()
            + self.extra.fixed_len.get_byte_size()
            + self.extra.nav_text.get_byte_size()
            + self.merged_binary_tags(scene_tags).get_byte_size()
    }

    pub(crate) fn write_byte_with_scene_tags(&self, scene_tags: &[String], buf: &mut Vec<u8>) {
        self.id.write_byte(buf);
        self.positions.write_byte(buf);
        self.extra.fixed_len.write_byte(buf);
        self.extra.nav_text.write_byte(buf);
        self.merged_binary_tags(scene_tags).write_byte(buf);
    }
}

impl EncodeBinary for Stage {
    fn get_byte_size(&self) -> usize {
        self.byte_size_with_scene_tags(&[])
    }

    fn write_byte(&self, buf: &mut Vec<u8>) {
        self.write_byte_with_scene_tags(&[], buf);
    }
}

/// Remove the `_a<number>` animation-slot token (case-insensitive) from an HKX stem,
/// keeping everything else, including the stage suffix:
/// `sth_sthmore_A2_S5` -> `sth_sthmore_S5`, `x_y_a3` -> `x_y`.
/// Uses the last such token; names without one (or where the token would be the very
/// start of the name) are returned unchanged.
pub fn strip_anim_tag(stem: &str) -> String {
    let b = stem.as_bytes();
    for i in (1..b.len()).rev() {
        if b[i] != b'_' || !matches!(b.get(i + 1), Some(b'a') | Some(b'A')) {
            continue;
        }
        let digits = b[i + 2..].iter().take_while(|c| c.is_ascii_digit()).count();
        let end = i + 2 + digits;
        if digits > 0 && (end == b.len() || b[end] == b'_') {
            return format!("{}{}", &stem[..i], &stem[end..]);
        }
    }
    stem.to_string()
}

/// Display name derived from an HKX/event file name: extension dropped, `_a<N>` removed.
pub fn name_from_hkx(event: &str) -> String {
    let raw = event.trim();
    let stem = match raw.len().checked_sub(4) {
        Some(i) if raw.is_char_boundary(i) && raw[i..].eq_ignore_ascii_case(".hkx") => &raw[..i],
        _ => raw,
    };
    strip_anim_tag(stem)
}

impl Stage {
    /// Name derived from the first position's first HKX/event file ("" when there is none).
    pub fn name_from_first_hkx(&self) -> String {
        self.positions
            .first()
            .and_then(|p| p.event.first())
            .map(|e| name_from_hkx(e))
            .unwrap_or_default()
    }
}
