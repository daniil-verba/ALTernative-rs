# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] — 2026-12-19

### Added

- Base Cargo workspace: `alt-core`, `alt-gfx`, `alt-editor`, `alt-player`.
- ECS with Transform, Sprite, Velocity, Collider, Health, Tag, Script, Name,
  Parent/Children, Visibility components.
- Entity generations (`index + generation`) and protection against dangling ids.
- Scene hierarchy and entity operations.
- World transforms: `Scene::world_transform`, `world_position`, and
  `set_world_position`; hierarchy affects rendering, picking, and selection.
- A hidden parent hides the entire subtree in the editor and in game.
- `.alt_scene` serialization with `serde`, including legacy C++ file support.
- Camera, grid, sprite rendering, picking, and texture cache.
- egui/eframe editor shell with docking, menus, and a status bar.
- Hierarchy, Inspector, Content Browser, Debug, and Script Editor panels.
- Entity creation, file, and texture dialogs.
- Play-in-Editor (F5): fixed-step scene simulation, WASD/arrow movement, and
  restoration of the original scene on stop.
- Shared `MovementInput` abstraction and `drive_entity` /
  `find_player_entity` systems for the editor and player.
- Project export system (copies scenes, assets, and the player).
- `alt-player` CLI (`--project`, `--scene`, `--fullscreen`, `--log`), project
  loading, scene-bounds framing, camera follow, and WASD/arrow controls.
- Undo/Redo history (`Ctrl+Z`, `Ctrl+Shift+Z` / `Ctrl+Y`) covering entity and
  component edits, viewport drags, hierarchy changes, and dialogs; continuous
  gestures coalesce into one undo step.
- CI workflow: `fmt`, `clippy`, and tests on Linux, Windows, and macOS.
- Release CI/CD workflow: pushing a `v*.*.*` tag verifies the workspace,
  builds prebuilt `alt-editor` and `alt-player` binaries for Linux, Windows,
  and macOS, packages the assets with them, and publishes archives, standalone
  binaries, and SHA-256 checksums to GitHub Releases.

### Changed

- Workspace version reset to `0.1.0` for the Rust port.
- Viewport dragging changes world position with parent transforms applied.
- Inspector shows the selected entity's parent and world position.
- Builds always use the authored scene, never the Play mode state.
- Textures replaced with original CC0 assets: `hero.png`, `companion.png`, and
  `logo.png`; SVG sources added under `assets/source/`.

### Removed

- Unused texture `Autorecessive_ru.png` and assets with unclear licensing
  (`Pyrene_adduct.png`, `tusur_logo.png`).

### Fixed

- (Phase 1) Restored workspace build.
- Parent transforms now apply to sprite rendering and selection.
- The player no longer requires a pre-existing `Velocity` component.
- Editor and player now use OpenGL (`glow`) by default, avoiding the wgpu
  `Invalid surface` crash on hybrid-GPU Wayland systems; wgpu can be enabled
  again with `ALT_RENDERER=wgpu`.
- Adding components from the inspector (Velocity, Collider, Health, Tag,
  Script, Visibility) now marks the scene modified and is undoable.
- Clicking "Change Texture" on an entity that already has a Sprite no longer
  marks the scene modified.
- Player log test now uses Windows-safe temporary directory names.

## [0.0.0] — 2026-11-19

- Imported the initial Rust skeleton and began the port.
