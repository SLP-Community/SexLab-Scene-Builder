//! Centralized sizing constants and helpers for the app.

use egui::Vec2;

// ─── Structs & Types ──────────────────────────────────────────────

/// Panel's range calculation helper.
pub struct SizeRange {
    pub min: f32,
    pub max: f32,
}

impl SizeRange {
    fn compute(
        total: f32,
        min_floor: f32,
        min_fraction: f32,
        max_fraction: f32,
        max_slack: f32,
    ) -> Self {
        let min = min_floor.min((total * min_fraction).max(0.0));
        let max = (total * max_fraction).max(min + max_slack);
        Self { min, max }
    }

    pub fn clamp(&self, value: f32) -> f32 {
        value.clamp(self.min, self.max)
    }

    /// Range handed to egui for a resizable panel. Its lower bound is deliberately *below*
    /// `min`, so a drag past `min` is visible to the app (which then collapses the panel)
    /// rather than being silently clamped by egui.
    pub fn drag_range(&self) -> std::ops::RangeInclusive<f32> {
        COLLAPSE_DRAG_FLOOR.min(self.min)..=self.max
    }

    /// True when a panel's actual size (width, or height for the bottom panel) has been dragged
    /// clearly below the minimum.
    pub fn is_below_min(&self, size: f32) -> bool {
        size < self.min - COLLAPSE_SNAP_SLACK
    }
}

// ─── Resizable Panel Modules ──────────────────────────────────────

/// Left sidebar (scene list). Collapses to a rail instead of getting narrower than `MIN_FLOOR`.
mod left_sidebar {
    pub const MIN_FLOOR: f32 = 180.0;
    pub const MIN_FRACTION: f32 = 0.5;
    pub const MAX_FRACTION: f32 = 0.35;
    pub const MAX_SLACK: f32 = 40.0;
}

/// Right sidebar (Scene Tags + Furniture). Collapses to a rail instead of getting narrower than `MIN_FLOOR`.
mod right_sidebar {
    pub const MIN_FLOOR: f32 = 240.0;
    pub const MIN_FRACTION: f32 = 0.5;
    pub const MAX_FRACTION: f32 = 0.60;
    pub const MAX_SLACK: f32 = 40.0;
}

/// Bottom panel (Scene Positions). Collapses to a rail instead of getting shorter than `MIN_FLOOR`.
mod bottom_panel {
    pub const MIN_FLOOR: f32 = 150.0;
    pub const MIN_FRACTION: f32 = 0.3;
    pub const MAX_FRACTION: f32 = 0.6;
    pub const MAX_SLACK: f32 = 40.0;
}

/// Center panel's top bar row (name | project actions).
mod top_bar {
    pub const LEFT_MIN_W: f32 = 120.0; // narrowest scene-name field worth showing on one row
    pub const RIGHT_STRIP_W: f32 = 290.0; // Undo + Redo + separator + Discard + Save
}

/// The stage editor window.
mod stage_editor_window {
    // Fixed-size window: min == max == default (not resizable, no maximize).
    // Width: the form is the window width minus ~86 of frames, indent and scrollbar allowance;
    // 800 keeps the Stripping / Position Tags column and the SLAL two-column rows comfortable.
    // Height: with SLAL Compatibility collapsed (default) the content measures ~600 (fields row,
    // full-width Stage Tags, Positions card, SLAL header); 650 leaves a little headroom. Expanding SLAL Compatibility (or many tags) uses the body scrollbar.
    pub const DEFAULT_W: f32 = 800.0;
    pub const DEFAULT_H: f32 = 650.0;
    // The HKX preview docks to the right of the form: a slim rail when collapsed (default),
    // `PREVIEW_W` wide when expanded. The form itself always keeps `DEFAULT_W`.
    pub const PREVIEW_W: f32 = 420.0;
}

// ─── Main Window Sizing ───────────────────────────────────────────
pub const MAIN_WINDOW_W: f32 = 1280.0; // Default inner size for the main application window.
pub const MAIN_WINDOW_H: f32 = 800.0;

