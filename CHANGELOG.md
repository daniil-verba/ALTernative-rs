# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Base Cargo workspace: `alt-core`, `alt-gfx`, `alt-editor`, `alt-player`.
- ECS with Transform, Sprite, Velocity, Collider, Health, Tag, Script, Name,
  Parent/Children, Visibility components.
- Scene hierarchy and entity operations.
- `.alt_scene` serialization with `serde`, including legacy C++ file support.
- Camera, grid, sprite rendering, picking, and texture cache.
- egui/eframe editor shell with docking, menus, and a status bar.
- Hierarchy, Inspector, Content Browser, Debug, and Script Editor panels.
- Entity creation, file, and texture dialogs.
- Project export system (copies scenes, assets, and the player).
- `alt-player` CLI (`--project`, `--scene`, `--fullscreen`), project loading,
  scene-bounds framing, and WASD/arrow controls.
- CI workflow: `fmt`, `clippy`, and tests on Linux, Windows, and macOS.

### Changed

- Workspace version reset to `0.1.0` for the Rust port.

### Fixed

- (Phase 1) Restored workspace build.

## [0.0.0] — 2026-11-19

- Imported the initial Rust skeleton and began the port.
