# scene_builder_app

The desktop UI (egui + eframe). Run with `cargo run -p scene_builder_app`.

## Layout

| Area | Contents |
|------|----------|
| Left | Pack info and scene list |
| Center | Scene graph |
| Right | Scene tags and furniture |
| Bottom | Scene positions |

## Canvas

| Action | Mouse |
|--------|-------|
| Pan | Drag empty space, or middle-drag |
| Zoom | Scroll |
| Move a stage | Drag its card |
| Link stages | Drag from a card's border to another card |
| Re-route a link | Drag its arrowhead |
| Insert a stage | `+` on a link |
| Edit a stage | Double-click |
| More actions | Right-click a stage or link |

The stage editor opens in its own window: Stage, Positions and SLAL Specific sections, plus an
HKX preview. The preview needs an XPMSSE `skeleton.hkx` or `skeleton_female.hkx`.

## Shortcuts

| Action | Keys |
|--------|------|
| New / Open | `Ctrl+N` / `Ctrl+O` |
| Save / Save As | `Ctrl+S` / `Ctrl+Shift+S` |
| Export Both (SLSB + SLAL) | `Ctrl+B` |
| Preferences | `Ctrl+,` |

## Logs

Written to `scene_builder.log` in the `SexLabSceneBuilder` local data folder. On Windows,
`--console` (`-c`) also shows them in a console.