pub const MAIN_WINDOW_MIN_W: f32 = 800.0; // Minimum inner size for the main application window.
pub const MAIN_WINDOW_MIN_H: f32 = 500.0;
pub const CANVAS_MIN_W: f32 = 420.0; // Narrowest centre canvas we keep; side panels collapse before squeezing it further.
pub const PANEL_LAYOUT_SLACK: f32 = 40.0; // Frames / margins / strokes around the panels, counted when checking whether they fit.
pub const COLLAPSE_DRAG_FLOOR: f32 = 100.0; // Lowest width egui lets a side panel be dragged to (below its min, so the drag can trigger a collapse).
pub const COLLAPSE_SNAP_SLACK: f32 = 8.0; // How far under its minimum width a panel may be dragged before it collapses.
pub const AUTO_COLLAPSE_BOTTOM_H: f32 = 650.0; // Window shorter than this auto-collapses the bottom panel.

// ─── Style & Margins ──────────────────────────────────────────────
pub const PANEL_MARGIN: i8 = 10; // Inner margin for side panels (left, right, bottom).
pub const CENTRAL_MARGIN: i8 = 8; // Inner margin for the central canvas area.
pub const GRAPH_CANVAS_MARGIN: i8 = 4; // Inner margin for the graph canvas Frame.
pub const FURNITURE_MARGIN_H: i8 = 0; // Inner margin for the furniture sub-panel (symmetric 0, N).
pub const FURNITURE_MARGIN_V: i8 = 8;

pub const WIDGET_RADIUS: u8 = 6; // Default corner radius for widgets and panels.
pub const ITEM_SPACING_X: f32 = 8.0; // Item spacing (x, y) for the global style.
pub const ITEM_SPACING_Y: f32 = 6.0;
pub const BUTTON_PAD_X: f32 = 10.0; // Button padding (x, y) for the global style.
pub const BUTTON_PAD_Y: f32 = 4.0;
pub const INDENT: f32 = 18.0; // Indent spacing.
pub const WINDOW_MARGIN: i8 = 10; // Window margin.
pub const MENU_MARGIN: i8 = 4; // Menu margin.
pub const TEXT_CURSOR_STROKE: f32 = 2.0; // Text cursor stroke width.
pub const TEXT_EDIT_MARGIN_X: i8 = 6; // Text-edit field inner margin (x, y).
pub const TEXT_EDIT_MARGIN_Y: i8 = 4;

pub const HKX_BADGE_W: f32 = 28.0; // Width reserved for the muted/green/red ".HKX" indicator glued to the field's right edge.
pub const HKX_BADGE_GAP: f32 = 4.0; // Gap either side of the separator between the typed text and the ".HKX" indicator.
pub const HKX_SEPARATOR_W: f32 = 7.0; // Width allocated to the vertical separator between the text field and the ".HKX" indicator.
pub const HKX_SUGGEST_MAX_H: f32 = 400.0; // Max height of the hkx-name autocomplete dropdown before it scrolls.

// ─── Text Sizes & Typography ──────────────────────────────────────
pub const TEXT_SIZE_SMALL: f32 = 10.5; // Small text size.
pub const TEXT_SIZE_BODY: f32 = 12.5; // Body text size.
pub const TEXT_SIZE_HEADING: f32 = 15.0; // Heading text size.
pub const TEXT_SIZE_MONO: f32 = 12.5; // Monospace text size.

// ─── Visual Effects & Shadows ─────────────────────────────────────
pub const SHADOW_DARK_OFFSET_Y: i8 = 4; // Dark-mode window shadow: offset y.
pub const SHADOW_LIGHT_OFFSET_Y: i8 = 2; // Light-mode window shadow: offset y.

// ─── Widget & Chip Dimensions ─────────────────────────────────────
pub const CHIP_FONT_SIZE: f32 = 12.0; // Font size for chip labels.
pub const CHIP_H: f32 = 24.0; // Chip height.
pub const CHIP_PAD_X: f32 = 10.0; // Horizontal padding inside a chip (a bit more so the indicator clears the rounded end).
pub const CHIP_CIRCLE_RADIUS: f32 = 5.5; // Chip's circle radius.
pub const CHIP_INDICATOR_GAP: f32 = 6.0; // Gap between circle/checkbox indicator and label.
pub const CHIP_RADIUS: f32 = CHIP_H / 2.0; // Chip corner radius (full pill).
pub const CHIP_BORDER_SOFTEN: f32 = 0.55; // Alpha multiplier for the border of idle (unselected, unhovered) chips.
pub const CHIP_STROKE_ACTIVE: f32 = 1.5; // Chip stroke width when selected or hovered.
pub const CHIP_STROKE_NORMAL: f32 = 1.0; // Chip stroke width in normal state.
pub const CHIP_CIRCLE_DOT_FRACTION: f32 = 0.55; // Fraction of circle radius for the filled dot.

