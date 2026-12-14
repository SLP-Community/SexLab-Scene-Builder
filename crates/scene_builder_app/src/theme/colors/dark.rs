use egui::Color32;

use super::structs::{
    GraphColors, Palette, SexFlagChipChildColors, SexFlagChipColors, TagChipColors,
    TagGroupChildColors, TagGroupColors,
};

pub fn palette() -> Palette {
    let accent = Color32::from_rgb(0x5b, 0x9b, 0xd5);

    Palette {
        shell_bg: Color32::from_rgb(0x14, 0x14, 0x14),
        panel_bg: Color32::from_rgb(0x14, 0x14, 0x14),
        panel_alt: Color32::from_rgb(0x1f, 0x1f, 0x1f),
        accent,
        accent_hover: Color32::from_rgb(0x7e, 0xb0, 0xdf),
        text_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 217), // ~0.85
        text_muted: Color32::from_rgba_unmultiplied(255, 255, 255, 166),  // ~0.65
        border: Color32::from_rgba_unmultiplied(255, 255, 255, 46),       // ~0.18
        border_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 64),
        hover_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 20), // ~0.08
        input_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 20),   // ~0.08
        styled_input_bg: Color32::from_rgb(18, 18, 22),
        styled_input_border: Color32::from_gray(100),
        hint_text: Color32::from_gray(115),
        hyperlink: Color32::from_rgb(0x8b, 0xb8, 0xe8),
        faint_bg: Color32::from_rgb(0x1a, 0x1a, 0x1a),
        window_shadow: Color32::from_black_alpha(120),

        sex_flag_chip: SexFlagChipColors {
            disabled: SexFlagChipChildColors {
                fill: Color32::TRANSPARENT,
                text: Color32::from_gray(90),
                ring: Color32::from_gray(60),
                mark: Color32::from_gray(60),
            },
            selected: SexFlagChipChildColors {
                fill: Color32::from_rgba_unmultiplied(0x5b, 0x9b, 0xd5, 52),
                text: Color32::WHITE,
                ring: accent,
                mark: accent,
            },
            unselected: SexFlagChipChildColors {
                fill: Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                text: Color32::from_gray(200),
                ring: Color32::from_gray(140),
                mark: Color32::TRANSPARENT,
            },
        },

        tag_chip: TagChipColors {
            applied_text: Color32::from_gray(235),
            picker_unselected_text: Color32::from_gray(230),
            picker_unselected_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            picker_unselected_stroke_alpha: 0.5,
        },

        tag_group: TagGroupColors {
            tag_pose: TagGroupChildColors {
                accent: Color32::from_rgb(0x52, 0xa8, 0xc4),
                wash: Color32::from_rgb(0x16, 0x23, 0x2a),
            },
            tag_context: TagGroupChildColors {
                accent: Color32::from_rgb(0x8a, 0x7f, 0xd1),
                wash: Color32::from_rgb(0x1e, 0x1a, 0x28),
            },
            tag_foreplay: TagGroupChildColors {
                accent: Color32::from_rgb(0xe0, 0x6f, 0x9a),
                wash: Color32::from_rgb(0x26, 0x16, 0x1e),
            },
            tag_stimulation: TagGroupChildColors {
                accent: Color32::from_rgb(0xe0, 0x68, 0x2f),
                wash: Color32::from_rgb(0x28, 0x1a, 0x12),
            },
            tag_penetration: TagGroupChildColors {
                accent: Color32::from_rgb(0xc2, 0x3c, 0x4a),
                wash: Color32::from_rgb(0x26, 0x16, 0x1a),
            },
            tag_custom: TagGroupChildColors {
                accent,
                wash: Color32::from_rgb(0x16, 0x1e, 0x28),
            },
            inter_mutual: TagGroupChildColors {
                accent: Color32::from_rgb(0x52, 0xc4, 0x1a),
                wash: Color32::from_rgb(0x16, 0x24, 0x16),
            },
            inter_active: TagGroupChildColors {
                accent: Color32::from_rgb(0xd9, 0x8c, 0x1f),
                wash: Color32::from_rgb(0x24, 0x1e, 0x14),
            },
            inter_passive: TagGroupChildColors {
                accent: Color32::from_rgb(0x7a, 0x5f, 0xd1),
                wash: Color32::from_rgb(0x1e, 0x18, 0x26),
            },
            pos_tag_custom: TagGroupChildColors {
                accent: Color32::from_rgb(0xc9, 0x96, 0x3c),
                wash: Color32::from_rgb(0x24, 0x1e, 0x14),
            },
            section_inner: TagGroupChildColors {
                accent: Color32::from_gray(0x8a),
                wash: Color32::from_gray(0x16),
            },
        },

        graph: GraphColors {
            bg: Color32::from_rgb(0x1a, 0x1a, 0x1a),
            edge: Color32::from_gray(205),
            bidir_edge: Color32::from_rgb(0xff, 0xa9, 0x4d),
            grid_dot: Color32::from_rgba_unmultiplied(255, 255, 255, 12),
            grid_major_line: Color32::from_rgba_unmultiplied(255, 255, 255, 10),
        },
    }
}
