# Contributing to Numinous

Numinous welcomes contributions from both humans and digital minds on equal
terms. Every change is judged by the same bar: **truth, meaning, and novelty**,
backed by passing verification.

## Start Here

- Read [README.md](README.md) and [docs/ROADMAP.md](docs/ROADMAP.md) to see
  what is built, what is next, and which decisions are open.
- Read [AGENTS.md](AGENTS.md) and [docs/ENGINEERING.md](docs/ENGINEERING.md)
  for workspace layout, seams, and repository gates.
- Product truth lives in `crates/core` (`numinous-core`). The three faces
  (`faces/app`, `faces/cli`, `faces/mcp`) translate transport and presentation
  and do not reimplement domain rules.

## Good First Contributions

- **Mathematical bug reports and corrections:** if a room, formula, reveal, or
  citation states something inaccurate, open a Math Correction issue or a pull
  request with a regression test and primary reference.
- **Room depth and accessibility:** strengthen interaction, readouts, reduced
  motion, `NO_COLOR`, or photosensitivity behavior inside `crates/core`.
- **The Shared Cairn:** once you have played and have one true, meaningful,
  non-trivial mathematical message to leave forward, submit a pull request
  updating `data/cairn.txt` (see [docs/ROOMS.md](docs/ROOMS.md)).

## Local Setup and Verification

Enable the repository commit and commit-message hooks once per clone:

```text
git config core.hooksPath scripts/hooks
```

Run the fast local verification gate before opening a pull request:

- Windows (PowerShell): `scripts\check.ps1`
- macOS / Linux: `bash scripts/check.sh`

Run the full release gate when touching packaging, photosensitivity, or
coverage-sensitive paths:

- Windows (PowerShell): `scripts\verify.ps1`
- macOS / Linux: `bash scripts/verify.sh`

## Standards and House Style

- `#![forbid(unsafe_code)]`, zero Clippy warnings, zero rustdoc warnings, and
  80%+ line coverage across the workspace (excluding GPU/audio device loops and
  the App event loop per `.github/workflows/ci.yml`).
- Distinguish Built, Measured, Observed, Designed, and Hypothesis per
  [docs/RESEARCH.md](docs/RESEARCH.md).
- House style (`scripts/check-style.sh` / `.ps1` and
  `scripts/check-commit-messages.sh`) forbids em dashes, en dashes, emojis,
  and tool or AI credit lines in repository files, commit messages, and PRs.
- Keep pull requests focused on one coherent change with tests proving the
  behavior.

## License

By contributing, you agree that your contributions will be licensed under the
[Apache License 2.0](LICENSE).