pub const INFO_TIP_MIN_W: f32 = 36.0; // Info-tip button minimum width.
pub const INFO_TIP_MIN_H: f32 = 18.0; // Info-tip button minimum height.

pub const SLAL_SWITCHER_HEIGHT: f32 = 32.0; // Row height of the SLAL pack switcher dropdown.

// ─── Tag Chips & Flyouts ─────────────────────────────────────────
pub const TAG_CHIP_FONT_SIZE: f32 = 12.0; // Font size for applied and picker tag chips.
pub const TAG_CHIP_MIN_W: f32 = 48.0; // Minimum width an applied/picker chip is clamped to when wrapping.
pub const TAG_APPLIED_X_W: f32 = 18.0; // Width of the "x" remove button on applied chips.
pub const TAG_APPLIED_LABEL_PAD: f32 = 18.0; // Padding budget around the label in applied chips (2 * (margin 8 + stroke 1)).
pub const TAG_APPLIED_H: f32 = 22.0; // Applied chip height.
pub const TAG_APPLIED_MIN_W: f32 = 40.0; // Applied chip minimum width.
pub const TAG_APPLIED_RADIUS: f32 = 11.0; // Applied chip corner radius.
pub const TAG_APPLIED_MARGIN_X: i8 = 8; // Applied chip inner margin (symmetric x, y).
pub const TAG_APPLIED_MARGIN_Y: i8 = 2;
pub const TAG_APPLIED_ITEM_SPACING: f32 = 4.0; // Applied chip item spacing.
pub const TAG_REMOVE_BTN_SIZE: f32 = 14.0; // Remove button size (the circle).
pub const TAG_REMOVE_BTN_RADIUS: f32 = 7.0; // Remove button circle radius.
pub const TAG_REMOVE_X_HALF: f32 = 3.0; // Remove button X half-width (distance from center).
pub const TAG_REMOVE_X_STROKE: f32 = 1.3; // Remove button X stroke width.
pub const TAG_PICKER_LABEL_PAD: f32 = 12.0; // Picker chip label padding.
pub const TAG_PICKER_MIN_W: f32 = 24.0; // Picker chip minimum width.
pub const TAG_PICKER_H: f32 = 22.0; // Picker chip height.
pub const TAG_PICKER_RADIUS: f32 = TAG_PICKER_H / 2.0; // Picker chip corner radius (full pill, matches applied chips).

pub const TAG_WRAP_ROW_SPACING: f32 = 5.0; // Applied tag wrap row spacing.
pub const TAG_ADD_BTN_SPACING: f32 = 6.0; // Spacing before "Add Tags" button.
pub const TAG_ADD_BTN_H: f32 = 26.0; // "Add Tags" button height.
pub const TAG_FLYOUT_MIN_W: f32 = 240.0; // Flyout minimum width (it otherwise follows the sidebar width).
pub const TAG_FLYOUT_ANCHOR_OFFSET: f32 = 4.0; // Flyout anchor offset below the button.
pub const TAG_FLYOUT_INNER_MIN_W: f32 = 220.0; // Flyout minimum width (inner).
pub const TAG_SEARCH_FONT_SIZE: f32 = 14.0; // Tag search/create field font size.
pub const TAG_SEARCH_MARGIN_X: i8 = 10; // Tag search/create field inner margin (x, y); y sets the height.
pub const TAG_SEARCH_MARGIN_Y: i8 = 8;
pub const TAG_SEARCH_STROKE_W: f32 = 1.5; // Tag search/create field border width.
pub const TAG_SEARCH_FOCUS_STROKE_W: f32 = 2.0; // Border width while the field has focus.
pub const TAG_SEARCH_FILL_DARK_ALPHA: u8 = 90; // Dark theme: black overlay alpha for the field's inset shading.
pub const TAG_SEARCH_HINT_FADE: f32 = 0.5; // Hint text colour = text colour * this (muted).
pub const TAG_FLYOUT_SEARCH_SPACING: f32 = 6.0; // Flyout search spacing.
pub const TAG_GROUP_HEADING_FONT_SIZE: f32 = 12.0; // Tag group heading font size.
pub const TAG_PICKER_WRAP_SPACING: f32 = 4.0; // Picker chip wrap row spacing.
pub const TAG_POST_GROUP_SPACING: f32 = 4.0; // Post-group spacing.

