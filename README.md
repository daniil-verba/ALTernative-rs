# ALTernative Engine (Rust)

A cross-platform 2D game engine with an ECS architecture, a built-in editor,
visual scripting, and a project build system.

A Rust rewrite of the abandoned C++/SFML project
[Noisy-J/ALTernative](https://github.com/noisy-j/ALTernative), preserving its
architecture and fixing accumulated issues.

> **Status: pre-alpha (Phase 0).** The workspace is assembled; build restoration
> and feature porting are in progress. `cargo build` may fail until Phase 1 is
> complete. See [ARCHITECTURE.md](ARCHITECTURE.md) and GitHub Milestones for the
> roadmap.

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

Already in the skeleton:

- ECS with Transform, Sprite, Velocity, Collider, Health, Tag, Script, Name,
  Parent/Children, Visibility components.
- Entity hierarchy and scenes.
- `.alt_scene` serialization with compatibility for the old format.
- Camera, grid, sprite rendering, selection, and object dragging.
- Dark theme and dockable editor panels.

In progress (see roadmap):

- Hierarchy, Inspector, Content Browser, Debug, and Script Editor panels.
- Undo/Redo, multi-selection, gizmos, prefabs.
- Full visual scripting VM.
- Project export and cross-platform player.
- Physics, animation, audio, particles.

## Quick start

Requires stable Rust (see `rust-toolchain.toml`) and the egui/eframe system
dependencies for your OS (on Linux, the typical X11/Wayland + OpenGL set).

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

## Editor controls

| Action | Key |
|---|---|
| Pan camera | MMB + drag (or Alt + LMB) |
| Zoom to cursor | Mouse wheel |
| Select entity | LMB |
| Move entity | LMB + drag |
| Context menu | RMB |
| Delete | Delete |
| Save | Ctrl+S |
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
- [ ] Phase 1 — buildability and minimal parity.
- [ ] Phase 2 — parity with the C++ editor.
- [ ] Phase 3 — core hardening and scene format v2.
- [ ] Phase 4 — editor UX: undo/redo, gizmos, prefabs.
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
