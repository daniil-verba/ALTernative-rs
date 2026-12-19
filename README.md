# ALTernative Engine (Rust)

A cross-platform 2D game engine with an ECS architecture, a built-in editor,
visual scripting, and a project build system.

A Rust rewrite of the abandoned C++/SFML project
[Noisy-J/ALTernative](https://github.com/noisy-j/ALTernative), preserving its
architecture and fixing accumulated issues.

> **Status: alpha (Phase 1 complete, Phase 2 in progress).** The workspace
> builds, the editor and player run, and scenes are saved and exported.
> Next steps are gizmos, prefabs, and the visual scripting VM.
> See [ARCHITECTURE.md](ARCHITECTURE.md) and GitHub Milestones for the roadmap.

## Why Rust

| Aspect | C++ version | Rust version |
|---|---|---|
| Platforms | Windows | Linux, Windows, macOS |
| Memory | Manual management, dangling references | Ownership and borrow checker |
| Serialization | Hand-written JSON, data loss | `serde`, v2 schema, atomic writes |
| Tests | None | Unit + integration + CI |
| Tooling | CMake, Visual Studio | Cargo, rustfmt, clippy, GitHub Actions |
| Editor | ImGui + SFML | egui + eframe |

## Features

Already in place:

- ECS with Transform, Sprite, Velocity, Collider, Health, Tag, Script, Name,
  Parent/Children, Visibility components.
- Entity generations: deleted ids never come back when indices are reused.
- Entity hierarchy: world transforms, inherited visibility, drag and drop.
- `.alt_scene` (v2) serialization with backwards compatibility for older files.
- Camera, grid, sprite rendering, selection, and object dragging.
- Hierarchy, Inspector, Content Browser, Debug, and Script Editor panels.
- Play-in-Editor (F5): run the scene without building, move with WASD/arrows,
  stop to restore the original scene.
- Shared input abstraction and movement systems for editor and player.
- Dark theme and dockable editor panels.
- Undo/Redo for scene edits, with coalesced drags and text input.

In progress (see roadmap):

- Multi-selection, gizmos, prefabs.
- Full visual scripting VM.
- Physics, animation, audio, particles.

## Quick start

Prebuilt archives and standalone binaries for Linux, Windows, and macOS are
published to
[GitHub Releases](https://github.com/daniil-verba/ALTernative-rs/releases).
Download the archive for your platform, extract it, and run `./alt-editor`
(`alt-editor.exe` on Windows) from the extracted directory; `alt-player`,
assets, and the example scene are included (`./alt-player` plays the example
scene). Standalone `alt-editor-*` and `alt-player-*` binaries are attached too
(run `chmod +x` on Linux/macOS and launch from a directory with `assets/` and
`scenes/`). No compiler is needed.

To build from source, install stable Rust (see `rust-toolchain.toml`) and the
egui/eframe system dependencies for your OS (on Linux, the typical
X11/Wayland + OpenGL set).

```bash
git clone https://github.com/daniil-verba/ALTernative-rs.git
cd ALTernative-rs

cargo build --workspace
cargo test --workspace
cargo run -p alt-editor
```

Run the player with a project:

```bash
cargo run -p alt-player -- --project ./builds/MyProject
```

The player accepts `--scene <name>`, `--fullscreen`, and `--log <file>`; the log
is appended on startup and on errors. The camera follows the player, and a
`Velocity` component is created automatically when the scene does not have one.

All textures in `assets/textures/` are original works created for this project
and released under CC0 1.0 (public domain). Editable SVG sources live in
`assets/source/`.

### Renderer

The editor and player use OpenGL (`glow`) by default. This works around a known
wgpu issue on hybrid-GPU Wayland systems where surface creation fails with
`Invalid surface`. To switch back to wgpu, set `ALT_RENDERER=wgpu`:

```bash
ALT_RENDERER=wgpu cargo run -p alt-editor
```

If wgpu picks the discrete GPU and crashes, `WGPU_POWER_PREF=low` prefers the
integrated GPU.

## Editor controls

| Action | Key |
|---|---|
| Pan camera | MMB + drag (or Alt + LMB) |
| Zoom to cursor | Mouse wheel |
| Select entity | LMB |
| Move entity | LMB + drag |
| Context menu | RMB |
| Start/stop play mode | F5 |
| Move player in Play mode | WASD / arrows |
| Exit Play mode | Escape |
| Undo | Ctrl+Z |
| Redo | Ctrl+Shift+Z / Ctrl+Y |
| Delete | Delete |
| Save | Ctrl+S |
| Save As | Ctrl+Shift+S |
| Open scene | Ctrl+O |
| New scene | Ctrl+N |
| Build project | Ctrl+B |

## Repository layout

```
crates/
  alt-core/     ECS, scenes, hierarchy, serialization, config, resources
  alt-gfx/      camera, rendering, texture cache, picking
  alt-editor/   egui editor: panels, dialogs, viewport
  alt-player/   game runtime
assets/         textures
scenes/         example scenes (.alt_scene)
docs/           documentation (as the project grows)
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for details.

## Roadmap

- [x] Phase 0 — repository, documentation, baseline.
- [x] Phase 1 — buildability and minimal parity.
- [ ] Phase 2 — parity with the C++ editor (in progress).
- [ ] Phase 3 — core hardening and scene format v2 (partially done: entity
  generations, world transforms, v2 serialization).
- [ ] Phase 4 — editor UX: undo/redo, gizmos, prefabs (partially done:
  undo/redo).
- [ ] Phase 5 — visual scripting and VM.
- [ ] Phase 6 — export, releases, v1.0 documentation.
- [ ] Phase 7 — physics, animation, audio, wgpu renderer.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). We use feature branches, Conventional
Commits, Pull Requests, and green CI.

## Authors

- **Noisy-J** — architecture, ECS, editor, build (C++ version).
- **egor417** — physics, gameplay, debugging (C++ version).
- **Daniil** — Rust port.

## License

MIT. See [LICENSE](LICENSE).
