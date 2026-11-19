# Contributing

## Branches

- `main` — always green, protected.
- `feat/<short-name>` — new features.
- `fix/<short-name>` — bug fixes.
- `chore/<short-name>` — infrastructure, documentation, dependencies.

Direct commits to `main` are forbidden; changes land through Pull Requests.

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

1. Branch off the latest `main`.
2. The PR contains a description, a link to the Issue, and a verification plan.
3. Green `fmt`, `clippy`, and `test` are required.
4. A screenshot or GIF for UI changes.
5. Squash merge after review.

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
