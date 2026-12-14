# scene_builder_app

Primary desktop app for SexLab Scene Builder — a native egui + eframe UI.

## Run

```bash
cargo run -p scene_builder_app                 # debug
cargo build -p scene_builder_app --release     # release
```

## Main window layout

| Area | Contents |
|------|----------|
| Left sidebar | Pack metadata (name, author, version) and the scene list |
| Center | Graph canvas with the current scene's header (name, Add Stage, Save Changes) |
| Right sidebar | Scene tags, furniture settings (type, Allow Bed, Private) |
| Bottom panel | Scene positions — add/remove a position across all stages, pick its race |

## Graph canvas

Left-drag empty space to pan, drag a card to move it, zoom to cursor. Node cards are wired with
orthogonal (L/Z bend) edges with wrap vertices and arrowheads. The toolbox offers undo/redo,
center / fit / arrange (imports arrive auto-arranged, stacked or zeroed), node lock and zoom
controls over a soft major-lines-plus-dots grid.

## Stage editor

A blocking in-app modal (the main UI is dimmed while it is open) with tabs for stage tags and
position offsets, an Extra tab, and validation feedback. Supports SFW/NSFW presets, Basic and
Sequence stage types, and SLAL flags.

## Menus and shortcuts

| Action | Shortcut |
|--------|----------|
| New / Open | `Ctrl+N` / `Ctrl+O` |
| Save / Save As | `Ctrl+S` / `Ctrl+Shift+S` |
| Export Both (SLSB + SLAL) | `Ctrl+B` |
| Preferences | `Ctrl+,` |

The **File** menu also imports SLAL packs and offset files, and opens **Preferences…**;
**Tools** enriches a project from FNIS or SLAnim sources; **Help** links the wiki,
Discord and donation pages.

## Logging

Logs always go to `scene_builder.log` in the app's local data folder (`SexLabSceneBuilder`).
Pass `--console` (or `-c`) on Windows to attach a console window as well.

## Linux notes

Needs a working OpenGL/EGL stack and windowing (X11 or Wayland). File dialogs use GTK via `rfd`.
