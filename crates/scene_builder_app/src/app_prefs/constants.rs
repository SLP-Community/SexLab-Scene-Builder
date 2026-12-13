//! Shared constants used throughout the app.

pub const APP_TITLE: &str = "SexLab Scene Builder";
pub const LOCAL_DIR_NAME: &str = "SexLabSceneBuilder";

// ─── Graph Canvas & Layout ────────────────────────────────────────
pub const ZOOM_MIN: f32 = 0.25; // Minimum allowed zoom level.
pub const ZOOM_MAX: f32 = 5.0; // Maximum allowed zoom level.
pub const GRAPH_ZOOM_OUT_FACTOR: f32 = 0.8; // Zoom-out multiplier applied per toolbar button click.
pub const GRAPH_ZOOM_IN_FACTOR: f32 = 1.2; // Zoom-in multiplier applied per toolbar button click.
pub const SCROLL_ZOOM_SENSITIVITY: f32 = 0.00105; // Scroll-zoom sensitivity exponent base.

pub const GRID_MIN_SCREEN_STEP: f32 = 20.0; // Minimum screen-space grid step before grid jumps to next coarser level.
pub const GRID_MAX_STEP_MULTIPLIER: f32 = 64.0; // Maximum multiplier applied to the base grid step when coarsening.
pub const GRID_DOT_RADIUS: f32 = 1.0; // Radius of each grid dot in screen pixels.
pub const DEFAULT_GRID_COLS: usize = 4; // Default number of columns when laying out nodes in a grid.
pub const MAX_STAGES_PER_ROW: usize = 7; // Maximum stages per row in auto-layout when no canvas width is known.
pub const BRANCH_SUB_COL_FRACTION: f32 = 0.28; // Fraction of LAYOUT_H_GAP used for sub-column offset in branching layouts.

pub const EDGE_STROKE_BASE: f32 = 1.6; // Edge stroke base width (un-zoomed).
pub const BIDIR_EDGE_STROKE_BASE: f32 = 2.0; // Bidirectional edge stroke base width (un-zoomed).
pub const EDGE_STROKE_ZOOM_MIN: f32 = 0.6; // Zoom clamp range for edge strokes.
pub const EDGE_STROKE_ZOOM_MAX: f32 = 1.6;
pub const EDGE_HIT_DIST: f32 = 6.0; // Maximum distance from edge path to register a hit.

pub const DEFAULT_NODE_ORIGIN_X: f32 = 40.0; // Default X position for new nodes in the graph.
pub const DEFAULT_NODE_ORIGIN_Y: f32 = 40.0; // Default Y position for new nodes in the graph.
pub const NODE_CULL_MARGIN: f32 = 60.0; // Off-screen culling margin (world units * zoom) around each node.

pub const FIT_VIEW_PADDING: f32 = 48.0; // Padding around content when fitting the view.
pub const FIT_VIEW_MAX_ZOOM: f32 = 2.5; // Hard cap on zoom level during fit-view (never zoom in past this).
pub const AUTO_FIT_MAX_ZOOM: f32 = 1.0; // Automatic fit (launch / scene switch) never zooms in past this; the Fit button still can.
pub const AUTO_FIT_MIN_W: f32 = 120.0; // Minimum canvas dimension (both axes) before the auto-fit triggers.
pub const AUTO_FIT_MIN_H: f32 = 80.0;
pub const TOOLBAR_FIT_MIN_CANVAS: f32 = 32.0; // Minimum canvas dimension before the toolbar "Fit" action is allowed.

// ─── Input Speeds & Drag Settings ─────────────────────────────────
pub const DRAG_THRESHOLD: f32 = 4.0; // Minimum pointer movement before a drag is initiated (pixels).
pub const FURNITURE_OFFSET_RANGE: f32 = 200.0; // Furniture X/Y/Z slider rail spans -N..=N (typed values may exceed it).

pub const SCALE_RANGE_MIN: f32 = 0.1; // Position scale: smallest allowed value and the left end of the slider rail.
pub const SCALE_RANGE_MAX: f32 = 2.0; // Right end of the slider rail only; typed values may exceed it.