// ─── Graph Canvas Geometry ──────────────────────────────────────────
pub const NODE_CARD_W: f32 = 300.0; // Stage node card width in world units.
pub const NODE_CARD_H: f32 = 140.0; // Stage node card height in world units.
pub const ENSURE_NODE_GAP: f32 = 40.0; // The minimum gap between adjacent nodes to be ensured.
pub const LAYOUT_H_GAP: f32 = NODE_CARD_W + ENSURE_NODE_GAP; // Default horizontal gap between nodes on same row.
pub const LAYOUT_V_GAP: f32 = NODE_CARD_H + ENSURE_NODE_GAP; // Default vertical gap between node rows.
pub const NODE_HEADER_H: f32 = 44.0; // Header area height within the node card (world units).
pub const GRID_STEP: f32 = 90.0; // Soft major grid spacing in world units.
pub const NODE_ICON_HIT: f32 = 22.0; // Status / hover control size in world pixels (scales with zoom).
pub const NODE_NAME_FONT_PX: f32 = 18.0; // Stage name size in world pixels.
pub const EDGE_FAN_BASE_SPACING: f32 = 18.0; // Base spacing between fanned-out sibling edges leaving the same node.
pub const EDGE_FAN_MIN_SPACING: f32 = 6.0; // Minimum spacing between fanned-out sibling edges.

pub const EDGE_STUB_LEN: f32 = 24.0; // Edge stub length (port offset in world units).
pub const EDGE_ARROW_LEN: f32 = 13.0; // Arrowhead length along the edge direction (world units).
pub const EDGE_ARROW_HALF_H: f32 = 5.5; // Arrowhead half-height across the edge direction (world units).
pub const LINK_CORNER_RADIUS: f32 = 14.0; // Rounded polyline corner radius (world units).

pub const TOOLBAR_BTN_W: f32 = 22.0; // Canvas dock button size.
pub const TOOLBAR_BTN_H: f32 = 18.0;
pub const TOOLBAR_ITEM_SPACING: f32 = 4.0; // Canvas dock item spacing.
pub const TOOLBAR_BTN_RADIUS: f32 = 2.0; // Canvas dock button corner radius.
pub const DOCK_MARGIN_BOTTOM: f32 = 14.0; // Gap between the canvas dock and the canvas bottom edge.
pub const DOCK_INNER_MARGIN_X: i8 = 8; // Canvas dock inner margin (x, y).
pub const DOCK_INNER_MARGIN_Y: i8 = 5;
pub const DOCK_RADIUS: u8 = 10; // Canvas dock corner radius.
pub const NODE_NAME_TEXT_MARGIN: f32 = 24.0; // Horizontal margin subtracted from node width for the name label.

// ─── Panels & Layout Spacing ────────────────────────────────────────
pub const STATUS_BAR_SPACING: f32 = 6.0; // Status bar spacing before the label.
pub const PANEL_STROKE: f32 = 1.0; // Panel stroke width.
pub const SCREEN_W_FALLBACK: f32 = 400.0; // Fallback screen width used when ctx.content_rect() is tiny.
pub const MIN_INNER_DIM: f32 = 200.0; // Minimum inner width/height when no scene is selected.

