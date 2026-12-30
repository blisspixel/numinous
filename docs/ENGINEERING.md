# Engineering standards and code quality

The aim is code that can be defended from first principles: correctness,
clarity, and simplicity over cleverness. That is an aspiration, not a claim of
perfection. This document separates gates enforced today from hardening work
that still has to earn its place. The automated enforcement that exists lives
in `QUALITY.md` and `.github/workflows/ci.yml`.

## Toolchain and versions (study renderer updated 2026-09-05)

The current baseline is deliberate and green. A newer major release is a review
candidate, not an automatic upgrade. Compatible patch and minor lockfile
updates are kept current through reviewed PRs opened by hand; they must
pass the full gate. Direct major bumps stay measured roadmap work, not
automatic merges.

| Component | Enforced baseline | Notes |
| --- | --- | --- |
| Rust edition | **2024** | The current edition; use it from the first commit. |
| Rust toolchain | **1.101.0** | Exact developer and CI toolchain (`rust-toolchain.toml`). `rust-version` is `1.101`. CI does not keep a second, older compiler. |
| `wgpu` | **30.0.1** | Current GPU stack. The migration preserves unbucketed adapter limits and handles mapped-range failures as typed errors. This patch removes a per-frame Vulkan validation failure and resolves Metal color-space constants dynamically. |
| `winit`, `softbuffer` | **0.30.x, 0.4.x** | Current native window and software presentation path. |
| `cpal` | **0.18.2** | Current native audio I/O. Every PCM format is converted from the shared float mix; DSD remains explicitly unsupported. |
| `png`, `pollster`, `ureq` | **0.18.1, 1.0.1, 3.4.1** | Current image (also used in `faces/mcp` for opt-in `image: true` PNG), blocking-future, and synchronous HTTP baselines. HTTP redirects remain disabled for the credentialed music request and error bodies remain bounded. |
| `gilrs` | **0.11.2** | Current cross-platform gamepad input. Linux CI installs `libudev-dev`. |
| Study text | **cosmic-text 0.19.0**, **unicode-script 0.5.8**, **unicode-segmentation 1.13.3** | App-only shaping and grapheme handling, with explicit bundled Noto fonts. [Decision 1](decisions/0001-study-text.md) records costs and limits. |
| Broadcast authentication | **hmac 0.13**, **sha2 0.11** | The shared broadcast crate uses the standard HMAC-SHA256 construction for fresh, role-separated pairing proofs. Authentication stays outside the dependency-free core. |
| Test runner | **cargo test** | Enforced today. `cargo-nextest` is a possible speed improvement, not a current dependency. |
| Supply chain | **cargo-deny**, **cargo-audit**, and SPDX 2.3 | Deny and audit are enforced in CI. Tagged releases add a locked all-feature Rust graph plus exact packaged executable hashes and header-declared PE, ELF, and Mach-O imports, with a separate keyless attestation. Embedded per-binary Rust reachability remains planned hardening. |
| Coverage | **cargo-llvm-cov** | Tracked, not fetishized (see Testing). |

**Version hygiene:** commit `Cargo.lock`, build with `--locked` in CI,
centralize shared versions in `[workspace.dependencies]`, and update through
reviewed changes. Direct stack lines above are on their current general-
availability majors. Compatible transitive packages were refreshed on
2026-07-24 (including wayland-scanner with quick-xml 0.41, which cleared the
former temporary RUSTSEC ignores). No update bot runs on this repository:
Cargo and GitHub Actions bumps are checked and opened by hand, so every
commit on `main` has one human author.

**CI action pins (current):** `actions/checkout` v7.0.1,
`actions/upload-artifact` v7.0.1, `actions/download-artifact` v8.0.1,
`actions/attest` v4.2.2, `taiki-e/install-action` v2.87.10,
`actions/dependency-review-action` v5.0.0, `github/codeql-action` v4.38.0,
`cargo-deny` 0.20.2 through `taiki-e/install-action`, and
`dtolnay/rust-toolchain` pinned to commit `683b588c487a69d01f6c6ddf40f036ff682cc2c8`
(`v1`) with toolchain input `1.101.0`.
Bump pins through review when a manual check shows a newer release.