// ─── Limits, Thresholds & Undo ────────────────────────────────────
pub const GRAPH_UNDO_DEPTH: usize = 64; // Maximum number of undo snapshots kept for the graph canvas.
pub const LOCAL_UNDO_DEPTH: usize = 50; // Local (stage editor) undo stack depth limit.
pub const PACK_UNDO_DEPTH: usize = 64; // Maximum number of undo steps kept for project, scene and stage-update changes.
pub const UNDO_COALESCE_IDLE_S: f64 = 0.6; // Idle time (seconds) after which a new undo snapshot is recorded (coalesces rapid edits into one step).

pub const NAV_TEXT_CHAR_LIMIT: usize = 100; // Character limit for the navigation text field.
pub const SCENE_NAME_CHAR_LIMIT: usize = 30; // Character limit for scene name field in the center panel.

pub const MAX_SCENE_POSITIONS: usize = 5; // Maximum number of actor positions for a scene.
pub const MAX_POSITION_CARDS: usize = 5; // Maximum number of position cards shown (clamped upper bound).

// ─── Toasts ───────────────────────────────────────────────────────
pub const TOAST_ERROR_TTL: f64 = 8.0; // Time-to-live for error toasts (seconds).
pub const TOAST_DEFAULT_TTL: f64 = 5.0; // Default time-to-live for non-error toasts (seconds).
pub const TOAST_REPAINT_MS: u64 = 250; // Repaint interval while toasts are visible (milliseconds).

// ─── Progress Fractions (Export/Import) ───────────────────────────
pub const PROGRESS_EXPORT_INITIAL: f32 = 0.1; // Initial progress fraction when starting an export.
pub const PROGRESS_EXPORT_WRITING: f32 = 0.3; // Progress fraction once file writing begins.
pub const PROGRESS_IMPORT_INITIAL: f32 = 0.1; // Progress fraction for import/enrich initial phase.
pub const PROGRESS_ENRICH_FNIS: f32 = 0.2; // Progress fraction for FNIS enrich initial phase.

// ─── Theming & Visuals ────────────────────────────────────────────
pub const SELECTION_ALPHA: u8 = 64; // Alpha for selection bg fill (accent-derived).
pub const ACTIVE_WIDGET_ALPHA: u8 = 48; // Alpha for active widget fill (accent-derived).
pub const SLAL_SWITCHER_FILL_ALPHA: u8 = 0; // Alpha for the SLAL pack switcher's accent-tinted fill.

pub const SHADOW_DARK_BLUR: u8 = 16; // Dark-mode window shadow: blur.
pub const SHADOW_LIGHT_BLUR: u8 = 12; // Light-mode window shadow: blur.

pub const SECTION_CARD_GAMMA_DARK: f32 = 0.55; // Section card stroke gamma (dark mode).
pub const SECTION_CARD_GAMMA_LIGHT: f32 = 0.35; // Section card stroke gamma (light mode).

// ─── Static Strings ───────────────────────────────────────────────

pub const REPO_URL: &str = "https://github.com/SLP-Community/SexLab-Scene-Builder";
pub const DISCORD_URL: &str = "https://discord.gg/JPSHb4ebqj";
pub const WIKI_URL: &str =
    "https://slp-community.github.io/SexLab-Wiki/slsb/creating-packs-using-slsb/";
pub const PATREON_URL: &str = "https://www.patreon.com/ScrabJoseline";
pub const KOFI_URL: &str = "https://ko-fi.com/scrab";
pub const KOFI_MISS_URL: &str = "https://ko-fi.com/misscorruption";

pub const INFO_FLAG_VAMPIRE: &str =
    "Vampire position. This position will only be accessible to actors in vampiric state.";
pub const INFO_FLAG_UNCONSCIOUS: &str =
    "Unconscious position, for actors in asleep, drunk, or dead actor states.";
pub const INFO_FLAG_SUBMISSIVE: &str = "Submissive position, such as male in femdom scenes.\n\
                                                This flag does not indicate non-con, that is, Submissive ≠ Victim.";

pub const INFO_MARK_AS_ROOT: &str =
    "Mark as root: this stage becomes the scene's starting point.\n\
                                             Every scene needs exactly one root stage.";