pub const NO_SCENE_CENTER_FRACTION: f32 = 0.4; // Vertical centering fraction for the "no scene" placeholder.
pub const NO_SCENE_BTN_SPACING: f32 = 8.0; // Spacing before the "New Scene" button.
pub const TOOLBAR_ROW_H_MIN: f32 = 28.0; // Minimum toolbar row height.
pub const DIRTY_ICON_SIZE: f32 = 20.0; // Dirty icon size.
pub const DIRTY_ICON_SPACING: f32 = 4.0; // Spacing after the dirty icon.
pub const SCENE_NAME_FONT_SIZE: f32 = 16.0; // Scene name font size.
pub const SCENE_NAME_WIDTH_PAD: f32 = 8.0; // Padding subtracted from available width for the scene name field.
pub const SCENE_NAME_MIN_W: f32 = 60.0; // Minimum desired width for the scene name field.
pub const REAL_CANVAS_MIN_W: f32 = 1.0; // Minimum canvas width to consider it "real" (for arrange).

pub const SCENE_STATUS_ICON_SIZE: f32 = 13.0; // Scene status icon size.

// ─── Position Cards Panel ───────────────────────────────────────────
pub const POS_GAP_FEW: f32 = 12.0; // Gap for ≤2 position cards.
pub const POS_GAP_MEDIUM: f32 = 10.0; // Gap for 3 position cards.
pub const POS_GAP_MANY: f32 = 8.0; // Gap for 4–5 position cards.
pub const POS_BUDGET_PAD: f32 = 2.0; // Budget padding deduction (subtracted from panel width before card calculation).
pub const POS_CARD_MIN_W: f32 = 240.0; // Minimum card width.
pub const POS_CARD_MAX_W: f32 = 360.0; // Maximum card width (a lone card must not stretch across the whole panel).
pub const POS_ROOMY_THRESHOLD: f32 = 300.0; // "Roomy" layout threshold (card width at or above this gets large padding).
pub const POS_PAD_LARGE: f32 = 10.0; // Large card inner padding.
pub const POS_PAD_LARGE_THRESHOLD: f32 = 280.0; // Card width at or above this gets the large inner padding (below POS_ROOMY_THRESHOLD it is not yet "roomy").
pub const POS_MEDIUM_THRESHOLD: f32 = 200.0; // Medium card width threshold.
pub const POS_PAD_MEDIUM: f32 = 8.0; // Medium card inner padding.
pub const POS_PAD_SMALL: f32 = 6.0; // Small card inner padding.
pub const RACE_COMBO_MIN_W: f32 = 64.0; // Race combo minimum width.
pub const SCALE_SLIDER_MIN_W: f32 = 56.0; // Scale slider minimum rail width.

// ─── Bottom Panel, Collapse Rails & Position Card Chrome ────────────
pub const BOTTOM_PANEL_H: f32 = 224.0; // Default height of the Scene Positions panel (drag its top edge to resize; cards scroll horizontally).
pub const PANEL_ANIM_SECS: f32 = 0.18; // Collapse / expand animation time.
pub const RAIL_THICKNESS: f32 = 34.0; // Collapsed rail height (bottom) / width (right).
pub const RAIL_RADIUS: f32 = 6.0; // Rail hover highlight radius.
pub const RAIL_TITLE_FONT_SIZE: f32 = 13.0; // Rail title font size.
pub const RAIL_BADGE_FONT_SIZE: f32 = 11.0; // Rail count badge font size.
pub const RAIL_CHEVRON_OFFSET: f32 = 16.0; // Chevron inset from the rail's leading edge.
pub const RAIL_TITLE_X: f32 = 32.0; // Title x-offset in the horizontal rail header (after the chevron).
pub const RAIL_SIDE_TITLE_Y: f32 = 36.0; // Title y-offset in the vertical side rails (below the chevron).
pub const RAIL_BADGE_PAD_X: f32 = 7.0; // Count badge inner padding (x, y).
pub const RAIL_BADGE_PAD_Y: f32 = 2.0;
pub const RAIL_BADGE_GAP: f32 = 8.0; // Gap between the rail title and its count badge.
pub const COLLAPSE_BTN_H: f32 = 18.0;
pub const CHEVRON_HALF: f32 = 4.0; // Chevron half-extent.
pub const CHEVRON_STROKE: f32 = 1.7; // Chevron stroke width.
pub const POS_TITLE_FONT_SIZE: f32 = 12.5; // "Position N" card title.
pub const POS_DELETE_BTN: f32 = 20.0; // Hover-delete cross hit size.
pub const POS_DELETE_INSET: f32 = 14.0; // Cross centre inset from the card's top-right corner.
pub const POS_DELETE_X_HALF: f32 = 3.5; // Cross arm half-length.
pub const POS_HOVER_ANIM_SECS: f32 = 0.12; // Card hover fade.

