//! Color structs of theme-dependent UI items used across the app.

use egui::Color32;

#[derive(Clone, Copy, Debug)]
pub struct SexFlagChipChildColors {
    pub fill: Color32,
    pub text: Color32,
    pub ring: Color32,
    pub mark: Color32,
}

#[derive(Clone, Copy, Debug)]
pub struct SexFlagChipColors {
    pub disabled: SexFlagChipChildColors,
    pub selected: SexFlagChipChildColors,
    pub unselected: SexFlagChipChildColors,
}

#[derive(Clone, Copy, Debug)]
pub struct TagGroupChildColors {
    pub accent: Color32,
    pub wash: Color32,
}

#[derive(Clone, Copy, Debug)]
pub struct TagGroupColors {
    pub tag_pose: TagGroupChildColors,
    pub tag_context: TagGroupChildColors,
    pub tag_foreplay: TagGroupChildColors,
    pub tag_stimulation: TagGroupChildColors,
    pub tag_penetration: TagGroupChildColors,
    pub tag_custom: TagGroupChildColors,
    pub inter_mutual: TagGroupChildColors,
    pub inter_active: TagGroupChildColors,
    pub inter_passive: TagGroupChildColors,
    pub pos_tag_custom: TagGroupChildColors,
    pub section_inner: TagGroupChildColors,
}

#[derive(Clone, Copy, Debug)]
pub struct TagChipColors {
    pub applied_text: Color32,
    pub picker_unselected_text: Color32,
    pub picker_unselected_fill: Color32,
    pub picker_unselected_stroke_alpha: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GraphColors {
    pub bg: Color32,
    pub edge: Color32,
    pub bidir_edge: Color32,
    pub grid_dot: Color32,
    pub grid_major_line: Color32,
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub shell_bg: Color32,
    pub panel_bg: Color32,
    pub panel_alt: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub text_strong: Color32,
    pub text_muted: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub hover_fill: Color32,
    pub input_bg: Color32,
    pub styled_input_bg: Color32,
    pub styled_input_border: Color32,
    pub hint_text: Color32,
    pub hyperlink: Color32,
    pub faint_bg: Color32,
    pub window_shadow: Color32,

    pub sex_flag_chip: SexFlagChipColors,
    pub tag_chip: TagChipColors,
    pub tag_group: TagGroupColors,
    pub graph: GraphColors,
}
