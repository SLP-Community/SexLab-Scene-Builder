//! Scene/Stage Tag editor types and state.

use std::sync::LazyLock;

use scene_builder_core::definitions::tags::{TagCategory, all_official_tags};

use crate::theme::colors;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagGroup {
    // For scene or stage
    Pose,
    Context,
    Foreplay,
    Stimulation,
    Penetration,
    Custom,
    // For position
    InterMutual,
    InterActive,
    InterPassive,
    PosCustom,
}

impl TagGroup {
    pub fn rank(self) -> u8 {
        match self {
            TagGroup::Pose => 0,
            TagGroup::Context => 1,
            TagGroup::Foreplay => 2,
            TagGroup::Stimulation => 3,
            TagGroup::Penetration => 4,
            TagGroup::Custom => 5,
            TagGroup::InterMutual => 6,
            TagGroup::InterActive => 7,
            TagGroup::InterPassive => 8,
            TagGroup::PosCustom => 9,
        }
    }

    /// Display label for this group.
    pub fn label(self) -> &'static str {
        match self {
            TagGroup::Pose => "Pose",
            TagGroup::Context => "Context",
            TagGroup::Foreplay => "Foreplay",
            TagGroup::Stimulation => "Stimulation",
            TagGroup::Penetration => "Penetration",
            TagGroup::Custom => "Custom",
            TagGroup::InterMutual => "InterMutual",
            TagGroup::InterActive => "InterActive",
            TagGroup::InterPassive => "InterPassive",
            TagGroup::PosCustom => "Custom",
        }
    }

    /// Solid accent color used for chip border / selected fill / group heading.
    pub fn accent(self, dark: bool) -> egui::Color32 {
        let c = colors::palette(dark).tag_group;
        match self {
            TagGroup::Pose => c.tag_pose.accent,
            TagGroup::Context => c.tag_context.accent,
            TagGroup::Foreplay => c.tag_foreplay.accent,
            TagGroup::Stimulation => c.tag_stimulation.accent,
            TagGroup::Penetration => c.tag_penetration.accent,
            TagGroup::Custom => c.tag_custom.accent,
            TagGroup::InterMutual => c.inter_mutual.accent,
            TagGroup::InterActive => c.inter_active.accent,
            TagGroup::InterPassive => c.inter_passive.accent,
            TagGroup::PosCustom => c.pos_tag_custom.accent,
        }
    }

    /// Pale fill color used for an applied tag chip's background.
    pub fn wash(self, dark: bool) -> egui::Color32 {
        let c = colors::palette(dark).tag_group;
        match self {
            TagGroup::Pose => c.tag_pose.wash,
            TagGroup::Context => c.tag_context.wash,
            TagGroup::Foreplay => c.tag_foreplay.wash,
            TagGroup::Stimulation => c.tag_stimulation.wash,
            TagGroup::Penetration => c.tag_penetration.wash,
            TagGroup::Custom => c.tag_custom.wash,
            TagGroup::InterMutual => c.inter_mutual.wash,
            TagGroup::InterActive => c.inter_active.wash,
            TagGroup::InterPassive => c.inter_passive.wash,
            TagGroup::PosCustom => c.pos_tag_custom.wash,
        }
    }
}

/// A single tag definition (UI view of a core `OfficialTag`).
#[derive(Debug, Clone, Copy)]
pub struct TagDef {
    pub name: &'static str,
    pub group: TagGroup,
    pub info: &'static str,
}

impl From<TagCategory> for TagGroup {
    fn from(c: TagCategory) -> Self {
        match c {
            TagCategory::Pose => TagGroup::Pose,
            TagCategory::Context => TagGroup::Context,
            TagCategory::Foreplay => TagGroup::Foreplay,
            TagCategory::Stimulation => TagGroup::Stimulation,
            TagCategory::Penetration => TagGroup::Penetration,
            TagCategory::InterMutual => TagGroup::InterMutual,
            TagCategory::InterActive => TagGroup::InterActive,
            TagCategory::InterPassive => TagGroup::InterPassive,
        }
    }
}

/// Every built-in tag for the UI. Built from the core's single source of truth
/// (`scene_builder_core::definitions::tags`)
pub static OFFICIAL_TAGS: LazyLock<Vec<TagDef>> = LazyLock::new(|| {
    all_official_tags()
        .map(|t| TagDef {
            name: t.name,
            group: t.category.into(),
            info: t.info,
        })
        .collect()
});