The release evidence for the major stack lines comes from the official
[`wgpu` 30.0.1 release](https://github.com/gfx-rs/wgpu/releases/tag/v30.0.1),
[`cpal` 0.18.2 release](https://github.com/RustAudio/cpal/releases/tag/v0.18.2),
and the published crate records for
[`png` 0.18.1](https://crates.io/crates/png/0.18.1),
[`pollster` 1.0.1](https://crates.io/crates/pollster/1.0.1), and
[`ureq` 3.3.0](https://crates.io/crates/ureq/3.3.0).

The broadcast authentication dependency supplies a maintained implementation
of the standard keyed MAC construction. Its
[HMAC API](https://docs.rs/hmac/0.13.0/hmac/) composes with the existing SHA-256
dependency. Pairing authenticates a fresh transcript before either face accepts
a session, and never sends the invitation's raw capability over the socket.

## Formatting and linting (zero-warning policy)

- **`rustfmt`** on everything; `cargo fmt --all --check` is a blocking CI gate. No unformatted code merges, ever. Style is not up for per-PR debate.
- **`clippy` at a strict level:** current CI runs `cargo clippy --workspace --all-targets -- -D warnings`, then compiles and tests the disabled-by-default GPU post spike with `--all-features`. Workspace-wide `--all-features`, selected `pedantic`, `nursery`, and `cargo` lints are hardening targets; opt out deliberately, per case, with a written reason.
- **`-D warnings` project-wide.** A warning is a bug that has not been fixed yet. CI is red on any warning.
- **Prefer `#[expect(lint, reason = "...")]` over `#[allow(...)]`** so that a suppression which is no longer needed becomes an error and gets cleaned up. Every suppression carries a `reason`.

## Language and idioms (edition 2024)

- **Rust owns product truth.** Gameplay rules, scoring, identity, defaults,
  persistence semantics, and protocol-neutral request behavior belong in the
  Rust workspace, normally in `numinous-core`. Faces translate transport and
  presentation around those shared types instead of reimplementing them.
- **Rust is the default for new code and maintained tooling.** Use another
  language only when Rust is a poor fit for the concrete task, such as a
  specialized analysis workflow whose established libraries materially reduce
  the work and risk. Record that reason at the tool's owner boundary. Familiarity
  or a shorter script alone is not enough. Documentation builders and reusable
  validators should use the existing Rust workspace when it is a reasonable fit.
- **Python stays outside the product boundary and needs that exception for new
  tooling.** Existing scripts may drive compiled
  executables as black boxes, inspect installers and release artifacts, collect
  study evidence, or check cross-platform packaging. A script must not become
  a second owner of domain rules. When a Python harness needs a product fact,
  expose that fact through a typed Rust interface or machine-readable artifact.
  Existing stable black-box harnesses remain supported; migrate them when their
  work requires a substantive change that makes the Rust boundary worthwhile.
- **Make illegal states unrepresentable.** Lean on the type system: newtypes over raw primitives (no primitive obsession, especially for units, ids, seeds, and mathematical quantities), enums for state, `#[non_exhaustive]` on public enums/structs where forward-compat matters.
- **All public types derive `Debug`** (and `Clone`/`PartialEq`/`Eq`/`Hash` where sensible). Follow the Rust API Guidelines for naming and common-trait implementation.
- **Errors are typed at library boundaries, contextual at the app.** Library crates return concrete error enums (`thiserror`-style); binaries/faces use a context-carrying error (`anyhow`/`eyre`-style). 
- **Avoid `unwrap` and `expect` in production paths.** Expected failures return
  errors. A workspace-wide lint does not enforce this yet, so promoting the
  relevant Clippy lints requires an inventory and deliberate exceptions first.
- **Prefer expressions, iterators, and exhaustive matches** over imperative sprawl; small pure functions; clear ownership; borrow over clone unless clarity wins.

## Unsafe-code policy

- **`#![forbid(unsafe_code)]` by default in every crate.** Because `wgpu`, `cpal`, and friends encapsulate the FFI, the overwhelming majority of our code should be 100% safe.
- The current workspace policy permits no local exception. A future need for
  unsafe code would require changing the workspace policy in a separately
  reviewed architectural decision, with focused tests and Miri where applicable.

## Workspace and module architecture

- A **Cargo workspace** with the crate layout in `ARCHITECTURE.md`, headless `core`, `rooms/*`, and the three `faces/*`, with shared versions in `[workspace.dependencies]`.
- **Enforce the dependency rules:** `rooms/*` depend on `core` only; the faces (`app`/`cli`/`mcp`) depend on `core`, never on each other. Consider `cargo-modules`/an architecture test to keep the graph honest.
- **Minimal public surface:** `pub(crate)` by default, `pub` deliberately; small, cohesive modules; no god-modules.

## Documentation standards

- `numinous-core` denies missing documentation. The other library crates inherit
  the workspace warning today. Promoting them to deny is unfinished hardening.
- **Doctests are real tests** and run in the local gates and CI; examples must
  compile and pass.
- **`cargo doc` builds clean under `-D warnings`;** the local gates and required
  CI quality job reject broken intra-doc links and other rustdoc warnings.
- **Architecture Decision Records (ADRs)** for consequential choices (the stack, Bevy-vs-bespoke, the Studio DSL, the sandbox model). A decision without a recorded rationale is a future argument waiting to happen.
- Comments explain **why**, not what; the code says what.

### What a downloaded package actually contains

A release archive carries four readable documents: `PLAY.md`, `README.md`,
`VERIFY.md`, and the packaged agent skill. Everything under `docs/` stays in the
repository. A player who installs from a release, and an agent playing from the
packaged skill, can read only those four.

So a release note that says something is documented has to point at one of them.
The alpha 22 note claimed the player manual explained a Journey counter. The
sentence had been written into `docs/PLAYING.md`, which no package carries, and
an external playtester found the mismatch by reading the packaged manual and not
finding it. When you write a player-facing fact, check which file a player can
actually open.

### Followable next

MCP structured `next` is a tool call a client can issue without editing:
`tool` plus `arguments`. Room doors, journal cues, Show, Studio keep, open,
and fork, plot and sing, and bundled experiments use that shape. A field
named `next` that carries a bare `id` instead of `arguments`, or that names
a tool the caller cannot invoke with the given payload, is not a door. A
regression that follows the returned pointer verbatim is the evidence. Do
not treat a comment, a release note, or a sentence in `docs/PLAYING.md` as
that evidence.

### The Python gates are linted, and typed by ratchet

Portable plugin and knowledge-export conformance use the exact validator
versions in `requirements-interoperability.txt`. Official plugin schemas are
kept as repository fixtures with source revision and digest metadata, so the
gate can validate offline. Canonical schema validation supplements the local
semantic contracts. A real YAML parser checks skill frontmatter and the
production MCP knowledge export, including escaping and correction lineage.
Protocol conformance does not establish that a particular host can discover
and load the plugin.

The scripts in `scripts/` decide whether a release ships, and for a long time
they were the least-checked code in the repository: no linter, no type checker.
Both now run in the local gate and in CI as `python-quality`.

Linting covers every file, because the whole directory passes and keeping it
that way costs nothing. Strict typing is a **ratchet** rather than a sweep.
Thirty-six of the scripts do not pass `mypy --strict`, and retrofitting them in
one pass would mean hundreds of hurried annotations and ignore comments, which
buys the appearance of rigor and none of it. So the declared set started with
every file that already passed and can only grow:

- a declared file that stops passing fails the gate, which is the guarantee;
- an undeclared file that **already** passes also fails it, which is what stops
  the set going stale while the directory improves around it.

Both rules are decided by running the checker, not by judgment, so there is
nothing to rubber-stamp. When you make a script type-clean, the gate tells you
to declare it and names it. When you write a new one, write it clean.

The checkers are pinned by exact version in `requirements-quality.txt` and
bumped deliberately, so a checker release cannot change what the gate means
overnight. That pins behaviour, not provenance: it is version pinning, not a
hash-verified supply chain, because pip resolves a different wheel per platform.

### Two registers for what a player reads

Numinous writes numbers to players in two different registers, and which one
you are in decides how the number is worded.

- **Prose** is a sentence a player reads: `Signals & Codes (1 room)`,
  `Touch changed 1 cell.`, `1 PLAY IN THIS LOCAL JOURNEY`. A sentence has to
  agree with its number, so route the count through `numinous_core::counted`,
  which takes a singular noun and adds the plural. Irregular plurals such as
  `entry` and `entries` are written out by the caller; the helper does not bend
  to fit them.
- **Instrument readouts** are the terse room status lines: `n=8  pairs=3`,
  `o={o}  pts={n}  DRAG:ORDER`. Fields are separated by two spaces, names carry
  the meaning, and the graders and status parsers depend on the exact shape.
  These are labels, not sentences. Leave them alone, and do not "correct" a
  label into a sentence.

This distinction has cost two releases. A count beside a plural noun reads
correctly until the count is one, and that first moment arrives when nobody is
rereading the line: the first wing that holds one room, the player's first
game. Both times a player found it, and the second time the fix was published
as a class fix after a sweep that covered only one face.

There is no automated gate for this, deliberately. A source scanner cannot tell
`3 rings` from `s=0.5  rings` without reading the sentence, so it either floods
the gate with false positives or grows an excuse list long enough that nobody
reads it. What is enforced instead is per-site: each corrected readout has a
regression written against live data, walking the real catalog or the real
rulebooks rather than a count copied down beside the code, because a copied
count is what let this survive twice. When you add prose with a count, add the
regression with it.

### Counts, versions, and links in the docs are locked

The same discipline applies to documentation, where the failure was quieter.
Every count lock used to be positive: a test asserted that the true phrase
appeared, and nothing failed on a wrong one beside it. So the roadmap kept
saying "41 tools" and five owner docs kept 354 or 355 rooms long after the
catalog grew. Three guards now hold the docs to live data:

- **Stale counts.** The census in `crates/core/src/prose_census.rs` reads
  every current Markdown document and returns every number stated in a locked
  phrase. Core requires the catalog and wing counts, the MCP face the tool
  inventory, and the App's screen matrix its size, each from live data. The
  changelog, release notes, packaged playtest records, evidence, and the frozen
  roadmap ledger are history and are not read.
- **Versions.** A bare version number in a current document states the current
  release and must equal the workspace version; a past release is named by its
  tag (`v0.4.0-alpha.9`) or as "alpha 9". README, the documentation map, and the
  roadmap must state the current version.
- **Packaged links.** `scripts/test-package-release.py` refuses a relative link
  in any shipped Markdown file to a path the release archive does not carry.
  Link those with a full repository URL instead.

The accessibility disclosure follows the same rule: the switches, `numinous
access`, and every room on the flash and color-free lists must appear in
`PLAY.md` as well as `docs/PLAYING.md`, because only one of them ships.

## Testing (the enforcement of `QUALITY.md`)

- **Runner:** `cargo test --workspace --all-targets --locked` is the current
  enforced runner. This includes example-target tests, such as the screen
  matrix's structural-oracle regressions. Consider `cargo-nextest` only when
  measured CI time justifies another tool.
- **Layers enforced now:** unit and integration tests, deterministic fixtures,
  direct invariants, hostile-input tests, end-to-end stdio coverage, and one
  release-profile performance harness for the five 0.3 flagships, plus one
  exact adjacent-revision dependency-migration receipt whose verifier runs in
  CI. Broader
  property-test, snapshot, GPU-golden, and nightly benchmark systems remain
  roadmap work until their dependencies and workflows exist in the repository.
- **Determinism is mandatory:** seeded RNG only, never ambient randomness or wall-clock time in logic; same seed, same result (so shares and tests reproduce exactly).
- **Coverage** is tracked with `cargo-llvm-cov` and read as a *smell detector*, not a target. The real metric is meaningful assertions on real behavior, not a percentage. We do not write tests to move a number.

## Continuous integration contract

`.github/workflows/ci.yml` is the only pull request and `main` entry point. It
fans out the quality, house-style, dependency-review, supply-chain,
RustSec audit, CodeQL, coverage, and three-platform build jobs, probes the
upcoming Ubuntu 26.04 runner with a locked workspace check, and calls the
release workflow to build and audit all four native packages. Linux jobs pin
`ubuntu-24.04`. Published Linux packages link glibc 2.39. macOS packages are
built and smoked on `macos-26` (Apple silicon) and `macos-15-intel` (Intel)
with `MACOSX_DEPLOYMENT_TARGET` set to 15.0 so macOS 15 Sequoia and newer
remain supported. [Decision 4](decisions/0004-package-platforms.md) records
that choice and why Intel left `macos-26-intel`.
CodeQL analyzes
Rust and workflow code with the extended security query suite. Its analysis and
ordinary-run upload must complete, but the presence of an alert does not itself
fail the action. Each build runner also drives a deterministic,
fully composed App frame
through the feature-gated production direct surface and retains a typed runtime
receipt. Those timings are explicitly informational and do not replace physical
pacing evidence. Every runner job has an explicit timeout and every checkout
disables credential persistence. The final `main CI` job uses `always()` and
succeeds only when every one of those dependencies succeeds. Branch protection
requires that single result, so the public gate has one stable name without
reducing the work behind it.

`.github/workflows/release-packages.yml` is the reusable package and closed-set
audit boundary. CI and manual previews call it with read-only authority. The
self-contained `.github/workflows/release-attest.yml` signer refuses any event
other than a tag push, validates the tag and `origin/main` ancestry itself, and
then invokes that audited build. It alone receives attestation authority and
semantically rechecks every archive, checksum, and the native SPDX document
before creating both attestations. It closes the final filename set before
uploading it once.
Publication downloads only that final set, rechecks the live remote tag, and
declares the `release` environment. Repository environment protection remains
a separate operator policy and is not implied by the workflow declaration. Any
change to this topology must update and pass
`scripts/test-release-workflow.py` before branch protection is changed.

## Performance discipline

- **Measure before optimizing.** Use focused timings or `criterion` benchmarks
  on hot paths. The app currently enforces an adaptive 33 ms room-render target
  on the measured Windows machine. `scripts/flagship-perf.ps1` and
  `scripts/flagship-perf.sh` enforce that p95 target for five category flagships
  when run on declared reference hardware; broader CI performance and soak
  budgets are planned in `QUALITY.md`. No optimization lands without evidence
  that it helped.
- **Close physical pacing evidence as a set.** Sensory Lift promotion requires
  the exact Windows, macOS, and Linux pair at 1080p and 1440p. Run
  `scripts/sensory-platform-set.py` over all six receipts so raw samples,
  identity, source parity, target coverage, and budgets are independently
  recomputed and bound before any feature default changes.
- **Documented release profile** (LTO, `codegen-units`, panic strategy, opt-level) with the reasoning; a `bench`/`profiling` profile for flamegraphs.
- Prefer clear code that the compiler optimizes well over hand-rolled cleverness; reach for `unsafe`/SIMD only with a benchmark that justifies it, behind the unsafe policy above.

## Supply chain and dependency hygiene

Broadcast pairing computes HMAC-SHA256 through `hmac` and `sha2`; their shared
`digest` dependency resolves `ctutils` 0.4.4, patched for
[RUSTSEC-2026-0385](https://rustsec.org/advisories/RUSTSEC-2026-0385.html).
Pairing's proof comparison remains `subtle::ConstantTimeEq`, so dependency
presence alone does not establish a timing exploit through that caller.
`Cargo.lock` contributes to the replay compatibility fingerprint: even a
dependency-only rebuild requires matching App and MCP builds. The proof format
and fail-closed pairing controls remain unchanged.

- **`cargo-deny`** enforces advisory, license, ban, and source policy on every
  push. The local release gate runs it when installed; CI never skips it.
- **`cargo-audit`** is a second, independent RustSec advisory check. CI runs it
  on every PR. Local `scripts/verify` runs it when `cargo-audit` is installed.
  Project ignores live in `.cargo/audit.toml` and must stay aligned with the
  advisory ignores in `deny.toml`. Add one only with a temporary reason and a
  named exit condition, then remove it when the dependency catches up. There is
  currently **one**: RUSTSEC-2026-0192, `ttf-parser` unmaintained, reached only
  through `cosmic-text` 0.19 and `fontdb` 0.23, which the App points at its
  three embedded Noto files and never at a system font. `fontdb` 0.24 dropped
  the crate, so the exception leaves with the first `cosmic-text` release that
  requires `fontdb` 0.24 or later. **`cargo-auditable`** release binaries
  remain planned hardening, not a current gate.
- **Dependency review** compares every pull request dependency diff against the
  dependency graph and rejects newly introduced moderate or higher known
  vulnerabilities in runtime, development, or unknown scopes. It does not post
  pull request comments and therefore needs no pull request write permission.
- **CodeQL** analyzes both Rust and GitHub Actions workflow code. The pinned
  matrix publishes results under a narrowly scoped security-events permission;
  alert triage remains a separate review because successful analysis does not
  mean the alert set is empty. GitHub Actions analysis currently carries
  GitHub's public-preview support status, so each pin review must recheck its
  limitations rather than treating that support boundary as settled. The
  photosensitivity ceiling is `flash_budget_scale`. Its previous name contained
  `cert`, and `rust/cleartext-logging` classified that call as certificate
  data wherever a status line or an assertion printed the speed. The value is
  a speed. Do not put `cert` back into that identifier.
- **Dependency updates are opened by hand.** No update bot is configured
  and Dependabot security updates are switched off at the repository, so no
  automation authors commits here. `cargo audit` and `cargo deny` in CI, and
  a periodic `cargo update --dry-run` plus a look at each pinned action's
  releases, are how a newer release is noticed. Compatible updates merge
  after the full CI gate. Breaking major bumps stay deliberate reviews.
- **Current posture (2026-09-05):** public `main` is green on deny and audit
  with the single documented `ttf-parser` exception above and no other ignores.
  The release audit creates and verifies a deterministic
  SPDX 2.3 inventory from exact `Cargo.lock` and `cargo metadata --locked
  --all-features`; a separate keyless statement binds it to every tagged archive.
  The inventory is source-derived and does not claim binary-native analysis.
  Standing repository security alerts should stay at zero; if an alert appears,
  fix or document a temporary ignore with an exit condition before claiming a
  clean supply chain.
- **Dependencies are minimal and vetted.** Each new dependency is justified in
  review; prefer well-maintained, widely-used crates; give extra scrutiny to
  unsafe-heavy deps (a CVE in an unsafe-heavy crate is more urgent than the same
  score in pure-safe code).

## Local threat model (security review baseline)

Numinous 0.3 targets a **local single-user desktop** deployment: the App, CLI,
and stdio MCP server run as ordinary user processes on the machine that owns
the play history. Hostile JSON on the MCP stdio boundary, oversized CLI input,
path and install provenance, and untrusted media decode are in scope. Remote
unauthenticated network MCP, multi-tenant OAuth, and cloud multi-player are
out of scope for this version unless productized later; claims about security
must name that boundary. Device-reported audio configuration is also treated as
untrusted: the output path rejects zero rates, zero channels, and sample rates
above 384 kHz before device-scaled rendering or mixer setup.

## CI gates (the merge bar)

Nothing merges red. On every PR, blocking:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`, plus all-feature
   Clippy and tests for `numinous-gpu` and `numinous-app` so the disabled direct
   presentation candidate cannot rot
3. `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`
4. `RUSTDOCFLAGS="-D warnings" cargo test --workspace --doc --locked`
5. `cargo test --workspace --all-targets --locked`
6. `bash scripts/check-style.sh`
7. `cargo deny check`
8. `cargo audit` (RustSec advisories; ignores in `.cargo/audit.toml`)
9. Dependency review rejects newly introduced moderate or higher known
   vulnerabilities on pull requests.
10. CodeQL analysis for Rust and GitHub Actions completes and uploads its
    results. Alert presence is reviewed separately and is not an automatic
    action failure.
11. `cargo llvm-cov --workspace --fail-under-lines 80 --ignore-filename-regex '(crates[\\/](gpu|audio)[\\/]|faces[\\/]app[\\/]src[\\/]main\.rs)'`
12. `cargo test --workspace --all-targets --locked` and
   `cargo build --workspace --locked` on macOS, Linux, and Windows
13. The native installer safety self-test on macOS, Linux, and Windows
14. Deterministic release-package regressions, plus four-platform release
    builds and disposable packaged-install smoke tests in the release workflow.
    Windows registration capture uses structured error codes, not localized
    command text. Restoration verifies typed values and subkeys, removes only
    additions, and retains the export on failure. Focused integration tests use
    unique disposable test-owned keys, never a player's registration. This is
    Python black-box qualification tooling, not product domain logic.
    Every installed package must render Times Tables through the CLI and complete
    modern MCP discovery, tool listing, and `play_room` from an isolated profile.
    Archive verification admits at most 256 entries, 256 MiB for any one
    regular member, and 512 MiB in total expanded payload before retaining
    member bytes. Classic ZIP central-directory metadata is parsed under a
    16 MiB budget before the standard reader is constructed, with ZIP64 and
    multi-disk forms rejected. Tar verification accepts the deterministic ustar
    directory and regular-file subset and rejects hidden PAX or GNU extension
    records before their bodies are expanded.
15. The physical input receipt contract is regression-tested on Windows,
    Linux, and macOS. It verifies archive and installed-binary identity,
    installed CLI and MCP engagement, complete ordered App observations, a
    positive XP value compared exactly across restart, content addressing, and
    a single-release four-target plus three-controller-profile matrix over at
    least three distinct models. CI tests the contract, not physical input.
16. Sixteen deterministic SBOM regressions require exact lock and resolved-graph
    agreement, registry checksums, stable package identities and relationships,
    revision, lockfile, and native-inventory binding, bounded ordinary inputs,
    exclusive evidence creation, exact verification, and a complete
    current-workspace integration. Twenty release-package regressions also
    parse bounded 64-bit PE, ELF, and Mach-O headers, require the exact three
    binaries on each of four targets, bind executable hashes and architectures,
    and retain unique direct native imports.
17. Nineteen workflow contract regressions pin both invocations of the official
    attestation action, keep the reusable package and audit boundary read-only,
    grant OIDC, attestation, and artifact-metadata write authority only through
    the tag-only attestation caller, require its self-contained audited build,
    complete tag history, and main ancestry before packaging, then repeat
    semantic archive and SBOM validation before signing. They recheck the live
    remote tag before release creation and require both signed bundles,
    close both input and final filename sets exactly, and make publication
    depend on that one final artifact. Dependency review, CodeQL, timeouts,
    checkout credential isolation, the named release environment, and the
    one-result aggregate are locked too. Pull requests and manual previews test
    the package boundary without minting an attestation or publishing a release.
18. Eighteen dependency-migration performance contract regressions plus exact
    receipt verification run on every PR and all three build operating systems.
    The retained Windows receipt binds adjacent commits, locked release builds,
    raw alternating CLI, GPU, audio discovery, and App visible-window samples,
    output and binary identities, machine details, guards, and the exact runner
    source. CI verifies the evidence structure and conclusions; it does not
    rerun the physical Windows measurement.
19. The portable Agent Plugins package passes strict schema, identity, command,
    skill-boundary, inventory, and release-version regressions. Release-package
    tests require the complete package in every binary archive.
20. The disabled App direct-surface candidate compiles and runs through the
    production presenter on Windows, macOS, and Linux. Each run binds a repeated
    deterministic App frame, executable, adapter, driver, sRGB surface, FIFO
    mode, outcomes, and raw timing in a retained receipt. The portable class
    never grants CI timing pacing authority; the physical class has a separate
    release-build, machine, power, sample, adapter, and p95 contract.

Hardening targets not yet enforced in CI: embedded per-binary Rust reachability,
cryptographic release signing, the visual and audio regression loops, and
real-hardware soak and performance jobs.

The nightly loop adds soak/perf and cross-GPU differential tests (`QUALITY.md`).

## Local enforcement (the pre-commit hook)

CI is the merge bar. The tracked pre-commit hook provides a faster local gate.
Enable it once per clone:

```
git config core.hooksPath scripts/hooks
```

`scripts/hooks/pre-commit` then blocks any commit that would fail the fast gate.
It runs the house-style guard on every commit (instant, and it applies to docs
as much as code), and runs workspace `fmt`, Clippy, rustdoc with warnings
denied, and doctests whenever the commit touches Rust, `Cargo.*`, or a shader,
so a docs-only commit stays fast. To keep local commits proportional without
dropping edge-dependent coverage, its `cargo test` step scopes to the staged
crates and their workspace dependents (including `--all-features` tests when
`numinous-gpu` or `numinous-app` is affected), while running the full workspace
test suite whenever `crates/core/`, root configuration, `assets/`, or `data/`
changes (and always in `scripts/check.*`, `scripts/verify.*`, and CI). Changes
to the 0.4 study runner, collector, fixture bank, encounter specification, MCP
mediator, or their test files run the focused Python regressions. The installed
release packaging, installed engagement, physical input session, tag
provenance workflow regressions, nightly workflow policy, and
dependency-migration performance receipt, including SBOM generation and
verification, likewise run whenever their drivers, tests, evidence, or a
covered workflow change. Agent Plugins package
or validator changes run the portable plugin regressions.
Coverage, the locked build, and artifact
regeneration stay in
`scripts/verify.sh` (the release gate); they are too slow for every commit.
Emergency bypass is `git commit --no-verify`, after which you must run
`scripts/verify.sh` before pushing.

`scripts/hooks/commit-msg` holds the commit message to the same three rules.
They cover commit messages and PR descriptions as much as files, and until this
existed only the files were enforced while the rest was an instruction someone
had to remember. The message is the half that matters more, not less: a stray
line in a source file is fixed with an ordinary edit, while a trailer in a
commit message is fixed only by rewriting published history, which changes every
downstream hash and breaks the provenance a released archive pins. Catching it
one second before it is written costs nothing. `scripts/check-commit-messages.sh`
is the same check over a range, and CI runs it over the commits a pull request
adds, so the rule does not depend on a contributor having enabled the hooks
path. A commit authored by a dependency bot is skipped: signing its own work
with its own name is honest authorship, and rewriting it would misattribute the
change to a person.

A note on why the hook matters beyond convenience: the house-style guard uses
`grep -P` with Unicode escapes, which silently aborts in a bare C/POSIX locale.
Before this was fixed (`scripts/check-style.sh` now forces a UTF-8 locale and
fails loudly if grep cannot run), the guard was a no-op in any shell with an
unset locale, so violations could land locally and only CI would catch them. A
wired, correct hook closes that gap.

## Git and review hygiene

- **Small, focused PRs**, one concern each; a clear, imperative commit subject and a body that explains the why.
- **Issue closeout.** Before an issue is marked finished, and before a merge
  closes it, the issue carries a short note: what changed or was decided,
  where that lives, and which checks passed, failed, were blocked, or were
  not run. `AGENTS.md` holds the working checklist, including scope changes,
  evidence labels, and duplicate or decision-only closes. The changelog, the
  roadmap, and the packaged player documents remain the record of what
  shipped. The note points at them.
- **Clean commit messages and PR descriptions with no tool/AI attribution** (project rule).
- **Review target:** math-touching changes need independent mathematical review
  before 1.0. That process is not yet staffed, so current claims remain bounded
  to tests and cited sources.
- **Branch protection target:** require green CI on the public default branch.
  Repository settings, not this document, are the evidence that it is active.

## The professor's test (the ethos, in one paragraph)

Could you stand at a whiteboard and defend every non-obvious line from first
principles? Is the simplest correct thing what shipped? Does the type system
prevent mistakes where practical? Is every public claim backed by a test,
measurement, source, or an honest label saying it is still a hypothesis? That is
the standard to keep working toward.
