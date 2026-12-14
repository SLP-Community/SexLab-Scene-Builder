use egui::Color32;

use super::structs::{
    GraphColors, Palette, SexFlagChipChildColors, SexFlagChipColors, TagChipColors,
    TagGroupChildColors, TagGroupColors,
};

pub fn palette() -> Palette {
    let accent = Color32::from_rgb(0x16, 0x77, 0xff);

    Palette {
        shell_bg: Color32::from_rgb(0xf5, 0xf5, 0xf5),
        panel_bg: Color32::WHITE,
        panel_alt: Color32::WHITE,
        accent,
        accent_hover: Color32::from_rgb(0x40, 0x90, 0xff),
        text_strong: Color32::from_rgba_unmultiplied(0, 0, 0, 224), // ~0.88
        text_muted: Color32::from_rgba_unmultiplied(0, 0, 0, 115),  // ~0.45
        border: Color32::from_rgba_unmultiplied(33, 35, 48, 71),    // ~0.28
        border_strong: Color32::from_rgba_unmultiplied(33, 35, 48, 230), // ~0.90 node border
        hover_fill: Color32::from_rgba_unmultiplied(0, 0, 0, 15),
        input_bg: Color32::WHITE,
        styled_input_bg: Color32::WHITE,
        styled_input_border: Color32::from_gray(150),
        hint_text: Color32::from_gray(155),
        hyperlink: accent,
        faint_bg: Color32::from_rgb(0xf0, 0xf0, 0xf0),
        window_shadow: Color32::from_black_alpha(40),

        sex_flag_chip: SexFlagChipColors {
            disabled: SexFlagChipChildColors {
                fill: Color32::TRANSPARENT,
                text: Color32::from_gray(150),
                ring: Color32::from_gray(190),
                mark: Color32::from_gray(190),
            },
            selected: SexFlagChipChildColors {
                fill: Color32::from_rgba_unmultiplied(0x16, 0x77, 0xff, 30),
                text: Color32::from_gray(20),
                ring: accent,
                mark: accent,
            },
            unselected: SexFlagChipChildColors {
                fill: Color32::TRANSPARENT,
                text: Color32::from_gray(45),
                ring: Color32::from_gray(110),
                mark: Color32::TRANSPARENT,
            },
        },

        tag_chip: TagChipColors {
            applied_text: Color32::from_gray(30),
            picker_unselected_text: Color32::from_gray(35),
            picker_unselected_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 180),
            picker_unselected_stroke_alpha: 0.35,
        },

        tag_group: TagGroupColors {
            tag_pose: TagGroupChildColors {
                accent: Color32::from_rgb(0x0e, 0x7c, 0x96),
                wash: Color32::from_rgb(0xe2, 0xf6, 0xfa),
            },
            tag_context: TagGroupChildColors {
                accent: Color32::from_rgb(0x5b, 0x4f, 0xc4),
                wash: Color32::from_rgb(0xed, 0xe9, 0xfb),
            },
            tag_foreplay: TagGroupChildColors {
                accent: Color32::from_rgb(0xc2, 0x25, 0x5c),
                wash: Color32::from_rgb(0xfb, 0xea, 0xf1),
            },
            tag_stimulation: TagGroupChildColors {
                accent: Color32::from_rgb(0xc2, 0x52, 0x1a),
                wash: Color32::from_rgb(0xfb, 0xe9, 0xdf),
            },
            tag_penetration: TagGroupChildColors {
                accent: Color32::from_rgb(0xa4, 0x1f, 0x2e),
                wash: Color32::from_rgb(0xfb, 0xe5, 0xe7),
            },
            tag_custom: TagGroupChildColors {
                accent,
                wash: Color32::from_rgb(0xe8, 0xf1, 0xff),
            },
            inter_mutual: TagGroupChildColors {
                accent: Color32::from_rgb(0x1a, 0x7f, 0x37),
                wash: Color32::from_rgb(0xea, 0xf7, 0xea),
            },
            inter_active: TagGroupChildColors {
                accent: Color32::from_rgb(0xa8, 0x65, 0x0a),
                wash: Color32::from_rgb(0xfb, 0xf0, 0xdf),
            },
            inter_passive: TagGroupChildColors {
                accent: Color32::from_rgb(0x56, 0x38, 0xa8),
                wash: Color32::from_rgb(0xed, 0xe7, 0xfb),
            },
            pos_tag_custom: TagGroupChildColors {
                accent: Color32::from_rgb(0xad, 0x4e, 0x00),
                wash: Color32::from_rgb(0xff, 0xf2, 0xe0),
            },
            section_inner: TagGroupChildColors {
                accent: Color32::from_gray(0x60),
                wash: Color32::from_gray(0xf1),
            },
        },

        graph: GraphColors {
            bg: Color32::from_rgb(0xeb, 0xeb, 0xed),
            edge: Color32::BLACK,
            bidir_edge: Color32::from_rgb(0xd4, 0x6b, 0x08),
            grid_dot: Color32::from_rgba_unmultiplied(33, 35, 48, 14),
            grid_major_line: Color32::from_rgba_unmultiplied(33, 35, 48, 10),
        },
    }
}
