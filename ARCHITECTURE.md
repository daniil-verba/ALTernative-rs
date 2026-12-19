# ALTernative Engine Architecture (Rust)

This document captures the target architecture of the Rust port and decisions
that should not change without explicit discussion.

## 1. Goals

1. Preserve the layered architecture of the C++ version: core → graphics → editor/player.
2. Preserve the ECS model, component set, and `.alt_scene` format.
3. Make the engine cross-platform (Linux, Windows, macOS).
4. Replace fragile parts (hand-written JSON, raw pointers, Windows-only build)
   with safe, testable solutions.
5. Provide an extensible foundation for physics, animation, audio, and scripts.

Not goals for v1.0: 3D, networked multiplayer, mobile platforms, tile-based
level editor.

## 2. Layers

```
┌─────────────────────────────────────────────────────────┐
│                       alt-editor                        │
│  app • panels • dialogs • viewport • gizmos • history   │
├──────────────────────────┬──────────────────────────────┤
│         alt-gfx          │         alt-script           │
│ camera • painter • cache │ graph • registry • VM        │
├──────────────────────────┴──────────────────────────────┤
│                        alt-core                         │
│ ECS • scene • hierarchy • serialization • project config│
│ resources • systems                                     │
├──────────────────────────┬──────────────────────────────┤
│        alt-player        │          alt-build           │
│ runtime • input • loop   │ export • manifest • package  │
└──────────────────────────┴──────────────────────────────┘
```

Dependencies point downward only. `alt-core` knows nothing about UI or graphics;
`alt-gfx` knows nothing about the editor; editor and player do not depend on each
other.

## 3. Crates

### `alt-core`
A pure library with no egui/eframe dependency.

- `entity` — entity identifiers. Target representation: index + generation so
  deleted entities do not come back when ids are reused.
- `components` — Vec2, Color and components: Transform, Sprite, Velocity, Tag,
  Script, Health, Collider, Name, Parent, Children, Visibility.
- `scene` — component storage, create/destroy, hierarchy, duplication, queries.
  Storage is one map per component (as in C++), with typed helper methods.
- `systems` — movement, render order, future systems.
- `serialization` — `serde` model for `.alt_scene`, versions, migrations, atomic writes.
- `config` — `project.alt_config`.
- `resources` — paths, extensions, asset scanning.

### `alt-gfx`
- `Camera` — world↔screen, pan, zoom to cursor.
- `TextureCache` — image decoding, `egui::TextureHandle`, invalidation.
- `paint_scene` — sprites, grid, bounds, colliders, selection.
- `pick_entity` — layer- and AABB-based picking.

For the MVP, rendering goes through `egui::Painter`. This gives one stack for
the editor and player and does not require a separate graphics backend. Later a
`Renderer` abstraction with a wgpu backend is added without changing the scene
API.

### `alt-script` (Phase 5)
- Graph model: nodes, pins, links, types.
- Node registry: events, flow, math, logic, transform, entity, debug.
- Type and cycle validation.
- VM with a step budget and error handling.
- JSON graph serialization embedded in the Script component.

### `alt-editor`
- `app` — application state, menus, docking, status bar, hotkeys.
- `panels` — viewport, hierarchy, inspector, content browser, debug, script editor.
- `play` — Play-in-Editor: scene snapshot, fixed step, player input, restoring
  the scene on stop.
- `dialogs` — files, textures, entity creation wizard, build.
- `history` — snapshot-based undo/redo with coalescing of continuous gestures.
- `settings` — persistent layout and settings.

Rule: every scene mutation performed by editor panels must be recorded with
`EditorApp::commit_edit` (discrete edits) or `EditorApp::commit_edit_grouped`
(continuous gestures) so undo/redo and the modified flag stay in sync. Play
mode mutates its temporary scene without recording history and restores the
pre-play snapshot on stop.

### `alt-player`
- Loading `project.alt_config` and the start scene.
- Game loop, input, camera, script execution.
- CLI: `--project`, `--scene`, `--fullscreen`, `--log`.

### `alt-build`
- Export: scenes, assets, config, player binary, manifest.
- Start scene and integrity validation.
- Cross-platform names and packaging (zip optional).
- Tests in temporary directories, without invoking `cargo` from code.

## 4. ECS

The model is deliberately close to the original: components live in separate
`HashMap`s. This is simple, predictable, and convenient for the editor. On top
of that we add:

- `Entity` with a generation (Phase 3).
- Typed `get/get_mut/insert/remove`.
- Query iterators (`query2`, `query3`) with no per-frame allocations.
- A render-order cache invalidated when layers change.

Hierarchy: `Parent`/`Children` store links, while world transforms are composed
from parents (`Scene::world_transform`). `set_world_position` converts a world
position into the parent's local space; the viewport uses it while dragging.
A hidden parent hides its entire subtree. In the C++ version, hierarchy was
organizational only; in the Rust version, it affects rendering, picking, and
eventually physics.

`Transform` composition is position + rotation + component-wise scale. With a
non-uniformly scaled parent and a rotated child, the exact affine matrix would
contain shear, which the model does not represent; this is a deliberate
approximation, as in most 2D engines.

## 5. Scene format

The current `.alt_scene` is JSON with `version`, `sceneName`, and an `entities`
array. Each entity contains `id`, `name`, `parent`, `transform`, and optional
components.

Rules:

1. Version 2 adds all components (Script, Visibility, full Collider/Health), but
   the loader must read version 1.
2. Texture paths are normalized to `/`; Windows separators are supported.
3. Writes are atomic: temporary file in the same directory + rename.
4. Unknown fields are preserved or ignored with a warning — never panic.
5. Load errors are typed (`thiserror`), including file and entity context.
6. Entity order is stable (sorted by id) so Git diffs stay meaningful.

## 6. Game loop

- Editor: immediate-mode UI, updated every frame; movement only in PIE.
- Play-in-Editor (F5) clones the scene, simulates it with a fixed step, and
  restores the snapshot on stop; saving and building during playback operate on
  the authored scene only.
- Player: fixed simulation step (60 Hz) + render interpolation.
- Delta time is clamped from above so minimizing the window does not "teleport"
  objects.
- Input is abstracted: `MovementInput` and the `drive_entity` /
  `find_player_entity` systems instead of raw keys in gameplay logic.

## 7. Build and export

1. Scenes and assets are copied to the output directory.
2. `project.alt_config` is generated with `start_scene` and version.
3. The player binary is copied and renamed for the project.
4. A manifest is written with version and file list.
5. Errors are returned as `Result`; the log is shown in the dialog.

## 8. Quality

- `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` on three OSes.
- Tests: ECS, hierarchy and world transforms, serialization (round-trip + legacy
  + corrupted files), movement systems and player lookup, VM, export in tempdir.
- No `unwrap()` on user-reachable execution paths; errors go to UI and logs.
- Public APIs are documented with `//!` and `///`.

## 9. Decisions requiring agreement

- `Entity` representation (generation handles) — Phase 3.
- Script graph format and node set — Phase 5.
- Migration to the wgpu renderer — after v1.0.
