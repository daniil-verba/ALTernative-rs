# Contributing

## Branches

- `main` — stable releases only. Updated only by merging `dev` as part of a
  release, together with a version tag (`vX.Y.Z`).
- `dev` — integration branch for ongoing development. Pull Requests target
  `dev`.
- `feat/<short-name>` — new features, branched from `dev`.
- `fix/<short-name>` — bug fixes, branched from `dev`.
- `chore/<short-name>` — infrastructure, documentation, dependencies,
  branched from `dev`.

Direct commits to `main` are forbidden. Changes reach `dev` through Pull
Requests, and `main` only through a release from `dev`.

### Releases

1. Update the workspace version in `Cargo.toml` and the changelog on `dev`;
   make sure CI is green (`fmt`, `clippy`, `test`).
2. Merge `dev` into `main`.
3. Tag the release on `main` (`vX.Y.Z`, matching the workspace version) and
   push the branch and tag.
4. The `Release` GitHub Actions workflow verifies the tag, builds prebuilt
   `alt-editor` and `alt-player` binaries for Linux, Windows, and macOS, and
   publishes archives, standalone binaries, and SHA-256 checksums to GitHub
   Releases.

## Commits

We use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```
feat(editor): add hierarchy drag and drop
fix(core): preserve collider data on scene load
test(serialization): cover legacy v1 scenes
docs: describe export pipeline
chore(ci): build on windows and macos
```

One commit — one logical change. Messages are in English; a body is optional.

## Pull Requests

1. Branch off the latest `dev`.
2. The PR targets `dev` and contains a description, a link to the Issue, and
   a verification plan.
3. Green `fmt`, `clippy`, and `test` are required.
4. A screenshot or GIF for UI changes.
5. Squash merge after review.
6. Changes reach `main` only during a release with a version tag.

## Code

- `cargo fmt` and `cargo clippy --workspace --all-targets -- -D warnings`.
- Public items are documented.
- Errors are returned via `Result`; no panics in user-facing flows.
- New systems are covered by tests.
- Cross-platform: no `unwrap()` on these paths, no hardcoded `/` or `\`, no
  Windows-only APIs without `cfg`.

## Issues

- Bug: reproduction steps, expected/actual behavior, OS, version.
- Feature: goal, user scenario, acceptance criteria.
- Labels: `bug`, `feature`, `tech-debt`, `docs`, `good first issue`.

## License

By submitting a PR, you agree to the terms of the project's MIT license.
