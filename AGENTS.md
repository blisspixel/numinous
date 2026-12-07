# Numinous

Numinous is a Rust workspace: a headless core (`crates/core`) with three faces
(App, CLI, MCP server in `faces/`), plus `crates/gpu`, `crates/audio`, and
`crates/broadcast`. Mathematics as a shared language, made playable, for humans
and digital minds as peers. The rooms are the product, Studio multiplies them,
and progression is ceremony rather than a gate on play or study. Start with
`README.md` and `docs/ROADMAP.md` (if they disagree on what is built or next,
`docs/ROADMAP.md` wins).

## Layout and seams

- **Product truth lives in `numinous-core`**: rooms, grading, persistence,
  Studio capsules, Journey, study content, and protocol-neutral request types.
  The three faces translate transport and presentation and never reimplement
  domain rules.
- **Rust is the default** for product code and maintained tooling. Use Python
  only when Rust is a poor fit, with the reason recorded in its owner doc;
  scripts drive compiled binaries as black boxes and never own domain facts.
- **Find before adding**: reuse the existing helper, parser, persistence path,
  or catalog. Source stays in `crates/` and `faces/`; user docs live in `docs/`;
  the root keeps only standard entry and Cargo/config files.
- **Sources of truth**: source, tests, and lockfiles outrank prose. Direction
  is `docs/NORTH_STAR.md`, scope boundary is `docs/SCOPE.md`, standards are in
  `docs/ENGINEERING.md`.
- **Agent scratch directory**: `.agent/` (also `logs/` and `renders/` are
  gitignored and must never be committed).

<!-- agent-baseline v1. Shared across repositories. Edit the canonical copy, not this block. -->
## Working agreements

### Start tidy, stop tidy
Work here may come from several agent tools, and sessions can end partway through a task.
- **Check first.** Before new work, run `git fetch --prune`, then check `git worktree list`, local and remote branches, and open PRs. Finish, merge or park leftover work instead of starting a parallel attempt. Squash merges hide merged work from ancestry, so check PR state, not only `git branch --merged`.
- **Checkpoint and hand off.** Commit and push at meaningful checkpoints. Before stopping, leave a short handoff note in the PR or commit message saying what is done and what is next.
- **Keep the tree clean.** Fixtures, scratch scripts, logs and generated output go only in the designated test or temp locations or this repository's gitignored agent scratch directory. Remove scratch artifacts before finishing.
- **Leave no orphans.** Merge promptly, delete merged branches, and close finished PRs and issues. Remove a worktree or branch only once its work is merged or pushed, never with `--force`. Run `git worktree prune` for entries whose directories are gone.
- **Goal state.** One `main` with CI passing. Never leave `main` red or work stranded on a side branch.
- **Ask when unclear.** If it is unclear whether leftover work should be finished, kept or removed, stop and ask instead of guessing.

### Evidence over assertion
- Done means the repository's own checks pass on the exact revision and the evidence matches the claim: a test, a smoke run, a measurement. Say which commands ran and what they showed.
- The author of a change never certifies its own work. Tests you wrote or changed are judged by CI or an independent reviewer, not by your summary.
- Never weaken, skip or delete a check, test or lint rule to get green. Fix the root cause, or stop and report.

### Stay current
- Use the latest stable release of dependencies, toolchains, actions and base images. Pins and lockfiles exist for reproducibility and are bumped by automation; they are never a reason to stay on an old version.
- Never downgrade or pin back to make CI pass. A hold needs a reason, a linked upstream issue and an expiry date, and is tracked as debt.
- Fix security advisories by updating.

### Privacy, spend and CI
- Privacy first: no telemetry, analytics or phone-home code. Network calls only for the product's stated purpose.
- No paid service calls, cloud resources or new spend without the owner's explicit approval. Add a dependency only with a stated need.
- Private repositories run CI only on the self-hosted runners, with no hosted fallback. Public repositories never use self-hosted runners.
- Never cancel CI runs, and never set `cancel-in-progress: true`.

### Writing and attribution
- No AI or tool attribution anywhere: no `Co-authored-by` trailer naming a tool, model or bot, no "Generated with" lines, and no tool names as credit in commits, PRs, issues, release notes, comments or docs.
- No em dashes, en dashes or emoji in anything written to the repository or forge.
- Instruction files name no individuals. Say "the owner" or "the maintainer".
<!-- end agent-baseline v1 -->

## Verify

Enable the local commit and commit-message hooks once per clone:

```text
git config core.hooksPath scripts/hooks
```

Toolchain: pinned in `rust-toolchain.toml`. Do not restate the version here.

Fast local gate (Windows / macOS and Linux):

```text
scripts\check.ps1
bash scripts/check.sh
```

Full release gate (includes coverage, photosensitivity, and locked builds):

```text
scripts\verify.ps1
bash scripts/verify.sh
```

Core CI commands (from `.github/workflows/ci.yml`):

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p numinous-gpu --all-features --all-targets -- -D warnings
cargo test -p numinous-gpu --all-features --all-targets --locked
cargo clippy -p numinous-app --all-features --all-targets -- -D warnings
cargo test -p numinous-app --all-features --all-targets --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo test --workspace --doc --locked
cargo test --workspace --all-targets --locked
python3 scripts/python-quality.py
bash scripts/check-style.sh
```

## Repository gates

- **Code bar**: `#![forbid(unsafe_code)]`, zero Clippy or rustdoc warnings,
  80%+ line coverage under `cargo llvm-cov` (see `.github/workflows/ci.yml` for
  excluded device loops), no duplicated domain logic, no placeholders or dead
  code. Distinguish Built, Measured, Observed, Designed, and Hypothesis per
  `docs/RESEARCH.md`.
- **House-style enforcement**: `scripts/check-style.sh` / `.ps1` and
  `scripts/check-commit-messages.sh` reject dashes (U+2013/U+2014), emojis, and
  attribution in files and commit messages.
- **Packaged player docs**: a release archive ships only `PLAY.md`, `README.md`,
  `VERIFY.md`, and `plugins/numinous/skills/play-numinous/SKILL.md`. Nothing
  under `docs/` ships in the archive; player-facing facts belong in those four
  files, with full repository URLs for anything outside them.
- **Counts and MCP `next`**: route prose counts through `numinous_core::counted`
  and lock them against live data. Every structured MCP `next` (`tool` plus
  `arguments`) must work verbatim and be locked by a regression test.
- **Record outcomes and closeouts**: update `CHANGELOG.md` (`[Unreleased]`) and
  relevant `docs/ROADMAP.md` rows. Before an issue is closed, leave a short
  closeout note naming what changed or was decided, the core code or doc and
  PR/commit, which checks passed, failed, were blocked, or were not run (linked,
  not pasted logs), reconciled acceptance items, and any remaining limits or
  follow-up links.

## Deeper docs

- [README.md](README.md), [PLAY.md](PLAY.md), [VERIFY.md](VERIFY.md)
- [docs/README.md](docs/README.md), [docs/ROADMAP.md](docs/ROADMAP.md)
- [docs/ENGINEERING.md](docs/ENGINEERING.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- [docs/NORTH_STAR.md](docs/NORTH_STAR.md), [docs/SCOPE.md](docs/SCOPE.md)
- [docs/RESEARCH.md](docs/RESEARCH.md), [docs/QUALITY.md](docs/QUALITY.md)