// ─── Furniture Panel (Right Sidebar) ───────────────────────────────
pub const FURN_GROUP_HEADING_FONT_SIZE: f32 = 13.0; // Furniture dropdown group heading font size.
pub const SLIDER_RAIL_H: f32 = 2.0; // Slider rail thickness (thin line).
pub const SLIDER_RAIL_FADE: f32 = 0.35; // Rail colour = text colour * this (faded out line).
pub const SLIDER_HANDLE_ASPECT: f32 = 0.45; // Slider handle width/height (<1 = vertical rectangle).
pub const FURN_OFFSET_VALUE_BOX_W: f32 = 64.0; // Width reserved for a slider's number box (fits "-200.0").
pub const FURN_OFFSET_SLIDER_MIN_W: f32 = 24.0; // Minimum rail width of a furniture offset slider.
pub const FURN_GROUP_LABEL_SPACING: f32 = 2.0; // Furniture group label spacing.
pub const FURN_CHIP_SPACING: (f32, f32) = (6.0, 4.0); // Furniture chip item spacing.
pub const FURN_OFFSET_SPACING: f32 = 8.0; // Furniture offset section spacing.
pub const FURN_HEADER_SPACING: f32 = 6.0; // Space between the Furniture header row and its content.
pub const FURN_OFFSET_GRID_SPACING: (f32, f32) = (8.0, 6.0); // Furniture offset field spacing (x = gap between columns).
pub const FURN_FLAGS_SPACING: f32 = 10.0; // Furniture flags section spacing.
pub const FURN_FLAGS_ITEM_SPACING: (f32, f32) = (6.0, 4.0); // Furniture flags item spacing.

// ─── Modals & Toasts ────────────────────────────────────────────────
pub const MODAL_MAX_W: f32 = 460.0; // Modal max width (export tip, merge warning, etc.).
pub const MODAL_BEFORE_CHECKBOX: f32 = 6.0; // Modal spacing before a checkbox.
pub const MODAL_AFTER_CHECKBOX: f32 = 4.0; // Modal spacing after a checkbox.
pub const MODAL_SEARCH_SPACING: f32 = 4.0; // Modal "Clone to" search field spacing.
pub const MODAL_SCROLL_MAX_H: f32 = 260.0; // Modal "Clone to" scroll area max height.
pub const MODAL_CANCEL_SPACING: f32 = 4.0; // Modal cancel button spacing.

pub const TOAST_ANCHOR: [f32; 2] = [12.0, -32.0]; // Toast anchor offset (x, y) from LEFT_BOTTOM.
pub const TOAST_INNER_MARGIN: i8 = 10; // Toast inner margin.
pub const TOAST_MAX_W: f32 = 340.0; // Toast max width.
pub const TOAST_GLYPH_SIZE: f32 = 15.0; // Toast glyph (emoji) size.

// ─── Stage Editor Sizing ────────────────────────────────────────────
pub const SE_SCROLLBAR_ALLOWANCE: f32 = 14.0; // Width reserved for the body scrollbar.
pub const SE_LABEL_COL_W: f32 = 96.0; // Stage fields: label column width.
pub const SE_TAGS_MAX_H: f32 = 170.0; // Stage Tags card: max height of the tag area before it scrolls.
pub const SE_BEFORE_ERROR: f32 = 4.0; // Spacing before error label.
pub const SE_SECTION_GAP: f32 = 8.0; // Vertical gap between the editor's stacked section cards.

pub const SECTION_CARD_RADIUS: f32 = 8.0; // Section card corner radius.
pub const SECTION_CARD_MARGIN: i8 = 10; // Section card inner margin.
pub const SECTION_CARD_CONTENT_DEDUCT: f32 = 20.0; // Section card content width deduction (2 * margin).

