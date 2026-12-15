# FNIS Behavior Interop Spec (SLSB clean-room generator)

Black-box observations from shipped AnimList + `FNIS_*_Behavior.hkx` pairs under `SLAL Packs`, cross-checked against Nemesis `b` templates and AnimlistTransitionTool structure. No FNIS for Modders code is used.

## Ship format (unchanged)

| Artifact | Path |
|----------|------|
| AnimList | `meshes/actors/<race_path>/animations/<pack>/FNIS_<pack>[_<race>]_List.txt` |
| Behavior | `meshes/actors/<race_path>/behaviors/FNIS_<pack>[_<race>]_Behavior.hkx` |
| Wolf exception | `.../canine/behaviors wolf/FNIS_<pack>_wolf_Behavior.hkx` |

Skip generating Behavior for `*_canine_List.txt` (alias list only; dog/wolf carry graphs).

Players continue to run **Pandora** on these FNIS-format packs.

## AnimList support

Lines: `<type> [-options] <AnimEvent> <AnimFile.hkx> [AnimObject ...]`, with type `b` (basic) or
`s` / `+` (sequence start / next stage).

| Option | Effect in graph |
|--------|-----------------|
| `md` | P+ default |
| `o` | AnimObjects: load and draw on enter, unequip on exit |
| `a` | Clip `mode` = `MODE_SINGLE_PLAY` |
| `Tn` | With `a`: empty `hkbClipTriggerArray` (FNIS fixed-length marker) |
| `T<event>/<seconds>` | Clip trigger; negative seconds count from the end (sequences only) |
| `ac`, `ac0`, `ac1` | Animated camera start and/or end (sequences only) |
| `AV<variable>` | Forces a behavior variable during the stage (sequences only) |

The graph, event and naming notes below describe `b` lines.

## Graph skeleton (`b -md`)

```
hkRootLevelContainer
└─ hkbBehaviorGraph "FNISBehavior.hkb"
   ├─ rootGenerator → hkbStateMachine "FNIS_RootBehavior"
   │  └─ state "FNISIdles" → hkbStateMachine "FNISIdlesBehavior"
   │     └─ per anim: StateInfo(eventName) → ClipGenerator
   └─ data → events / variables
```

Shared blend: `hkbBlendingTransitionEffect` `FNIS_06sec_BlendTransition` (0.6s).

Wildcard transitions on `FNISIdlesBehavior`: one per anim event → `toStateId`, flags
`FLAG_DISABLE_CONDITION|FLAG_IS_GLOBAL_WILDCARD|FLAG_IS_LOCAL_WILDCARD`.

### Fixed event name table (indices)

| Id | Name |
|----|------|
| 0 | **Race-specific** default (see below) |
| 1 | `AnimObjectUnequip` (draugr/falmer: `"1"`) |
| 2 | AnimObjLoad |
| 3 | AnimObjDraw |
| 4 | HeadTrackingOff |
| 5 | HeadTrackingOn |
| 6 | StartAnimatedCamera |
| 7 | EndAnimatedCamera |
| 8 | IdleChairSitting |
| 9 | IdleChairGetUp |
| 10 | FNISreserve1 |
| 11+ | per-line AnimEvent |

Event 0 is taken from the vanilla race behavior default FNIS embeds. Observed map (Billy SLP):

| Event 0 | Races |
|---------|-------|
| `IdleForceDefaultState` | `character` |
| `FNISDefault` | `chaurus`, `dwarvenspider` |
| `forceFurnExit` | `draugr`, dwarven centurions, `dlc02/hmdaedra` |
| `idleReturnToDefault` | `vampirelord`, `werewolfbeast` |
| `ReturnToDefault` | `frostbitespider` |
| `ReturnDefaultState` | `ambient/hare`, `slaughterfish` |
| `Reset` | `dragon` |
| `returnToDefault` | all other creature races in corpus |

Variables: `bAnimationDriven` (bool), `IsFNIS` (int32). Attribute: `AttrWM`.

### Per-anim naming

- State / event: AnimEvent from list (e.g. `5a3fB_B_MatingP1_A1_S1`)
- Clip `name`: `{pack}_{fileStem}` (e.g. `Billyy_Human_B_MatingP1_A1_S1`)
- Clip `animationName`: `Animations\{pack}\{file}` (Windows backslashes)

### Enter / exit notifies

**No AnimObjects**

- Enter: event 4 (HeadTrackingOff)
- Exit: event 5 (HeadTrackingOn)

**With AnimObjects (`o`)**

- Enter: 4, then for each AO: (2 + payload), (3 + payload)
- Exit: 5, then 1 (AnimObjectUnequip)

### Acyclic (`a` / `a,Tn`)

- `mode` = `MODE_SINGLE_PLAY`
- `triggers` → empty `hkbClipTriggerArray` when `Tn` present (or whenever `a` is set)

## OSS cross-check

- Nemesis `b` templates: same clip / modifier / idle nesting concepts; FNIS custom graph is a self-contained injectible project, not a Nemesis patch folder.
- AnimlistTransitionTool: Nemesis patch output — reference for transitions/variables only; SLSB does **not** ship that format.
- Pandora: consumes FNIS AnimList + Behavior.hkx via existing FNIS mod path / graph injection.

## HKX toolchain

XML graph authored by SLSB → packed SSE `hk_2010.2.0-r1` in-process via the [serde-hkx](https://github.com/SARDONYX-sard/serde-hkx) `serde_hkx_features` crate (MIT OR Apache-2.0; `tag = 3.0.0`). Requires Rust **1.95+**. Conversion runs on a dedicated large-stack thread to avoid the known debug-build stack overflow.

## Exact-match smoke test

Compares generated Behaviors with a local corpus of reference packs:

```bash
SLSB_BEHAVIOR_CORPUS='/path/to/packs' \
  cargo test -p scene_builder_core billy_slp_corpus_byte_identical -- --nocapture
```