pub const POS_TAB_H: f32 = 28.0; // Position tab height.
pub const POS_TAB_PAD_X: f32 = 10.0; // Position tab horizontal padding.
pub const POS_TAB_GAP: f32 = 2.0; // Gap between position tabs.
pub const POS_TAB_INACTIVE_DROP: f32 = 3.0; // How much lower inactive tabs sit than the active one.
pub const POS_TAB_CONTENT_RADIUS: f32 = 6.0; // Position tab content corner radius.
pub const POS_TAB_CONTENT_MARGIN: i8 = 8; // Position tab content inner margin.

pub const SE_STAGE_SWITCHER_W: f32 = 180.0; // Stage switcher dropdown width (stage editor header).
pub const FORM_ROW_GAP: f32 = 6.0; // Position form: vertical gap between stacked rows (one rhythm everywhere).
pub const FORM_CARD_GAP: f32 = 10.0; // Position form: total vertical gap between stacked cards.
pub const SOS_VALUE_BOX_W: f32 = 44.0; // Position form: width reserved for the SOS angle number box (single digit).
pub const COL_PAIR_GAP: f32 = 28.0; // Gap between the left/right halves of a two-column row (Nav Text | Fixed Length, Animation Type | Add Cum, ...).
pub const FORM_SECTION_SPACING: f32 = 4.0; // Generic small spacing before a labelled section.
pub const FORM_LEFT_COL_FRAC: f32 = 0.54; // Position form: left column share (Event/HKX/Anim Object/Stripping/Offset).
pub const FORM_3COL_MIN_W: f32 = 90.0; // 3-column minimum column width.
pub const FORM_3COL_SEP_GAP: f32 = 5.0; // Half-gap before separator in 3-col layout.
pub const ITEM_SPACING_CHIP: (f32, f32) = (6.0, 4.0); // Generic chip row item spacing (6, 4) used for sex chips, state flags, etc.

// ─── Default Preferences Constants ─────────────────────────────────
pub const DEFAULT_LEFT_PANEL_W: f32 = 260.0; // Default left panel width.
pub const DEFAULT_RIGHT_PANEL_W: f32 = 300.0; // Default right panel width.
pub const JITTER_THRESHOLD_PX: f32 = 1.0; // Jitter threshold to avoid writing prefs every frame (pixels).

// ─── Public API Helper Functions ───────────────────────────────────
pub fn left_sidebar_range(screen_w: f32) -> SizeRange {
    use left_sidebar::*;
    SizeRange::compute(screen_w, MIN_FLOOR, MIN_FRACTION, MAX_FRACTION, MAX_SLACK)
}

/// Height range of the bottom panel for a central region `total_h` tall.
pub fn bottom_panel_range(total_h: f32) -> SizeRange {
    use bottom_panel::*;
    SizeRange::compute(total_h, MIN_FLOOR, MIN_FRACTION, MAX_FRACTION, MAX_SLACK)
}

pub fn right_sidebar_range(screen_w: f32) -> SizeRange {
    use right_sidebar::*;
    SizeRange::compute(screen_w, MIN_FLOOR, MIN_FRACTION, MAX_FRACTION, MAX_SLACK)
}

/// Window width below which the right panel (at its minimum width) plus the left panel
/// (`left_w` wide) would squeeze the canvas under `CANVAS_MIN_W`, so the right panel collapses.
pub fn right_collapse_below(left_w: f32) -> f32 {
    left_w + right_sidebar::MIN_FLOOR + CANVAS_MIN_W + PANEL_LAYOUT_SLACK
}

/// Window width below which the left panel (at its minimum width) plus the right panel's rail
/// would squeeze the canvas under `CANVAS_MIN_W`, so the left panel collapses too.
pub fn left_collapse_below() -> f32 {
    left_sidebar::MIN_FLOOR + RAIL_THICKNESS + CANVAS_MIN_W + PANEL_LAYOUT_SLACK
}

/// Where the center panel's top-bar strips go, and how much height they take.
pub struct TopBarRects {
    pub left: egui::Rect,  // scene name
    pub right: egui::Rect, // Undo / Redo / Discard / Save
    pub height: f32,       // total height to reserve
}

/// One row (name | actions) when it fits; otherwise two rows, with the name on top and the
/// actions underneath, so nothing collapses to zero width or gets clipped on a narrow canvas.
pub fn top_bar_rects(full: egui::Rect, row_h: f32, row_gap: f32) -> TopBarRects {
    let avail = full.width().max(0.0);
    let size = |w: f32| Vec2::new(w, row_h);
    let right_w = top_bar::RIGHT_STRIP_W.min(avail);

    if avail >= top_bar::LEFT_MIN_W + top_bar::RIGHT_STRIP_W {
        let left = egui::Rect::from_min_size(full.min, size(avail - right_w));
        let right = egui::Rect::from_min_size(egui::pos2(left.max.x, full.min.y), size(right_w));
        TopBarRects {
            left,
            right,
            height: row_h,
        }
    } else {
        let left = egui::Rect::from_min_size(full.min, size(avail));
        let right = egui::Rect::from_min_size(
            egui::pos2(full.max.x - right_w, full.min.y + row_h + row_gap),
            size(right_w),
        );
        TopBarRects {
            left,
            right,
            height: row_h * 2.0 + row_gap,
        }
    }
}

/// Gap between the stage editor's side panel and the window edges (matches the form's margin).
pub const STAGE_EDITOR_PANEL_GAP: f32 = 8.0;

/// Width of the expanded HKX preview panel (gap included).
pub fn stage_editor_preview_w() -> f32 {
    stage_editor_window::PREVIEW_W + STAGE_EDITOR_PANEL_GAP
}

/// Width of the collapsed HKX preview rail (gap included).
pub fn stage_editor_rail_w() -> f32 {
    RAIL_THICKNESS + STAGE_EDITOR_PANEL_GAP
}

/// Fixed stage editor window size: the form plus the HKX preview rail or panel.
pub fn stage_editor_window_size(preview_open: bool) -> Vec2 {
    use stage_editor_window::*;
    let side = if preview_open {
        stage_editor_preview_w()
    } else {
        stage_editor_rail_w()
    };
    Vec2::new(DEFAULT_W + side, DEFAULT_H)
}

/// Pin `ui` to exactly its currently-available region so content inside it can never expand
/// the containing panel's response rect and spill past a sibling panel's boundary.
pub fn clamp_ui_to_available(ui: &mut egui::Ui) {
    let w = ui.available_width().max(0.0);
    let h = ui.available_height().max(0.0);
    ui.set_max_size(Vec2::new(w, h));
    ui.set_clip_rect(ui.max_rect());
}

/// Run `add_contents` in a child ui pinned to exactly the currently-available rect.
///
/// Anything that overflows is clipped and is never reported back to the parent. A resizable
/// egui panel remembers the size its content actually took, so without this a widget that is a
/// few pixels too wide makes the panel grow every frame until it hits its max width.
pub fn pinned_child<R>(
    ui: &mut egui::Ui,
    id_salt: &str,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let rect = ui.available_rect_before_wrap();
    let layout = *ui.layout();
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id_salt)
            .max_rect(rect)
            .layout(layout),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    let _ = ui.advance_cursor_after_rect(rect);
    add_contents(&mut child)
}

/// Clamp `current` into `range`, and report whether it moved enough to be worth persisting.
/// Avoids writing prefs to disk on sub-pixel jitter every frame.
pub fn changed_enough_to_save(current: f32, saved: f32, range: SizeRange) -> Option<f32> {
    let clamped = range.clamp(current);
    if (clamped - saved).abs() > JITTER_THRESHOLD_PX {
        Some(clamped)
    } else {
        None
    }
}

/// Ease-out cubic for panel animations.
pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Lay `add_contents` out at its full `full_size` (anchored top-left of the available rect) but
/// clip it to what is currently available. Used while a panel animates open/closed so the content
/// is revealed rather than reflowed.
pub fn reveal_child(ui: &mut egui::Ui, full_size: Vec2, add_contents: impl FnOnce(&mut egui::Ui)) {
    let visible = ui.available_rect_before_wrap();
    let full = egui::Rect::from_min_size(visible.min, full_size);
    let layout = *ui.layout();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(full).layout(layout));
    child.set_clip_rect(visible.intersect(ui.clip_rect()));
    add_contents(&mut child);
}
