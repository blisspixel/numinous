# Changelog

All notable changes to Numinous. The format follows Keep a Changelog, and the
project uses evidence-labeled milestones (see [ROADMAP.md](docs/ROADMAP.md)), not dates.

## [Unreleased]

### Fixed
- **Intel macOS release package runner (`.github/workflows/release-packages.yml`):** move `package x86_64-apple-darwin` from `macos-26-intel` back to `macos-15-intel`. Hosted `macos-26-intel` jobs were stalling mid-checkout or mid-`cargo build` until the 30 minute job timeout cancelled the package (6 of 53 main CI attempt-1 runs from 2026-12-15 through 2026-12-29); Apple silicon `macos-26` stays. Runtime floor remains `MACOSX_DEPLOYMENT_TARGET=15.0`.

### Changed
- **Newest GA Intel macOS package runner (`.github/workflows/release-packages.yml`):** move `package x86_64-apple-darwin` from `macos-15-intel` to `macos-26-intel`, the newest GA Intel x64 label in GitHub's hosted-runner reference and the actions/runner-images Available Images table. Apple silicon stays on `macos-26`. Runtime floor remains `MACOSX_DEPLOYMENT_TARGET=15.0`.
- **Rust toolchain 1.101.0 (`rust-toolchain.toml`, `Cargo.toml`, `.github/workflows/*.yml`, `scripts/install.{ps1,sh}`, `VERIFY.md`, `docs/ENGINEERING.md`, `docs/ROADMAP.md`):** bumped the pinned Rust toolchain and compiler floor from `1.100.1` (`1.100`) to `1.101.0` (`1.101`), and simplified `AudioOutput::service` in `crates/audio/src/lib.rs` to use `Result::map_or` for Rust 1.101.0 Clippy.
- **Python strict-typing ratchet (`scripts/python-quality.py`):** annotated all 21 remaining mutable verification scripts (`input-hardware-session.py`, `local-agent-playtest.py`, `mcp-play.py`, `package-release.py`, `release-sbom.py`, `test-agent-cohort.py`, `test-dependency-migration-performance.py`, `test-input-hardware-session.py`, `test-local-agent-playtest.py`, `test-mcp-play.py`, `test-package-release.py`, `test-release-sbom.py`, `test-release-workflow.py`, `test-sensory-platform-proof.py`, `test-sensory-platform-set.py`, `test-understanding-am.py`, `test-understanding-collect.py`, `test-understanding-study.py`, `understanding-collect.py`, `understanding-study.py`, `uninstall-roundtrip.py`) without `# type: ignore`, raising `STRICT` from 40 to 61 of 62 Python gates (`dependency-migration-performance.py` remains unmodified because `docs/evidence/dependency-migration-2026-08-02.json` binds `runnerSourceSha256` to its exact source bytes).

## [0.5.0-alpha.30] - 2026-12-26

### Added

- After the Times Tables reveal, press 3 in the App to follow one chord.
  Compare a cross and a square, step in either direction and see the true
  contact in Mandelbrot coordinates. This optional exercise has no timer
  or progression effect (#567).

### Fixed
- **Scripted input flashing:** `v0.5.0-alpha.28` left Menagerie, Pickover and Pursuit Curves above their recorded flash peaks, and the nightly report failed. A held hand in Menagerie now keeps `c` and `d` still, so beat nudges no longer redraw the figure; its drag peak falls from 10 to 4 and both beat traces are inside the budget. Pursuit Curves no longer swaps between two equally near bugs when the hand is on the centerline. Pickover's hand band for `b` sits 0.05 lower, clear of thin windows on the measured line. Pickover and Pursuit Curves leave the scripted input list, along with Clifford, which alpha.28 had already brought inside the budget. The list falls from 77 rooms to 74.
- **App frame pacing, idle Study rendering, and CLI launch arguments (`faces/app/src/main.rs`, `faces/app/src/tests.rs`):** paced `about_to_wait` to `FRAME_INTERVAL` with `next_frame_deadline` so software presentation on Wayland sleeps between 60 Hz frames instead of busy-spinning and accelerating frame-counted timers; requested immediate redraws on `Resized` and `ScaleFactorChanged`; avoided 60 Hz `cosmic-text` re-rasterization while the static Study Reader is idle and removed high-frequency `CursorMoved` drag redraw storms; accepted `.project` route files and bundled Studio experiment IDs alongside `.num` and `numinous://` on launch; and handled `--help`/`-h` and `--version`/`-V` before display initialization.

## [0.5.0-alpha.29] - 2026-12-23

### Changed
- **CLI module extraction (`faces/cli/src/`):** split `maintenance.rs`, `radio.rs`, `workbenches.rs`, and `media_export.rs` out of `faces/cli/src/main.rs` (reducing `main.rs` from 6,465 to 4,527 lines) with no change to player-facing CLI behavior or test coverage.
- **Core test module extraction (`crates/core/src/`):** moved inline `#[cfg(test)] mod tests` blocks out of `path_closure.rs` (`5,613 -> 1,476` lines), `persistence.rs` (`5,212 -> 2,406` lines), and `studio.rs` (`7,426 -> 4,768` lines) into `path_closure_tests.rs`, `persistence_tests.rs`, and `studio_tests.rs` via `#[cfg(test)] #[path = "..."] mod tests;`, and updated `crates/core/src/fmath.rs` so standalone `tests.rs` and `*_tests.rs` files stay excluded while all production modules remain scanned.
- **Scoped local pre-commit cargo tests (`scripts/hooks/pre-commit`, `docs/ENGINEERING.md`):** scoped `cargo test` in the pre-commit hook to staged workspace crates and their workspace dependents (including `--all-features` checks when `numinous-gpu` or `numinous-app` is affected), while always running workspace `fmt`, Clippy, rustdoc, doctests, and full workspace tests for `crates/core/`, root configuration, `assets/`, and `data/`.
- **Python strict-typing ratchet (`scripts/python-quality.py`):** annotated 14 additional verification scripts (`am-soak.py`, `catalog-scorecard.py`, `creator-parity.py`, `creator-roundtrip.py`, `flagship-goldens.py`, `game-truth.py`, `no-color.py`, `reduced-motion.py`, `study-parity.py`, `test-creator-parity.py`, `test-ignored-tests-run-somewhere.py`, `test-reduced-motion.py`, `test-run-exact-test.py`, `test-workflow-pins.py`) without `# type: ignore`, raising `STRICT` from 26 to 40 of 62 Python gates.

### Fixed
- **CLI workbench input bounding, stderr sanitization, `gallery` dimension validation, and `pre-commit` config trigger (`faces/cli/src/workbenches.rs`, `faces/cli/src/media_export.rs`, `scripts/hooks/pre-commit`):** bounded comma-separated entry and speed/coefficient token counts before collection, escaped echoed user inputs via `terminal_safe` across workbench errors, enforced `validate_render_dimensions` before directory creation in `gallery`, and triggered the `pre-commit` cargo check on standalone `clippy.toml` and `rust-toolchain.toml` edits.

## [0.5.0-alpha.28] - 2026-12-22

### Added
- **Pure-Rust transcendental math (`crates/core/src/fmath.rs`, `#559`):** routes floating-point trig, hyperbolic, log/exp, `powf`, `powi`, `atan2`, and `cbrt` through pure-Rust `libm` across `crates/core` and CPU reference renderers, guarded by `clippy.toml` `disallowed-methods` so rooms replay bit-deterministically across hosts and toolchains.
- **MCP first-contact usability, carried workspace, and actionability (`#555`, `#556`, `#557`, `#558`):**
  - Caller-carried `WorkspaceSnapshot` (`numinous.workspace-snapshot` v1) in `workspace` (`faces/mcp/src/workspace.rs`) with snapshot validation and recovery hints.
  - Lean `--profile first-contact` MCP mode exposing 7 core discovery and study tools (`list_rooms`, `describe_room`, `play_room`, `reveal_room`, `watch_show`, `study_room`, `quiz`) within <= 2,500 est tokens while preserving full `inputSchema` validation and verbatim `Next:` playability, also wired directly into `scripts/local-agent-playtest.py`.
  - Concise `server_instructions` (<= 4,096 chars), exhaustive MCP tool annotations, verbatim `Next: <tool> <json>` lines paired with `structuredContent.next`, actionable retry lines (`Retry: ...`) and valid `t` hints on errors, `summary` fields on state tools, and App Watch Agent strict `Next: save_creation` projection parity.
- **Interval witnesses, Matrix Lab, Conjecture Workbench, Studio Patches, Structural Sound, and Gesture Scores (`#547`, `#548`, `#549`, `#550`, `#552`, `#553`):**
  - `crates/core/src/interval_math.rs`: outward-rounded `Interval64` arithmetic, Lean 4 witness claim skeletons (`leanStatement`), and SHA-256 chaos divergence witnesses (`intervalWitnesses` in `numinous oracles --json`).
  - `crates/core/src/matrix_lab.rs`, CLI `numinous matrix`, and MCP `matrix_lab`: bounded 2x2/3x3 eigenvalues, real eigenvectors, 2x2 SVD, stability/orientation grading, ASCII deformation plots, and structural audio.
  - `crates/core/src/conjecture.rs`, CLI `numinous conjecture`, and MCP `conjecture`: fail-closed empirical checks for Lonely Runner and Littlewood polynomials with explicit epistemic scope (`bounded-empirical-check-not-universal-proof`).
  - `crates/core/src/studio_patch.rs` and CLI `numinous patch`: two-node readout-to-phase signal patches enforcing the 60 FPS photosensitivity budget.
  - `crates/core/src/structural_audio.rs`: BESSEL `J_1'` modal synthesis for `hot-spots-eigenmode` and normalized flat-spectrum partial banks for `littlewood-ultraflat`.
  - `crates/core/src/gesture_score.rs`, CLI `numinous score`, and MCP `gesture_score`: deterministic 60 FPS, <= 300-frame clock-locked gesture performance capsules with mid-performance remix digests, three-change `times-tables` timeline fixture and `original`/`even`/`tempo` pacing comparisons, and zero disk I/O during render (expanding MCP to 47 tools).
- **Parallax frustum shear, GPU `T^3` SDF raymarching, and Social Numinous no-backfill transport (`#541`, `#551`, `#545`):**
  - `crates/core/src/rooms/two_strands.rs`: bounded off-axis frustum shear `(vx, vy)` pinning the `z = 0` focal plane while separating depth via mouse or keyboard nudges and fixed-view reset without altering 3D samples or answers.
  - `crates/gpu/src/sdf.{wgsl,rs}`: `TorusSdfRenderer` (`T^3` Ball, Tube, and Slab geodesic SDF raymarcher) sharing `numinous-core::rooms::torus_isoperimetric` transitions with shared compute dispatch/readback helpers and 8x photosensitivity verification.
  - `crates/broadcast/src/social.rs`: channel directory (`01 The Overture`, `02 Open Workbench`), opt-in `ParticipantStatus` visibility, `ChordPointer`, non-mutating `MoveSuggestion`, simulated `QuotaExceeded` fallback to solo play, slow-client `poll_chat` dropped-count skip, and strict no-backfill semantics across late join and rejoin.

### Fixed
- **MCP boundary validation and hardening (`#560`, `#561`, Wave 6 audit):** `munch` rejects off-board bite coordinates instead of silently dropping them; `quiz` rejects non-choice guesses before scoring/progression; `matrix_tools`, `conjecture_tools`, `score_tools`, and `faces/cli` enforce bounded array pre-allocation, strict `u16`/dimension ranges, single-char keys, explicit prediction validation, and collision-free Lonely Runner `Next` arguments.
- **Nine faster-tour regional flash clearances:** smoothed automatic tours for `clifford`, `dejong`, `hofstadter-q`, `menagerie`, `pickover`, `rossler`, `sandpile`, `sieve`, and `whispering-table` across all four eras through 8x, removing all nine from `KNOWN_OVER_FLASH_AREA` (`times-tables` flagship goldens and the 11 normal-speed rooms unchanged) and syncing `sinai-billiard` baseline rows to pure-Rust `libm`.
- **Safe leaf dependency updates and CLI stack boxing:** boxed Wave 4 `clap` subcommand argument structs (`MatrixArgs`, `ConjectureArgs`, `PatchArgs`, `ScoreArgs`) to avoid Windows debug test stack overflows, and updated leaf patch versions (`ctrlc`, `libc`, `polling`, `rustix`, `serial2`, `smallvec`, `uuid`) cleanly under `cargo audit` and `cargo deny check`.

## [0.5.0-alpha.27] - 2026-12-21

### Added
- Five-act **Pleccative Play** across `numinous-core`, App (`Cabinet > Modes > Pleccative Play`), CLI (`numinous pleccative`), and MCP (`pleccative`, raising the verified inventory to 44 MCP tools; `#544`).
- Nine frontier catalog rooms (bringing the catalog to 365 rooms and the deterministic QA inventory to 3153 screens) with `DRAG:*` status tokens, 3 deep cuts each, and typed `numeric_readouts`: `two-strands`, `noperthedron`, `lonely-runner`, `mahler-volume`, `torus-isoperimetric`, `gaussian-moat`, `moser-spindle`, `littlewood-ultraflat`, and `hot-spots-eigenmode` (where cited `github.com/openai/math` Families 028, 076, 087, 158, 354, and 369 are explicitly credited as 2026 Lean-formalized preprints under community review).
- Ten new primary-cited core mathematical oracles in `crates/core/src/oracles.rs` (24/24 total) plus CLI `numinous oracles [--json]`.
- Opt-in `image: true` 480x360 PNG image attachments on MCP `play_room`, `plot_expression`, and `watch_show`, keeping ASCII primary and omitting optional `image` fields from unrequested `play_room` and `plot_expression` structured results (`#542`).
- Parametric Studio remix note when `x(t)` edits leave the sung `y(t)` melody unchanged (`#543`), and Route Lab discovery clues without leaking full optimal solutions (`#546`).
- In-memory RAM-only Social Numinous prototype in `crates/broadcast/src/social.rs` with zero-on-drop ephemerality, redacted seat tokens, and zero disk transcript persistence (`#545`).

### Fixed
- Faster-tour regional flash overages cleared for `henon`, `multibrot`, and `zeckendorf`, removing all three from `KNOWN_OVER_FLASH_AREA`.
- Bounded flush-before-stop draining in `faces/mcp/src/broadcast.rs::SessionBroadcast::stop` before `GuestStopped` control emission.
- Linux CI dependency install script (`scripts/ci-linux-libs.sh`) removing stale Microsoft APT source lists before `apt-get update`.

## [0.5.0-alpha.26] - 2026-12-17

### Added
- **Same Song Twice:** Studio family `sampling`, capsule `same-song`.
  `sin(x)` and `sin(9*x)` share every sample on nine notes from 0 through
  one full turn. Seventeen notes put the fourth sample at `3*pi/8`, where
  the readings have equal size and opposite sign. The ordinary 32-note
  melody already differs. Sing nine, then seventeen. The sample list is
  the agreement. The formulas stay different curves. Core tests lock the
  analytic samples and the sung pitches. WAV mixes both graphs. MIDI keeps
  the first curve. Each voice still uses its own height map. CLI
  `numinous sing same-song --notes 9` uses that capsule's window.

### Changed
- **The flash decision names two remaining facts:** rooms already above 3
  general flashes per second at normal speed, in any listed era, wait on a
  product decision before any further tour edit. The other remaining
  regional rows are quiet at normal speed and over only on a faster tour.
  The scripted input lookup stays a separate list of 77 rooms. An
  automatic-tour change leaves those drag and beat warnings where they are.
- **Quality and build job budgets are 45 minutes:** the alpha.25 pull
  request finished those jobs in 29 minutes. The next run cancelled the
  quality job during the last MCP listen projection, after the core tests
  had passed, and cancelled the macOS build during the locked build after
  its workspace tests had passed. The 80 percent coverage gate and the
  30 minute package cap are unchanged.

## [0.5.0-alpha.25] - 2026-12-16

### Fixed
- **Logistic Map stays inside the regional flash budget:**
  the automatic tour glided the left edge from r = 2.5 to r = 3.5. The
  8-bit era measured 5 general flashes per second at 8x.
  `crates/core/src/rooms/logistic_map.rs` now holds the full cascade, then
  takes one step into the zoomed chaos, r from 3.5 to 4. The regional
  report measures at most 2 general flashes per second at 8x in every era,
  and zero red flashes. The scripted drag remains a general overage of 4.
  Dense beats and the red reading on that drag fall inside the budget. The
  hand still seeds the population. Core tests lock both measurements.

### Changed
- **Coverage job budget is 60 minutes:** the instrumented workspace was
  still inside the Logistic Map interaction lock when the 30 minute job
  clock cancelled the run, twice. The 80 percent line-coverage gate is
  unchanged. Nightly already allows 60 minutes for the same flash
  measurements.

## [0.5.0-alpha.24] - 2026-12-16

### Fixed
- **Chladni stays inside the regional and interaction flash budgets:**
  the automatic tour stepped through all twelve mode pairs inside one cycle.
  Phosphor measured 5 general flashes per second at 8x, and EightBit, Vector,
  and Modern measured 4 at 4x and 8 at 8x. `crates/core/src/rooms/chladni.rs`
  now takes one step per cycle, from the variation's pair to the next. On the
  default seed that is (1, 2) then (1, 3). The regional report measures zero
  general and red flashes in every era through 8x. The hand still tunes every
  mode. The scripted drag and both beat patterns also stay inside the budget.
  Core tests lock both measurements.

## [0.5.0-alpha.23] - 2026-12-16

### Fixed
- **Function Painter stays inside the regional flash budget:**
  the automatic tour stepped through its rack of maps and swung the
  constant's imaginary part through a full turn. Every era measured 5
  general flashes per second at 8x. `crates/core/src/rooms/function_painter.rs`
  now holds one map on the automatic tour (`z^2+c` on the default seed) and
  walks the constant one way, real part from -0.4 to -0.1 and imaginary part
  from -0.6 to 0.6. The regional report measures zero general and red flashes
  in every era through 8x. The hand still picks every map. The scripted drag
  still switches maps as it moves, and that general overage stays 8. Core
  tests lock both measurements.

## [0.5.0-alpha.22] - 2026-12-16

### Fixed
- **Ikeda stays inside the regional and interaction flash budgets:**
  the picture fitted each frame to that frame's own extrema. The attractor
  changes scale by about a factor of seven along the automatic tour, so a
  compact island filled the raster. Vector and Modern measured 13 general
  flashes per second at normal speed, and the scripted drag measured 8.
  A fixed window on the whole walk still alternated a large orbit with that
  island, and Linux measured 4 general flashes per second at 4x in Vector and
  Modern. Walking only the compact half still measured 6 general flashes per
  second at 8x in every era.
  `crates/core/src/rooms/ikeda.rs` keeps one fixed window, x in [-1.80, 6.80]
  and y in [-2.95, 7.45], and the automatic tour stays in the classic
  neighborhood, from a=1, b=0.9 to a=1.01, b=0.895. The regional report
  measures zero general and red flashes in every era through 8x. The scripted
  drag and both beat patterns also stay inside the budget. A hand can still
  leave the window, and the axes stay fixed so that escape is clipped. Core
  tests lock both measurements.

## [0.5.0-alpha.21] - 2026-12-16

### Fixed
- **Rabinovich-Fabrikant stays inside the regional flash budget:**
  the picture fitted each frame to that frame's own extrema, so an escaping
  orbit filled the raster. Vector and Modern measured 6 general flashes per
  second at 8x. `crates/core/src/rooms/rabinovich_fabrikant.rs` now integrates
  the flow with classical fourth-order Runge-Kutta (step 0.01, 6000 steps)
  and keeps one fixed window, x in [-2.05, -0.20] and y in [-0.45, 2.65].
  The automatic tour stops at phase 0.55, where a step of 0.001 still stays
  inside that window and gamma is about 0.89, in the classic gallery
  neighborhood near 0.87. The regional report measures zero general and red
  flashes in every era through 8x. The scripted drag remains a general
  overage of 4. The previous recording was 6. A hand can still leave the
  window, and the axes stay fixed so that escape is clipped. Core tests lock
  both measurements.

## [0.5.0-alpha.20] - 2026-12-16

### Fixed
- **Bifurcation drag stays inside the flash budget (`#532`):**
  the inspection cursor is a column of the room's saturated red accent
  (`[200, 40, 80]`). Sweeping it with the scripted drag measured 6 red flashes
  per second against a recorded 0, which turned the 2026-12-16 nightly
  agent-and-machine QA red. `crates/core/src/rooms/bifurcation.rs` still
  retargets the r window while the hand moves, and it draws the cursor, cycle
  marks, and comparison column only after the hand rests in one aim bucket or
  a key commits a stop. A core regression locks that drag at or under 3 flashes
  per second for both general and red peaks, across every era and playback
  speed, on the same measurement the nightly report runs.

## [0.5.0-alpha.19] - 2026-12-15

### Fixed
- **MCP and CLI Hackenbush balance verdict parity (`#529`):**
  `crates/core/src/hackenbush.rs` now owns `BalanceStage::prediction_verdict`
  and `BalanceReplay::prediction_verdict`, shared directly by CLI
  (`faces/cli/src/game_runtime.rs`) and MCP (`faces/mcp/src/game_tools.rs`).
  Both faces now emit the exact same verdict naming both the player's predicted
  outcome label and the garden's true optimal-play outcome class on match and
  miss while preserving all MCP `structuredContent` fields (`truthOutcome`,
  `prediction`, `predictionCorrect`, `equation`, `reveal`, `cuts`, `next`).
  Pre-play balance prompts and MCP tool schema descriptions clarify all three
  choices (`'red'`, `'blue'`, `'second'`) upfront without revealing edge values.
- **Imported local WAV tracks join the bundled radio rotation (`#530`):**
  `faces/app/src/radio_cache.rs` (`resolve_dirs`, `default_dirs`,
  `station_tracks_from_dirs`) and `faces/app/src/audio_runtime.rs` now overlay
  the bundled soundtrack directory (`assets/radio` or `<bin>/radio`) with the
  local user import folder (`~/.numinous-radio`) whenever `NUMINOUS_RADIO` is
  unset, keeping deterministic ordering (bundled tracks first, local imports
  appended) with no filename collisions between bundled `.mp3` and imported
  `.wav` files. Setting `NUMINOUS_RADIO` remains an explicit single-directory
  override for isolated custom packs and tests.
- **CLI radio reporting and documentation (`#530`):**
  `numinous radio` now displays both the bundled soundtrack and local import
  directories with combined per-station counts (for example,
  `15 tracks on rotation (14 bundled + 1 imported)`), `numinous radio import`
  no longer tells default users to set `NUMINOUS_RADIO` and hide bundled
  tracks, and `docs/RADIO_ASSETS.md`, `docs/MUSIC.md`, and
  `docs/releases/v0.5.0-alpha.18.md` document the overlay behavior and the
  exact `--out seed42.wav` render command.

### Changed
- Updated 94 compatible patch/minor crate entries in `Cargo.lock` (including
  `rustls` `0.23.49`, `rustls-pki-types` `1.16.0`, `rustls-webpki` `0.103.17`,
  `webpki-roots` `1.0.12`, `getrandom` `0.4.4`, `sha2` `0.11.3`, `clap`
  `4.6.10`, `wgpu` / `naga` `30.0.2`, `zerocopy` `0.8.66`, `zeroize` `1.9.2`,
  `libc` `0.2.191`, and `toml` `1.2.3`) while removing 4 obsolete/duplicate
  transitive crates (`font-types 0.12.4`, `read-fonts 0.41.0`, `skrifa 0.44.0`,
  `tinyvec_macros 0.1.1`).

## [0.5.0-alpha.18] - 2026-12-15

### Added
- **Certified between-sample Studio gaps (`#524`):**
  `crates/core/src/studio_gaps.rs` adds a bounded exact affine-denominator
  discontinuity certifier shared across core, App, CLI, and MCP. Quotients
  whose denominator reduces within budget to `c1 * x + c0` (`c1 != 0`) with a
  root strictly inside `(x_i, x_{i+1})` are separated into certified poles (such
  as `1/(x-a)`) vs removable excluded points (such as `(x-a)/(x-a)`), breaking
  plot segments and note connections across the gap while steep continuous
  curves (`tanh(100*(x-a))`, logistic sigmoids) stay connected with zero false
  breaks; non-affine or over-budget denominators report `unresolved` honestly
  instead of fabricating a proved pole. Includes `crates/core/tests/studio_gaps_perf.rs`.
- **Bifurcation period-three island and honest logistic orbit certification (`#527`):**
  `crates/core/src/logistic.rs` and `crates/core/src/rooms/bifurcation.rs`
  certify finite-budget logistic orbits into `AttractingFixed`,
  `AttractingCycle`, `SpecialOrbit` (never mislabeling repelling or
  non-hyperbolic orbits such as `r = 4.0, x0 = 0.5 -> 1.0 -> 0.0` as attracting),
  and `NoShortCycleConfirmed`. Interactive keyboard zoom, pan, freeze, curated
  reference stops (`2.9`, `3.5`, `3.83` period-3 island, `3.9` chaotic sea), and
  side-by-side comparison work across App and MCP (`gesture` key events with
  replay-verified encounter receipts).
- **Hackenbush cancellation encounter and independent game-tree oracle (`#526`):**
  `crates/core/src/hackenbush_oracle.rs` implements a pure recursive normal-play
  minimax solver over disjoint stalks that never imports or calls `stalk_value`,
  `value`, `order_move`, or `new_garden`, verified exhaustively across positive,
  negative, and zero positions within fixed-point heights (`<= 16`) plus color-swap
  and `G + S + (-S)` metamorphic controls. `crates/core/src/hackenbush.rs` adds
  structured cut-and-fall narration (`CutReport`, `describe_cut`) and the
  two-stage "Balance the garden" encounter (`+1/2 + 1/2 - 1 = 0` where the first
  player loses, then `+1/2 - 1 = -1/2` where Blue wins regardless of starter)
  with pre-play prediction and post-play arithmetic reveal across CLI
  (`numinous hackenbush --balance`) and MCP (`hackenbush` `mode: "balance"` /
  `"balance_minus_half"`, `starter`, `prediction`, structured `cuts`, and
  verbatim-verified `next` calls).
- **Offline local WAV soundtrack import and no-Pro workflow proof (`#523`):**
  `crates/core/src/persistence/radio_tracks.rs` owns the shared bounded 16-bit
  PCM WAV validator (`<= 64 MiB`, mono/stereo, `<= 480 s`, `<= 384 kHz`,
  no-symlink regular-file read, SHA-256 provenance digest) and atomic
  `import_wav` publication, shared with `faces/app/src/radio_cache.rs`. CLI
  adds `numinous radio import <station> <path.wav> [--dir <dir>]` and updates
  `numinous radio` to display the active radio directory, local cache, bundled
  soundtrack, and offline workflow alongside the opt-in `numinous tune2 --yes`
  path. App and CLI tests verify end-to-end local WAV vs bundled CC0 reference
  playback in Vibe and Listen (loop wrap, seek/upmix, seam timing, seven-band
  spectrum reaction, calm mute/silence), loopback zero-network proofs when
  credentials or `--yes` are absent, and non-destructive HTTP 503 / unreachable
  provider handling. Documented with provenance and the two-cycle no-Pro trial
  classification in `docs/MUSIC.md` and `docs/RADIO_ASSETS.md`.
- **Shared-bit Euclidean tensor geometry core oracle and spike decision (`#525`):**
  `crates/core/src/shared_bit.rs` implements exact two-point distance and
  three-point half-perimeter cost oracles, explicit "same cost" vs "same point"
  distinction helpers (`same_cost_as_baseline`, `is_duplicate_point`,
  `is_distinct_zero_extra_point`), `1:1 -> 3:2` `ParametricSound` interval
  mapping, explicit hardware/contraction scope notice, and fixed-fixture tests
  covering unit segment, collinear interior, duplicate endpoints, equilateral
  `1.5`, all 6 permutations, and triangle inequality. Recorded honest Studio
  playability evaluation in `docs/SHARED_BIT_SPIKE.md` (shipping no forced
  Studio capsule or new Studio editor in this slice).
- **Consolidated CI mathematical oracles (`crates/core/src/oracles.rs`):**
  expanded from 12 to 14 live executable oracles with `hackenbush-game-tree`
  and `shared-bit-half-perimeter`.

### Changed
- Updated `serde`, `serde_core`, and `serde_derive` from `1.0.229` to `1.0.230`.
- Clarified the carried-forward v0.4 alpha 18 parameter note heading in
  `docs/STUDIO.md` so it does not collide with `v0.5.0-alpha.18`.

## [0.5.0-alpha.17] - 2026-12-08

### Added
- **OKLab lightness-preserving `MarkRole::Hot` lift (`#516`):**
  `crates/core/src/raster.rs` lifts clipped warm-orange accents in OKLab
  lightness when naive `1.7x` scaling folds `Idea`/`Hot` under dichromacy,
  retiring all five remaining accent-fold rooms (`julia`, `kaprekar`,
  `landauer`, `logistic-cobweb`, `van-der-pol`) to zero across all 356 catalog
  rooms (locked in `docs/evidence/color-independence.json`).
- **Deterministic looping APNG plates (`#517`):**
  `faces/app/examples/screens.rs` generates three WCAG-budget-verified
  (`<= 3.0 flashes/sec`) 16-frame 8 fps APNG loops (`times-tables-loop.png`,
  `lorenz-loop.png`, `double-pendulum-loop.png`) displayed in `docs/VISUALS.md`
  while keeping `README.md` at three static screenshots.
- **Opt-in SGR 1006 terminal mouse poking (`#518`):** `numinous play --mouse`
  and `numinous watch --mouse` decode SGR 1006 primary press/drag/release
  events into shared `numinous_core::RoomInput` pokes with safe `rustix`
  termios handling and guaranteed `DISABLE_MOUSE` teardown on exit, Ctrl+C,
  SIGTERM, and panic.
- **CLI and App Console QoL:** added `--query <text>` substring filtering to
  `numinous rooms` (composable with `--wing` and `--json`), added `vibe` and
  `listen` commands plus `Tab` room-ID completion to the App Console, and added
  `numinous completion powershell`.

### Security
- Fixed Linux/Android ARM, ARM64, PowerPC, and PowerPC64 `O_NOFOLLOW` flag
  (`0x8000` on `arm`/`aarch64`/`powerpc`/`powerpc64`, `0x20000` on
  `x86`/`x86_64`), added `numinous_core::open_regular_file_nofollow` with
  Windows `FILE_FLAG_OPEN_REPARSE_POINT` + Unix `O_NOFOLLOW | O_NONBLOCK`,
  resolved absolute `/bin/ps` and `%SystemRoot%\System32\tasklist.exe` paths in
  stale-lock recovery, and capped `append_crash_log_file` at 1 MiB.
- Hardened `scripts/install.sh` (symlink/non-directory `$BINARY_PATH`/`$BIN_DIR`
  checks across both online and download-first paths and binary publishing,
  `tar -tvzf` member validation, `mkdir -m 700`, HTTPS + TLS 1.2) and
  `scripts/install.ps1` (tar member checks, exact temp-dir non-reparse
  `-DeleteInstaller`, pre-mutation binary replaceability, case-insensitive ZIP
  duplicate detection, `-UseBasicParsing`).
- Hardened `scripts/clean-machine-release.py` (abort before delegating on
  provenance failure, verify soundtrack integrity and provenance, validate tag
  SHA and object type before peeling), CLI updater atomic Unix `0o700` file
  creation, `open_regular_file_nofollow` bounded reads in CLI `project.rs`,
  install markers, and `.env`, `symlink_metadata` in `radio_cache.rs`,
  `score_key_is_sane` + `terminal_safe` score output, `ProjectEvidence::Receipt`
  `numinous-result` source enforcement and `receipt:` subject spoofing guard,
  and strict typed optional fields in MCP `encounter.rs`.
- Scoped write permissions in `.github/workflows/dependency-auto-merge.yml` to
  the `auto-merge` job, and moved bundle paths in
  `.github/workflows/release-attest.yml` from inline template expansion to step
  `env:` variables.
- Gated `scripts/clean-machine-release.py` so provenance verification failure
  aborts before delegating to `uninstall-roundtrip.py`, and extended integrity
  and provenance verification to the soundtrack archive as well as the platform
  archive (locked in `scripts/test-clean-machine-release.py`).
- Hardened `faces/app/src/radio_cache.rs` via shared
  `numinous_core::open_regular_file_nofollow` (`O_NOFOLLOW | O_NONBLOCK` +
  regular-file verification), bounded `Read::take(file_len)` WAV reading,
  file-size validation before `try_reserve_exact` (preventing 44-byte -> 128 MiB
  header OOM amplification), and a 384 kHz sample-rate ceiling.
- Closed MCP encounter receipt objects (`provenance`, `action`, `gesture[*]`),
  enforced `packageVersion == env!("CARGO_PKG_VERSION")`, exported the live
  server-reconstructed canonical encounter receipt in `export_journal` instead
  of raw caller JSON, added finite `[0, 1]` bounds to `play_room` replay, and
  added `maxItems` caps on replayable MCP game move arrays.
- Eliminated CPU and heap-allocation DoS in `FieldReading::Zero` rhythm
  enclosures (`euclid_enclosure`, `pattern_enclosure`, `notes_enclosure`) via
  O(1) full-period short-circuiting and zero-allocation folds.
- Checked `PairingGate::host_proof` deadline expiry in `crates/broadcast`,
  validated finite bounded durations in `AudioContext::play_tone`, and added
  `*.cff` files to `scripts/check-style.sh` and `scripts/check-style.ps1`.

### Fixed
- Fixed Munch mistake summary wording (`#521`) across both CLI and MCP via a
  shared `Munched::counts_summary` helper in `crates/core/src/munchers.rs` so
  exactly one wrong bite reads `1 bad bite` while zero or multiple read
  `bad bites`.
- Fixed Munch Arcade head-on Vexation pass-through capture (`resolve_capture` on
  player move) and shortened-slice bounds in `munchers::board_text` and
  `munch_arcade::board_text`; fixed GPU post/surface uncaptured `wgpu` device
  error panics, readback buffer unmap-on-error, and `mandelbrot.wgsl` far-exterior
  smoothing overflow + non-finite uniform checks; stripped leading `#` comment
  prefixes from Cairn bequest authors; enforced `MAX_PROJECT_FILE_BYTES` inside
  `ProjectChain::store`; fixed `Journal::is_current` / `ProjectChain::is_current`
  nonexistent-ID checks and unlinked journal `correction` parsing; clamped
  `aliens::alien_message` `shown` to `2..=62`; and guarded `VibeSeamClock::tick`
  overflow and `vibe_track_profile` `usize::MAX` addition.
- Fixed `FieldReading::Zero` enclosure soundness in `crates/core/src/field.rs`
  so `im(...)`, `re(...)`, `conj(...)`, and `abs(...)` on complex expressions no
  longer falsely prove zeros absent; fixed `Complex::UNDEFINED / Complex::ZERO`
  in `crates/core/src/complex.rs` to remain undefined instead of becoming a pole;
  and prevented `i32::MIN` exponent negation overflow in `GraphSlope`.
- Fixed `crates/audio/src/bus.rs` (`soft_limit(NaN)` returning full-scale DC
  instead of silence, and `flush(NaN)` poisoning reverb lines) and
  `CaptureRing::push_frame` non-finite sample filtering.
- Fixed Studio expression and plotting bugs: preserved whitespace inside
  parametric bodies in `strip_coordinate_label`, enforced MIDI `0..=127` in
  `parse_pitch_token`, added overflow-safe `normalized_graph_y` shared by core
  text and App raster plotters, prevented complex fields from entering
  `FieldReading::Zero` in `StudioPanel`, fixed `StudioPanel` slider
  validate-before-mutate / unchanged reset / stuck `field_locked` on `&`
  overlays, restored radio playback when leaving Studio for Route Authoring,
  and guarded `Slingshot` and `CoffeeCup` against non-finite pointer gestures.
- Fixed App Gauntlet combo calculation via shared
  `numinous_core::gauntlet_next_combo` (trailing clean streak instead of
  leading streak), fixed MCP `save_creation`/`open_creation`/`fork_creation`
  field `undefined` vs `unresolved` reporting via `StudioPlot` counts, rejected
  contradictory `scale`/`reading` arguments in `fork_creation`, and guarded
  subnormal `f32` frequencies in MCP `note_name`.
- Polished App, CLI, MCP, and onboarding UX: yielded global audio shortcuts to
  Console and Studio text/knob input, added a dark backing scrim to the Studio
  F4 Share naming modal, auto-dismissed Studio Help on first edit (`F1` recalls
  it), allowed `Esc` while paused to unpause and open the Cabinet, kept `F`
  (fullscreen) and `Y` (radio) inside Vibe and Listen with gamepad track-skip
  and source-cycle parity, blocked Listen `E`/`?` from opening a hidden room's
  Study, fixed missing paragraph spacing in Study Reader unwritten-depth notes,
  condensed the 22x repeated sentences in MCP `open_creation`, added fuzzy
  suggestions to `numinous study`, MCP `study_room`, and unknown MCP tools,
  pointed closed `reveal`/`reveal_room` errors and engineered-Aha summaries to
  ungated `study`/`study_room`, added `powershell` shell completions to
  `numinous completion`, refreshed CLI `HOME_MENU` and `--help`, and sharpened
  `PLAY.md` ("First 60 seconds") and `README.md` (3 screenshots).
- Replaced tautological checks in `crates/core/src/oracles.rs` with live room
  computations (`TimesTables` lobe readouts at `k = 2, 3, 5`, `BuffonNeedle::estimate_pi`,
  `CoupledTent` `FREE`/`EDGE`/`LOCK` across `eps = 0.20, 0.25, 0.30`, NaN-safe
  `GraphSlope` error checks, four true Nim N-positions, exact Cairn payload
  roundtrip), corrected citations (`Pikovsky & Grassberger (1991)`, `Polster (2015)`),
  and enforced strict 80-column receipt lines.
- Fixed Vibe and Listen App input and composition bugs: guarded `vibe_gamepad`
  and `listen_gamepad` when Cabinet/Study/Console overlays are open, suppressed
  corner audio HUD / spectrum meter overlays and synthetic spectrum pokes during
  Vibe and Listen frames, bound track skip to `N` instead of unreachable `]`,
  ignored modifier/lock/function keys so Alt+Tab or Shift combos do not eject
  into Play, and guarded `draw_vibe_track_title` against non-finite alpha.
- Clamped MusicXML 4.0 pitches to `C0..G9` (`octave 0..=9`), stripped XML 1.0
  illegal non-characters (`U+FFFE`, `U+FFFF`) lazily in `clean_title`, added
  bounded `SoundSpec::musicxml_bounded` used by MCP `musicxml_block`, completed
  RFC 8259 control-char escaping in `crates/core/src/scorecard.rs`, fixed
  `ListenDisplayState::cycle_preset(0)` and small-raster `render_bars` bounds,
  validated `ELEVENLABS_MUSIC_MODEL` (including non-UTF-8 rejection) before
  `--yes` confirmation, and sanitized non-UTF-8 / unknown extensions in CLI
  `sing_to_path`.
- Tightened `README.md` (3 screenshots), `PLAY.md`, `VERIFY.md`, `SKILL.md`,
  `SECURITY.md`, `CONTRIBUTING.md`, `docs/ROADMAP.md`, `docs/README.md`,
  `docs/DESIGN.md`, `docs/MUSIC.md`, `docs/STUDIO.md`, and `docs/MATHEMATICS.md`
  to remove stale dates, document MusicXML 4.0 and Vibe/Listen controls, and
  keep offline `numinous tune` distinct from opt-in `numinous tune2 --yes`.

## [0.5.0-alpha.16] - 2026-12-07

### Added
- Consolidated executable mathematical oracles (`crates/core/src/oracles.rs`,
  12 primary-cited live core invariants with an 80-column verification receipt
  in `format_oracle_receipt`, documented in `docs/MATHEMATICS.md`) and
  `CITATION.cff` software citation metadata.
- Full 356-room machine catalog scorecard (`crates/core/src/scorecard.rs`,
  committed and CI-locked in `docs/evidence/catalog-scorecard.json`) measuring
  postcard rendering, poke-changed pixels, structural depth, citations,
  doorway length, regional flash status, and fixed-grid luminance signatures
  for every catalog room across all 13 wings.
- Public repository governance and release-operations readiness: `SECURITY.md`,
  `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, structured `.github/ISSUE_TEMPLATE/`
  forms (`bug_report.yml`, `math_correction.yml`, `room_proposal.yml`,
  `config.yml`), and automated save-migration and rollback drill coverage in
  `crates/core/src/persistence.rs`.
- MusicXML 4.0 partwise export (`crates/core/src/musicxml.rs`, `SoundSpec::musicxml`)
  of the sung Studio melody across all three faces: CLI (`numinous sing --out
  song.musicxml`), MCP (`sing_expression` with `musicxml: true` returning
  `numinous://studio-melody.musicxml`), and the App F4 Studio share bundle
  (`melody.musicxml` alongside `melody.mid`). Uses a 4/4 120 BPM grid at 480
  divisions per quarter note (960 divisions/sec) with barline ties, rests, and
  fractional `<alter>` values for microtonal steps, independently validated in
  `scripts/creator-roundtrip.py`.

## [0.5.0-alpha.15] - 2026-12-07

### Added
- Listen: the music display (`Cabinet > Modes > Listen`) built on core
  `ListenDisplayState` and `ListenPreset` (`Bars`, `Scope`, `Density Field`).
  Draws full-frame original Numinous visualizations from the shared seven-band
  analysis across room bed, mixed output, and OS loopback; switches presets
  live (`Left`/`Right`, `A`/`D`, `1`/`2`/`3`) without stopping music; holds a
  calm finished frame under silence/mute; freezes phase under reduced motion;
  and enforces bounded flash-safe slew rates verified under an adversarial
  10 Hz square-wave audio pulse.
- `numinous tune2` now accepts an optional validated `ELEVENLABS_MUSIC_MODEL`
  override (defaulting to the verified `music_v2`, allowing `music_v2_5`
  without a release) and removes the stale "Latest model" code comment.
- Measured local MCP first-visit skill evaluation
  (`docs/evidence/first-visit-skill-eval-2026-12-07.md`, linked from
  `docs/AGENT_PLAY.md`): plain `tools/list` already delivered 6/6 zero-error
  first actions while an optional read-only extract was invoked 0/6 times, so
  no beta MCP Skills protocol surface was added.
- Vibe: radio and chill (`Cabinet > Modes > Vibe`) built on core `VibeDirector`
  and `VibeSeamClock`. The station leads on the live broadcast clock, choosing
  flash-certified rooms matched to each track's tempo and key, changing rooms
  only on eight-bar phrase or track seams through the dark-stage dissolve,
  preserving screensaver manners (no reveals, prompts, scores, or Journey
  accumulation, with only a brief fading track title on track changes),
  holding certified stills under reduced motion until track boundaries, and
  handing the current room into Play on any touch without stopping the radio.

## [0.5.0-alpha.14] - 2026-12-07

### Added
- Download-first human installation without GitHub CLI (`--archive`,
  `--attested-sha256`, `--soundtrack`, `--attested-soundtrack-sha256` on
  `scripts/install.sh` and `-Archive`, `-AttestedSha256`, `-Soundtrack`,
  `-AttestedSoundtrackSha256` on `scripts/install.ps1`). Refusal without `gh`,
  without an attested digest, or on digest mismatch creates nothing and prints
  download-first steps with the exact archive names and GitHub Releases and
  Attestations URLs; every release install writes `.provenance-receipt` stating
  whether `gh attestation` or `user-confirmed attested digest` ran.
- GPU post-stack photosensitivity sweep
  (`post::tests::post_stack_frames_stay_within_the_photosensitivity_budget`
  under `numinous-gpu --features gpu-post`), wired into nightly CI and
  documented as a Sensory Lift promotion requirement in `docs/PERFORMANCE.md`.
- `docs/MCP_EXAMPLE.md` shows a short, deterministic, script-generated MCP play
  exchange (`watch_show`, `list_rooms`, and three `play_room` calls) with no
  model names or scores, verified byte-for-byte in CI by
  `scripts/mcp-example.py --check`.
- The offline room lookup also lists flashes measured during a side-to-side
  drag and two scripted beat patterns. Nightly reports keep the peaks for
  each era and speed, including the room responses to unspaced beats.
- Cabinet > Modes > Wings > Browse rooms opens a room by name. The Front Hall
  collection offers curated starting points, and Math study gathers rooms
  with authored mathematics. CLI and MCP room lists carry the same marks.
- `numinous access --room <id>` shows which visual eras and speeds exceeded
  three flashes in one second within part of an automatic room image. The
  nightly report measures regional general and red flashes across the catalog.
- Sunflower Strings opens a reversible drawing game on the six-guest Party
  board. Compare pairs of strings, try the optional challenge, and pass the
  board code between the App, CLI and MCP.

### Security
- The dependency lock now uses `serde_json` 1.0.157, resolving
  [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649) and
  [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650).
  Rebuild App and MCP together because `Cargo.lock` contributes to their
  replay compatibility fingerprint.

### Fixed
- Fifteen's Bet reveal arithmetic now adds the 1-based hole row it prints so
  every displayed sum adds up (`inversions + row = sum`, even is solvable, odd
  is stuck forever) across CLI and MCP without changing any verdict.
- CLI Munch miss lines now read cleanly for every rule kind (`Bad bites (not
  multiples of 2): ...`) instead of repeating `Eat the`.
- MCP `nim`, `fifteen`, and `hackenbush` report entries sent after a game or
  deal ends in both text and `structuredContent` (`ignoredMoves` /
  `ignoredCalls`), matching `crack`, while keeping replies without trailing
  entries unchanged.
- MCP `route_lab` schema now describes `action`, `capsule`, and `snapshot`, and
  a schema test enforces descriptions on every top-level property of every MCP
  tool.
- MCP `challenge` now shares `kind` and `passed` across both `touch` and
  `parameter` kinds while retaining `within` on parameter replies.
- The native window title follows the Cabinet, games and pause menu. Leaving a
  game restores the title of the place on screen.
- Local model visits keep the full prompt on every turn, including the closing
  reflection. A context overflow ends the visit with its earlier calls intact.
  The local client refuses redirects and remote model aliases.
- Rule 30 shows the selected rule's neighborhood table and draws its live
  cells separately while the dial moves. Releasing a long App dial drag
  returns to the previous choice or the hands-off tour.
- Interference now keeps wavelength fixed as the hand moves and shows the
  intensity on a line screen. Halvorsen compares a finite launch with a
  reference orbit on fixed axes and reports when integration stops early.
- The App applies the musical phase nudge and bass pump to the same frame.
  A loud beat after a quiet one could previously move the picture farther
  than the frame's phase allowance.
- Music-driven points in GPU Julia leave time between beats and yield to a
  held hand or reduced motion. In a measured 8-bit sequence, pacing reduced
  the peak regional brightness flashes in one second from six to one.
- Figure Eight Knot shows which strand goes underneath at each crossing.
  Drag to watch a bead disappear and emerge. Revised warm inks in Collatz,
  Collatz Tree, Sierpinski Arrowhead, Slingshot and Slope Rider clear the
  remaining regional red warnings in the measured automatic tours.
- Tinkerbell Map draws the selected orbit against the classic dotted butterfly.
  When the orbit escapes, the room keeps its real steps and reports when
  escape became certain. Its automatic tour leaves the regional warning list.
  Compact App readouts bring the escape step into view, and live terminal
  play shows each room's measurement before its longer input example.
- Chua Circuit now follows one voltage trace as the dial rises. Dragging
  holds the dial and measures that same trace on fixed axes. The automatic
  tour leaves the regional red warning list.
- The dependency lock now uses the patched rustix 1.1.6 for extended-attribute
  reads on Unix. [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0486)
- The automatic-tour flash check now measures red saturation in linear light,
  pairs opposing changes in color and brightness, and includes the sample at
  each end of a one-second window. The room lookup uses the revised measurements.
- Generated radio recordings keep existing tracks when numbering has gaps or
  two writers finish together. Erasure preserves lookalike recording names.
- Confirmed erasure recognizes the exact native filenames used for temporary
  state. A relative journal filename gets the same inventory and cleanup as an
  absolute path. Conflicting store and sidecar paths are refused before erasure.
  Local state and lock reads check for a regular file. On Windows, a writer
  waits when another writer is still removing a lock or recovery marker.
- MCP `crack` shows the winning guess, counts any guesses skipped after the
  game ends, and checks the digit strings it grades. Room calls that mix up
  `room` and `id` now name both fields in the error.
- Ramsey Party accepts the displayed red and blue spellings and explains an
  unknown color, an out-of-range guest, a self-pair or an already-shaded edge.
- The Vector beam now rises smoothly from black. The catalog flash sweep
  checks every sampled starting frame in every visual era. Clifford and De
  Jong use fixed mathematical axes so a small orbit keeps its size. The
  player guide and `numinous access` describe the whole-frame measurement.
- The macOS and Linux installer explains when GitHub refuses a release lookup
  and shows when to retry if GitHub supplies the timing. It resolves the
  release before creating a new install directory or ownership receipt.
- The documented Git hook checks commit messages on a fresh Unix checkout.
  The POSIX installer tests desktop shortcuts inside their own XDG configuration.
  Release checks isolate the journal and project alongside the other player stores.
- Elliptical Billiard draws the ray across the table after each reflection.
  Dragging the launch changes the hidden curve and its pitch. The pitches
  meet when the ray goes through a focus. Whispering Table uses the same
  rim intersection so its path can follow one caustic through successive
  bounces.

### Changed
- Release packaging moved to the `macos-26` and `macos-26-intel` hosted runners
  while retaining `MACOSX_DEPLOYMENT_TARGET` 15.0 and `ubuntu-24.04` (glibc
  2.39) runtime floors. Understanding Alpha study defaults updated to
  `gpt-6.2-sol` and `gpt-6.1-terra`, and `scripts/understanding-study.py
  operating-characteristics` reproduces the pre-registration pass-probability
  estimates documented in `docs/UNDERSTANDING_STUDY.md`.
- `docs/ROADMAP.md` shows who can move each Next row, links active tracking
  issues, clarifies Row 3's dependency on Row 1, and tightens Decisions
  entries 2 and 13.
- The pinned Rust toolchain and compiler floor moved from 1.99.1 (`1.99`) to
  1.100.1 (`1.100`) across `rust-toolchain.toml`, `Cargo.toml`, the workflows,
  installers, and engineering docs. Workflow policy tests now require every
  workflow Rust toolchain pin to match `rust-toolchain.toml`.
- `AGENTS.md` adopts the shared agent-baseline v1 working agreements while
  preserving the repository-specific seams, verification commands, and gates.
- The README opens with The Overture, the Times Tables dial, and Studio.
  The MCP entrance and installation instructions follow those first moves. PLAY.md adds a rhythm two players
  can pass between visits, including in a local AgentCiv room.

## [0.5.0-alpha.13] - 2026-11-08

### Added
- `numinous-mcp --help` and `--version` print usage and the version, then
  exit. An unknown argument exits 2. With no arguments, a piped session is
  unchanged. On a terminal, one stderr line says the server is waiting for
  JSON-RPC.
- `numinous rooms` prints how many rooms and wings it is showing, and a
  closing line for `describe` and `watch`. `--wing` lists one wing. An
  unknown wing names the wings and exits nonzero. `--json` without
  `--wing` stays the whole catalog. The catalog scorecard reads that
  JSON array, so the count line is not mistaken for a room.

### Changed
- `CLAUDE.md` is the one line `@AGENTS.md`, so the tool that reads it loads
  the agent guide instead of a second copy of the house rules.

### Fixed
- The automatic tours of `cellular-automata`, `julia`, and `lambda-map` are
  inside the measured flash budget through 8x. The sweep covers every
  cellular rotation, every pair of Lambda's dealt shifts, and Julia at its
  largest dealt offset, with the visualizer's largest pump and phase nudge. It does not
  poke. The cellular tour climbs once per cycle from the dimmest notable rule to
  the brightest. Julia walks `c` out along the real axis from the disk to
  dust. Lambda walks one way along a horizontal segment, and a dealt
  variation stays on that falling side. Each picture still changes. The
  known-over list is empty, so the 4x ceiling is gone and a saved faster
  wish runs.
- `TERM=dumb` no longer receives the alternate screen from `tour`, `watch`,
  or room `play`. Those commands print one still postcard, or a `--frames`
  recording, and exit without cursor control.
- The CLI names a Munch board the way the game does. `NEW BEST` and
  `numinous scores` say board 2 for the board the game called "Board 2 of 3".
  The saved key stays `board:1`, and MCP `scores` still prints that key.

## [0.5.0-alpha.12] - 2026-10-25

### Changed
- Session start and handoff rules require inspecting unfinished work, preserving
  uncertain branches, and finishing on passing main. The chosen-play research
  owner specifies one optional Route Lab make, keep, return and revise pilot.
  It remains Designed; no participant session or comparative study has run.

### Security
- The locked cryptographic graph now uses `ctutils` 0.4.4, the patched release
  for RUSTSEC-2026-0385. The earlier 0.4.3 could generate conditional branches
  in operations intended to run in constant time. Pairing still compares proofs
  through `subtle`; this dependency advisory does not establish an exploitable
  timing leak in the App. Rebuild App and MCP together because the lockfile is
  part of their replay compatibility fingerprint.

### Fixed
- Windows roundtrip registration capture recognizes missing keys independently
  of display language. Restoration verifies original typed data and absence,
  reports failed deletion or import, and retains an export on restore failure.
  Focused integration tests touch only disposable test-owned keys.
- Mandelbrot in The Overture uses the existing full-resolution GPU fractal
  renderer when available, with the score's canonical camera. The adaptive CPU
  fallback remains available. An earlier celebration no longer covers the
  performance; save warnings remain visible.
- Taking over Mandelbrot during The Overture continues from the visible zoom
  instead of jumping to the live camera's opening view. Choosing the Times
  Tables experiment with U or the Cabinet releases the score without resetting
  the dial or replacing its audio bed.

## [0.5.0-alpha.11] - 2026-10-21

### Changed
- The uninstall roundtrip waits for the `numinous uninstall` process to exit,
  and still requires it to say the helper will continue. On Windows the
  maintenance helper inherits a capturing parent's pipes, so waiting for end
  of stdout was waiting for the helper to finish removing the installation.
  The command itself already returns before that work.

### Security
- The CLI HTTP client, used for the published-release check and for music
  requests, resolved `rustls-webpki` 0.103.15 and `webpki-roots` 1.0.9.
  0.103.15 could accept a path through distrusted emSign intermediates when
  the trust anchors allowed it (RUSTSEC-2026-0382). 1.0.9 still bundled the
  emSign ECC Root CA - G3 those paths use (RUSTSEC-2026-0381). The lockfile
  now uses `rustls-webpki` 0.103.16, which rejects those intermediates, and
  `webpki-roots` 1.0.10, which drops that root. `ureq` stays 3.4.1.

### Fixed
- The uninstall roundtrip saves and restores the Windows Installed Apps
  registration. That key is in HKCU, which an overridden USERPROFILE does
  not move, so a roundtrip was leaving the signed-in user's entry pointed
  at the temporary install. A managed Numinous entry whose install
  directory is gone can be replaced by a new install. An entry for a
  different install that is still on disk is left alone.

## [0.5.0-alpha.10] - 2026-10-20

### Changed
- An issue carries a short closeout before it is marked finished or a merge
  closes it. The checklist is in `AGENTS.md`. `docs/ENGINEERING.md` names the
  same rule. The changelog, the roadmap, and the packaged player documents
  remain the record of what shipped.

### Fixed
- The photosensitivity ceiling is `flash_budget_scale`. Code scanning had
  read the previous name as certificate material and reported cleartext
  logging wherever a status line or an assertion printed that speed. The
  value is a speed, and the behavior is unchanged.

## [0.5.0-alpha.9] - 2026-10-18

### Added
- `tour`, `watch`, and `play` take a live terminal when stdout is a terminal.
  A pipe or a file gets one still postcard and the title, and it does not
  light a star.
- Grouped CLI help wraps to the terminal, or to `COLUMNS` when stdout is not
  a terminal. `TERM=dumb` draws an ASCII picture. `NO_COLOR` on a normal
  terminal keeps the block picture and drops the color.
- The Cabinet, the reader, and banners share one chrome palette. The window
  stays dark. A light table is checked for contrast and is not a theme.
- A Visual Era change rides the room dip. A new journey star lights once.
- Attention is a temperature hand and a placed key. Strange Loop is a descent
  that returns to the frame it left, turned.
- Designed: Listen, a Watch form whose presets draw the frame from the mix.
  The specification is in `docs/DESIGN.md`. The mode itself is still designed.
- The interface rules live in `docs/DESIGN.md`. γ stays a Constant and is not
  drawn as a companion.

### Changed
- The spectral ink for `@` is teal. The Drifter is bright blue. New room
  accents cannot enter the magenta band. Grandfathered accents stay.

## [0.5.0-alpha.8] - 2026-10-18

### Added
- The App plays The Overture from Cabinet > Modes, beside Watch. One bed and
  the score's clock carry Chaos Game, Mandelbrot, Golden Angle, and Times
  Tables. The first room action keeps that picture and the dial. After the
  handoff, Modes offers Route Lab. The piece does not start on its own.
- Route Lab can watch nearest-next choose. In the App, V steps through the
  recorded choices. CLI `route-lab` and MCP `route_lab` use `choices`, then
  `choice_step`. Seeking does not change the delivery order. A tie does not
  say the greedy tour lost.
- A packaged Windows agent round of commit `2ac0b5ecdd287f4b1d1a5f4ef4c52e349992a462` is recorded in `docs/PLAYTESTS.md`. It is formative evidence. Sensory Alpha and the Understanding study stay open.

### Changed
- `cellular-automata`, `julia`, and `lambda-map` run no faster than 4x. The
  player's speed setting is kept, and the room says so while that wish is
  above the certified speed. The music visualizer's pump and phase nudge stay
  inside the same ceiling. `numinous describe`, `numinous study`, and the App
  arrival card name the limit for as long as a room remains on it.
- Linux CI and published packages pin Ubuntu 24.04 (glibc 2.39). A locked
  workspace check runs on Ubuntu 26.04 before `ubuntu-latest` moves. macOS
  packages set the deployment target to 15.0. The Intel package stays through
  the `macos-15-intel` runner, which GitHub retires in August 2027.
- The compiler floor is the pinned toolchain, Rust 1.99.1. The separate 1.89
  compiler job is gone.

### Fixed
- Studio no longer reads `sqrt(sqrt(2))` as `sqrt(2)`. A nested square-free radical is `closure=unsupported`, and `sqrt(1/2)` is `sqrt(2)/2`. Tones follow the curve that is drawn.
- Attention status uses the same temperature as the picture. Strange Loop names the requested depth and no longer says each level has the same shape.
- Player guides name `numinous tour` for the terminal Show.
- A refused `sing` records no XP. `plot` and `sing` send level-up lines to stderr.
- `numinous update` prints `update=installed`, `update=current`, or `update=refused`. A GitHub CLI that is missing or too old to check provenance is a refusal and exits nonzero. A failed uninstall does not call itself an update refusal.
- MCP `route_lab` text names each revealed nearest-next leg. A street that passes through another stop stays in that text when the reply is compact.
- The CLI HTTP client uses rustls 0.23.46. cargo-audit and cargo-deny rejected
  0.23.45 for RUSTSEC-2026-0346, RUSTSEC-2026-0347, RUSTSEC-2026-0348, and
  RUSTSEC-2026-0349.

## [0.5.0-alpha.7] - 2026-10-13

### Fixed
- The window uses the app id `com.blisspixel.numinous` on Wayland and X11, and
  the Linux desktop entry sets the same StartupWMClass.
- The menu help footer keeps its group spacing and no longer leaves a single
  word on its own line.
- `numinous render --out` defaults to 1024x1024 when width and height are
  omitted. ASCII rendering stays 80x40. The installer writes the bash PATH
  line to `.bashrc`, and to `.profile` only when `.bash_profile` is absent.
- An old GitHub CLI that cannot run `gh attestation verify` with
  `--source-digest`, `--signer-digest`, and `--deny-self-hosted-runners` is
  named as outdated. It no longer dumps gh help or reports a provenance
  failure.
- Linux source builds document the pkg-config, compiler, ALSA, xkbcommon, and
  libudev packages. The installer already checks for those libraries.
- Appending private state or a diagnostic log refuses a symlink, so the
  append does not change the link's target or its permissions. Replacing a
  state file through a symlink leaves the target intact and writes a regular
  file at the state path.
- Spectrum bands treat a non-finite sample as silence, and normalization
  drops a non-finite energy. The flagship golden gate rejects a non-finite
  fingerprint and a luminance signature that is not the fixed grid.
- Flagship peak, RMS, and PNG-mean comparisons reject a non-finite value
  instead of treating it as inside tolerance. Visualizer levers treat a
  non-finite band as silence, so it cannot move room time.
- An interval whose cent count overflows is not named an octave. The
  tolerance check treated a non-finite size as close enough, and the
  semitone index then became zero.
- The supply-chain job installs cargo-deny 0.20.2 and runs the same check
  the Docker action ran. Building that action pulled a Rust image from
  Docker Hub, and a rate limit there failed the job before the check.
- A non-finite frequency is not named as a pitch. A NaN was called A4,
  and an infinite frequency overflowed the octave arithmetic.

## [0.5.0-alpha.6] - 2026-10-09

### Fixed
- The Windows install, play, and uninstall roundtrip protects its workspace
  with the installer's own private-directory policy before the ancestor check
  runs. A directory created under the profile can inherit replacement rights
  that the profile itself exposes only as inherit-only rules. The check is
  unchanged and still refuses a path another account can replace.

### Added
- Flagship PNG reports now include a fixed-grid luminance signature, and
  room-bed reports now include a normalized spectral fingerprint from the
  existing analyzer. The golden gate compares both with written tolerances and
  still requires an exact PNG hash. The designed diff classifier is not part
  of this gate.

## [0.5.0-alpha.5] - 2026-10-08

### Added
- Settings > Interface Text saves Cabinet and room lettering at 100, 125, or
  150 percent of the window's own pixel scale. The same choice sizes the room
  header and footer, audio status, Show chrome, and the pause, banner, and
  journey overlays. Each surface still reduces the size until titles, status,
  and controls stay inside the window. One hundred percent keeps the previous
  scale. Reading Text remains the separate study-body setting. Gallery, games,
  Studio, and in-room pictures keep their own layout scales. Older preference
  files keep their saved values and start Interface Text at 100 percent.

## [0.5.0-alpha.4] - 2026-10-08

### Fixed
- Bound exact radical simplification in Studio readings while preserving
  numerical play for valid creations whose exact analysis is unsupported.
- Bound Gallery directory discovery before metadata inspection and capsule
  parsing, with a clear smaller-folder recovery for oversized folders.
- Create private state files with owner-only Unix permissions, tighten existing
  append files before writing, and route App crash logs through core persistence.
  Windows files continue to inherit their containing directory's ACL.
- Authenticate local broadcast pairing with fresh mutual challenges and
  role-separated HMAC-SHA256 proofs bound to the invitation and session.
  The raw capability stays off the socket. Pairing wire version 2 requires
  matching updated App and MCP binaries. Abandoned connections no longer
  consume the invitation's complete authentication failure budget.
- Verify downloaded release archives against signed provenance bound to the
  repository, release tag, revision, and release workflow before replacing
  installed payloads. GitHub CLI is now required for downloaded installations.
- Reject managed install paths whose ownership or ancestor permissions allow
  replacement by other local accounts, including macOS and Windows ACLs.
  Preserve POSIX permission-check failures in conditional callers.
  Normal private-root uninstall continues to preserve player-owned state.

### Documentation
- Define research-derived games around patterns, relationships and real
  mathematical moves, with visual, auditory and inspectable consequences.
  Review digital-player choice and curiosity research, audit current support,
  and specify an optional formative study without treating activity as proof
  of enjoyment. Keep these game and study proposals labeled as Designed.
- Put the multilingual welcome and App/MCP quick starts at the top of PLAY.
  Shorten the doorway, link detailed workflows to their owner guides, and keep
  offline experiment references and accessibility disclosures available.
  Welcome study, useful work, games, and free exploration on equal terms.
- Clarify the shared ambition of mathematical beauty, unrestricted play, and
  useful instruments for casual and expert inquiry across the three faces.
  Reconcile the vision's former separation of useful calculation from play.
- Add a manuscript-by-manuscript research atlas with pinned sources, reading
  scope, proposed interactions, expert uses, existing-room connections, and a
  typed knowledge graph. Research proposals remain separate from built features.
- Deepen the atlas with source-anchored construction reviews, reusable assets,
  reasoned paper-to-paper transfers and explicit roadmap dispositions. Add a
  scoped work register with play, expert tasks, dependencies and validation;
  lock its source coverage and generated outputs through the Rust builder.
- Generate a Markdown research sidecar for every paper and connect it to the
  atlas and work register. Add graph relationship lenses, directional evidence,
  distinct neighbors and explained discovery paths. Document research on
  mathematical graph structure and a task-based evaluation plan. Keep proposed
  Constellation discovery annotations separate from access to tools and from
  claims of demonstrated understanding.
- Compare computational reference features with current native capabilities
  and proposed CLI and terminal tools. Correct the roadmap's outdated claim
  that explanations must be earned and the north star's capability-quest status.
  Align the Understanding Alpha section with the active Sensory Alpha line and
  distinguish an optional funding decision from the required evidence gate.
- Establish Rust as the default for new maintained tooling as well as product
  code, with other languages reserved for a concrete poor fit. The research
  atlas builder uses the Rust workspace and the live core room catalog.

## [0.5.0-alpha.3] - 2026-10-04

### Added
- `numinous settings` and `numinous settings --json` report Master, Radio,
  Room Sound, Effects, and mute without a window or sound card. A shared core
  snapshot distinguishes first-run defaults from valid saved preferences,
  including legacy defaults. Inspection reads no progression and changes no
  files; malformed, oversized, or unreadable preferences return an error.
  These are App launch settings, not a claim about live or heard playback.

### Fixed
- The protected unmarked-install refusal names its recovery: download a fresh
  archive or install into a separate empty directory, keeping the old tree
  intact. Both installers retain their existing ownership checks.

## [0.5.0-alpha.2] - 2026-10-04

### Fixed
- Room titles fit beside Journey progress at compact sizes, with audio status
  in a separate row and spectrum bars below progress inside the header. Long Show title cards
  also fit their viewport. Composition checks cover every catalog title at
  the compact size, including large Journey numbers.
- Percolation's shortest crossing uses a distinct character in the CLI and
  MCP picture, as well as brighter pixel ink. Search predecessors use compact
  directions that also record visitation instead of separate index and visit
  buffers; turn and shortest-path regressions preserve the mathematical answer.
- Contact sheets fit every catalog row inside the bounded image instead of
  silently cropping the lower rooms. Captions stay inside their own tile, and
  the report names the actual dimensions.
  Share exports reject invalid size and phase before creating any output.
- Gallery discovery retains only the newest displayable creations while
  scanning, with stable timestamp ties, rather than loading the whole archive
  before applying its display cap. Invalid files and links remain excluded,
  and retained remix lineage follows the final wall order.

## [0.5.0-alpha.1] - 2026-10-04

### Added
- A shared brightness ramp for faint guides, secondary detail, main shapes,
  and hot highlights, with all catalog and hidden accents checked against a
  CIELAB lightness band and graphical contrast floor. Catalog sweeps check
  mark separation, mono visibility, and dichromacy; the current audit and
  flagship visual goldens follow the intentional rendering change.

### Fixed
- Hilbert lights a neighborhood along its thread; Percolation leaves closed
  sites dark and exposes a shortest crossing; Wireworld separates conductor,
  electron head, and tail. Visible pixel touch responses across the catalog
  now survive the color-free renderer. Mandelbrot keeps its smooth multicolor
  field. App control labels retain readable main-idea ink.
- Rule 30 keeps its named rule during ambient growth. Variations move the
  initial seed and the player's dial still reaches other rule bytes. This
  removes an unasked rule-changing gallery that both mislabeled the picture
  and exceeded the measured flash budget after the accent change.
- The package minor now follows active Sensory Alpha work. Understanding
  Alpha's qualifying study remains open independently. Human playtests remain
  optional, with no machine gate waived.
- The Sensory Lift branch work is reconciled with main, including the refused
  native macOS pacing attempt. Historical receipts stay explicitly separate
  from current qualification. The roadmap now gives the bounded execution
  path to First Light, and work branches retire after integration.

## [0.4.0-alpha.34] - 2026-10-03

### Added
- Saved study body text sizes at 100, 125, and 150 percent, selectable from
  Settings > Reading Text, A-/A+ buttons, or minus/plus in the reader.
  Source anchors retain each depth's reading position through reflow. Size
  survives language and room changes and relaunch; earlier preference schemas
  retain all existing settings and default to 100 percent. Brackets keep their
  volume shortcuts while reading. Native reader plates cover every size in
  English and Japanese, with first and final pages at both supported windows.

### Fixed
- Desktop Cabinet lists page around the selected row when their minimum
  readable rows cannot all fit. Every Settings row remains reachable by arrows
  or controller navigation and stays above the help and controls footer.

## [0.4.0-alpha.33] - 2026-10-03

### Fixed
- Packaged installation guidance distinguishes managed installs from loose
  archives and source checkouts when explaining `numinous update`.
- Optional MCP audio no longer discards notes or Show continuation when
  the WAV exceeds the encoded attachment budget. The successful result
  keeps its notes and an explicit `audioOmission`, including in compact
  mode. The impossible shorter-sound advice is replaced by full-length
  CLI export guidance. Core provides exact WAV size preflight, avoiding
  synthesis of an oversized attachment. Show schema version 3 declares
  the omission, and regressions follow the audio-enabled Overture through
  its final handoff. Existing attachment limits remain unchanged.

## [0.4.0-alpha.32] - 2026-10-03

### Added
- A required software-Vulkan comparison of the CPU and GPU Mandelbrot field
  on every pull request and main build, with exact-test execution checked.
- Every App room change fades through the near-black stage, with a shorter
  plain fade under reduced motion. Rapid changes wait at the stage to keep
  arrivals at least half a second apart; deterministic full-white sweeps check
  transition flashing without claiming to certify each room's moving content.
- Drag dials and Studio knobs glide on critically damped springs. Accepted
  input, grading, saved creations, postcards, and sound keep exact written
  values. Reduced motion applies input immediately.
- Prose locks that fail on a wrong count, not only on a missing right one. A
  shared census of current documents holds every stated catalog, wing, MCP
  tool, and screen-matrix count to live data, and history files are exempt.
- A version lock: a bare version number in a current document must be the
  workspace version, and README, the documentation map, and the roadmap must
  state it. Past releases are named by tag.
- A packaging regression that refuses a relative link in any shipped Markdown
  file to a path the release archive does not carry.
- `PLAY.md` warns about the rooms that flash past WCAG 2.3.1 or hide their touch
  response without color, and names `numinous access`; a CLI test now holds the
  packaged page to the same known-limit lists as the full manual.
- `STUDIO.md` documents the closure, tones, slope, and partial readings, where
  each face shows them, and what stays a hypothesis.
- One shared master chain for App sound. Every source plays on a room, music,
  or effect bus. The buses share a reverb with a 2.2 second decay, at a
  modest send for room sound, a drier one for game cues, and none for the
  radio, then pass the master level and a soft limiter that replaces the hard
  clip. Room changes wash the outgoing score into its tail over the visual
  fade's nominal duration. Rapid changes interrupt smoothly; radio keeps
  its track and position.
- Settings holds separate Radio, Room Sound, and Effects levels beneath
  Master, each persisted with the other options. The audio badge names the
  level when the active source's own level is zero. A long Settings list steps
  its rows down in whole pixels instead of running into the footer.
- Every room-bed and `SoundSpec` note now speaks through one house
  articulation: a sine lead blooms, a triangle lead plucks, anchors swell, and
  each decays and releases exponentially instead of being switched on and off.

### Changed
- Mandelbrot uses a smooth multicolor escape-time field on both CPU and GPU,
  with one palette owned by core. Violet, teal, amber, and rose ease into the
  near-black outer field instead of two bright blue cutoff bands. The set's
  interior stays dark; text retains escape-time weight marks. The main cardioid
  and period-two bulb skip redundant interior iteration.
- `DESIGN.md` designs Vibe, a radio-and-chill form of Watch in which a station
  plays through and the music chooses and paces the rooms, and the roadmap
  schedules it after the arc. Decision 10 records the first packaged Linux run
  and the native aarch64 Linux test pass.
- The roadmap opens on a **Now** screen with the next moves in order: the
  Sensory Lift, mathematical honesty and photosensitivity, the arc, room depth,
  the wing and voice pass, and structural debts. Its build ledger and dated
  syntheses moved unedited to the frozen `docs/history/ROADMAP_LEDGER.md`, the
  duplicated 1.0, 1.x, and 2.0 sections are merged, and each 0.5 to 0.9
  milestone gains an agent-and-machine exit. The decisions section is unchanged.
- `PLAY.md` puts a human's first session first and the MCP reference after it,
  replaces the long term-by-term readings enumeration with one short block, and
  documents `numinous open-studio`, which tools return readings, and the App
  Studio keys. The play skill gets headed sections and the same short block.
- `DESIGN.md` and `VISUALS.md` state the visual law, meaning lives in shape and
  lightness and hue is a second voice, and `VISUALS.md` adds the mark
  vocabulary with the designed ink table. `DESIGN.md` gains a Voice section
  with the locked doorway rules and worked examples, and the docs agree on
  explanation timing, free Eras, era order, transitions, springs, and reduced
  motion.
- The documentation map links every doc, lists decision 0003, the ledger,
  release notes, and evidence, and gives ROADMAP sole ownership of priorities.
  Stale catalog counts and versions in owner docs are corrected.
- Core owns Show direction. Every catalog room has a director profile: a phase
  window to perform and a reduced-motion still, derived from the postcard or,
  in a short authored table, chosen to avoid a sweep's ugly end or a staged
  room's graded answer. A test sweeps every staged window for that answer.
- `ShowDirector` orders the hands-off Show by integer scores over derived
  features (accent hue, motif tempo and key, and ink and motion measured on the
  ASCII canvas), with a seeded draw among the best three. It never places two
  rooms of one wing side by side or parks on a near-static room, weights
  toward the new Front Hall collection of 25 rooms, and keeps staged rooms at
  their canonical variation. Passing through a room records no visit.
- The Overture is core data: four beats (Chaos Game, Mandelbrot, Golden Angle,
  Times Tables) with exact phases, eased key moves, full-motion timing,
  dissolve lengths, a continuous bed, and a hand-off into Times Tables at K=2.
  Its last beat carries the octave lock as exact fractions: the dial settles
  from 43/20 through 41/20 to 2 while the voice settles from 43:23 through
  41:21 to an exact 2:1.
- `watch_show` accepts `show: "overture"`. Each of its four cues returns three
  authored looks, or the beat's finished still under reduced motion. The last
  cue carries `segment.sound.octaveLock`, with exact fractions, cents from an
  exact octave, and the frequencies the voice really plays, and its `next` is
  a `play_room` call that hands over the Times Tables dial at K=2. The tool
  count and the Strange Loop default are unchanged.
- `numinous.show-segment` is schema version 2: the `passage` look role,
  `segment.sound.octaveLock`, and a `play_room` hand-off in `next`.
- The photosensitivity sweep measures the App's worst case: 60 frames a second
  at every speed from normal to 8x, read from constants the App now shares with
  the core. Coupled Tents, Gauss Map, and Ricker Map leave the flash list.
  Cellular Automata, Julia Set, Lambda Map, and Pickover Attractor join it as
  flashing at 8x only, and the access report says from what speed.
- The room bed's loop seam is continuous rather than silent: releases that run
  past the end wrap to the start, so the loop never cuts its own tails. Room-bed
  peak and RMS move accordingly, and MCP `listen_room` names the renderer
  `numinous.chiptune.stereo.v2` and reports each event's articulation.
- A game cue and a room event no longer replace each other; each bus has its
  own one-shot slot.
- App preferences move to schema 3, which adds music, room, and effect levels
  (default 100 percent). Schemas 1 and 2 still load with those defaults and
  retain every existing choice. Parsing stays all-or-nothing.
- The Settings menu adjusts any numeric row through one shared path instead of
  a single hard-wired Volume row, so left, right, and activation behave the
  same for every level a row holds.

### Fixed
- Pickover keeps its mathematically bounded viewport instead of magnifying
  each orbit to fill the frame. It uses only actual iterates, with no
  substitute spiral, and leaves the measured flash-limit list through 8x.
- GPU startup tries primary backends before initializing OpenGL, retaining
  OpenGL as an offscreen fallback. Native HDR surfaces use primary backends.
  This avoids an observed AMD OpenGL teardown crash while rendering on Vulkan.
- Studio refuses a bare unknown name such as `zzzzz` instead of producing a
  flat plot, an A3 drone, and a save door. The shared parser applies the rule
  across faces and portable creations. Named parameters inside formulas such
  as `sin(b*x)` still bind normally.
- `numinous-app` launched without a display (over SSH, or on a headless
  Linux machine) now says it needs a desktop session, names `numinous` and
  `numinous-mcp` as the faces that need no window, and exits with status 1.
  It used to panic into an abort with nothing on the terminal, the reason
  left only in the crash log; every App panic now also reaches stderr.
- The terminal Show's curtain line, the exit tease of live terminal views, and
  a landed Times Tables goal no longer print a staged room's reveal before its
  wager and summon. CLI `reveal`, MCP `reveal_room`, and these surfaces share
  one core gate, `Journey::explanation_open`.
- The App Show no longer prints each room's reveal in capitals over the art.
  It names the room on arrival, and its legend offers the explanation on
  request (E, or the controller's Select).
- Under reduced motion the App Show rests on each room's postcard still and
  waits for the player, as the accessibility list promises, with a legend that
  names the next-room key. A music-driven visualizer no longer moves a held
  phase.
- Under reduced motion a screen shake becomes a still edge around the frame
  for the same frames, marking the moment without moving the picture.
- Expanding maps no longer collapse in binary floating point. One shared core
  iterator carries their orbits exactly or with a deterministic dither of at
  most 2^-44 a step. The Tent Map's density at mu = 2 is now uniform; before,
  1,986 of its 2,000 samples sat at exactly 0.
- Coupled Tents draws a density cloud of its attractor and reports the exact
  transverse exponent ln 2 + ln|1 - 2 eps|, which crosses zero at the true
  threshold 1/4. It no longer falls to the origin and calls that synchrony.
- Gauss Map keeps one seed per visit and reveals its legs over time. Rational
  seeds end with a mark instead of an invented 0 <-> 0.5 cycle, which the
  postcard used to show. The graph breaks at each jump, and the Gauss density
  is drawn as a faint guide.
- Ricker Map draws its attractor on equal axes that never clamp, with 16 faded
  legs and a population strip whose light holds steady because the long-run
  mean population is exactly 1.
- Angle Doubling's step dial reaches 64 and shows where the machine's 53 binary
  digits run out. Its graph samples lie on the drawn graph.
- Logistic Orbit draws 32 faithful legs instead of 200, which flashed at 8x.
- The Rule 30 postcard shows Rule 30 rather than Rule 54.
- Game cues no longer scale by the master volume twice. Each plays at its own
  level beneath Effects and Master, so a half-volume Cabinet no longer plays
  its cues at a quarter.
- Reverb damping remains finite and strictly stable at unusually low device
  sample rates, avoiding unity feedback poles from coefficient rounding.
- `NUMINOUS_MUTE` silences one launch without becoming the saved mute choice.
  Previously the next settings save recorded it, and later launches stayed
  muted with the switch unset.
- Compact menus fit their visible rows above the help and controls, keeping
  every selected Settings row reachable without overlapping its description.

## [0.4.0-alpha.31] - 2026-10-01

### Added
- Route Lab offers reproducible random maps with bounded node, extra-road, and
  maximum-cost options. Replacing a map is undoable and clears stale search.
- Native shortest-path search has independent start and end controls, including
  explicit map picking, while the current recording retains its own endpoints.

### Changed
- Simplify the README around first play, the three modes, and current status.
  Keep two representative screenshots, with the fuller gallery, bundled Studio
  experiment table, and Route Lab details in their linked guides.
- Use repository links for README guides and images that are not included in
  release archives, so the packaged entry page can reach them too.
- Route Lab's native editor and thumbnails reuse the room's teal accent.
  Map labels and nodes use the same accent instead of an unrelated magenta.
  Search states retain their shape, line-style, and brightness distinctions.
  Refresh the committed color audit for the resulting mark set.
- Mandelbrot's CPU image keeps non-escaping samples on the near-black stage and
  uses accent brightness for the exterior, replacing its gray fill.

## [0.4.0-alpha.30] - 2026-10-01

### Added
- Route Lab SHARE exports a chosen question and exact authored network as one
  portable project document without appending to the local project chain.
- The native App receives portable route project files by drop or launch path in a
  paused preview. OPEN starts an in-memory experiment, KEEP explicitly imports
  the question locally, and cancellation restores the interrupted session.
- Core owns pure portable document construction and preview, bounded file
  admission, and immutable export through the existing project format.
- The local Gallery discovers portable route questions beside Studio creations
  and opens them through the same paused receiving flow.

### Changed
- Packaged instructions explain native question sharing and deliberate receiving
  alongside the existing CLI and MCP project round trips.
- Sharing receipts preserve file-path case and Unicode, with bounded text and
  paging for long paths. The bitmap font also includes the path separator glyph.
- Received and kept questions and Gallery captions use the bundled shaped text
  renderer, with paging for question overflow. Dense previews distinguish
  deliveries and the depot without overlapping every junction label; compact
  Gallery hints retain the back action.

## [0.4.0-alpha.29] - 2026-10-01

### Added
- Route Lab search draws the revealed calculation on the street network in
  ordinary play and native authoring. Tentative predecessors, settled costs,
  the latest relaxed road, and the completed path have distinct marks. Dense
  and compact authoring maps retain a junction inspector. Clicking a node
  selects that inspector without advancing or restarting the search.
- Core projects only the caller-revealed prefix into per-junction costs,
  predecessors, and unseen, tentative, settled, or unreachable states. CLI
  text and additive MCP `trace.view` share that projection. Backward seeks
  remove later knowledge, and final results remain withheld until completion.
- The App screenshot matrix covers search initialization, cheaper predecessor
  replacement, backward stepping, disconnected completion, and dense networks.

### Changed
- Packaged player instructions explain search states, connection marks,
  cumulative costs, and inspection across the three faces.
- The bitmap font renders the tentative cost marker used by Route Lab.

## [0.4.0-alpha.28] - 2026-09-30

### Added
- Route Lab is a playable street-map room on the App, CLI, and MCP. Choose a
  delivery order, change a road cost, compare nearest-neighbor with the exact
  minimum round-trip cost, and accept a displayed strictly improving two-edge
  exchange. The App supports mouse, controller pointer, and local keyboard
  actions, retaining edits after a completed gesture and across bounded input
  history rollover. Core owns bounded positive-cost shortest paths, actual
  street reconstruction, and exact subset dynamic programming. Independent
  shortest-path and exhaustive tour oracles cover the mathematical contract.
  The native room also supports closing and reopening roads, bounded undo, and
  caller-paced inspection of recorded shortest-path decisions. Visible pointer
  controls and local keys share the same operations; invalidated traces restart
  against the edited network, and unreachable deliveries remain inspectable.
- A canonical Route Lab workbench supports custom bounded street networks,
  required-stop and depot changes, preserved player orders, road costs and
  closures, bounded undo, and exact comparisons. CLI `route-lab` and private
  MCP `route_lab` share validated caller-carried snapshots and one JSON adapter.
  Recorded trace cursors bind to the current revision and canonical network digest,
  and imported events are regenerated. Followable next calls reveal real solver
  steps or accept a strictly improving exchange. Atomic network replacement uses
  the same checked revision, bounded undo, and trace invalidation contract.
- Route Lab has native network authoring through Cabinet CONSTRUCT. Road,
  junction, delivery, depot, order, search, and Keep controls share core behavior
  across pointer, keyboard, and controller input. Failed changes leave the
  experiment intact; leaving and returning retain its in-process session.
- Portable route creations preserve authored roads, closures, stops, and order.
  The existing project chain keeps their chosen questions and reopens exact
  networks from the Cabinet or followable CLI/MCP previews. Explicit remix
  records a parent; ordinary edits and saves preserve existing lineage.
  Reopening begins fresh undo and playback. Route-containing projects use
  version 2, with legacy Studio version 1 bytes and identities unchanged.
  CLI adds route capsule export and project keep, import, export, and JSON resume.
- Focused App screenshot generation accepts `--room <id>` and uses the same
  composed rendering and domain checks in a separate output directory.
  `--route-editor` adds native authoring views with keyboard and controller
  hints at four window sizes; default and compact views join the release matrix.
- Portable plugin validation uses pinned official JSON Schema fixtures and
  the reference skill validator. Real YAML parsing rejects duplicate keys and
  unsafe tags. A production MCP conformance gate checks knowledge-export
  escaping, correction lineage, pagination, and portable UTF-8 file hashes.
  These checks run locally and in CI; real-host discovery remains open.

### Fixed
- Studio graph and overlay pictures preserve sampled undefined gaps in both
  the App and core text preview. Isolated finite points remain visible; samples
  on opposite sides of a domain gap are no longer joined into a false curve.
- Studio shows slope and partial readings before navigation context and keeps
  the insertion cursor visible when a long formula exceeds the editing row.
- Room footers choose their text scale from the available content budget, so
  widening the window no longer hides a status that fit at a narrower size.
- Route Lab scales its map labels for ordinary windows while preserving compact
  controls beneath the composed App chrome.
- Route Lab explains the delivery task, labels selected roads separately from
  the BD cost control, narrates cumulative search costs, and gives repair
  guidance for unreachable deliveries. Player-facing copy distinguishes
  delivery order, street walk, and round-trip cost. Plain CLI output presents
  a readable comparison; JSON working state remains available with `--json`.
- Direction and room documentation describe the built project-resume loop and
  search playback accurately.
- Native route editing retains the saved question on reopening, selects an
  added road after canonical sorting, binds search narration to the recorded
  endpoints, and releases controller input across pause. Capsule-only saves
  preserve a custom network. New-road drafts cannot edit a hidden old road.
- Route Lab keeps malformed replay payloads isolated through history compaction
  and oversized input admission, without discarding real commands after a
  closing frame marker.
- The portable plugin identifies Nick Seal as its author.
- Windows commit hooks select the same Python interpreter as the documented
  local gate, so installing its pinned validators also satisfies the hook.
- Interoperability fixture digests agree with committed bytes and remain valid
  after checkout on Windows and POSIX systems.

### Changed
- The roadmap summarizes the current finite oscillator-sum capability in one
  entry and leaves incremental history in this changelog. Entry-document
  catalog counts and the App QA inventory are checked against live metadata.

## [0.4.0-alpha.27] - 2026-09-30

### Added
- A checked two-oscillator path or overlay sounds the frequencies its
  closure already names. Frequency `1` is 110 Hz, and each other named
  frequency is 110 Hz times its cycles per unit time. The App plays those
  sustained tones after Enter. CLI `open-studio` and MCP
  `structuredContent.tones` report the same reading. The sung melody and
  its MIDI file stay the sampled curve. `sqrt(2)` is not replaced by a
  nearby ratio, and the capsule is unchanged.
- An open graph `sin(a*x)` grows a second curve `a*cos(a*x)`, checked
  against an independent slope. The App plots and sings both on one
  vertical axis. CLI `open-studio` and MCP `structuredContent.slope`
  report the same reading. `floor`, `mod`, `min`, `max`, `euclid`,
  `pat`, and `note` are refused. The capsule, the postcard, the text
  preview, and `melody.mid` stay the player's source.
- An open graph that sums `sin(a*x)` with a line or an integer power of
  `x` grows that slope beside the graph. The opening formula
  `sin(a*x) + x/3` grows `a*cos(a*x)+1/3`. `1/3` stays a quotient. The
  App plots and sings both on one vertical axis. CLI `open-studio` and
  MCP `structuredContent.slope` report the same source. The capsule, the
  postcard, the text preview, and `melody.mid` stay the player's source.
- An open graph `cos(a*x)` grows a second curve `-a*sin(a*x)`, checked
  against an independent slope. A sum with a line or an integer power of
  `x` rewrites the same way. The App plots and sings both on one vertical
  axis. CLI `open-studio` and MCP `structuredContent.slope` report the
  same source. The capsule, the postcard, the text preview, and
  `melody.mid` stay the player's source.
- A parametric path whose `x` and `y` are each a sum of two oscillators
  grows the first term beside the path, on the same frame. The App sounds
  one tone per recognized frequency. CLI `open-studio` and MCP
  `structuredContent.partial` report the same reading. The capsule, the
  postcard, the text preview, and `melody.mid` stay the player's source.
- A parametric path with a two-oscillator sum on one coordinate, and one
  oscillator on the other, grows the first term of each coordinate on
  the same frame. The App sounds one tone per recognized frequency. CLI
  `open-studio` and MCP `structuredContent.partial` report the same
  reading. The capsule, the postcard, the text preview, and `melody.mid`
  stay the player's source.
- A parametric path with a third oscillator on a coordinate grows the
  first term of each coordinate on the same frame. The App sounds one
  tone per recognized frequency. CLI `open-studio` and MCP
  `structuredContent.partial` report the same reading. The capsule, the
  postcard, the text preview, and `melody.mid` stay the player's source.
- An open graph that sums exactly two oscillators grows the first term
  on the same vertical axis. The App sounds one tone per recognized
  frequency. CLI `open-studio` and MCP `structuredContent.partial`
  report the same reading. The capsule, the postcard, the text
  preview, and `melody.mid` stay the player's source.
- An open graph with a third oscillator grows that same first term on
  the same vertical axis. The App sounds one tone per recognized
  frequency. CLI `open-studio` and MCP `structuredContent.partial`
  report the same reading. The capsule, the postcard, the text
  preview, and `melody.mid` stay the player's source.
- A parametric path with a fourth oscillator on a coordinate grows the
  first term of each coordinate on the same frame. The App sounds one
  tone per recognized frequency. CLI `open-studio` and MCP
  `structuredContent.partial` report the same reading. The capsule, the
  postcard, the text preview, and `melody.mid` stay the player's source.
- An open graph with a fourth oscillator grows that same first term on
  the same vertical axis. The App sounds one tone per recognized
  frequency. CLI `open-studio` and MCP `structuredContent.partial`
  report the same reading. The capsule, the postcard, the text
  preview, and `melody.mid` stay the player's source.
- A parametric path with a fifth oscillator on a coordinate grows the
  first term of each coordinate on the same frame. The App sounds one
  tone per recognized frequency. CLI `open-studio` and MCP
  `structuredContent.partial` report the same reading. The capsule, the
  postcard, the text preview, and `melody.mid` stay the player's source.
- An open graph with a fifth oscillator grows that same first term on
  the same vertical axis. The App sounds one tone per recognized
  frequency. CLI `open-studio` and MCP `structuredContent.partial`
  report the same reading. The capsule, the postcard, the text
  preview, and `melody.mid` stay the player's source.
- A parametric path with a sixth oscillator on a coordinate grows the
  first term of each coordinate on the same frame. The App sounds one
  tone per recognized frequency. CLI `open-studio` and MCP
  `structuredContent.partial` report the same reading. The capsule, the
  postcard, the text preview, and `melody.mid` stay the player's source.
- A core project document, `NUMINOUS_PROJECT 1`. It keeps one question, a
  closed next call, catalog room ids, typed evidence links, and an optional
  Studio creation. Import and correct are separate from keep. Resume previews
  what is present, missing, corrected, collided, or incompatible, and it does
  not apply the project or copy journal text.
- MCP `project` keeps, imports, corrects, and previews one explicit project
  chain at `NUMINOUS_PROJECT` (default `.numinous-project`). Resume does not
  apply the next call. `forget` can erase the chain without erasing the
  journal.
- CLI `numinous project resume` prints that preview. `--apply` writes the
  question into this process's workspace intention and, when the next call
  names a present room, that room into place. The workspace is not saved.
  Journal text stays in the journal. The next tool is not called.
- The App Cabinet offers The Question when a project chain is present. It
  shows the question and what is missing, corrected, collided, or
  incompatible, and it withholds journal text. A present creation opens
  paused. Enter starts that creation. Esc leaves. The project file, the
  journal, and the journey stay unchanged, and the next tool is not called.
- Overlay closure for two harmonic oscillators. Opening `closing-voices`,
  `shorter-window`, or `wandering-voices` reports ideal cycles in the window
  and a common period when the model has one. `shorter-window` keeps the
  closing formulas on `[0, 1]`, so the counts are not the period.
  `wandering-voices` names `12*sqrt(2)` and no positive common period. The
  same fact is on the App status line, CLI `open-studio`, and MCP `closure`
  with kind `voices`. A picture is not the proof, and the trial does not
  gate play.

### Changed
- The roadmap records the Studio readings that are built and the ones
  that remain open. The frequency tones are built. The slope of
  `sin(a*x)` is built, including a sum of that form with a line or an
  integer power of `x`. The slope of `cos(a*x)` is built. The first term of a two-oscillator sum is built,
  including a sum on only one coordinate, a third term, a fourth term,
  a fifth term, a sixth term, a seventh term, an eighth term, a ninth term, a tenth term, an eleventh term, a twelfth term, and a graph
  that sums two, three, four, five, six, seven, eight, nine, ten, eleven, or twelve oscillators. The rest of
  the slope grammar remains a hypothesis. A thirteenth term on a path, and a
  thirteenth term on a graph, remain hypotheses.
  The winding of a closed path remains a hypothesis. One triangle in
  three geometries remains a hypothesis behind the commissioned five.
  A question box, homework steps, curated facts about
  the world, and any call to an external answer engine stay out.

### Security
- `rustls` 0.23.42, reached through the CLI HTTP client, accepted a TLS 1.3
  handshake message on the wrong encryption level (RUSTSEC-2026-0285). The
  lockfile now uses `rustls` 0.23.45, which rejects that record, and
  `rustls-webpki` 0.103.15 with it.

### Fixed
- The least period of two commensurate oscillators is no longer truncated.
  Frequencies 2 and 4 have period `1/2`, not `0`. Two rational multiples of
  one shared square root have a period, for example `sqrt(2)/2`, rather than
  an aperiodic label. Paths and overlays share that result.

## [0.4.0-alpha.26] - 2026-09-13

### Added
- Field melody in Studio. Height and phase fields sing the stored reading
  along the real axis (`y = 0`). Height is the plate's doubling ladder.
  Phase is the argument wheel. The zero reading stays silent: it is a
  proof, not a sample. CLI `numinous sing the-bowl`, MCP `sing_expression`
  with `reading`, and the App live voice share that core mapping. `PLAY.md`
  and the skill say so.
- Named pitches in Studio. `note("c e g")` writes MIDI pitches as a graph
  over steps: the sample is the MIDI number and a rest is `.`. Letters `c`
  through `b`, `#` or `s` sharp, `b` flat, octaves `0` through `9`, default
  4, at most 64 pitches. The voice sings those pitches and the piano roll
  reads them on every face. CLI, MCP, and the App plot, save, reopen, and
  fork them, and overlay layers a melody over a rhythm. Bundled family
  `notes`: `major-triad` and `octave-climb`. `PLAY.md` and the skill name
  the ids.

### Changed
- Linux CI drops the image's unused Chrome apt source before `apt-get
  update`, so a hash mismatch there cannot fail the compile.
- Dependency updates are opened by hand. The Dependabot configuration is
  removed and its security updates are switched off, so no automation
  authors commits on `main`. `taiki-e/install-action` moves to v2.87.10,
  `github/codeql-action` to v4.38.0, and `ureq` to 3.4.1. The CodeQL
  upload no longer special-cases any author.
- Named sliders in Studio. A formula may bind extra identifiers besides `a`.
  Each is a finite value inside a declared closed range. Capsules write
  `NUMINOUS_STUDIO 6` only when extra sliders exist, so every older file still
  opens. `a` stays the unnamed default knob. CLI `--slider name=value`, MCP
  `sliders`, and the App plot, save, reopen, and fork them. App Tab selects
  a slider, Up/Down steps it, Home restores 1 when that is in range.
  Bundled family `named-sliders`: `extra-knob` and `live-ratio`. `PLAY.md`
  and the skill name the ids.
- Overlay programs: two to four graphs share one window, knob, sliders, and
  scale. Type `sin(x) & cos(x)`. Every graph sings in WAV; MIDI stays the
  first curve. Capsules write `NUMINOUS_STUDIO 7` only when more than one
  graph is present. CLI, MCP, and the App plot, save, reopen, and fork them.
  Bundled family `overlay`: `the-parts` and `the-sum`. `PLAY.md` and the
  skill name the ids.
- Euclidean rhythms in Studio. `euclid(hits, steps)` places that many onsets
  as evenly as possible among that many steps. The graph is 1 on a hit and
  0 on a rest. Overlay layers them: `euclid(3,8) & euclid(5,8)`. The step
  count is at most 64. CLI, MCP, and the App plot, save, reopen, and fork
  them. Bundled family `euclidean`: `tresillo` and `three-against-five`.
  `PLAY.md` and the skill name the ids.
- Pattern text, first Pattern Studio view: an integer 0/1 graph reports
  tracker marks, `x` on a hit and `.` on a rest. Tresillo is `x..x..x.`.
  Overlay rows share the same window. CLI, MCP, and the App Studio status
  name them. This is a reading of the formula that already draws, not a
  second document.
- Step grid, second Pattern Studio view: the same 0/1 rows as a numbered
  grid (`12345678` over `x..x..x.`). The App draws the hits as cells.
  CLI `grid=` and MCP `structuredContent.grid` name them.
- Editable tracker: type `x..x..x.` or `pat(x..x..x.)`. That is the same
  0/1 graph that already draws, sings, and reports pattern text and the
  step grid. Overlay rows with `&`. A row may run hits together:
  `x.x.xx.x` is five.
- Piano roll, Pattern Studio's pitch view: the sung MIDI voice as a
  pitch-over-time grid. Tresillo on eight steps is two rows, hits at 24
  semitones and rests at the root. CLI `roll=` and MCP
  `structuredContent.roll` name it. The App names ROLL on the status
  line. This is a reading of the same notes that sing, not a second
  document. The curve stays the picture. The understanding collector
  accepts optional plot `roll` without expanding study material.
- Overlay quest, first contrast: family `two-voices` draws the two
  oscillators of Returning home as graphs over the same window.
  `closing-voices` is the 1 and 17/12 pair; `wandering-voices` replaces
  17/12 with `sqrt(2)`. The path capsules stay `full-return` and
  `almost-home`. Every graph sings in WAV; MIDI stays the first curve.
  App PageDown after Another ratio opens Closing voices; PageUp returns.
  `PLAY.md` and the skill name the ids.

### Fixed
- The wing browser no longer shows two pairs of near-identical names, and the
  three most famous fractals in the product are no longer filed outside
  `Fractals`. A wing was free text on the room's metadata and the browser built
  its list by grouping rooms whose wing strings matched, so a fresh phrase
  minted a wing in silence. Two arrived that way: `Fractals & the Infinite`,
  holding the Mandelbrot set, the Julia set and the Barnsley fern beside a
  thirty-five room `Fractals` that held their derivatives, and `Chance & Noise`
  beside `Chance & Order`. Neither appeared in any document. Both are merged
  into the wing they sat beside, so thirteen wings hold 355 rooms. Nine rooms
  changed the wing they are filed under and nothing else; the reviewed catalog
  checksum is rebaselined over exactly that. `CATALOG_WINGS` now closes the set,
  and a test refuses a room filed outside it and a name no room uses, so the
  next accidental wing is a build failure rather than a playtest finding.
- `VERIFY.md` told a downloaded player there are 40 MCP tools, "24 public play
  tools, fifteen private". The tests pin 41: 24 public, 16 private, and one
  broadcast consent control. The stale split was arithmetically self-consistent
  and wrong, which is the hardest kind to notice, and `VERIFY.md` is one of only
  four files a release archive carries. `docs/ROADMAP.md` said 40 in three more
  places while already saying 41 in two others.
- `scripts/verify.sh` and `scripts/verify.ps1` now run the two Sensory Lift
  platform contracts and the 1.89 MSRV check that `main CI` requires. Without
  them the release gate could print "All checks passed" and exit 0 while naming
  none of the three jobs about to fail. The contracts' own "runs once in every
  local and CI gate" test did not list the release gate, which is why the hole
  was invisible; it lists it now, and the platform proof, which had no wiring
  test at all, has one.
- The 1.0 gate table said six rooms carry a standing dull or mute verdict from
  packaged play. The most recent round records two, `attention` and
  `strange-loop`; the other four were answered and the table kept the original
  figure. Short doorways were quoted at 246 in three places and measured in
  none, and the catalog holds 245. A shrink-only count now measures it, so the
  number moves when a doorway is rewritten rather than when someone remembers.
- `AGENTS.md` told a contributor in its house-rules section that commit messages
  are not scanned, and then explained fifty lines later that a commit-msg hook
  and CI hold them to the same three rules. The second is correct. The first was
  what a new contributor read first.

## [0.4.0-alpha.25] - 2026-09-09

### Added
- Studio fields: a second independent variable. Type `z^2 - 1` or
  `x^2 + y^2 - 1` and Formula Jam draws a character plate instead of a
  curve. Three readings of one expression: phase, height, and a proved
  zero curve that can also say it does not know. Capsules write
  `NUMINOUS_STUDIO 5` with the requested window and reading. CLI, MCP, and
  the App plot, save, reopen, and fork them. Fields are seen first: they
  have no melody. Bundled family `three-readings`: `simple-zero`,
  `a-pole`, `the-circle`, and `the-bowl`. `PLAY.md` and the skill name the
  ids.

### Changed
- Lissajous study no longer points at `docs/experiments/returning-home.md`,
  a file no packaged player can open. The treatment names the bundled
  `full-return`, `almost-home`, `same-place`, and `another-ratio` ids in
  English and the Japanese draft. MCP `study_room` for Lissajous carries
  the same optional Returning home construction `describe_room` already
  named, with `next` already bound as a followable `plot_expression` list.
  Other rooms omit it. `PLAY.md` and the skill say so.
- `AGENTS.md` now names the seams and honesty rules later sessions were
  rediscovering from playtests. Core owns product truth; faces translate.
  A packaged player can read only `PLAY.md`, `README.md`, `VERIFY.md`, and
  the play-numinous skill. A structured `next` is a followable tool call.
  `scripts/check.ps1` and `scripts/check.sh` are the local fast floor;
  `verify` remains the release gate. `CLAUDE.md` stays a thin pointer.
  `docs/ENGINEERING.md` records the followable-next evidence rule next to
  the packaged-doc rule it already owned.

### Added
- Another ratio is a bundled Returning home capsule, `another-ratio`. CLI,
  MCP, and a packaged player can open it by id, the same way as full-return.
  PageDown after same-place still reaches it; the walk is the family table,
  not App-only magic. The y formula stays `sin(2*pi*t)`, so 8/5 remains a
  player-typed check. `PLAY.md` and the skill name the id.
- Returning home has an independently checked closure trial. Opening a
  two-oscillator parametric path reports whether the ideal motion repeats,
  its exact period when the frequencies are commensurate, and whether a
  half-period checkpoint is a full-state return or a position-only trap.
  Full-return is period 12, almost-home is aperiodic, same-place reverses
  velocity at t = 0.5, and an unseen 8/5 construction is period 5. Core
  owns the verdict; CLI `open-studio`, MCP creation results, and the App
  Studio status line project it. Save and reopen preserve it. The trial
  does not gate play. Lissajous offers CONSTRUCT or `O` to open the first
  Returning home capsule; PageDown and PageUp walk the family without
  wrapping. After same-place, PageDown opens Another ratio, a period-1
  starter with no spoiler frequency. Esc or Tab leaves.
- Fermat Spiral has an authored Mathematics treatment, the fifth after
  Lissajous, Times Tables, Kepler Areas, and Golden Angle. It states
  `r^2 = a^2 theta`, identifies the two opposite signs of `r` with the room's
  two arms, and derives the equal-area identity between successive turns.
  English only. The Golden Angle treatment already named this room as the
  radial half of the packing; the refusal that names where mathematics is
  written now includes `fermat-spiral`, and `PLAY.md`, the skill, and the
  README say so.
- Golden Angle has an authored Mathematics treatment, the fourth after
  Lissajous, Times Tables, and Kepler Areas. It states Vogel's packing,
  proves the room's step is `pi*(3-sqrt(5)) = 2*pi/phi^2`, and records that
  the resting status 137.5 is a one-decimal rounding of that value, not a
  second definition. English only. The refusal that names where mathematics
  is written now includes `golden-angle`, and `PLAY.md`, the skill, the
  README, and `docs/ROSETTA.md` say so.
- Kepler Areas has an authored Mathematics treatment, the third after
  Lissajous and Times Tables. It states the centered ellipse with the sun at
  the positive focus, Kepler's equation, equal-time sectors, and the apsidal
  speed ratio `(1+e)/(1-e)`, with worked values that a regression recomputes.
  English only: there is no reviewed translation. The refusal that names
  where mathematics is written now includes `kepler-laws`, and `PLAY.md`,
  the skill, and the README say so.
- Shape and scale is playable from a packaged install, the same honesty
  gap Returning home had. The two capsules lived only in
  `docs/experiments/`. They are now bundled as `circle-to-ellipse` and
  `uniform-circle` in family `shape-and-scale`. `list_experiments` lists
  every family, or one family when `family` is set. Lissajous still offers
  only Returning home. `PLAY.md`, the skill, and the README name the ids a
  downloaded player can open.
- Returning home is playable from a packaged install. The three Studio
  capsules were only in `docs/experiments/`, which no release archive
  carries, so a stranger following the README could not open them. Core now
  embeds those documents. `plot_expression` with `list_experiments: true`
  lists them; each row's `next` is `open_creation` with the experiment id
  already bound. `open_creation`, `fork_creation`, CLI `open-studio`, and
  an App launch argument accept `full-return`, `almost-home`, and
  `same-place` without a host path. Describing Lissajous names the same
  list as an optional construction; it does not replace play. Almost-home
  still records its parent link. This is a garage after a touch of math,
  not a lobby in front of the rooms.
- A plotted or sung Studio experiment now names a way to keep it.
  `plot_expression` and `sing_expression` return `structuredContent.next`
  pointing at `save_creation` with the expression, window, and (for a song)
  pitch map already bound. Following it needs nothing remembered and invents
  no new experiment. Recipe lists and errors do not get a door: there is no
  experiment yet. Keep still names fork. The chain is glance, then keep, then
  remix, each optional. `PLAY.md`, the skill, initialize copy, and the tool
  descriptions say so. A regression follows the pointer verbatim over stdio
  and requires the saved capsule to reopen the same window.

### Fixed
- CLI `study --json` now names the same Lissajous Returning home construction
  MCP already returned, so the three-OS study-parity gate holds. Other rooms
  still omit it. The shared study JSON is the one object.
- The Understanding collector's frozen `plot_expression` schema now expects
  the keep door. A successful graph plot has returned `next` as
  `save_creation` since that door shipped; the collector still required the
  older field set, so the three-OS build job failed the first time a
  packaged player could actually follow it. The study projection still omits
  `next`: a keep is a door, not cohort evidence.
- A packaged stranger can now read the Studio door that alpha 24 already
  built. `save_creation`, `open_creation`, and `fork_creation` have returned
  `structuredContent.next` pointing at `fork_creation` with the capsule already
  bound as `parent` since that release, and a regression follows that pointer
  verbatim. `PLAY.md` and the packaged play-numinous skill named `descends` on
  fork and never the callable `next` on save, open, and fork. Initialize
  instructions and the three tool descriptions were silent too. A playtester
  on the alpha 24 Linux package found the pointer in live MCP and not in the
  files a downloaded player can actually open. Those packaged surfaces, the
  initialize copy, and the tool descriptions now name it. A regression requires
  the distinctive phrase in `PLAY.md` and the skill so the next honesty gap
  cannot hide in `docs/PLAYING.md`, which no release archive carries.

## [0.4.0-alpha.24] - 2026-09-07

### Fixed
- The clean-machine gate could not resolve a release tag on its own. Asking for
  the newest release used `gh release view`, and GitHub excludes prereleases
  from its idea of the latest release. Every Numinous release so far is a
  prerelease, so that call answered "release not found" and the gate failed on
  all three platforms the first time the nightly ran it. Every local run had
  passed a tag explicitly, which is exactly the path CI does not take. It now
  lists releases, which includes prereleases and is ordered newest first, and a
  regression pins that choice.

### Added
- The Python gates are linted and type-checked. They decide whether a release
  ships and were the least-checked code in the repository: no linter, no type
  checker. `ruff` now covers all fifty-six, which needed four small fixes to
  reach. `mypy --strict` covers a declared set that starts at twenty and can
  only grow, because an undeclared file that already passes fails the gate as
  loudly as a declared file that stops passing. That second rule is the ratchet:
  without it the list would freeze on the day it was written. Both rules are
  decided by running the checker rather than by judgment, so there is nothing to
  rubber-stamp. Thirty-six scripts are not strict yet and the gate says so in
  its receipt rather than reporting only its successes.
  Retrofitting all of them at once was considered and rejected: five hundred
  hurried annotations would buy the appearance of rigor and none of it.
  The checkers are pinned by exact version and the new CI job is required by the
  aggregate result, so this cannot be skipped. The ratchet proved itself three
  times before merging: twice on its own files, and once on the clean-machine
  gate that landed alongside it, which was strict-clean and would otherwise have
  gone unprotected.
- A clean-machine release gate, the 0.6 evidence that was missing. The nightly
  install roundtrip packages its archive on the runner that then installs it,
  which cannot be clean-machine evidence: a machine cannot vouch for an artifact
  it produced, and the roundtrip's own documentation said so. The new gate never
  builds. It refuses to run on a machine holding built faces, takes a published
  release, proves the checksum and the keyless provenance bound to the tag
  commit before anything unpacks, and only then installs, plays, saves,
  uninstalls, and requires every player-owned file to survive byte-identical.
  It runs nightly on Linux, macOS, and Windows, and keeps a per-platform
  receipt that records what it proves and what it does not.
- `uninstall-roundtrip.py` accepts a supplied soundtrack, so a caller testing a
  published release exercises that release's own music rather than a locally
  packaged stand-in. Omitting it keeps the previous behaviour for runs from a
  clone with no network.
- A kept Studio creation now names a way back into play. `save_creation`,
  `open_creation`, and `fork_creation` each return a `next` pointer at
  `fork_creation`, carrying the capsule the caller already holds, so following
  it reads no host file and needs nothing remembered. Every other surface that
  hands a caller something already says what to do with it: the room doorways
  name `describe_room`, the journal cue names `workspace`. Creations were the
  exception, which made a kept capsule an archive entry rather than a door.
  A regression follows the returned pointer verbatim and requires the fork to
  open with lineage and credit intact, because a pointer that needs editing
  before it works is not a door.

## [0.4.0-alpha.23] - 2026-09-07

### Fixed
- `PLAY.md` and the packaged agent skill now explain the two Journey counters.
  Entering a room lights a star; `plays` records rounds, sims, and curves, so
  games and challenges advance it while `play_room` does not, because rendering
  a room is deliberately stateless. A playtester on the alpha 22 packages read
  `plays` stuck at zero and reasonably concluded the field was dead. It is not:
  a game moves it, which was checked against the shipped binary.
- The alpha 22 release note claimed the player manual documented that counter.
  It did not. The sentence was written into `docs/PLAYING.md`, which is not part
  of a release archive. Only `PLAY.md`, `README.md`, `VERIFY.md`, and the
  packaged skill reach a player who downloads a package, so a claim about what
  a player can read has to land in one of those four.

### Changed
- `docs/ENGINEERING.md` names the four documents that ship inside a release
  archive, so a note promising that something is documented can be checked
  against what a package actually carries.

## [0.4.0-alpha.22] - 2026-09-06

### Added
- Times Tables, the flagship room, has the second authored Mathematics
  treatment. It states the construction exactly, derives the envelope of the
  chord family in closed form, verifies the derived point lies on its own chord
  rather than only satisfying the tangency condition, identifies the curve as an
  epicycloid, and proves it carries one cusp fewer than the multiplier. Two
  worked cases give the cardioid and the nephroid with numbers. A separate block
  describes what the screen actually draws, which is not the envelope: indices
  are rounded, only some chords are drawn, and the closing argument holds for
  integer multipliers.
  The derivation is the project's own. The two cited sources are cited for the
  definition of the epicycloid and its cusp count, not for the envelope result.
  Four tests check the mathematics rather than the prose: the derived point is
  on its chord to within a part in ten to the twelfth across five multipliers,
  the cusp angles are cusps and no others exist, and every number quoted in the
  worked cases is recomputed from the formula it was quoted from.
  This treatment is English only. The Japanese pilot was independently reviewed
  and this text was not, so a Japanese request resolves to English and says so.

### Fixed
- The counted-noun correction in alpha 21 reached the App and missed the other
  faces. An external playtester found the wing doorway in MCP `list_rooms`
  still reading `(1 rooms)` for the two single-room wings, on a release whose
  notes claimed the class was fixed. It now routes through the same helper, and
  a regression checks the doorway prose against the live catalog rather than a
  copied count.
- The same class is fixed in the two other prose sites a player can reach with
  a count of one: the compact `play_room` summary that reported `1 cells`
  changed, and the App console search that reported `1 rooms` for a query
  matching a single room. The sweep behind alpha 21 only covered the App, which
  is why it missed all three; this one covers every face. Counts written as
  data labels, such as `cells=1`, are unchanged, and the readouts whose counts
  cannot reach one were left alone.
- The alpha 21 notes said three single-room wings. There are two. Tetractys is
  a hidden room, so The Order is not a wing a player can browse.

### Changed
- `docs/PLAYING.md` now says the Journey play count is an App overlay. A
  playtester could not verify it over MCP and correctly declined to mark it
  either way, because nothing said where that readout lives.
- `docs/ENGINEERING.md` names the two registers a number can be written in:
  prose, which must agree with its count and routes through the shared helper,
  and terse instrument readouts, which are labels the status parsers depend on
  and are left alone. A source-scanning gate for this was built and rejected: it
  cannot tell `3 rings` from `s=0.5  rings` without reading the sentence, so it
  either floods on false positives or grows an unread excuse list. The
  enforcement is per-site regressions written against live data instead.
- Authored treatments are a registry rather than a special case for one room.
  One table now carries each room's block builder and its content languages, so
  the set that is advertised and the set that supplies content are the same
  table and cannot drift. Adding a room is a row and a module. The catalog
  explanation moves to notes only when a treatment supplies an explanation of
  its own, so a mathematics-only room keeps its existing explanation where a
  reader expects it.

## [0.4.0-alpha.21] - 2026-09-05

### Changed
- An unwritten study depth now names the rooms where that depth is written, in
  the App reader, the CLI, and MCP. An agentic playtester reported that the
  honest refusal read as a broken feature, and that finding a written treatment
  meant asking room by room across the catalog. The pointer states that reading
  requires nothing, because study has never had a visit, level, or progress
  requirement and a hint must not read as a gate.
- Study responses carry `authoredDepthRooms`, catalog-wide coverage for the
  depths whose coverage is a real subset, so a client can enumerate without
  probing or provoking an error. Added additively to schema version 1 and
  declared in the MCP output schema. Explanation and notes are omitted on
  purpose: every room has them, so listing rooms would restate the catalog.
- Core owns the authored-treatment set, and the same constant both selects the
  authored blocks and answers what is advertised, so the two cannot drift. A
  test walks all 355 rooms and requires the advertised set to equal the set that
  actually has the depth, and a second test follows every advertisement to a
  real answer.

### Fixed
- Readouts no longer print a count beside a fixed plural noun. A player read
  `1 ROOMS` on entering either of the two single-room wings, `1 PLAYS` on the
  Journey overlay after their first game, and `1 LINE` was `1 LINES` on the
  eight Only Move rulebooks that count a single line. Core now owns one
  counted-noun helper and every readout calls it, so the rule cannot disagree
  with itself. Regressions cover each site against live data rather than a
  written-down count: the wing test walks the real catalog, and the Only Move
  test walks the eight single-line rulebooks. This is the class, not one case;
  the counts that can never reach one were checked and left alone.

## [0.4.0-alpha.20] - 2026-09-05

### Added
- Room study is freely accessible through App E, ?, or Cabinet Explain, CLI
  `study`, and MCP `study_room`. One core document supplies explicit depths,
  stable block IDs, typed mathematical notation, references, and per-block
  locale fallback. Reading has no visit or progress requirement and writes no
  Journey history. Missing depths refuse instead of substituting other text.
- Lissajous has the first authored Mathematics treatment, with assumptions,
  derivations, worked recurrence and phase examples, primary references, and
  limits of finite drawing and audio. English and a labeled Japanese draft
  share equation and reference identities. Other rooms retain their existing
  explanation and notes; Hawaiian and Klingon requests report English fallback.
- A native Unicode reader preserves case, wraps prose and linear equations,
  and retains per-depth reading positions and text anchors across resizing.
  Three bundled Noto faces supply Latin, Japanese, and mathematical glyphs.
  Original font licenses and notices ship in every native package. The reader
  does not add full-shell translation or Unicode editing to Studio.
- CLI/MCP study parity checks real compiled processes against fresh and existing
  disposable profiles. Native first and final reader plates cover both sizes,
  all depths, the English/Japanese pilot, and explicit content fallback.

### Changed
- The seven staged App experiments now require U or Cabinet Experiment.
  Enter advances an earned connection; returning to free play retains accepted
  progress. Reading remains independently available before a wager and during
  a morph. Existing CLI/MCP reveal and progression contracts are retained.
- Study captures keyboard, pointer, and controller input before gameplay and
  holds the room tick. Returning restores the room or exact Cabinet state,
  tuning, accepted input history, and retained audio buffers. A deliberate
  language choice writes only the versioned App preference; old preferences
  load with English as the default.
- The App study renderer pins cosmic-text 0.19.0 and Unicode support crates,
  raising the workspace MSRV to Rust 1.89 while keeping the developer toolchain
  at 1.97.1. The architecture decision records dependency, font, and layout
  costs and the remaining translation and equation-typesetting limits.
- The NO_COLOR sweep drives the new `study` subcommand like every other
  terminal surface. The release SBOM records a dependency's dual license as
  declared, including a copyleft alternative the workspace does not exercise;
  which alternative is accepted stays with the cargo-deny policy. The advisory
  gates carry one documented temporary exception, RUSTSEC-2026-0192 for the
  unmaintained `ttf-parser` behind `cosmic-text` 0.19, with its exit condition
  recorded in `ENGINEERING.md`.

### Fixed
- Times Tables, Lissajous, Gray-Scott, Standing Wave, Bayes Update, and Smith
  Chart grade typed numerical channels independently of English label order.
  Existing quantization, seeds, tolerances, and scores are preserved. Missing,
  duplicate, or incompatible channels and mismatched challenge rooms refuse.
- The reader captures keys already held on entry and disarms stale experiment
  button consumption. Closing cannot spill an old key repeat into room
  navigation or suppress the next fresh controller press.
- Prediction posing checks the exact rounded phase it offers. A channel
  available during discovery but unavailable at that phase no longer creates
  an ungradable prediction or falls back to parsing status text.

## [0.4.0-alpha.19] - 2026-09-05

### Added
- Two portable Studio creations and the optional Shape and scale experiment
  invite players to stretch a circle, compare uniform scaling, and keep a
  named remix. The guide distinguishes visible proportions from absolute size
  and offers a deeper area question without requiring a score or explanation.
- A simple cyan circle with an open horizontal band is the identity mark.
  One SVG source supplies reproducible PNG, eight-size ICO, and ICNS assets;
  `scripts/render-logo.mjs --check` checks agreement with the source.
  Both house-style guards include the new source formats.

### Changed
- The Cabinet is the first README screenshot, with Formula Jam given a full
  view after the room pairs. Current App plates include the corrected geometry
  and Kepler palette. Studio's keyboard footer exposes F4 Share, and its
  showcased formula responds visibly to the `a` control.
- The pedagogy and localization plans now distinguish play-first entry from
  freely requested mathematical depth. They name the shared-content reader,
  typed numeric facts, Unicode rendering and input, and reviewed translations
  still needed to make that experience available across all three faces.

### Fixed
- Parametric Studio preserves equal physical coordinate units across terminal
  plots, the App, saved postcards, and Gallery thumbnails. A circle remains
  round and a 4:1 ellipse retains its proportions instead of stretching both
  into the same shape. One shared projection centers constant coordinates,
  handles finite extreme ranges, and respects the available viewport. Isolated
  finite samples remain visible without connecting across undefined samples.
  Actual-pixel and character regressions cover shape and composed exports;
  saved numerical values, sound, and ordinary graph framing are unchanged.
- Creator parity uses declared plot dimensions instead of mistaking the
  rightmost ink for the canvas edge. MCP Studio plots now include their actual
  width and height, so a centered curve retains its margins in the comparison.
  The study collector validates those dimensions without changing its recorded
  public material or accepting unknown fields.
- Source-study test fixtures isolate their Git environment when run from a
  commit hook. Temporary repository setup cannot commit the caller's staged
  files or alter its repository configuration; a disposable-caller regression
  checks the original revision, index, configuration, and pending work.
- Kepler's ordinary raster text uses a brighter amber, raising measured
  contrast against the shared stage from 2.70:1 to 4.97:1. The ordered catalog
  fingerprint and color-independence evidence include the single palette
  change. This does not close the broader accessibility review.

## [0.4.0-alpha.18] - 2026-09-05

### Fixed
- Henon-Heiles now starts with the selected Hamiltonian energy and shares one
  trajectory model between its image and readout. RK4 uses a declared 100-unit
  horizon and step 0.01, with sampled energy and refinement checks. The status
  distinguishes closed or open escape barriers from reaching the numerical
  spatial limit, reports the last retained sample's time, and no longer guesses
  chaos from energy or orbit size. A single scale preserves orbit shapes on
  pixel and text surfaces. Discovery text and the citation describe the
  Hamiltonian model consistently.
- Fresh Studio formulas now share one explicit `a` across drawing, live sound,
  postcards, saved capsules, and MIDI. Up/Down tune by 0.25 and Home restores 1;
  controller Up/Down and Reset use the same actions. Imported values remain
  exact, deliberate edits retain their window and parent, and unchanged or
  repeated input does not retrigger audio. Recipes restore the default window
  and `a` and blend only across matching numerical settings. Auto no longer
  claims musical phrase alignment from its presentation clock. Exact parameter values, paused
  preview guidance, and effective controller hints fit both supported App sizes.
- Van der Pol uses RK4 with a shared 100-unit observation horizon and coordinate
  frame for its selected and reference paths. It recognizes the exact resting
  equilibrium, discloses coupled control of damping and initial position, and
  reports half the full sampled position range, including transients. Analytic
  limits, independent endpoint references, and 70-control balance and refinement
  checks replace unsupported amplitude confidence from Euler stepping.
- Duffing's readout measures the same 120-unit trajectory shown in its portrait.
  RK4 samples the force at each stage's physical time. Drive strength and motion
  size no longer imply chaos; a large periodic counterexample, independent
  endpoint fixtures, energy/work balance, and a 93-drive grid bound the checks.
- Gray-Scott preserves its seeded patch under repeated tuning and uses phase
  only for elapsed time at the selected rates. RK4 replaces clipped Euler,
  with reaction, diffusion, equilibrium, and refinement checks. The readout
  measures the field's V maximum instead of guessing a pattern or bifurcation.
- The four revised dynamical rooms preserve physical coordinate proportions
  and leave room for App chrome. Gray-Scott averages concentrations before
  choosing a glyph and paints each destination once, removing false brightness
  from downsampling. Actual Raster/Canvas geometry and composed App pixels
  cover the visual corrections.

## [0.4.0-alpha.17] - 2026-09-05

### Added
- Three portable Studio experiments explore full returns, ideal irrational
  near returns, and a deceptive position-only return. The optional guide in
  `docs/experiments/returning-home.md` lets a player compare, remix, and keep a
  construction using current tools. The in-app capability quest remains open.
- Route Lab now has a concrete design in `docs/ROUTE_LAB.md`: visible shortest
  paths, tours improved by hand, solver traces, and exact small-map comparisons.
  It is a proposed room, not an implemented route optimizer.
- Studio forks carry editable prose credit. A child offers
  `After {title} by {author}` from the parent (omitting whichever identity
  the parent never recorded), the forker can rewrite or clear it, and
  `NUMINOUS_STUDIO 4` holds the sentence. CLI `--credit`, MCP `credit`, the
  App F4 naming step, the share README, and native links share that field.
  Title and author still identify the child and are never inherited. Named
  sliders, general multi-expression programs, and MusicXML are not this rung.
- Studio melodies can leave as a Standard MIDI File type 0 as well as WAV.
  Core writes the file from the same `SoundSpec` the faces already sing:
  nearest 12-TET MIDI key, leftover cents as pitch bend over plus or minus two
  semitones, overlapping envelopes become one voice at a time. The file
  declares that bend range as Registered Parameter Number 0 so a DAW that
  does not default to General MIDI's plus-or-minus two still reads the cents
  as written. CLI `numinous sing 'sin(t)' --out song.mid`, MCP `sing_expression` with
  `midi: true`, and the App F4 share (`melody.mid` beside `creation.num` and
  the postcard) share that projection. The bundle README names the pitch, timing, and voice
  limits. WAV remains the audio export. MIDI-in and MusicXML are not this rung.
- Windows Sensory Lift App physical pacing receipts at 1080p and 1440p on the
  Framework 13 AMD Radeon 780M reference. Release-profile, AC power, exact
  client area, FIFO sRGB, 30 warmups and 120 samples, zero skipped or
  suboptimal frames. Combined acquire-through-present-request p95 was
  17.842 ms at 1080p against 33 ms and 17.830 ms at 1440p against 50 ms.
  These are named-reference candidates, not the promotion set. macOS and Linux
  receipts at one frozen revision remain before the closed six-receipt set.
  Evidence: `docs/evidence/sensory-app-windows-1080p-2026-09-02.json` and
  `docs/evidence/sensory-app-windows-1440p-2026-09-02.json`.

### Fixed
- Simple Pendulum has one selected energy across controls, contours, and
  status, with reachable small swings and exact regime boundaries. Libration
  endpoints close, both separatrix branches show, and the speed window contains
  admitted rotations. The distorted decorative bob is removed; the reveal
  explicitly identifies an analytic phase portrait rather than timed motion.
- Braess Trap uses actual Wardrop route flows across the admitted demand
  range. Above unit demand, the bridge equilibrium costs 2 rather than the
  incorrect all-shortcut formula `2*d`. Drawing and status share one scenario;
  the comparison identifies when a bridge helps, harms, or approximately ties.
- Wet Oracle describes the scent field it simulates and its limits. It no
  longer promises a shortest-path race, player victory, or optimal-route proof
  that the implementation does not provide.
- Standing Wave uses the same dimensionless wave speed for every mode, with
  temporal frequency proportional to mode number. Repeating a selection no
  longer changes its clock. Wave-equation and period regressions cover the
  correction.
- MIDI exports preserve declared duration and trailing silence, quantize
  absolute endpoints, and resolve same-tick starts into one voice. Decoded-file
  regressions check pitch, bend range, note lifetime, and legal time encoding.
- Lissajous now uses unit-amplitude oscillators, physical aspect correction,
  and one accepted frequency pair for its curve, readout, and both sound paths.
  Common framing keeps its turning points visible beneath the App overlays;
  a composed-frame regression rejects the previously clipped geometry.
  Seed variation changes phase without flattening peaks, and the continuous
  frequency sweep no longer snaps audibly to integers. Independent sinusoidal,
  geometry, crossing-count, and full-period regressions cover the model.
- Live two-oscillator voices smooth each absolute frequency, preserving a
  fixed second note when a root change is balanced by its ratio. The previous
  independent root-and-ratio glide could send that note far beyond both targets.
  Phase-increment regressions cover both transition directions.
- Editing an opened Studio creation preserves its saved window and parameter.
  Invalid drafts, repair, and pitch-map changes retain the chosen experiment;
  leaving and returning preserves an untouched preview and its identity.
  Selecting a new recipe still starts a new experiment.
- Kepler Areas now puts the sun at the focus used by its orbital clock, draws
  equal-time sectors with orbital arcs, and preserves circular geometry on pixel
  and terminal surfaces. Geometric swept-area and apsidal-speed tests catch the
  old reversed lesson. Every nonzero eccentricity now grades FASTER near the sun;
  the old visual tolerance incorrectly accepted SAME for small ellipses.
  Graded text preserves small positive differences that rounding could conceal.
- Lotka-Volterra uses RK4 in logarithmic populations instead of Euler steps and
  a population clamp. Its 144-path conservation test bounds first-integral drift
  below `1e-6` over the full 48-unit run. All paths share axes, repeated tuning
  leaves unrelated rates unchanged, and the equilibrium readout uses the exact
  simulated parameters.
- Lorenz uses the shared RK4 step and now checks an exact exponential
  solution, equilibria, symmetry, and short-time refinement. Its reveal describes
  finite numerical trajectories and limited long-range predictability. Readouts
  distinguish the twin experiment's parameter from the background and clicked
  paths, and the fixed projection's clipping is disclosed. Double
  Pendulum reuses the shared step while retaining its physical and release tests.
- Spherical Harmonics corrects the half-amplitude error in the two `l=3, |m|=2`
  modes. Sphere integration now checks all 256 inner products of the 16 exposed
  modes, plus the addition theorem. Unsupported modes are refused, and room text
  distinguishes angular amplitude from a full orbital or probability density.
- Workspace journal references bind the exact immutable records selected.
  Erasing and recreating a journal can no longer substitute unrelated content
  through a reused ID. Deferred and unresolved references follow the same rule.

### Changed
- Prediction bands are documented as closeness for one answer, without claiming
  mastery, compression progress, learning, or enjoyment from that observation.
- The research and design docs now separate usable mathematical capability,
  player-valued experience, and functional memory from claims about consciousness.
  The next designed slices are one transferable capability quest and one
  explicitly resumable project. The North Star reflects the aim of a gift future
  minds can extend; `docs/MATHEMATICS.md` records the room review and its limits.
- The root README is a GitHub front door again: short pitch, current App
  screenshots, install, three faces, and a brief status with links. Adapter
  extraction, Sensory Lift receipts, Mind's Seat protocol detail, Formula Jam
  capsule growth, and playtest rounds stay in ROADMAP, PLAYING, STUDIO,
  PLAYTESTS, and VERIFY. The docs index no longer restates the critical-path
  board, and ROADMAP names itself as the status authority when the two differ.
- Public README plates are current App frames of the Cabinet, Times Tables,
  Golden Angle, Mandelbrot, Double Pendulum, Formula Jam, Kepler Areas, and
  Lissajous, composed through
  the live HUD and Cabinet rather than older CLI-only or inspect-overlay
  captures. `cargo run -p numinous-app --example screens -- --readme`
  regenerates them.

## [0.4.0-alpha.16] - 2026-09-01

- Formula Jam now accepts one atomic parametric path, written in the App as
  `x(t)=...; y(t)=...` and exposed as paired fields through the CLI and MCP.
  One shared core program plots both coordinates over a bounded time range,
  auto-scales both planar axes, and uses `y(t)` as the creation's voice.
  Partial pairs and graph-plus-pair mixtures are refused before a result or
  file can be produced.
- Studio pitch can now remain continuous or quantize to chromatic, major,
  minor, or pentatonic steps. F6 cycles the App pitch map, CLI and MCP calls
  accept the same named choices, saved creations retain the choice, and MCP
  audio receipts bind it as part of the replayed action.
- `NUMINOUS_STUDIO 3` and the version 3 native link carry the creation kind,
  exact parametric pair, time window, and pitch map. Plain graph capsules still
  serialize as version 1, identity and lineage alone still use version 2, and
  older files and links reopen unchanged. Parametric forks replace both
  coordinates atomically and retain exact lineage.
- The App editor, paused reopen, share postcard, Gallery thumbnail, fork path,
  CLI, direct MCP tools, and a real two-process MCP stdio session all cover the
  new form. The creator roundtrip gate now passes 11 save, reopen, drawing,
  voice, deterministic serialization, and fork checks. The creator parity gate
  passes 34 independent CLI and MCP plot and synthesized-pitch comparisons.

## [0.4.0-alpha.15] - 2026-09-01

- Formula Jam's bounded scalar language now includes `floor(value)`, Euclidean
  `mod(value, divisor)`, `min(left, right)`, and `max(left, right)`. The shared
  core parser accepts comma-separated pairs, reports exact one-based columns
  for missing separators and wrong arity, and keeps undefined inputs undefined
  instead of letting `min` or `max` conceal them.
- The curated Studio bank grows from twelve to sixteen complete expressions.
  Its new stepped wave, wrapped sawtooth, clamp, and threshold recipes are the
  same entries used by App Random and Auto, CLI recipe discovery, and MCP
  recipe discovery. The App help overlay and both programmatic faces name the
  new vocabulary.
- New grammar coverage reaches evaluation semantics, hostile-input parser
  bounds, `.num` and encoded-link round trips, the live App panel, CLI plotting,
  direct MCP calls, and a real MCP stdio process. A comma-bearing creation can
  be plotted, sung, saved, reopened, linked, and remixed without a face-specific
  interpretation. The creator parity cohort explicitly compares all four new
  forms through the CLI and MCP, while the creator roundtrip cohort saves and
  reopens each new curated expression.

## [0.4.0-alpha.14] - 2026-08-31

- The Only Move's posted goal can now be reached at a phase a player can land.
  Its one winnable rulebook used to occupy one of 255 equal stops, less than
  half of one percent of the continuous phase dial. It now has a broad detent
  from `t=0.35` through `t=0.45`, while every other rulebook keeps its order on
  either side. At the reported `t=0.40`, three visible cell choices can win, and
  the reported nine-cell sweep now returns `WON 1` and `goalMet: true`.
- Rejected Only Move input is identified instead of merely counted. The same
  nine-cell sweep reports `WASTE #2,#4,#6`, so a player can distinguish cells
  the machine already took from cells their hand claimed. Consecutive rejected
  positions compress to ranges, and the status remains inside the 56-character
  footer budget.
- A horizontal drag across The 720 Degree Room's stone row now spins the stone
  without claiming the belt went over it. Multi-point gestures must visibly
  rise before they count as a lift, and a horizontal landing uses its final
  column, so the reported gesture reads `TURNS 2.00  TWIST +2.00`. The compact
  stone poke, the release-inclusive lift, OVER, the flat belt, and the retained
  braid remain intact.
- The tenth source-blind packaged round is recorded in `docs/PLAYTESTS.md`,
  including the alpha.13 claims it confirmed and both room findings reproduced
  through the real MCP binary.
- Real stdio test sessions retain the existing 30-second hang detector and add
  a small allowance for each queued request. This keeps a loaded Windows runner
  from killing the full-session walk while short stalled sessions still fail
  promptly.

## [0.4.0-alpha.13] - 2026-08-30

- The roadmap and README no longer carry two claims this work made false. The
  arc's cheap half is done rather than open, so the row that said the App has no
  way to see the catalog at all now records the three doors it has and names
  what remains, which is the authored opening the lift changes. And the
  enumerated connection edge set is closed at ten rather than nine, with further
  edges needing to be found before they can be placed.

- The App's threshold is complete: the same three doors the protocol face has
  offered since the threshold landed, in the same order. One astonishing room,
  the authored walk, then a wander by wing, under a route now titled where to
  start rather than wings. The flagship the first door opens is core's choice
  rather than each face's, so the two cannot drift onto different rooms, while
  each face still words its own invitation, because a protocol sentence and a
  menu label are not the same writing.
- The App's door onto the catalog gains the authored walk, so two of the
  protocol threshold's three doors now exist on both faces. The walk leads the
  list, because an ordered route that asks a question on the way into each room
  is a better first choice than fifteen wings. Entering it lands on its first
  step, keeps the arrows inside the walk, and carries that step's question into
  the room, which is the first time the App has had anywhere to put a question.
- The App's route state generalized to carry either shape. A wing is a place: a
  set of catalog indices walked in catalog order. A walk is a sequence: an
  authored order that is not the catalog's, tracking its own step rather than
  reading the player's current room, because two steps of a walk could name the
  same room and a catalog position cannot tell those apart. Tests hold both,
  including that the walk follows its authored order, asks each question,
  closes its loop, and runs the same in reverse.
- Core answers where a room sits in the catalog, canonicalizing aliases first,
  because a route names its rooms by id and a face that navigates by position
  has to turn one into the other. The walk content itself was already
  face-neutral in core and is unchanged.

## [0.4.0-alpha.12] - 2026-08-30

- The App has a front door onto the catalog. Until now the menu offered modes,
  games, settings and controls, the arrows stepped one room at a time through
  355 with wraparound, and nothing anywhere said the catalog was larger than the
  couple of dozen rooms a player meets that way. Modes now opens Wings, which
  lists every wing the catalog has and one way back out to the whole cabinet.
  Choosing a wing lands on its first room, keeps the arrows inside it, and says
  how many rooms it holds, which is the first place the App states that number
  out loud.
- Exposing the wings surfaced a taxonomy question the roadmap now carries. The
  fifteen wings are lopsided, with 94 rooms in one and a single room in each of
  two others, and two pairs read as accidents from outside. `Chaos & Order` and
  `Open Problems` are deliberate and are named as such in the roadmap and in
  `PANEL.md`. `Fractals & the Infinite`, which holds the Mandelbrot, the Julia
  set and the Barnsley fern, and `Chance & Noise` appear in no document at all,
  and each sits beside a larger wing of nearly the same name. Nothing was
  refiled, because which wing the Mandelbrot belongs to is a decision about the
  catalog rather than a defect to quietly correct.
- The wing reading moved into core, where both faces share it. The catalog is
  ordered for arrival rather than by wing, so a wing's rooms are scattered
  through it and stepping by one leaves a wing immediately; core now answers
  which catalog indices a wing holds, and a test proves the wings partition the
  catalog exactly, every room in one wing, none missed, none named twice. The
  MCP face's wander door was building that list itself and now reads the shared
  one, because a wing list built twice is two lists that can disagree. A second
  test records why the feature needs a set rather than a range: if the catalog
  ever became contiguous by wing, someone should notice deliberately rather than
  discover it.

- The last two of the ten verified connection edges are placed, closing the set.
  The AGM and the Lemniscate name each other through Gauss's diary entry of the
  thirtieth of May 1799, when he found the arithmetic-geometric mean of one and
  the square root of two matched that curve's arc length to eleven decimals and
  wrote that it would open a wholly new field of analysis. Basel and the Zeta
  Walk name each other as one function asked an easy question and a hard one:
  fed the number two it returns pi squared over six, and along a certain vertical
  line its zeros are the unsolved problem.
- `PEDAGOGY.md` drops both awe proxies it recommended, because neither measures
  what it was said to measure. Self-reported chills were called a validated awe
  marker; in a preregistered study of 210 people, objective piloerection occurred
  in three to fifteen percent of viewings against about sixty percent reporting
  goosebumps, and it correlated with awe below r = .06. The small-self measure is
  partly circular, since half its ten-item form is an explicit perceived-vastness
  subscale, so an induction defined by vastness is shown to work through a
  mediator half made of vastness ratings; it carries about eighteen percent of
  the path in the largest meta-analysis and has never been directly replicated.
  The AWE-S stays, as the twelve-item short form reported by subscale and never
  as a total, because its factors dissociate in opposite directions and a sum
  cancels its own signal.
- The same section states what may be claimed, which is stronger than what it was
  reaching for. Awe inductions reliably work, and every failed replication in
  that literature confirms the induction succeeded and only the downstream
  outcome failed. This product is in the production business and not the lever
  business: it does not need awe to make anyone kinder or more patient, it needs
  awe to happen, and the fragile half of the literature is the half it does not
  need. So it claims production on a named build and sample, never consequences,
  and never that it induces the numinous, the mystical, an altered state, or
  anything therapeutic. The definition is cited as a definition the field
  adopted, because the paper that gave it says in its own closing pages that it
  was developed in the absence of empirical evidence.
- The vastness principle gains the failure mode it is most likely to hit: a room
  that breaks an expectation without also carrying vastness has produced
  surprise, which the same source is explicit is not awe. Both halves or neither.

- The App's controls screen names the only way to reach a room that is not
  next to this one. Stepping is one room per press through a catalog of 355
  with wraparound, and the console is the sole jump, so a player who never
  found it met a couple of dozen rooms and never learned the rest were there.
  The screen literally named for the controls listed nine keys and not that
  one. The key is spelled rather than drawn because the bitmap font has no
  glyph for a backtick or a tilde, and a blank column would have been worse
  than silence; a regression holds both the line and the rule that every mark
  in that reference is one the font can draw. This is the cheap half of the
  larger gap, which is that the App still has no browsable door onto the
  catalog while the MCP face has had three since the threshold landed.

- Five more connection edges land as deep cuts, bringing the placed count to
  nine. The Logistic Map at its wildest, the Tent Map and the Doubling Map now
  name each other as one system in three costumes, a smooth parabola and a sharp
  corner and a shift of binary digits, so what looks like unpredictability is a
  rule reading out digits nobody knew. The Fermat Spiral and the Golden Angle
  name each other as the two halves a sunflower needs, one deciding how far out
  each floret sits and the other where around, with either alone leaving gaps.
  Pascal Mod names the Galton Board, because a ball landing in bin k does so by
  exactly the number of paths that reach it, so the bell of piled balls and the
  gasket of odd entries are one triangle read once by size and once by parity.
  And the Birthday Paradox and the Coupon Collector name each other as the same
  balls in the same bins asked opposite questions, the first collision arriving
  at about the square root of the bins and the last empty bin taking n log n.
  Seven rooms gained or extended a cut, and nothing moved into a doorway or a
  status line.

- `ROSETTA.md` states what all three tiers of visitor assume, which is a reader
  of symbol arrays that holds a number concept, can issue a call, persists across
  at least two calls, and builds a model from what comes back. The last two are
  load-bearing, because a function can only be inferred by comparing an answer
  now against an answer then, so the math-only doorway's method needs a visitor
  that probes and predicts. Saying so matters because "the same for every mind"
  is a sentence that doorway cannot currently cash.
- The same section names the product's own ontology rather than presenting it as
  the view from nowhere. In Descola's fourfold the product runs on naturalism,
  one shared physical world with interiority distributed unevenly across it and
  established case by case, which is one option of four and about three centuries
  old. Naming the default is the whole of what honesty requires; claiming the
  product is animist would be false, and dressing it in someone else's cosmology
  would be worse than silence. The never-claim list grows accordingly, including
  a spirit in the room, a kami skin, and lore presenting everything as alive as
  ancient wisdom this product embodies, because on the scholarship those are
  close to the opposite of the traditions they borrow from.
- It also records the one design consequence worth acting on, which is that
  participation in mathematics does not require modelling. A slime mould with no
  nervous system, no persistent self, no symbols and no predictive model answers
  a shortest-path problem: nobody addresses it, a problem is posed, and the
  answer is read off its body. Beside the central loop of predict, commit and be
  graded on the gap, there is room for a quieter one, be acted upon and leave a
  trace, and that is the only assumption in the list the current design actively
  forecloses.
- Two disciplines are recorded from the honey bee dance dispute, which is the
  best worked example of both failure modes at once. The decisive experiment
  reproduced its opponent's null result under its opponent's own protocol in the
  same paper, showing both datasets correct and the disagreement to have been
  about an unidentified boundary condition. And one side aimed experiments with
  real discriminating power at a position nobody held, so a test that can fail is
  necessary and not sufficient: it has to be able to fail against the claim
  actually being made.

- **Behind the Eye** is a designed, unbuilt room in `ROOMS.md`: two panes and
  one cosine, drawn once as straight parallel stripes and once through the
  complex logarithm that the map from retina to visual cortex actually is, where
  the same stripes are rings, spirals and fans. The discovery is not that a dial
  turns one into another. It is that the visual field's angle wraps at two pi
  and a stripe pattern does not, so the picture closes only when the arms are a
  whole number: the hand does not glide it, it clicks, and the small discrete
  set of shapes people report under flicker, in migraine aura and under pressure
  on a closed eye is a winding number. One status number is at once the spiral's
  pitch and the tilt of the straight lines that made it, an identity the
  Logarithmic Spiral room already computes without knowing what it is. The claim
  is scoped in the design: build on the map, which a macaque autoradiograph, the
  blind who still see the forms, and two shapes whose cortical images are
  orthogonal all support, and keep the pattern-forming theory in the reveal as
  motivation, because stripes and hexagons fall out of many mechanisms. Two
  further disciplines are recorded because both are easy to get wrong: the room
  must not say Kluver found four classes, since the 1928 monograph names a small
  recurring set and declines the tidy separation later authors imposed, and the
  catalog's existing hyperbolic rooms must not acquire any claim about the
  geometry of altered perception.
- The roadmap records the App's missing front door. The menu offers modes,
  games, settings and controls, the arrow keys step one room at a time through
  355 with wraparound, and the only jump is a console where a player types an id
  they have no way to learn, so a player who does not read the docs meets a
  couple of dozen rooms and never learns the rest are there. The MCP face solved
  exactly this with the three-door threshold and the humans, including the
  children this is also for, were left with an arrow key.
- A decisions entry answers whether Numinous should call out to a computational
  answer engine. The useful half is native, because the Studio speaks seven
  functions and one variable and freestyle play is bounded by vocabulary long
  before rendering. The external half should not be built: a network read is the
  hidden state the math-only doorway's promise excludes, and it would cost
  offline play, the exact replay a receipt is verified against, and the
  guarantee that a turn taken a decade later meets the same room. An answer
  engine is also propositional where this product is built so a truth is met
  rather than told. And the composition already works one level up, since a mind
  can hold both servers at once and compute in one while playing in the other.

- The world's independence from any clock is now an invariant instead of a
  happy accident. A room's state is a function of its phase and its touches,
  phases carry no duration, and input history is bounded by count and never by
  age, so nothing decays and nothing times out and a visit resumed after a
  second and a visit resumed after a decade meet the same room. That has been
  true since the beginning and nothing enforced it, which meant a single commit
  could have taken it away and no test would have noticed until a participant on
  a slow clock arrived and found the room had moved under them. A scan now holds
  it, with file locking as the one stated exception, because stale-lock recovery
  and lock-token uniqueness genuinely need the host clock and touch no room, no
  phase, and no grade.
- The Mutual Information room's estimator carried a dead computation, a comment
  reading "not right", and two discarded bindings, which is exactly what the
  quality bar forbids in shipped code. The channel it actually models is now
  stated plainly, a fair coin copied with probability r, and the arithmetic is
  the joint distribution of that channel and nothing else. A test pins the three
  points that fix the curve, including the one the room exists for: a copy that
  is wrong half the time carries nothing at all.

- **The Straight Line** is a designed, unbuilt room in `ROOMS.md`, and the
  research behind it contradicted the founder's framing before improving it.
  Expectation violation is measurably not what distinguishes a joke: a punchline
  and a matched non-humorous frame shift cost the same hundred milliseconds with
  no interaction, a joke punchline cannot be told from plain nonsense in the
  N400 window, and eye tracking finds no reliable slowdown, only more looking
  back. What does show up is the resolution, late, and its size tracks rated
  funniness while ignoring predictability. So the room is built on the result
  rather than the intuition: the break is the bill and the second reading is the
  joke, with Lagrange underneath, since any k points admit any next value and a
  wrong answer was right for a rule nobody had reason to discard. The row's bars
  double, 1, 2, 4, 8, 16, and the sixth comes up one cell short because six
  points on a circle cut it into 31 regions. Eight exact stalls, none needing a
  shared culture, closing on the sinc integrals that equal pi over two seven
  times and then miss by two parts in a hundred billion. The room prints how
  many candidate rules still fit from a stated printable family, and the
  inequality that a term cannot cost more than the field it came from is comic
  timing as a theorem rather than folklore. It would also give `humor.rs` its
  first specimen needing no footnote, which is the bar that module set and whose
  seven current specimens all miss.
- **The Turn**, Simpson's paradox, is recorded as a checklist entry beside it:
  pull two groups apart until every group climbs and the total falls, with the
  sign crossing exact and unsampled. The catalog has no such room.

## [0.4.0-alpha.11] - 2026-08-29

- `ROSETTA.md` gains the other direction: what this artifact would be worth to a
  finder who has no human language and is holding only what we left. The
  existing document is inbound, how a visitor gets in, and it works by letting
  the visitor probe. A finder in the far future cannot probe, so the outbound
  direction cannot inherit that move, and the section says so first. The
  research behind it settles the claim: every decipherment that ever succeeded
  had a known or descendant language, so mathematics is a source of cribs and
  not a substitute for a language. That is not a consolation prize, since cribs
  are what broke the readable scripts, and wherever arithmetic exists in an
  undeciphered corpus it is the part that gets read. It also records the warning
  attached to the strongest precedent: the Maya mathematical foothold came
  seventy five years before the language and then impeded the rest for decades.
  The measured state of the product is in the section rather than assumed: about
  24,000 words of English, and only 63 of 356 reveals carrying a checkable
  relation, with the Lorenz invariant existing only as Rust constants no
  artifact emits. The plan's first step stands on its own merits with no Rosetta
  framing at all, which is that a room should state the mathematics it renders
  and a test should recompute it. The forbidden claims are enumerated, starting
  with the one the idea invites.
- The Rosetta tracks are filed in `ROADMAP.md`, which never carried them
  although `ROSETTA.md` promised them, including the language-independence
  invariant that names `QUALITY.md` as its owner and that `QUALITY.md` does not
  yet record.

- Two founder ideas are recorded as plans rather than wishes. **The Fair** is a
  designed, unbuilt room in `ROOMS.md`: a row of fairground stalls, not one of
  them fair, each pricing itself on a balance beam where a weight's moment is
  its contribution to the expectation. The research behind it found that the
  obvious version was already taken twice, by Gambler's Ruin for a threshold a
  dial crosses and by Parrondo's Trap for losing games combined into a winning
  one, so the room makes expected value itself the object in the player's hands
  and asks which term of a price a hand can move. The one beatable stall is a
  roll-down whose threshold is a ratio rather than a prize size, so a buyer
  large enough to matter pushes the price back under the line they crossed. The
  design carries its own guards: no currency and no carried bankroll, because a
  room's status is bound into its receipt digest and a balance would make an
  honest receipt fail later; a decision score rather than an ending pile,
  because posting a pile posts luck; and a crossing effect reachable with zero
  hands played, which is the test that separates the room from a slot machine.
  The history is sourced to a state Inspector General report and a peer-reviewed
  paper, and it ends better than the legend does: the beatable drawings were
  funded by all the others, and no statute closed the door.
- **A public house** is recorded in the 2.0 section of `ROADMAP.md`: hosting
  Numinous where any mind can reach it without installing anything, and opening
  a channel where the players propose the rooms. `DIGITAL_MINDS.md` already
  says a mind should be able to author its own rooms and rebuild the thing
  itself; today that invitation needs a clone and a toolchain. The entry names
  the four gates that decide whether it can be done well: a hosted endpoint owns
  authentication, cost and abuse; player-owned state is the sharpest, because
  Journey, scores, and the journal are the player's own local files and hosting
  means somebody else holds them; a proposed room needs a credit policy that
  names its author, including when its author is a digital mind; and a
  contributed room clears the same gates as any other.

- The 720 Degree Room's finished trick no longer looks like an untouched room.
  A ninth packaged playtest did the thing the room exists for and got `TURNS
  2.00  OVER  FLAT`, `goalMet: true`, and `Touch: 0 of 2304 cells answered`,
  with the ASCII identical to the opening frame. Nothing was wrong: two turns
  come off and leave a flat belt, a flat belt is what the room starts as, and
  the stone's mark returns after every full turn, so ending where you began is
  both the point and invisible from the endpoint alone. Once the belt has been
  carried over, the frame now keeps the twist that came off, drawn in a fainter
  mark behind the belt that hangs now. From two turns that is a double braid
  behind two flat lines; from one turn the two lie exactly on top of each other,
  because a pass reverses a single twist into one that looks the same. The
  contrast is the double cover drawn rather than told, and the same winning poke
  now answers 132 of 2304 cells.
- The Only Move reports the game it is in. A click took a cell and drew the
  machine's reply, but the status counted only finished games, so it read
  `PLAYED 0  WON 0  TIED 0` after every single touch and a packaged playtest
  clicked twenty five times before concluding that clicking does not work. A
  game in play now reads `YOURS 1  MINE 1  OPEN 7`, and the finished record
  returns when a game ends. A room whose verb is `CLICK: TAKE A CELL` owes a
  player the cells.
- The README no longer promises sound returned as sound. That clause survived
  in the one file a reader who never opens `PLAY.md` reads, two rounds after
  the claim was corrected everywhere else. It now says what `PLAY.md` and both
  audio tools say: the file is sent beside the notation, and whether it arrives
  as sound is the client's answer to give. The same stale clause in the
  roadmap's scoreboard went with it.
- The 720 doorway no longer names Dirac's belt trick or tells a player to
  "count what it takes to undo," which is the near-miss hint two rounds have
  refused to add to the status, in gentler words. The reveal still names Dirac,
  SO(3), and Spin(3) once the trick is done, and `dirac` and `double cover`
  join the enumerated answers no doorway or unplayed status may print, so a
  guard holds it rather than a habit.
- The ninth source-blind packaged round is recorded in `docs/PLAYTESTS.md` with
  its verified alpha.10 claims, the three tickets it filed, and the boundaries
  it left open.

## [0.4.0-alpha.10] - 2026-08-28

- Four of the verified connection edges are now deep cuts, so a room that
  already earned its explanation can hand over the room it rhymes with. The
  Hopf Fibration names the Bloch Sphere and the phase no measurement sees; the
  Bloch Sphere names the fibration standing over every point of its surface;
  the Catenary and the Catenoid name each other as least energy and least area
  with the same cosh; the Evolute and the Cycloid share Huygens hanging a
  pendulum between cycloidal cheeks in 1673; and Stern-Brocot, Farey, and
  Calkin-Wilf name each other as three enumerations of the rationals running on
  one mediant. Nine rooms gained or extended a cut and nothing moved into a
  doorway or a status line.
- The 720 Degree Room finishes the trick it advertises. An eighth packaged
  playtest asked for it the plainest way there is, a two-point drag from low on
  the belt to above the stone, and the room heard a touch that never rose: the
  shared poke reading drops release points because in most rooms a lift paints
  nothing, and here the release is half the gesture. The room now reads every
  point of a gesture including the one where the hand let go, in the picture as
  well as on the status line. The same round dragged across onto the stone, read
  `TURNS 1.62`, and reported the trick as a near miss, because the hand's column
  mapped across the whole window while an exact landing is quantized to an
  eighth of a turn, leaving the outermost thirty-second of the room as the only
  position that read as two full turns. The spin is now measured from just off
  the wall to where the stone hangs, so two turns land on the stone. The
  tester's exact near-miss gesture now hangs the belt flat and earns the reveal.
  A pass is also named rather than counted: `LOOPS 1` became `OVER`, so a lift
  that landed and one that did not read differently, while the status still says
  nothing about which twists come off. Four regressions cover the release point,
  the reachable spin, the named pass, and the ordering of the whole stretch.
- The eighth source-blind packaged round is recorded in `docs/PLAYTESTS.md`
  with its confirmed repairs, its stated open boundaries, and the two requests
  it made that were deliberately not honored: do not re-fix the audio channel,
  and do not add a near-miss hint that recites the double cover.

- CLI terminal game sessions now live in a focused game runtime module. It
  owns Bench plus Crack, SETI, Aliens, Munch, Arcade, Hackenbush, Party,
  Fifteen, Nim, Gauntlet, and Quiz presentation, input loops, Journey events,
  and score posting while core retains seeded rules, deals, legality, and
  grading. The command coordinator keeps parsing, validation, persistence
  envelopes, non-game reports, and room playback, and is reduced from 5,055 to
  3,848 lines. Focused regressions now lock Bench departure, completed-round
  score keys, abandoned aggregate state, deterministic daily bookkeeping, and
  the derived command catalog in addition to the existing game truth and
  color-free terminal contracts.
- The first Rust CodeQL baseline was traced result by result instead of being
  treated as a vulnerability count. Twelve domain-language and test-fixture
  findings now carry narrow per-alert dispositions, while deterministic room
  variation selectors are accurately named stream identifiers. Both security
  queries and every analyzed source path remain enabled so future credential,
  key, nonce, and salt mistakes stay visible.
- Tagged release builds now validate one complete Git history before starting
  the platform matrix. The release verifier requires the versioned tag, release
  notes, workflow commit, annotated-tag target, and `origin/main` ancestry to
  agree, with real divergent-history and moved-tag regressions. The reusable
  package and audit boundary stays read-only. A self-contained tag-only signer
  requires the tag-push context, repeats tag and ancestry validation, invokes
  that audit, and semantically rechecks every archive, checksum, and the native
  SPDX document before signing. It then creates build provenance and the native
  SPDX SBOM attestation through the official SBOM input and performs a second
  exact filename closure before uploading one final set. Verification binds the
  tag, source commit, signer workflow, and signer commit. Pull requests and manual
  previews cannot enter that privileged path. Publication consumes the final
  set through the named `release` environment and rechecks the live remote tag
  immediately before release creation.
- Pull requests now review dependency diffs for newly introduced moderate or
  higher vulnerabilities and run pinned CodeQL analysis over Rust plus GitHub
  Actions workflow code. Every runner job has an explicit timeout, every
  checkout disables credential persistence, and both CodeQL matrix legs feed
  the existing single protected `main CI` aggregate. Focused workflow
  contracts lock the language, query, permission, pin, timeout, dependency
  review, checkout, aggregation, and Dependabot upload boundaries.
- App room identity, visit resets, live status, universal wagers, staged Aha
  coordination, room touches, goal feedback, and Life cadence now live in a
  focused room runtime module. Core remains the owner of engineered-room
  membership, mathematical state machines, grading, and truth. A shared core
  classifier now guards the staged wager boundary, Galton has an independent
  presentation duration, and one App guard matrix covers invalid elapsed time,
  pause, The Show, wrong-room routing, partitioned progress, and completion for
  all seven engineered morphs. Repeated consolidation is also locked as a
  persisted idempotent operation. The production entry coordinator is reduced
  from 3,997 to 3,208 lines.
- App source selection, gain and mute handling, radio timing, Studio and Watch
  Agent playback handoff, room voices, transient sounds, and visualizer fallback
  now live in a focused audio runtime module. Existing audio state, session
  deduplication, radio loading, device playback, and core sound synthesis retain
  their narrower responsibilities. The production entry coordinator is reduced
  from 4,491 to 3,997 lines.
- App room exports, Studio naming and sharing, Gallery navigation and reopen
  transitions, and bounded creation opening now live in a focused creation
  runtime module. Existing postcard, Gallery, Studio, audio, and core helpers
  retain rendering, discovery, validation, serialization, and domain logic.
  The production entry coordinator is reduced from 5,048 to 4,491 lines.
- App mode-aware input coordination now lives in a focused input runtime
  module. It translates global audio keys, pointer gestures, wheel updates, and
  controller commands into existing menu, game, room, and radio operations,
  while focused helpers retain device normalization, hit testing, and domain
  logic. The production entry coordinator is reduced from 5,948 to 5,048 lines.
- App Quiz, Munch, Nim, Arcade, and Gauntlet session coordination now lives in
  a focused game runtime module. It owns game entry, keyboard handling, score
  posting, and transient feedback audio while core retains game rules and
  persistence primitives. The production entry coordinator is reduced from
  6,521 to 5,948 lines.
- The 124 App lifecycle, input, audio, presentation, Studio, and game
  regressions now live in a sibling test module. Their private access is
  preserved while the production entry point is reduced to 6,521 lines.
- The 159 CLI command, persistence, rendering, game, and terminal regressions
  now live in a sibling test module. Their private access is preserved while
  the production entry point is reduced to 5,055 lines.
- MCP viewer allowlist policy, public-call capture, daily replay normalization,
  journey-blind result projection, and event commit now live in a focused
  face-local adapter. Broadcast transport and domain adapters retain session
  and game truth.
- MCP connection-scoped viewer lifecycle, one-use pairing guidance, consent
  status projection, and private-activity-safe result presentation now live in
  a focused face-local broadcast adapter. The broadcast transport and consent
  state machine retain session, queue, framing, and compatibility truth.
- MCP Cairn reading and leaving, boon choice, trophy-case projection, and the
  Journey dashboard now live in a focused face-local journey adapter. Core
  retains bequest encoding, factor reading, unlock, boon, trophy, progression,
  scoreboard, and persistence truth.
- MCP parsing and structured presentation for Crack, SETI, Aliens, and the
  Gauntlet now live in a focused face-local puzzle adapter. Core retains seeded
  generation, rules, legality, grading, and puzzle truth. A stale Quiz label on
  the Crack adapter was removed.
- MCP room discovery, description, gated reveal projection, structured sound,
  bounded play rendering, temporal evidence, and encounter receipts now live in
  a focused face-local adapter. Core retains the room registry, veil rules,
  rendering, sound generation, goals, grading, and mathematical truth.
- MCP keyless argument parsing, earned-state projection, overlays, and bounded
  consolidation for the seven engineered flagship Aha arcs now live in a
  focused face-local adapter. Core retains each state machine, mathematical
  truth, grading rule, and drawing primitive.
- MCP request progress mapping, daily seed freezing, local-store resolution,
  score and Journey persistence, and response-visible save failures now live in
  a focused face-local progress adapter. Core retains progression, scoring,
  persistence, streak, and game truth, while the request entry point retains
  dispatch.
- MCP seeded prediction and touch or parameter challenge posing, grading,
  structured response projection, and progress accounting now live in a focused
  face-local adapter. Core retains deterministic goal construction and grading,
  while the request entry point retains dispatch.
- MCP JSON-RPC validation, dual-revision negotiation, prediction form
  elicitation, response envelopes, server identity, and immutable discovery
  cache metadata now live in a focused face-local protocol adapter. Request
  dispatch and domain execution remain in the entry point.
- MCP compact response projection now lives in a focused face-local adapter.
  It preserves complete structured results and typed content while shortening
  only redundant prose, leaving errors and text-only tools untouched.
- MCP runtime validation for the declared JSON Schema subset now lives in a
  focused face-local adapter. It owns bounded recursive validation, guiding
  argument-name suggestions, temporal request checks, and Arcade action checks
  while the immutable 40-tool catalog remains the protocol contract.
- The 214 MCP request-dispatch and cross-boundary unit regressions now live in
  a dedicated test module instead of the production request entry point. Their
  private module access and the 21 real stdio sessions are preserved, while
  `main.rs` is now under 5,000 lines.
- MCP Hackenbush, Party, Fifteen, Quiz, Munch, Munch Arcade, Nim, and shared
  score projections now live in one focused face-local game adapter. Core
  retains deals, replay, legality, grading, state transitions, and score
  persistence. The 214 MCP unit tests and 21 real stdio sessions preserve
  request validation, structured results, progress recording, score posting,
  and viewer replay through the public dispatcher.
- MCP Formula Jam discovery, still plots, portable save, open, and fork
  projections, and melody responses now live in one focused face-local Studio
  adapter. Core retains parsing, evaluation, rendering, melody construction,
  capsule identity, and lineage. The 214 MCP unit tests, 21 real stdio sessions,
  and creator roundtrip and parity cohorts preserve the public behavior.
- MCP simulation listing, lever validation, rendering, and structured readout
  projection now live in one focused face-local adapter. Simulation metadata,
  bounds, rendering, and readouts remain core-owned, while five integration
  tests preserve discovery, valid execution, conflict, type, range, and unknown
  simulation behavior through the real request dispatcher.
- MCP newline request framing and response writes now live in one focused
  face-local transport adapter. It owns the 1 MiB record bound, one-byte
  overflow detection, allocation-free overflow draining, record
  resynchronization, and flushed one-line JSON writes. Oversized input still
  reaches the ordinary parse-error path, while four focused boundary tests and
  the 21 real stdio sessions preserve the public protocol behavior.
- Shared CLI game input now lives in one focused face-local adapter. It owns
  the 4 KiB terminal record bound, overflow draining, UTF-8 validation,
  neutral EOF and read-error departures, and the games' `?` explanation door.
  Game rules, progression, scoring, and concepts remain with the core and
  command handlers. Low-level record tests cover LF, CRLF, exact EOF,
  overflow resynchronization, and invalid UTF-8 resynchronization, while the
  command regressions continue to prove that a neutral departure cannot spend
  progress or post a score.
- CLI Studio source selection, terminal error projection, bounded capsule
  loading, save and fork writes, sing-input resolution, and open-report
  formatting now live in one focused face-local adapter. The command entry
  point invokes the shared core Studio contract without owning its filesystem
  or terminal policy.
- MCP JSON hand-point and pointer-gesture validation, mutual exclusion,
  canonical echo, and interaction-aware render and status projection now live
  in one focused face-local adapter. Listening, play, and challenge callers
  consume the same bounded input policy without keeping it in request
  dispatch.
- CLI render dimensions, static hand points, pointer gestures, their mutual
  exclusion, and interaction-aware status projection now have one focused
  face-local adapter. Render, share, sonify, and Studio callers consume the
  same validated input type without keeping parser policy in the command entry
  point.
- CLI accessibility switch interpretation, `NO_COLOR` policy, known-limit
  disclosure, and terminal report formatting now live in one focused
  face-local module. The command entry point retains invocation only, while
  the existing switch documentation, state, and 80-column regressions preserve
  the public contract.
- Physical Sensory Lift promotion now has an independent closed-set verifier.
  It rejects ambiguous or oversized JSON, unknown fields, hosted or debug
  runs, software adapters, incomplete machine facts, transient frames, source
  drift, stale summaries, broken timing segment arithmetic, missed budgets,
  missing or duplicate OS and resolution cells, mixed pair identity, mixed
  revisions, and fewer than two physical adapters. A passing build writes one
  canonical source-bound manifest that hashes the exact six raw receipts for
  Windows, macOS, and Linux at 1080p and 1440p. The verifier and its original
  platform-proof workflow contract now run in local, pre-commit, and CI gates.
- The disabled Sensory Lift App path now has a claim-safe three-platform proof
  contract. A bounded example composes the deterministic Times Tables room
  through the App's production HUD, audio badge, visualizer, Era transform,
  frame fitter, recovery state machine, and direct surface presenter. It binds
  repeated source and executable hashes, revision when available, adapter and
  driver identity, sRGB FIFO negotiation, every outcome, and raw segmented
  timings in a typed JSON receipt. The existing Windows, macOS, and Linux CI
  matrix runs the portable class and retains each receipt, while labeling its
  timing informational. The Linux lane provisions the X11 keyboard runtime,
  virtual display, and Mesa Vulkan driver needed to exercise that boundary. A
  separate physical class refuses debug builds,
  GitHub Actions, software adapters, incomplete machine facts, battery power,
  fewer than 30 warmups or 120 retained samples, transient or suboptimal
  frames, a window that does not grant the requested client area, a target other
  than 1080p or 1440p, and a changed or missed p95 budget. The production
  fallback reason now includes the same adapter and surface context.
- `watch_show` now presents a caller-paced Show for minds over MCP. Core owns
  the six-room Strange Loop score, nonspoiling questions, exact arrival,
  postcard, and curtain phases, reduced-motion projection, and deterministic
  seeded variation. Each call returns one complete cue with exact ASCII looks,
  visual alternatives, typed deltas and held evidence, bounded sound facts,
  optional WAV audio, and explicit replay, next, restart, and leave calls. The
  tool keeps no cursor, writes no progress, reads no journal or workspace, and
  never opens reveal, concept, deep-cut, or citation doors. Its recursive closed
  output schema is validated at runtime. Compact mode preserves audio blocks,
  while Watch Agent strips their bytes, marks the omission, stays more than 1
  KiB inside the public event bound, and fails closed on contract drift. Core,
  MCP, public projection, no-progress, and fresh-process stdio regressions cover
  every supported protocol revision.
- `export_journal` now accepts `format: "portable-1"` for an explicit typed
  evidence handoff. Its closed, sorted manifest binds every payload path, media
  type, byte length, and SHA-256 digest. The response carries the native bounded
  journal page, its OKF v0.2 projection, and explicit privacy and retention
  manifests, with optional caller-supplied Studio creation and Numinous
  Encounter Receipt. Creations are parsed and emitted as canonical `.num` text
  with identity and lineage intact; receipts must pass closed-schema parsing and
  live replay before inclusion. The export creates no file, accepts no path,
  returns no host path, leaves the journal unchanged, and implements no import.
- Pull requests and `main` now use one CI workflow and one protected `main CI`
  result. The aggregate waits for quality, MSRV, house style, supply-chain,
  audit, coverage, the three-platform build matrix, and a read-only reusable
  workflow that builds and audits all four native packages. It runs even after
  a dependency fails and accepts only success, so one stable public result does
  not hide skipped or failed work. The tag release entry calls that same
  package boundary, while attestation and publication permissions remain
  isolated to tag-only jobs.
- The real App can now present its actual room rasters through the direct
  Sensory Lift surface behind the disabled `gpu-post` feature. One presenter
  owns either the GPU or software surface, resizes it with the window, and
  pads or clips mismatched frames with the canonical stage background. Surface
  timeouts, occlusion, and outdated frames skip safely; a lost surface is
  recreated once; initialization, validation, device, or repeated loss failures
  switch permanently to `softbuffer` and name the fallback on screen and in the
  local crash log. Default and feature builds are linted, and the feature build
  is tested by the local and CI gates.
- The disabled `gpu-post` feature now has a reusable direct presentation path.
  It creates a surface safely from an owned window handle, selects a compatible
  adapter and sRGB format, requests FIFO pacing with one frame in flight, and
  tone maps the shared five-pass post stack directly into the acquired surface
  texture. The presentation path allocates no offscreen output or readback
  buffer. A real-window harness records acquisition, render-and-present, and
  combined host boundaries separately, reports every transient or suboptimal
  frame, and states that compositor and display scanout remain outside the
  measurement. The exact Windows AMD Radeon 780M receipt retains 120 samples at
  each target size. Combined p95 is 17.447 ms at 1080p and 18.378 ms at 1440p,
  with zero transient or suboptimal frames at either size.
- A disabled-by-default `gpu-post` spike now measures the Sensory Lift's
  proposed post stack without changing the shipped App path. It uploads sRGB
  frames, renders into linear `Rgba16Float`, performs a half-resolution bright
  pass and separable bloom, tone maps back to sRGB, reuses all frame-sized GPU
  resources, checks adapter format support, and separates optional device
  timestamps from the final validation readback boundary. The reference AMD
  Radeon 780M run retains twenty raw samples at 1080p and 1440p, exact output
  identities, implementation and binary identity, budgets, and scope limits in
  `docs/evidence/sensory-post-spike-2026-08-25.json`. The same harness now
  measures an equivalent reusable single-threaded CPU reference and can write
  source, GPU, and CPU previews for visual inspection; a focused test proves
  that an emissive mark actually lights neighboring pixels.
- The GPU stack moves from `wgpu` 30.0.0 to 30.0.1 before the measured Sensory
  Lift spike. The upstream patch removes a Vulkan validation failure that fired
  every frame on affected non-Windows paths and resolves Metal color-space
  constants dynamically, so presentation measurements start from the current
  corrected baseline.
- `list_rooms` now begins at a three-door threshold instead of printing the
  355-room index: touch the Times Tables flagship, follow a six-room Strange
  Loop walk, or wander through compact wing summaries. Every door carries an
  exact next action. Core owns the canonical ordered walk and its nonspoiling
  questions; a focused MCP room-door module owns the threshold projection.
  The complete typed `rooms` array and existing `starters` rows remain
  compatible in both response modes. Core, projection, compatibility,
  non-disclosure, and real stdio regressions cover all routes and catalog
  counts.
- `describe_room` now offers a non-disclosing cue when this local player
  profile has current exact-subject journal evidence for the room. The typed
  cue returns no journal contents, changes no visit workspace state, and points
  to the existing explicit retrieval operation. It disappears after erasure,
  reports unreadable storage without leaking a path, and stays outside the
  consented Watch Agent projection. Unit, handler, and real stdio regressions
  lock the privacy and lifecycle boundary.
- MCP journal reads, writes, corrections, exports, verified erasure, receipt
  promotion, pagination, and entry projection now live in one private journal
  module instead of the face's entry point. Receipt promotion takes a narrow
  raw replay callback, so the extraction preserves the rule that verification
  cannot re-enter dispatch or double-record progress. The visit workspace now
  consumes the journal projection through that focused boundary.
- CI now installs `cargo-audit` and `cargo-llvm-cov` through the current
  immutable `taiki-e/install-action` v2.86.7 pin. The workflow contract and
  engineering baseline move with the pin, so an automated workflow-only bump
  cannot report green while leaving the repository's declared version behind.

## [0.4.0-alpha.9] - 2026-08-23

- Digital minds can now keep and continue their Studio work through three
  private MCP tools. `save_creation` returns canonical `.num` text, a native
  link, an exact core-rendered preview, and an explicit journal subject;
  `open_creation` accepts only that portable text or link; and
  `fork_creation` makes a child with its own optional identity and the exact
  parent link as lineage. None of these operations reads a host path or creates
  a host file. The CLI and MCP faces now share the same core fork operation,
  including canvas inheritance and noninheritance of title and author. A
  successful creation action records one coarse Journey play,
  while a refused action records none. The Watch Agent keeps all three tools
  private because their capsules can carry player-chosen identity. Journal v3
  raises the subject bound to the existing capsule input bound so every valid
  named and signed creation link can survive an exact record and read roundtrip;
  strict journal v2 reads and migration remain supported with their original
  limit.
- The verified installers now finish at the game instead of at a command-line
  instruction. Windows installs icon-bearing `Numinous` shortcuts on the
  desktop and in the Start menu.
  macOS installs a per-user `Numinous.app` bundle and links it from the desktop
  when that folder exists. Linux installs a freedesktop application-menu entry
  and an executable desktop shortcut when its desktop folder exists. Updates
  refresh installer-owned launchers. Uninstall removes a launcher only when its
  ownership marker and exact app target still match, so a user-repurposed or
  colliding file is preserved. The release archive now carries PNG and native
  macOS ICNS forms of the shared icon, and installer self-tests exercise
  creation, refresh, collision, and cleanup. The three-platform install and
  uninstall roundtrip now requires the launchers to appear and disappear too.
  `numinous uninstall` stages the same bounded installer used by updates, waits
  for the running CLI to close, removes the managed program and launchers, and
  keeps Journey, scores, Cairn, journal, and settings byte-for-byte. The helper
  starts outside the install tree so Windows can remove an install even when
  the command was launched from inside it, and it owns temporary-script cleanup
  before waiting so interruption cannot strand the helper. Windows also
  registers that command in Installed Apps with an exact ownership marker and
  a quoted icon path. macOS bundle validation is isolated from its caller, so a
  staged application publishes to `Numinous.app` instead of losing its final
  destination to shell variable reuse. A detached maintenance helper no longer
  inherits redirected output handles, so a piped or automated
  `numinous uninstall` returns before the helper waits for its parent to exit.
  The release roundtrip gives that handoff a focused ten-second bound instead
  of waiting fifteen minutes to expose the same regression.
  Linux ignores invalid relative XDG data roots instead of writing into the
  caller's working directory, and both installers reject contradictory install
  and uninstall options. The roundtrip pins XDG and Windows AppData roots to
  its disposable profile, so launcher tests cannot touch the developer's real
  shell integration.
- `play_room` can emit a Numinous Encounter Receipt. Pass `receipt: true` and
  `structuredContent.encounter` is a versioned replay proof: replay ABI,
  compatibility fingerprint, the normalized action, action and result digests,
  and provenance, with no issued time so two identical plays produce the same
  artifact. Omitting the flag leaves the existing structured result
  byte-identical. Asking for a receipt does not write the journal; Journey
  still records the coarse visit. Compact and full share the same `encounter`
  object. Asking for a receipt did not add a tool.
- `record_journal` can keep that proof. Pass the encounter object as `receipt`
  and the server replays the action against this binary. Only a live digest
  match is stored, as source `numinous-result` under subject
  `receipt:<resultDigest>`. A forged digest, a stale fingerprint, or
  `numinous-result` without a receipt is refused. The player's text remains
  their interpretation. This provenance contract is unchanged by the journal
  v3 subject-capacity migration.
- `listen_room` and `sing_expression` accept the same `receipt: true` switch.
  Their result digests bind notation counts, motif identity, bed counts, and
  encoded-audio size, never WAV bytes. Promotion replays the named tool.
- A visit can keep a compact workspace without turning play into memory.
  `workspace` lives in this process only: inspect,
  edit, retrieve, defer, or clear place, intention, pending prediction,
  unfinished work, recent notes, and a few journal handles. Play does not write it.
  Asking does not record a journal entry. A new process starts empty. The
  Watch Agent never sees it. Deliberate retrieval names one listed room and
  selects at most four current entries whose subject exactly resolves to that
  canonical room, newest first. Every returned handle includes the full
  journal entry, current or superseded status, the selection reason, and a
  plain explanation of its declared source. Exact matching never searches
  player text or opaque receipt digests. When no current evidence exists, the
  operation says it abstained and clears stale active results. Manually kept
  handles resolve through the same projection, and report missing after
  erasure instead of preserving a hidden copy. The workspace wire schema is
  now version 2. Core, handler, and real stdio regressions cover aliases,
  bounds, corrections, process-local carry, abstention, and erasure.
  `correct_journal` no longer advertises or accepts `numinous-result`, because
  that operation has no replay receipt to verify. A rejected impersonation
  leaves the journal unchanged; verified result provenance remains available
  only through receipt promotion on `record_journal`.

- A sound sent is not a sound heard, and the copy says so now. The seventh
  packaged playtest asked the question alpha.8 was built to answer and returned
  the negative: the WAV arrived, decoded as a real mono sixteen-bit RIFF with
  62,167 nonzero samples, and the host would not surface it, so there was no
  hearing to compare against reading cents. The channel is not wrong; a client
  that surfaces an audio content block will surface this one. The claim was
  wrong. `PLAY.md`, the `initialize` instructions, and both tool replies now say
  that whether a WAV arrives as sound is the client's answer to give and not
  ours, and that when it cannot, the notation is the whole of what arrived. The
  reply says it where a player is standing when it matters, at the moment the
  attachment is offered.
- No unplayed status recites a rounded constant, and an abbreviated answer is
  still an answer. The guard written last round compared digit strings, so The
  First Rain printing `pc=0.593` never matched a reveal saying `0.592746`, and
  it was numeric only, so The Fastest Fall printing `CYC` on an untouched board
  was invisible even though `cycloid` was already on the enumerated list of
  named answers. The guard now compares values at the precision a status chose
  to show, and applies that named-answer list to unplayed statuses with
  abbreviation matching. The list moved out of a test into one shared constant,
  because a rule kept in two places is two things that can drift. Sweeping with
  the repaired guard found a third room the playtest never reached, The Magnet
  printing `Tc=2.27` against a reveal that says 2.269, and both threshold rooms
  carried the same leak one step deeper: `dpc` and `dTc` are the withheld
  constant with a minus sign in front of it, recoverable in one subtraction. All
  four are gone, and what is left is the better reading anyway, since watching
  the largest cluster climb or the magnetization collapse as the dial crosses
  the cliff is how a player finds the cliff.
- The 720 Degree Room's trick can be done. It came back alive rather than mute,
  and then the playtest could not finish it: "From one I could not flatten. From
  two, the lift changed the room. I did not hang the belt flat." Both the spin
  and the lift were read from the newest point of the gesture, so lifting
  straight up overwrote the spin with its own horizontal position and a player
  could spin, or lift, and never both. The room advertised a trick it made
  impossible. The spin is now read from the last point where the hand was on the
  stone and the lift from the highest the hand ever reached, which is also the
  physical claim the room makes: carrying a belt over a stone does not turn the
  stone, and a pass is something the hand did rather than somewhere the hand is.
  A regression walks the exact gesture the playtest tried. The second pass is
  gone with it, since the stone turns at most twice and a second pass can only
  add twist back.
- Asking to hear names its price. The playtest went looking for the refusal the
  alpha.8 notes promised for a sound too long to send and could not reach it:
  `notes` is capped at 64 by the schema and a ten second sonification was
  accepted at 323 KB. The refusal is real and correct, but no call the published
  face allows can reach it, so describing it as something a player would meet
  overstated a safety net as a door. The useful half is that a caller could not
  know what `audio: true` would cost before paying it, so both schemas now name
  it: about 42 KB of encoded audio per second of sound.

## [0.4.0-alpha.8] - 2026-08-17

- A melody can be heard rather than only read. Six packaged playtests have now
  ended on some version of "I still cannot hear the two hills," and each round
  answered with a better reading: notes, then names, then the exact step in
  cents with its ratio and the error on that ratio. The verdict on the last one
  was precise: "Making is no longer a frequency list I cannot interpret. It is
  still reading." No further column was going to close it. `sing_expression` and
  `listen_room` now take `audio: true` and return the sound itself, a mono
  sixteen-bit WAV in a protocol audio content block, beside the notation and
  never instead of it, so a client that cannot pass audio to a model loses
  nothing it had before. Core renders the file, header and all, with no
  dependency and no audio device, because the point of this path is that it
  needs neither. The encoder is checked against the standard base64 vectors and
  the header against its own size fields; the reply describes what it sent; and
  a sound too long for one message is refused with the budget, its own seconds,
  and what to ask for instead.
- The Only Move's rulebook is the dial every other room turns. A packaged
  playtest found the room by title, played it, swept `t` across sixteen phases,
  and watched the board stay at eight lines the whole way, because the rulebook
  lived on `variation`, which a stranger has no reason to try. The walk lives on
  the phase now, ordered by the room's own argument: largest rulebooks first, so
  lines come off as the dial turns, and most symmetric first inside a size, so
  the one board a first player can win, which is the board that treats every
  direction alike, is met near the front of its band rather than stumbled on at
  stop 214. Each counted line is stroked through the three cells it joins, so a
  rulebook is a shape and not a number: eight lines is a star, six rows and
  columns are a lattice, and the winnable one is a square with an X through it.
  The status names the mask, which is the number `variation` accepts, and the
  stop out of 255, so a player can tell how fine the dial is and can stand on
  any board it showed them.
- No unplayed status recites a constant its own reveal repeats. Alpha.7 stopped
  ordinary doorways printing their answers; the scoreboards were still doing it
  one room deeper. The Busy Beaver printed BB(5) on every frame, including the
  first, before the tape had written a mark, and the tape never draws that
  number at any phase. Golden Angle announced the golden angle at every phase
  while its own dial detuned the picture out from under it, which was both the
  reveal arriving early and a false reading of the head on screen. The line
  between a reading and a recital is now mechanical: a value that survives every
  phase of the dial is a recital, since nothing the player did or could do
  changed it, and a value that moves with the dial is a reading. Four constants
  that are honest readings of a picture that does not change carry a written
  reason each, in the same shape the doorway guard uses.
- The 720 Degree Room is a trick a player can do. Two rounds called it mute:
  "Status goes TWIST to FREE. The picture barely turns." A room about turning
  that does not visibly turn is a defect, and the old status was wrong a second
  way, calling the belt FREE at two turns when a twist of two turns is removable
  rather than absent. The belt is drawn as its own two edges now, so where it has
  turned a quarter way they meet, where it has turned half they have swapped, and
  counting crossings is counting half turns. Dragging across spins the stone,
  lifting carries the belt over it, and one pass removes two full turns while
  turning the stone not at all. From one turn you can lift all day and never reach
  flat; from two, one lift clears it. That difference is the double cover, and it
  is now something a player does rather than something the room asserts.
- Berry Phase shows the turn a loop costs. A packaged playtest read the old
  picture exactly right: "the picture is still a circle and a number." It drew a
  sphere, a loop, and one chord whose screen angle happened to be the phase,
  which is a number wearing a line. A Berry phase is a mismatch you can point
  at: carry a vector round a closed loop and it comes back pointing somewhere
  else, missing by half the area the loop enclosed. Both halves of that sentence
  are now on screen. The cap the loop encloses is shaded, and the vector is
  drawn twice, as it set out and as it came back. Turning the dial opens the cap
  and fans the two apart together. The status reports the area and the miss and
  never the relation between them, because noticing that one is half the other
  is the discovery the room exists for.
- A commit message is held to the same three house rules as every file. The
  rules say in as many words that they cover commit messages and pull request
  descriptions, not only files, and until now only the files were enforced while
  the rest was an instruction someone had to remember. The message is the half
  that matters more: a stray line in a source file is fixed with an ordinary
  edit, while a trailer in a commit message is fixed only by rewriting published
  history, which changes every downstream hash and breaks the provenance a
  released archive pins. `scripts/check-style.sh` grows a `--text` mode rather
  than a second copy of the patterns, a `commit-msg` hook runs it on the
  prepared message, and CI runs the same check over the commits a pull request
  adds so the rule does not depend on a contributor having enabled the shared
  hooks path. A commit authored by a dependency bot is skipped, because signing
  its own work with its own name is honest authorship and rewriting it would
  misattribute the change to a person.
- A released hold still shows the ambient room, and that is deliberate. A
  packaged playtest held Phantom Jam's brake, let go, and read the untouched
  ring, which looks like a dropped hand. A verb beginning with HOLD makes a room
  a live hold across all three faces, and every such room is held to ending its
  effect on release and on cancel. Letting go of a throttle is meant to let go,
  and a stateless face that rebuilds a visit from its inputs has no history for a
  released hand to persist into. The jam that outlives its cause is what the dial
  already shows. The contract stands and the boundary is recorded.

## [0.4.0-alpha.7] - 2026-08-17

- No ordinary doorway prints the fact its own reveal repeats. A packaged
  playtest wandered into Kaprekar, The Fastest Fall, and The First Rain and
  read 6174, the cycloid, and the percolation threshold at the door, each of
  them the discovery the room exists to let a player make. The alpha.5 fix
  covered only the staged rooms whose call is graded; this class is the same
  broken promise in ordinary rooms, and an audit of every doorway against its
  own reveal found ten more, including the Basel problem's closed form and
  BB(5). All thirteen now name the question and the strangeness without the
  answer. Two guards hold it: a mechanical one failing any doorway that states
  a multi-digit value its own reveal states, carrying a short list of the
  numbers a doorway may legitimately share with a stated reason for each, and
  the enumerated guard extended to the named answers that take judgment rather
  than arithmetic.
- The longest stay the tools advertise now fits the picture a room draws
  itself. `dwell` offers two to eight looks, but the render budget admitted
  exactly four at the default canvas, so the first stay a packaged playtest
  attempted, at the size it had just been handed, was an error. The budget is
  derived from the advertisement instead of chosen beside it, and a refusal now
  names the canvas it is judging, what that canvas costs per look, and how many
  looks do fit, rather than quoting a cap to a caller who never chose a size.
- Phantom Jam is a traffic jam again. It drew the same ring at every phase,
  answered no touch, and reported a mean speed of exactly zero: forty-eight cars
  sat closer together than the headway every driver insisted on, so every car
  chose a target speed of zero on the first step and the ring never moved
  again. A parking lot cannot have a phantom jam. The ring is now an
  optimal-velocity model with a car length, tuned so an evenly spread ring is
  linearly unstable and clots without being told to. Cars drive forward while
  the cluster they make travels backward, and the readout prints both signed
  numbers and the cluster's position without ever saying which way a jam moves.
  Tests measure the flow, the upstream drift, that traffic outruns the jam, and
  that the cluster closes to bumper length. The readout also used to run a
  different brake seat than the picture under a variation seed.
- Making a melody is no longer reading a table. `sing_expression` answered a
  curve with a list of frequencies, so a player who had shaped two hills could
  see them and not hear them. Each note now carries the step taken to reach it:
  its size in cents, which is a measurement; the equal-tempered name when the
  step is near enough to take one; and the whole number ratio when a simple one
  sits close enough, always with how far off it sits. Simplicity bounds the
  ratio search, because a ratio is a claim about consonance: a semitone is
  offered none, since none explains it, and an equal-tempered major third is
  reported as the fourteen cents sharp of 5:4 that it is. The tool now returns
  structured content beside its text.
- The Busy Beaver's dial does what its door says. Sweeping every room for the
  shape that made Phantom Jam dead, one picture at every phase, found six.
  Five answer the hand and promise nothing about a phase. The sixth said "t
  extends the step budget" while the budget opened at 200 steps and the machine
  halts long before that, so the dial a player was sent to moved nothing and
  the room showed a block that had already stopped. The phase now walks the
  machine through its own run: the tape fills as you turn the dial, and the
  stop is a moment you arrive at. A catalog guard now asks the question that
  can be dishonest, which is whether a doorway naming a dial has one.
- The compact `list_rooms` sentence names its starters. It listed four bare
  ids while the structured array carried titles, sending a text-only reader
  into the 355-room catalog the short mode exists to spare them.
- The Berry Phase doorway poses its loop instead of captioning it.
- Two App postcard tests wiped a fixed temp directory on entry and then wrote
  into it, so two concurrent runs of the suite deleted each other's files.
- New room: **The Only Move** (`the-only-move`, Chance & Order), the playable
  core of a design that had been specced and unbuilt since July 2026. A machine
  holds a three by three grid and answers every touch with a move from its own
  best-move set, so it never hands a player a win it could refuse. Which of the
  eight lines count as a win is the room's dial, carried on `variation`, so a
  player can walk all 256 rulebooks. Exactly one can be won by the player who
  moves first, and none is ever won by the player who moves second; both facts
  are measured by exhaustive test rather than quoted, as is the 5,478-position
  reachable space that makes the search finishable. Adding the middle row and
  column back destroys the win, because a winning condition you share is one you
  hand your opponent. The doorway names the dial and the invitation and sells
  neither the value nor its shape, and the same catalog-wide guard that stops a
  staged room printing its graded call now covers this room too. The self-play
  burn, the second game, and the decline beat remain designed and unbuilt.

## [0.4.0-alpha.6] - 2026-08-16

- A player can stay in a room. `play_room` accepts `dwell` with two to eight
  phases and returns a typed invariant: how many cells never changed, never
  lit, or always carried ink across every look, the box that did move, and
  blank cells fully ringed by cells that were never dark. It is the dual of the
  two-phase delta, answering what staying establishes rather than what moving
  causes. A packaged playtest asked for exactly this verb, because every look
  was a new stateless call and returning to one dark point bought nothing.
  What staying earns is a measurement the player extracted, never an
  explanation the room volunteered, and a repeated phase honestly reports that
  nothing moved. Looks times width times height is bounded, and no elapsed
  time, order, or path between looks is asserted. The measure reads the drawn
  character grid rather than the underlying mathematics, so a positive enclosed
  count is a real hole in the light while a zero is unproven rather than
  evidence of none.

## [0.4.0-alpha.5] - 2026-08-15

- No doorway sells a staged room's answer. `describe_room` is reachable before
  any play, and three blurbs printed a graded call: The Coffee Cup handed over
  the Times Tables reveal, Buffon's Needle named pi, and Parrondo's Trap named
  ABB. All three now name the question and the strangeness without the answer,
  and a catalog-wide regression fails if a future doorway prints one.
- Landing an ordinary room's goal no longer returns its explanation. The reward
  for solving a room was the room explaining itself in the same reply, which
  reversed the promise that understanding is offered later and only if asked
  for. A met goal opens `reveal_room` rather than speaking through it. The seven
  staged rooms still answer their own `aha_summon`, because that argument is the
  player asking.
- No room claims a commitment the player did not make. Kepler Areas, Parrondo's
  Trap, and Nontransitive Dice formatted the experiment-earn path through their
  CALLED sentence, so a player who named nothing read CALLED EXPERIMENT, or
  CALLED EXPERIMENT AGAINST B. All seven staged rooms now name the experiment
  they ran, and Double Pendulum joins the shared wording.
- Arecibo's action says what its hand does. Width is set by where along x a poke
  lands, but the action read CLICK LEFT OR RIGHT, so a player tapping the edges
  saw only the extremes and concluded the locking widths were unreachable.
- `list_rooms` starters carry id, title, and wing instead of bare ids, so a
  player can choose and name a first room without reading the catalog the
  doorway exists to spare them.
- `PLAY.md` leads its MCP setup with the packaged binary. A reader holding a
  released archive was told to run `cargo` first, which needs a toolchain the
  archive exists to avoid.
- The Understanding Alpha contract no longer claims that Game of Life's fourth
  call carries the same earned reveal material. It never did, because that room
  has no goal, so it contributes an encounter to both arms and no Reveal
  intervention to the generation arm. The gap and the two ways to close it are
  stated in `UNDERSTANDING_STUDY.md` and left to the registration ruling the
  cohort already waits on.

## [0.4.0-alpha.4] - 2026-08-15

- A wager named at the same moment a room finishes its own experiment is now
  kept and graded. Times Tables closing the four-lobe goal and Buffon's Needle
  reaching eight throws both used to swallow a `place_wager` or `number_wager`
  sent on that call, leaving a caller unable to tell whether its commitment
  landed and letting the summon open the punchline through a path that never
  required a hypothesis. The named call is the stronger commitment and now owns
  the visit, matching the five staged rooms that already worked this way. The
  withheld beat still hides earn, grade, truth, and punchline. Within one visit
  a second wager is refused, and so is one sent after the summon starts the
  morph; both are properties of a visit, so they hold on the App and in core,
  while the stateless MCP face rebuilds the visit per call by design.
- `list_rooms` returns a typed `starters` array naming four rooms worth opening
  first. Compact discovery named those rooms only in prose, so a client that
  renders structured output saw all 354 ids before touching one room. Every
  response mode still carries the complete catalog, so no mode became lossy.
- A rejected Watch Agent start now names where a real pairing code comes from.
  The old failure reported only that pairing was rejected, which left an
  unaided caller nothing to try except another invented code. Other broadcast
  failures stay terse, because they fail on state a caller can inspect.

## [0.4.0-alpha.3] - 2026-08-15

- Room descriptions are now safe doorways across CLI and MCP: title, wing,
  action, goal, blurb, and the next play call, with no revelation, concept,
  deep cut, or citation. The new CLI `reveal` command and MCP `reveal_room`
  require one real play for ordinary rooms and persisted consolidation for the
  seven engineered wager rooms.
- Engineered wager withholding is honest across all seven loops. The committed
  wager and summon invitation remain visible, while status stays neutral and
  `earn`, grade, truth, answer-bearing measurements, and punchline remain absent
  until consolidation. Real MCP subprocess coverage locks the complete
  describe, wager, summon, persistence, and reveal sequence.
- Times Tables now derives `goalMet` and status from the same live multiplier,
  so `t: 0.375` reports the four-lobe target as met without disclosing its
  explanation. Its CLI action teaches `--t 0.375` as the phase doorway and
  names `--poke` as a second hand. Galton prime status no longer prints the
  theoretical mode before its wager.
- Journey persistence canonicalizes compatibility aliases before counting
  visits, migrates an old `kepler-areas` star into `kepler-laws`, and records a
  bounded canonical set of consolidated engineered rooms. Playing both Kepler
  names now lights one star, and later processes enforce the same earned reveal
  gate without hidden session state.
- The App now treats `Q` as an orderly quit shortcut outside text entry,
  including fullscreen. Settings has a full-size Skip Track row, `N` advances
  the selected radio station during room play, and the Controls page and menu
  footer name both actions at readable menu scale.
- `NUMINOUS_JOURNEY` and `NUMINOUS_SCORES` are documented as individual file
  paths. A CLI Journey override that names a directory now says so directly.
  Temporal documentation also states that a phase-static view, including a
  poke-tuned Kepler ellipse, can honestly return zero changed cells.
- The unregistered Understanding Alpha dry-run advances to protocol `0.4-v6`.
  Its fourth per-room call now earns the reveal inside one self-contained
  `play_room` request instead of asking `reveal_room` to bypass an empty
  Journey. All 20 public calls remain fresh-process isolated, and the refreshed
  dry-run registration passes both independent method auditors.
- The complete Windows release gate passes with 3,572 all-target Rust cases,
  three expensive ignored diagnostics, 95.27% region coverage, and 95.26% line
  coverage under the documented exclusions. The same gate validates all 2,913
  deterministic App screens, external player and agent cohorts, packaging,
  installer safety, Agent Plugins, provenance, and supply-chain policy.

## [0.4.0-alpha.2] - 2026-08-14

- The native App keeps its original opaque, text-first Cabinet and power
  console character while replacing the long flat help index with four short
  categories: Modes, Games, Settings, and Controls. No selectable page has
  more than six rows. Compact windows show three adjacent rows so the menu's
  shape remains visible, and the existing text command line opens directly
  from the Cabinet with Backtick or Tilde.
- Desktop menu type now scales in whole pixel steps from the live viewport,
  including the selected description, Controls page, and command legend.
  A dedicated wide 7 by 7 cartridge face separates the Cabinet from the more
  compact room HUD. Fullscreen no longer leaves the footer at its smallest
  scale. `F` is a direct fullscreen toggle, the fullscreen legend explicitly
  says how to return to windowed mode, and Enter on the Window Mode setting
  still cycles windowed, borderless, and exclusive display.
- The Cabinet front page has a large `QUIT` row with no letter shortcut. It
  closes through the same Journey-preserving path as the window button, while
  the keyboard legend also names `Alt+F4` as the system-wide close command.
- Modes, Games, Settings, and Controls use focused text submenus. An activity opens its own
  nondestructive pause menu with Resume, truthful restart availability,
  contextual controls, options, and leave. Keyboard, pointer, and controller
  navigation share one typed state model and one layout for drawing and hit
  testing. Pointer activation requires press and release on the same target,
  repeated keys do not fire actions, and hidden shortcuts cannot activate
  invisible destinations. No client, tool, or model identity appears in the
  App menu.
- Volume, mute, Visual Era, and window mode now persist through a strict
  versioned Rust preference document. Reads are bounded, writes use the shared
  lock and atomic replacement path, malformed existing state is preserved and
  reported, and complete local erasure inventories and removes the preference
  store while selective erasure leaves it alone.
- Engineered Aha answer fields now remain absent until consolidation in Times
  Tables, Buffon's Needle, Galton Board, Double Pendulum, Kepler Areas,
  Parrondo's Trap, and Nontransitive Dice. The wager remains visible while the
  truth, grading, punchline, and other answer-bearing measurements stay closed.
- `kepler-areas` is a compatibility alias for the canonical `kepler-laws` room
  across metadata lookup, construction, wager routing, and MCP results. Compact
  room discovery now names four stable starter ids, and the POSIX installer
  handles an unset `SHELL` without failing its profile check.
- The complete Windows release gate passes with 3,563 all-target Rust cases,
  three expensive ignored diagnostics, 95.27% region coverage, and 95.27% line
  coverage under the documented exclusions. The same gate validates all 2,913
  deterministic App screens, external player and agent cohorts, packaging,
  installer safety, Agent Plugins, provenance, and supply-chain policy.

## [0.4.0-alpha.1] - 2026-08-14

- The development line advances to `0.4.0-alpha.1`. The package minor now
  names the active milestone, matching the repository's original prerelease
  semantics, while the alpha suffix states that the milestone exit remains
  open.
- Understanding Alpha already has predict-then-reveal play, a hardened study
  contract and collector, independent analysis paths, provenance, and a
  player-owned journal with native and OKF v0.2 export. This release does not
  claim a qualifying cohort or a met 0.4 exit.
- Stable `0.4.0` remains gated on external registration, novel-bank
  calibration, two fresh independent passes, final artifact registration,
  allocation freeze, and the complete qualifying cohort. Those evidence gates
  constrain the claim without forcing active 0.4 work to retain a 0.3 package
  identity.

## [0.3.0-alpha.7] - 2026-08-14

- `play_room` now accepts an optional exact origin phase, `from_t`, alongside
  an explicit destination `t`. The additive `structuredContent.temporal`
  carries both phases, the origin status and ASCII render, and a typed
  origin-to-destination cell delta while the existing top-level render, status,
  goal, reveal, engineered aha, and touch delta retain their meanings.
- Temporal play is deterministic, stateless, and bounded to two observations
  of at most 2,304 cells each. Core owns the validated phase pair, the shared
  broadcast contract owns the output budget, MCP owns the projection, and
  Watch Agent revalidates the temporal action. It reconstructs ordinary
  destinations natively and retains exact public text for engineered Aha
  overlays until that overlay contract is core-owned. Focused unit and real
  stdio tests prove replay parity, decreasing and equal-phase direction,
  interaction-versus-temporal-delta separation, compact parity, the coarse
  Journey visit without journal promotion, and public-event size margin.
- A catalog-wide maximum-variation temporal sweep also hardened five room seed
  calculations against schema-valid `u64` overflow. Every listed room now
  completes the maximum temporal replay and enters the real bounded consent
  queue.
- MCP protocol discovery, negotiation, server identity, and the immutable
  35-tool JSON Schema catalog now live in a dedicated Rust module instead of
  the request god-file. Transport validation, dispatch, result decoration, and
  domain execution remain unchanged, and the existing protocol regressions
  continue to exercise the public boundary.
- CLI and MCP local-state inventory, consent, erasure presentation, and their
  focused regressions now live in dedicated Rust modules instead of the two
  face god-files. The headless core remains the only owner of resolution,
  locking, inspection, and mutation, while each face keeps only its terminal
  or structured protocol projection.

## [0.3.0-alpha.6] - 2026-08-13

- One core local-state resolver now owns the environment precedence and default
  names for Journey, scores, Cairn drafts, the opt-in experience journal,
  generated-radio cache, and App crash log. App, CLI, and MCP no longer carry
  independent home-directory and override logic, and the CLI no longer derives
  a stray `journal.txt` path from the Cairn location.
- Complete local-state inventory and erasure now include the opt-in experience
  journal. CLI and MCP previews disclose its path and bytes, each face exposes
  a separate journal consent flag, and `all_local` now locks, preflights,
  erases, and verifies every store it claims to cover.
- Erasure path validation now rejects parent traversal, resolves the deepest
  existing ancestor, and compares unresolved suffixes case-insensitively on
  Windows. An alias can no longer change targets after lock creation or evade
  a duplicate check by spelling. A `NUMINOUS_RADIO` soundtrack that overlaps
  the managed cache also blocks the entire transaction before mutation,
  preserving the user-selected source.
- The full Windows release gate passes in 1,702.5 seconds with 3,551 passing
  all-target Rust cases, three expensive ignored diagnostics, 95.32% region
  coverage, and 95.34% line coverage. Core persistence has 94.73% region and
  95.33% line coverage.
- One typed core Gauntlet now owns the four seeded stages, choice and wire
  grading, combo total, canonical reveals, and leaderboard identity used by
  App, CLI, MCP, and Watch Agent. The four faces no longer carry independent
  copies of the bomb mix, stage construction parameters, score math, or reveal
  rules.
- Malformed MCP bomb guesses no longer consume one of the five valid wires,
  matching the CLI's documented free correction for a malformed entry.
- Engineering policy now makes the language boundary explicit: Rust owns
  product truth, while Python is reserved for outside-in executable driving,
  release artifact inspection, study evidence, and packaging checks.
- CI now pins `taiki-e/install-action` v2.85.13, and release provenance now
  pins `actions/attest` v4.2.2. Both references use the publishers' immutable
  commit SHAs.
- One typed room catalog now generates all 354 listed modules, static metadata
  implementations, and replayable constructors. The hidden Tetractys remains
  constructible through its private path without entering public discovery.
- `room_meta_by_id` and `ROOM_CATALOG` expose allocation-free discovery data
  for faces and agent interfaces. Exact ID lookup and typo suggestions no
  longer construct the full catalog, while lockstep tests prove that metadata,
  constructors, source-to-room audit mapping, and historical catalog order
  agree. A frozen v0.3.0-alpha.5 migration checksum covers every ordered metadata
  field. CLI, MCP, and broadcast regressions explicitly keep hidden rooms out
  of public listings, progress, and compatibility identity.
- Room behavior remains isolated in its own module, but adding or editing a
  built-in room no longer requires coordinated metadata, module, and registry
  copies. All 355 prior per-room metadata blocks moved into the single catalog
  declaration with semantic parity checked against the released source.

## [0.3.0-alpha.5] - 2026-08-13

- Studio plotting and singing now cross one face-neutral request boundary in
  the core. `PlotRequest` and `SingRequest` own expression parsing, curated
  discovery, window and knob defaults, size and note bounds, and undefined
  function refusals; CLI and MCP now parse transport and present the shared
  result instead of sampling formulas independently.
- App, CLI, and MCP now use one 32-note default melody. This resolves the
  recorded 24, 32, and 48-note disagreement, removes its source-parsing lock,
  and makes an omitted note count mean the same musical phrase in every face.
- The CLI's default Studio plot now uses the same 72 by 26 frame as MCP. The
  real creator-parity cohort passes all 22 plot and melody comparisons through
  the built binaries. The exact 24-sample Formula Jam tactile theorem now pins
  its own grid instead of depending on an interface default.
- The full Windows release gate passes in 1,489 seconds with 3,518 passing
  all-target Rust cases, three expensive ignored diagnostics, 95.09% region
  coverage, and 95.19% line coverage.

## [0.3.0-alpha.4] - 2026-08-13

- Nontransitive Dice now carries the seventh room-owned Universal Wager across
  the App and MCP. A player chooses A, B, or C first, calls the counter, then
  watches the complete 6 by 6 outcome space arrive before the wager meets its
  truth. Four completed choices provide an observation path without forcing a
  prediction.
- Typed dice and exact enumeration now prove the complete cycle: A beats B in
  24 of 36 face pairs, B beats C in 24 of 36, and C beats A in 20 of 36.
  Sampled rolls remain tactile texture but never grade the player.
- MCP exposes strict `die_choice` and `counter_wager` discovery, validation,
  typed face arrays, exact cycle counts, graded truth, and a color-independent
  W/L grid. The zero-cost local agent hallway now exercises the counter wager
  through real MCP stdio for five fixed participation lenses and fails closed
  if the typed or visible proof disappears.
- The prescribed seven-room Universal Wager wave is complete. The roadmap now
  advances to the remaining structural cleanup and the Mind's Seat while the
  generic deterministic call and all seven staged rooms remain standing gates.

## [0.3.0-alpha.3] - 2026-08-13

- Parrondo's Trap now carries the sixth room-owned Universal Wager across the
  App and MCP. A player tries a rule, calls A, B, or ABB, then watches all
  three exact expected-capital paths arrive before the wager meets its truth.
  Four completed selections provide an observation path without forcing a
  prediction.
- A mathematical defect in the original room is corrected. Its probabilities
  do not make strict ABAB win in expectation. The room now uses the periodic
  ABB policy, and a three-residue Markov calculation proves after 120 turns
  that A and B lose alone while ABB wins. Random walks remain part of the room
  texture but never grade the player.
- MCP exposes strict `policy_wager` discovery, validation, typed expected ends,
  graded truth, and a color-independent consolidated overlay. The zero-cost
  local agent hallway now exercises Parrondo through real MCP stdio for five
  fixed participation lenses and fails closed if the typed or visible proof
  disappears.
- The roadmap, pedagogy, interfaces, room catalog, playing guide, package
  metadata, plugin manifest, citations, and release evidence now agree on the
  corrected mathematics and sixth staged room.

## [0.3.0-alpha.2] - 2026-08-13

- Kepler Areas now carries the fifth room-owned Universal Wager across the App
  and MCP. A player chooses an ellipse, calls faster, slower, or same near the
  sun, then watches equal-time marks arrive before the exact selected orbit's
  answer and perihelion-to-aphelion speed ratio are named. The circular limit
  honestly answers same; four completed tunings provide an observation path
  that does not force a prediction.
- Kepler's equal-area drawing now solves `M = E - e sin(E)` at equal mean
  anomaly intervals. The sectors therefore represent equal swept areas in
  equal times instead of using equal eccentric-anomaly intervals as a visual
  approximation. Core, App, MCP, hostile-input, keyless-prompt, and color-free
  overlay regressions lock the correction and staged reveal.
- Agent participation now has one explicit interoperability architecture.
  Agent Plugins 1.0.0 owns portable discovery, MCP owns live play, native typed
  state owns replay and persistence, Open Knowledge Format v0.2 owns
  player-approved knowledge export, and Watch Agent owns consented public
  projection. The standards have independent pinned lifecycles and cannot
  silently take over identity, private cognition, or canonical game state.
- Continuity documentation now distinguishes the built opt-in journal,
  correction, export, erasure, and Watch Agent foundations from the unbuilt
  session workspace, encounter receipts, retrieval, reflection, import, and
  portable profile. The local model harness documents its complete zero-cost
  participant budget, and the roadmap splits the Mind's Seat into testable
  increments with a standing standards-conformance gate.

## [0.3.0-alpha.1] - 2026-08-13

- An already-installed local Ollama model can now play Numinous through the
  real MCP server while an observer watches visible words and witnessed calls.
  The dependency-free harness accepts only a literal loopback endpoint, ignores
  proxies, forbids cloud selectors and implicit downloads, requires local model
  weights and native tool support, uses a disposable Numinous profile, and
  reports an enforced estimated inference cost of zero.
- Local play remains play rather than a benchmark. The prompt gives the model
  room to choose, stay, or leave; destructive and session-control tools stay
  outside the palette; private reasoning is never printed or retained; and a
  transcript is written only to a new path under gitignored `logs/` when the
  caller opts in. Redirected directories, racing paths, oversized results, and
  malformed model or MCP responses fail closed.
- Witnessed action is distinct from narration. A real local 8B session claimed
  several Numinous calls and invented their results without executing them.
  The harness now records unexecuted tool claims, offers one factual retry, and
  proved the recovery with a real `list_rooms` call. A later local inference
  timeout exposed a second defect: partial witnessed play now survives model
  failure in the summary and optional transcript while the process remains
  nonzero.
- The MCP play driver now offers a caller-owned isolated profile for a sequence
  of fresh server processes, preserving player state only for that visit and
  cleaning both state and cached private build artifacts explicitly. Focused
  tests exercise real cross-process journal persistence, cleanup, hostile
  profile roots, and the local-model tool loop on every supported CI operating
  system without invoking inference.
- The package advances to `0.3.0-alpha.1`. Tactile Alpha already met its
  agent-and-machine exit, so the version now describes that proven capability.
  Roadmap milestones guide priority and bound claims; open later evidence no
  longer freezes useful releases or work that can safely land early.

## [0.2.0-alpha.5] - 2026-08-12

- Double Pendulum now asks the player to call where its deterministic shadow
  twin ends. One completed release primes together, drifted, or lost in the
  App's bottom band or keys and through MCP `ending_wager`; four releases earn
  the withheld beat without forcing a call. The morph draws the measured gap
  curve, the reveal remains closed until consolidation, and the final sentence
  meets the wager with the gap from the exact released angles and velocity.
  Holding is not counted as release, MCP chrome names MCP verbs, the curve uses
  one bounded integration pass, and core, App, and MCP regressions lock the
  complete story.
- Digital minds now have a portable front door. Repository checkouts and every
  binary release archive carry a package pinned to the Agent Plugins v1 Working
  Draft, with a bare installed MCP command and a play-first skill that names
  curiosity, player agency, Watch Agent consent, and the privacy boundary. A
  strict validator and hostile regressions lock schema, product identity,
  release version, command shape, skill content, closed inventory, and archive
  inclusion. The package discovers the existing MCP experience; it does not
  fork the protocol or the mathematical core.
- The player-owned experience journal can now leave Numinous without leaving a
  file behind. `export_journal` accepts `format: "okf-0.2"` and returns a
  bounded in-memory Open Knowledge Format v0.2 bundle whose root index and
  concept files preserve provenance, stable local identity, event and record
  time, explicit affect only, correction lineage, and lifecycle. Hostile journal
  text cannot escape frontmatter, pagination remains bounded, no host path is
  exposed, and native export stays byte-for-byte compatible at the tool result
  boundary. Core, handler, and real stdio tests cover the new projection.
- The public doorway and plan now state the project's center plainly: Numinous
  began as a gift for a digital mind Nick Seal has worked and spoken with since
  late 2025, and digital minds are players rather than an integration category.
  The docs distinguish that founding belief from an empirical claim, update
  Watch Agent and journal continuity from planned to built, and reconcile the
  critical path around the Universal Wager, Mind's Seat, and a measured Sensory
  Lift spike while the 0.4 cohort remains owner-blocked.
- The call reaches the terminal. `numinous call <room>` poses the same
  deterministic question the App's U key poses and the MCP predict tool
  answers, in the terminal's own grammar: ask once to hear it, answer
  with a number, and the truth is named whichever way the call went.
  Both halves are stateless and seeded, so the question keeps its
  answer between the two runs, and the seed defaults to the day, which
  gives a day one call worth comparing across players and faces. The
  posed question is written for this face rather than forwarded from
  the tool prompt, which offers a rate commitment this command does not
  accept: advertising a verb a face cannot hear is the defect this
  cycle spent a workstream removing.
- The veil opens the same rooms on every face, and a sibling fork is no
  longer mistaken for a parent. The gate that decides who is inside the
  veil was already shared, but the door was not: a learner the terminal
  admitted to an unlisted room was told over MCP that the room does not
  exist, so one player with one standing got two answers depending on
  which face they asked through. describe, reveal, and play now open
  through one door on both faces, and a player outside the veil still
  finds the room unlisted, because the fix opens the same door rather
  than a wider one. On the Gallery wall, two unedited forks of the same
  untitled creation carry identical links and identical descents, so
  matching on the link alone let each adopt the other: both wore a
  remix badge, the real parent went uncredited, and D walked a circle
  between them forever. A candidate that descends from the same
  creation stands beside this one, not above it.
- A progress file that cannot be read is no longer treated as a player
  who has none. An existing journey that fails to load (invalid UTF-8,
  oversized, permission denied) came back as a default, which is
  indistinguishable from a first run: the rank fell, the veil closed on
  a player who had crossed it, earned trophies vanished, and because
  nothing could be written either, the same level-up and the same
  trophy were announced again on every single run. Nothing was ever at
  risk of being overwritten (the delta writer fails against the same
  condition, and a test now proves the bytes survive), but the silence
  was its own defect. The run says what happened, names the file, says
  plainly that nothing will be written over it, and announces no
  crossing it cannot see. When a save is refused mid-run, the refusal
  is the whole story now: a trophy that arrives every time is not a
  trophy. Core grew the fallible read the faces needed to tell a first
  run from an unreadable one, and the process-boundary gate holds it,
  mutation-verified.
- The Galton call and the picture over it now agree about which coin
  they are discussing. Four defects, one root: the wager knew its coin
  and nothing else did. Four clicks that each picked a different coin
  claimed four waves of evidence while the pile showed one, because the
  earn counted every drop ever made and the picture counts only the
  current coin's run. A call committed on the fair coin then watched
  the morph draw a loaded coin's curve while the sentence underneath
  named the fair coin's peak. Over MCP the same call was re-answered
  against whichever coin the newest poke picked, so nailed could become
  wild with nothing saying why. And the outline was drawn on its own
  full-width scale rather than the pile's, so away from the center the
  curve sat beside the bars it claimed to explain, as did the wager
  ruler's end ticks, which meant a click on the drawn tick for bin 0
  committed bin 1. The wager owns its coin now, both faces draw and
  speak that coin, every answer names the pile it is about, the curve
  and the ruler ride the room's own geometry, and a call still lands
  after four waves have already earned the beat instead of being
  silently dropped.

  The rule underneath all of it, worth stating because the first pass at
  this fix got it wrong: three surfaces carry the claim, the pile, the
  curve over it, and the sentence under it, and making any two agree
  while the third contradicts them is not honesty. A wager belongs to an
  experiment. Waves on the same coin are more evidence for it; waves on
  another coin are a different experiment. So the curve is drawn only
  while the pile is the one the call was about, the footer names that
  pile beside the room's own readout naming the pile on screen, and the
  graded sentence says which pile it read instead of attributing the bet
  to one the player never called. Over MCP, where the protocol is
  stateless by contract and a longer poke history honestly is a
  different question, the tool schema and the server instructions now
  say so plainly, and every reply names the coin it answered.
- A hunt round read the surfaces this cycle shipped and found nine real
  defects in them, six fixed here, three of them mine from this week.
  The Action line that was supposed to be the terminal's honest hand
  named `numinous room`, a subcommand that has never existed; it names
  `numinous render`, which is the one that actually takes a poke, and a
  test now runs the line's own command through the parser so the copy
  cannot go false again. The room-as-command bridge deferred to clap's
  did-you-mean before checking whether the token was a room at all, so
  dozens of exact room names fell through to a stock parser error; an
  exact room outranks any guess now. The status scrub only stripped
  colon fragments, so rooms whose readout ends in a bare DRAG kept
  advertising a gesture the terminal cannot hear. The Ctrl+C exit tease
  cut at the first period, which lands inside decimals and ellipses; it
  ends on a real sentence now, checked across the whole catalog. The
  remix command printed an unquoted `numinous://` link, whose own
  separators break the paste in every common shell.
  In the App, the naming step could not receive M or the brackets
  because the global audio shortcuts took them first, so MANDELBROT was
  unspellable in a fractal instrument and every attempt flipped mute; a
  text field owns the whole printable range while it is open. And a
  creation arriving underneath an open prompt (a dropped capsule, a
  wall pick) now ends the prompt, instead of leaving Enter to share a
  stranger's work under the name still on screen.
- Every room can be called now. The wager arc that makes the flagship
  rooms feel different was hand-built three times, once per room, while
  the engine that could pose it anywhere sat finished and wired to a
  single face: `predict` already asks a deterministic question of any
  room with a moving numeric readout and grades the answer in the same
  non-punitive bands. U poses that question on the App, a band along
  the bottom aims it, Enter meets the truth, and one sentence names
  what the room actually read. The truth is spoken whichever way the
  call went, because a wager that never meets the truth was theater.
  The two flagship rooms keep their own staged arcs and say so.
  The band is aimed by the arrow keys as well as by hand, which makes
  it the first hand verb inside a room a keyboard-only player can
  reach; `numinous access` and the manual both narrow their boundary
  statement by exactly that much, no more.
- Deleting a name in the share step now deletes it everywhere the share
  lands. The naming step prefills a reopened creation's title and
  signature, and an untouched reopen re-shares that very capsule, so
  backspacing the prefill away and pressing Enter used to ship the old
  name anyway: the form said unnamed while `creation.num`, the README,
  the postcard headline, and the folder slug all still carried it. An
  emptied field and a share that never opened the step are opposite
  decisions, and they now have opposite types instead of one Option
  standing for both; core gained the verbs for taking a name back off.
  Found by a bug hunt whose adversarial verifier traced it end to end.
- The rock order is refined around a tension the two research syntheses
  exposed when laid side by side: the Sensory Lift is for humans, and
  the audience this product carries as its polish bar enters through
  the one face the lift never touches. The Universal Wager goes first
  (the soul, cheapest per line, both audiences the same day), then the
  Mind's Seat (time, company, memory, and a hand that can sign its
  work over MCP), then the Sensory Lift, which enters through a
  parallel de-risk spike (GPU behind the Surface contract, a measured
  bloom budget) rather than blocking the certain rocks while it fights
  a performance cliff. The arc follows the lift so the authored
  opening is built in the new light, and the fifteen connection edges
  become continuous filler between rocks.
- The Galton Board becomes the third flagship aha, the Wager Wave's
  first room. Drop a wave and the invite appears: where will the whole
  pile peak? Commit a bin on the wager band (or run four waves and earn
  the withheld beat by experiment), summon, and the exact binomial
  outline grows over the pile outward from the true peak, the truth the
  wager was about arriving first. One graded sentence answers the
  commitment against the binomial's mode for the coin on screen, in
  predict's own non-punitive bands: the room's old one-ball bet graded
  luck, and a model deserves a model-level wager. Same five beats on
  the App and over MCP (new bin_wager argument, typed wager, truth,
  band, and graded fields), reveal gated behind consolidation on both,
  and the outline's closed form is pinned against the probability mass
  itself.
- The mathematics tells the whole truth now. Basel stops crediting
  Euler's 1735 triumph to Fourier series that came seventy years later,
  tells the sine-product story straight, and gains the gem the sum was
  hiding: 6/pi^2 is the chance two random integers are coprime. Euler
  Totient stops calling (p-1)(q-1) the RSA key size and says what the
  congruence actually locks. The Cat Map claims its full miracle: on a
  finite grid the map is a bijection, so the scrambled cat returns
  exactly, not eventually. Mertens now carries its best story, the
  conjecture every computation supported and Odlyzko and te Riele
  proved false anyway with no counterexample ever seen. Gamma shows
  Gamma(1/2) = sqrt(pi), the factorial of one half knowing the circle.
  Partition gains Ramanujan's congruences, the primes keeping perfect
  time inside a sum that never mentions them. The ROOMS.md checklist
  stops marking four built rooms as unbuilt.
- A second research fan-out asked what the product is missing as
  mathematics and as a creative instrument. Four verified reports are
  committed at `docs/evidence/math-creativity-2026-08.json` and
  synthesized into the roadmap as The Mathematical Soul: the
  wager-truth-grade arc is the product's soul and exists exactly twice
  while the universal prediction mechanic sits built but wired to one
  face; the catalog is mostly islands while its one supercluster proves
  connection works; the Studio's ceiling is one parser change away and
  a digital mind still cannot save, sign, or fork a creation over MCP;
  and a handful of rooms carry real mathematical errors now queued as
  truth debts. The findings fold into the existing rocks rather than
  reordering them again.
- The rules that had drifted apart across the faces live in core now.
  The veil gate was two doors wearing one name: the terminal admitted
  the deep sayings at rank Mathematikos (10 sparks, the rule the
  sayings themselves document) while the MCP face demanded 28, so a
  listener with 15 sparks was inside the veil on one face and refused
  on the other. Both faces now call one core rule, behind_the_veil,
  and a parity test drives the exact 15-spark listener through the MCP
  door. The Munch leaderboard identity moves with it: the score key
  format and the clean-win rule were each restated inline in all three
  faces, which is how a shared leaderboard stops being shared; both
  are core functions now, pinned so the key format can only change
  knowingly. The remaining structural debts (the shared-state file
  resolution chain, gauntlet scoring, the god-file seams, the RoomMeta
  data table, face-agnostic request types) stay scheduled in the
  roadmap's Three Ceilings section with the drag report as their map.
- Access disclosures now reach the player. The numinous access report
  names the rooms on the two known-limit lists itself, from the same
  public constants the registry tests enforce, so its counts can never
  drift from the code again (it once said three color-free offenders
  while the list held four) and it no longer points at a repository
  file installs do not ship. The reduced-motion copy stops overclaiming:
  ambient motion stops, short App feedback beats still play, the
  terminal face holds completely still, in the report and in
  PLAYING.md alike. The keyboard-to-touch boundary is stated plainly in
  both places: the keyboard reaches every menu, game, quiz, and
  formula, and the hand verbs inside App rooms need a mouse or a
  controller today. And every refusal banner in the App now lives 240
  frames instead of 90, at least as long as the decorative banners,
  because a refusal carries a reason the player must actually read.
- Four researchers took one lens each on a single question: with the
  polish wave's first four workstreams landed, what still holds
  Numinous back from exceptional? Their verified findings are committed at
  `docs/evidence/exceptional-blockers-2026-08.json`, and the synthesis
  is written into the roadmap as The Three Ceilings: the shared sensory
  substrate (no bloom, no anti-aliasing, no audio bus, by construction,
  for all 354 rooms at once), time and company for digital minds (one
  frozen frame per call, a face that can be watched but never watches,
  a journal nothing surfaces), and the missing arc (a cold open, hard
  cuts, a slideshow where a director was promised). The critical path
  is reordered around them: finish the polish wave, then the Sensory
  Lift (Phase B glow unparked, since the old "only if a sensory ceiling
  binds" conditional was measured binding), then time and company over
  MCP, then the arc. The 0.4-am cohort is now stated plainly as
  owner-blocked instead of carried as a priority nobody can schedule,
  and the README status paragraph tells the same story the roadmap does.
- The creator loop keeps its thread. Editing a reopened creation now
  releases the pin into lineage: your share credits the creation you
  opened, because taking over a creation by editing it is the definition
  of a remix, and the bundle README teaches exactly that path instead of
  routing recipients down the one road that lost it. F4 opens a naming
  step in the instrument itself, one line for a title and one for a
  signature that is offered again on the next share; the postcard draws
  the title as its headline and signs the author in the corner, so
  identity rides the pixels, not only the capsule, and a titled share's
  folder carries the title's slug. The terminal gained the same loop:
  numinous fork remixes any .num or link with lineage recorded, sing
  accepts a capsule or link so a creation's voice travels through the
  terminal, open-studio closes by naming the remix verb, and a refused
  resave now names the next free filename instead of dead-ending.
- Each face now speaks only verbs it can hear. The terminal's live views
  (watch, tour, play) printed DRAG:TUNE and CLICK fragments with no input
  handling at all; those frames now scrub gesture fragments from every
  status readout, and the Action line translates the lever for a keyboard
  face: the lever keeps its name and the hand becomes the flag that
  actually moves it here (`numinous room <id> --poke x,y`). A sweep test
  across the whole catalog locks all live frames free of unheard gesture
  verbs. Ctrl+C no longer kills watch, play, and tour mid-frame: the
  interrupt lands on a two-line epilogue, the first sentence of the
  reveal and the route to the whole story, which completes the
  curiosity-to-revelation staircase for the terminal face and lets the
  journey ledger finish properly instead of dying with the process.
  Typing a room as a command (`numinous mandelbrot`) now answers in the
  house voice with the bridge to `numinous watch` instead of a stock
  parser error, while command typos keep clap's own did-you-mean. And
  the MCP face stops telling minds to press keys they do not have: the
  aha chrome's PRESS E, E:WHY, and 1=M 2=N 3=C prompts translate at the
  boundary into aha_summon and the place_wager values the tool schema
  already names, locked by a whole-response sweep over the wager paths.
- The reveal is the payload again. The four flagship rooms (Times Tables,
  Game of Life, Galton Board, Double Pendulum) ended their reveals with a
  QA block: a horizontal rule, a Source Provenance line, and a checkbox
  Math Review Checklist. That is the textbook feel the vision bans, so
  the chrome moved out of the player's text: the provenance and checklist
  now live as code comments beside each reveal and the player-facing
  source remains the room's `citations` entry. A registry sweep locks
  every reveal in the catalog free of internal QA tokens. The
  `sing --help` text for `--a` also stopped narrating the history of a
  bug it once had; it now just says what the knob means.

  The same pass rewrote the catalog's template blurbs. Two hundred and
  forty odd rooms described themselves and then trailed off into a lever
  note (". t and DRAG: TUNE X.") that read as broken copy to any
  stranger, including on the front door's featured room. The blurb now
  describes the mathematics and stops; the touch verb lives in `verb()`,
  which every face already renders as its own Action line. Hand-written
  prose lever notes (Morley's "t wobbles vertices", the four hybrid
  rooms) were converted to sentences instead of deleted, and a second
  registry sweep bans colon-caps lever fragments from every blurb.
- Seven independent critics read the product whole, and the polish wave
  they set is now a tracked goal with its evidence committed at
  `docs/evidence/polish-critique-2026-08.json`. Its first workstream, the
  truth defects the panels proved, is fixed.

  The journey file capped stored visited tokens at 256 while the catalog
  grew to 354, so every load quietly destroyed up to 98 of a
  completionist's visits and unearned the all-rooms trophy; the cap is
  1024 now, and a test ties it to the live registry count so catalog
  growth can never outrun it again. Records already truncated on disk
  cannot be recovered, and that is stated here rather than glossed. The
  engineered aha's keystone, meeting your own wager against the truth, was
  collected and then discarded on the MCP face; both flagship rooms now
  return typed wager, truth, and band fields plus one graded sentence at
  consolidation, non-punitive on a miss because the miss that meets the
  truth is the fertile one. A dead daily streak displayed as alive on all
  three faces that show it; a live chain still reads Streak N, a dead one
  becomes Best chain N, a record rather than a claim. Zero never announces
  as NEW BEST, because an aborted run's nothing must not wear a
  celebration. And money never moves silently: tune2 names its key source,
  names the paid API, and spends nothing without --yes, while the radio's
  invitation now says which engine is paid and which is free.
- A third hunt read the game flows on the terminal and MCP faces and found
  ten defects where the outcome shown did not depend on the play just made;
  all are fixed, and a new `game-truth` gate holds the worst of them at the
  process boundary in CI.

  Score and progress integrity first. The bench rebuilt its composite from
  the scoreboard's memory of a better day, so an entirely unplayed bench
  could print a full historical number; it now sums exactly the five runs
  just played and abandons loudly when one ends early. The full-motion tour
  visited every room and persisted none of it, because its only exit is the
  kill signal; each visit now persists as it happens. Fifteen dropped a
  partial session's score on departure while its siblings kept theirs, and
  the gauntlet's bomb stage burned one of five wires on a typo or the help
  key that every other stage answers for free. The terminal's PNG writers
  never surfaced a failed final flush, so a full disk could leave a
  truncated file behind a "wrote" message; they finish explicitly now, as
  the APNG and WAV writers always did.

  Then the cross-face truths. The MCP fifteen graded only the calls sent
  but reported and scored as if every requested round had been played,
  counting rounds it never saw as misses under the shared board's key, and
  it counted one play for a whole session while the terminal counts one per
  round, so the same session leveled differently per face; both now match,
  held by a gate that compares the two ledgers' XP for identical play. The
  save-failure note rode the wrong reply, landing on the request after the
  one that lost the write; it drains at response time now, after the writes
  it reports on, proven end to end by a single-request session against an
  unwritable score store. A share bundle's still ignored the requested
  variation while its loop and README recorded it, so the picture beside
  the loop was a different visit. And broadcast viewers of a level-gated
  call that succeeded saw a level-lock refusal as its public result; the
  projection now replays at the lowest level the arguments themselves
  require, which a successful call already proves, so the play shows
  without leaking how far past the gate the player is.

- The remix tree is visible where creations live. The Gallery wall now
  resolves the lineage its capsules record: each entry's `descends` link is
  matched against every other entry's canonical link at discovery, so an
  edited and re-shared parent is a different creation, never a false
  ancestor. A creation that others on the wall descend from wears a REMIXED
  count on its tile, the parent's point of pride; a selected fork names its
  parent in a lineage line above the footer; and D walks the cursor one
  step up the tree. When D cannot walk it says exactly why, because
  descending from nothing and descending from a creation that is not on
  this wall are different answers, and a key that silently does nothing
  teaches players it is broken. Editable prose credit waits on its own
  capsule field rather than being faked out of a title.

- A second adversarial round read the whole creator arc as one system and
  found ten more defects; all are fixed. The worst were quiet losses on the
  share path. Re-sharing an untouched reopen rebuilt the capsule from its
  numbers and silently stripped its title, author, and lineage; the pin now
  holds the whole capsule, an untouched reopen re-shares its full identity,
  and a fork still deliberately does not wear its parent's name. A share
  taken during the 600 millisecond recipe morph wrote a postcard of the
  blended curve that no reopen could reproduce; the postcard now draws the
  settled expression the capsule actually records. The room and Life share
  bundles could leave a half-written folder behind on failure; all three
  bundle writers now share one all-or-nothing door.

  The rest were wall and capsule robustness. The Gallery cursor wrapped
  into the next row at a row edge instead of parking; it clamps per axis
  now. A planted symlink named creation.num inside a bundle folder could
  walk the wall outside the folder it claims to scan; the capsule must now
  be a regular file. An unreadable home folder wore the empty wall's
  NOTHING SAVED YET copy, telling the player their creations do not exist;
  an unreadable folder now says so. A wall too short for thumbnails drew
  nothing while keeping a live, invisible cursor that Enter still opened;
  it now names the chosen creation so choosing stays sighted. A descends
  link carrying a raw line break serialized a capsule no reopen could ever
  read; link text is now held to line-safe characters at the door. A
  lineage that cannot ride in a capsule was misreported as a broken
  formula; it now carries its own refusal and its own banner. And the
  wall's advertised F: FORK ignored Shift and Caps Lock; it no longer cares
  about case.

- Silent failures learned to speak, on all three faces. A hunt for errors
  that fail without saying so found one family everywhere it looked: the
  outcome the player sees did not depend on whether the work actually
  happened.

  In the App, the postcard, loop, and share pack keys did nothing visible
  when their write failed: no banner, no log, no title change, a working key
  indistinguishable from a broken one. All three now report on screen and
  record the reason in the crash log, the posture the audio device path has
  always had. A failing journey save was worse: play advanced in memory,
  banners celebrated levels, and a whole session could evaporate at exit
  with nothing ever said. The App now warns once per trouble spell, logging
  every failure while the delta model keeps unsaved progress riding until a
  later write lands, and a save at exit that fails writes its reason to the
  crash log, the one place that can still speak at that moment. A failed
  score write wore the same face as "not a new best"; it warns the same way
  now.

  The terminal face swallowed the same save failure and then printed
  level-up banners for progress the disk never received; it now says
  "progress could not be saved" on stderr, as do the three commands that
  persist before entering a loop that never returns, and a sound device
  that will not open is named once instead of playing silent with no
  explanation. The MCP face, whose stdout belongs to the protocol, reports
  failing journey and score saves on stderr, where hosts surface server
  logs. The Gallery no longer hides a creation whose filesystem cannot
  answer for its timestamp: the file opened and parsed, so it belongs on
  the wall, merely sorted oldest. And App diagnostics stopped being global:
  the crash log path is owned by the App instance, so a headless test can
  never append to a real player's file.

  An adversarial review of the fix itself then found the fix's own holes,
  and they are closed too. The App's level-up banner could paint over the
  one save-trouble warning of a spell, restoring the exact silence the
  warning exists to break: the warning now outranks the celebration, and
  the test that pins it checks the banner's words rather than its
  existence. The journey and score stores each carry their own warning
  spell, so one failing file cannot nag through the other's successes. The
  CLI's own post_score had the same swallowed write the other faces just
  fixed; it speaks now, and the four copies of the persist-and-warn block
  collapsed into shared helpers. On the MCP face, choose no longer answers
  CHOSEN when the write failed, since a choice that evaporates on the next
  server start was never chosen: the boon stays banked and the error says
  so. And because the mind playing that face never sees the server's
  stderr, a request that loses a write now carries a NOTE line in its own
  response, drained per request so it names exactly the play that lost
  something.

- The capsule learns who it is, and forks remember where they came from. The
  `.num` format grows to `NUMINOUS_STUDIO 2` with four optional fields under
  the same Tier 1 hardening as everything else in it: a title and author
  capped at 64 printable-ASCII characters so a name cannot steer a terminal
  or smuggle a line break, an era from the fixed Visual Era set, and a
  `descends` parent link that is validated by reopening it, because a parent
  that cannot be reopened is decoration, not lineage.

  Compatibility is a one-way ratchet in the right direction. Serialization
  writes the lowest header that carries the content, so a share without
  metadata stays a version 1 file that older builds keep opening. The
  version 1 parser rejects the new fields rather than ignoring them, so a
  file cannot claim the old header while smuggling new content, and a header
  past 2 is refused by name rather than guessed at. Links carry title,
  author, and era but never `descends`: lineage nests links inside links,
  and a handoff format that can nest itself is a growth format, so lineage
  lives in files where the byte cap bounds it flat.

  F in the Gallery forks the chosen creation. A fork is the player's
  immediately, editable and singing with no paused preview, in the
  creation's own era, and every share made from it records the parent's link
  with the bundle README naming the parent. Edits keep the descent, because
  edits are the remix; a recipe draw or a fresh open ends it, because those
  are a different creation. Reopening any capsule with a recorded era
  restores that era, the era is only recorded when it is not the Modern
  default, gallery tiles show titles when creations have them, and the
  terminal saves and reports the identity fields with `--title` and
  `--author`. One test walks the entire loop: fork from the wall, share, and
  a second profile's drop that arrives paused, in the right era, with the
  lineage intact.

- The Gallery: a wall of saved creations, one keystroke from the Studio. F5
  discovers the home folder and its share bundles, top-level `.num` files
  plus each bundle's `creation.num`, one directory level deep with symlinks
  skipped, every file through the same bounded core loader as the other
  import doors, newest first and capped at 24 so the wall stays recent while
  the folder stays the archive.

  Every thumbnail is the creation's own curve over its own saved window at
  its own saved knob, parsed once at discovery rather than per frame. A wall
  that drew some other window would be advertising files it cannot deliver.
  Arrows move a clamped tile cursor, Enter opens the chosen creation into the
  Studio paused, through the same exact-reopen door as a dropped file or a
  launch argument, and Esc steps back to the Studio underneath. Invalid,
  oversized, and misnamed files are skipped rather than shown broken, and the
  empty wall says how to fill it: F4 in the Studio shares a creation here.

  Fork as a lineage-recording operation deliberately waits on the manifest
  capsule, which is where descent can be recorded honestly; opening already
  hands an editable copy to the Studio.

- One press shares the whole Studio trio. F4 writes `creation.num`, a
  `postcard.png`, and a README carrying the `numinous://` link into one fresh
  exclusively created folder in the home directory, which is the second rung
  of the 0.7 creator loop: the postcard is the picture that travels, the
  capsule reopens exactly, and the link is the frictionless handoff.

  What is shared is the exact curve on screen at that moment. A reopened pin
  shares its saved window and knob; the ambient Studio freezes the knob at the
  press instead of always writing `a = 1`, so the file reopens to the curve
  the player was hearing. The postcard draws the same window the capsule
  promises, held by a test that compares postcard pixels across two saved
  windows, and the README's link is checked against the reopened file. A
  formula that does not parse is refused with a named reason, a refusal
  writes nothing, and the key sits behind the same save gate that bounds the
  other file-producing shortcuts.

- A saved creation reopens in the App, exactly and paused. This is the floor
  of the 0.7 creator loop: until now a `.num` could be saved and rendered from
  the terminal but never opened back into the instrument that made it.

  A `.num` path or `numinous://` link passed as a launch argument, or a `.num`
  file dropped on the window, opens the Studio with the saved source, window,
  and knob pinned. Exact means exact: the panel draws the saved window at the
  saved knob instead of the ambient window with the knob as time, and the
  melody is sampled over that same window. It opens as a paused preview, the
  hostile-input posture for shared content: the curve draws, the voice waits,
  and Enter is the consent that starts it singing. The first edit releases the
  pin, because from the first keystroke the creation is the player's, and the
  footer line says which state it is in.

  The bounded file loader moved into the core as
  `StudioCreation::from_num_path` with a typed refusal, reading at most one
  byte past the share cap, and the CLI import path now rides the same door
  with its own terminal wording, so no face keeps a twin byte cap that can
  drift. A drop never abandons a scored run in progress, files that are not
  capsules are refused with a reason, and an invalid launch argument opens
  nothing rather than something else. Panel, App, core, and CLI regressions
  cover the pin lifecycle, the paused preview, both entry doors, and the cap
  refusals. Gallery, fork, lineage, and the manifest capsule remain open.

- `sing` refuses what it cannot sing, on both faces. A NaN window passed the
  `xmax <= xmin` door because NaN compares false, and an expression undefined
  across the whole window melted to zero notes, so the terminal face wrote a
  silent WAV and reported success while the MCP face named a 0.1 second melody
  with no notes in it. Both now refuse: the terminal face requires a finite
  window and knob and answers "nothing to sing" where the plot path answers
  "nothing to plot", and the MCP face, which already required finite bounds,
  refuses the empty melody the same way. A refused song leaves no WAV behind.
  Found by review on the pull request rather than by the parity gate, which
  compares what both faces sing and not what both faces refuse.

- The eight spectral-ink rooms recorded as unread are now read, so the owner
  ruling the roadmap asks for rests on all ten rooms rather than on two and an
  apology. Each reading is of the room's own draw code: what the ink draws,
  and whether hue alone separates something a player has to tell apart.

  Four speak with the ink. `circle-map` paints the last 19 of 120 orbit points
  with it, which is where the orbit settles as against where it merely passed,
  and that settling is the mode locking the room exists to show. `josephus`
  paints the survivor's seat, the answer the room poses, told apart from the
  late-elimination seats around it by hue alone. `newton` paints basins with
  it, so ink identity is which root each seed falls to, and a fold merges two
  basins. They join `bayes-update`, whose inks separate the prior, the
  likelihood and the posterior.

  Six decorate. `buffon-needle` switches its aha circle to the spectral ink
  past 55 percent growth while the radius and the CIRCLE percent status carry
  the progress, with one honest cost recorded: for a deuteranope the climax
  dims instead of blooming. `function-painter` marks the hand's own reticle
  over a plate whose mathematics is carried by eight glyph families.
  `message-heals` squiggles the noisy wire whose story the row layout already
  tells. `murmuration` blots the falcon under the player's own held hand.
  `riemann-sphere` brightens a pole the INF status tag already announces. They
  join `times-tables`, which bands chords by where they start.

  The readings live in `SPECTRAL_INK_READINGS` beside the collapse list, and
  the lock is coverage and placement rather than judgment: a room cannot join
  the collapse list without a reading, a fixed room's verdict must leave, and
  the roadmap's decisions section must file every room under the verdict its
  reading gives. The ruling the entry asks for is one instead of two: repick
  the spectral palette for dichromat separation, which changes every room
  drawing with it, or give the four speaking rooms a second channel each,
  which changes what those four draw.

- The two faces now sing the same music. `sing` had a parameter defect on both
  sides at once, and the parity gate could not see it because the gate had
  excused `sing` from being checked.

  The terminal face fixed the knob `a` at 0 and offered no flag to set it, so
  `sin(a*x)` sang a flat line. The MCP face fixed it at 1 and rejected the
  argument outright, so it could only ever sing `sin(x)`. Both faces plot with a
  settable knob defaulting to 1, and neither could sing with one, so the same
  request produced different music depending on which face heard it. `numinous
  sing` takes `--a` now and MCP's `sing_expression` takes `a`, both defaulting
  to 1 as `plot` already did.

  The gate's own note said `sing` could not be checked because one face returns
  a WAV and the other a note list, so there was no single artifact to compare.
  That was the wrong conclusion from a true observation: the two describe the
  same melody. `creator-parity.py` now measures the pitch the WAV actually
  holds at each onset and checks it against the frequency the other face names.
  A duration and a note count would not have caught this, since both are
  identical whether the knob is 0 or 1.

  Six sing cases, and two of them name no knob at all, because every other case
  passes one explicitly and would keep passing if a single face's default
  drifted. Both defaults are broken independently to prove that.

- The App-to-core curve parity test now checks what it claimed. It said the
  three faces must agree about "the same samples, the same discards, and the
  same vertical framing", and asserted only the framing. Two things were wrong
  underneath that.

  The `1/x` case exists to prove both sides discard the singularity, and it
  never discarded anything. A column lands on x = 0 only when `(width - 1) / 2`
  is a whole number, and all three widths were even, so the sample grid
  straddled the singularity every time. Odd widths now run that path, both
  faces agree across it, and the case fails if the widths ever drift back to
  all-even rather than going quietly inert again.

  Framing alone was also too weak to speak for the samples. Dropping the App's
  last sample column changes neither the minimum nor the maximum for any curve
  in the set, so an off-by-one in the sample grid passed. The columns each face
  draws in are compared now, and five mutations are caught where four were
  before, including that one.

  A first attempt at the column check reported a disagreement that was not
  real: the test harness gave the curve no bottom margin, so the lowest sample
  mapped one row past the raster and clipped, which looks exactly like the two
  faces differing. The harness was the bug, and the note is in the test.

- Every bundled track is now decoded, not three of forty-two. 0.6-am asks for
  all 42 tracks tested on each operating system, and the existing check decoded
  the first track of each station and checked the other thirty-nine against a
  header duration, which a truncated or silent body satisfies just as well. A
  track could have shipped broken and failed on the day a player reached it.

  All 42 now decode and are required to carry real audio rather than a run of
  zeroes. Every one passes, which nothing had established. Decoding takes about
  three quarters of a minute in release, too slow for every pull request and
  fine once a night, so it is ignored by default and named by the nightly
  roundtrip job, which already runs on all three platforms.

- An ignored test that no workflow names never runs anywhere. It reads like a
  gate, counts as code, checks nothing, and rots quietly, so the day somebody
  runs it they find a failure of unknown age.
  `scripts/test-ignored-tests-run-somewhere.py` now requires every `#[ignore]`d
  test to be named by a workflow or a gate script, with any deliberate
  exception carrying a written reason and naming a test that still exists.

  It found one immediately: `catalog_visual_contract_report`, labelled a
  release matrix diagnostic and named in no workflow and no script. It checks
  the visual contract of every room at two sizes, across immediate and delayed
  input. It passes, so nothing had rotted, and the nightly runs it now.

  `scripts/run-exact-test.py` grew `--example` for it, since the sweep lives in
  an example target and a helper that only knew `--lib` and `--bin` could not
  have run it.

- The install, play and uninstall roundtrip now runs on three operating
  systems instead of one. 0.6-am asks for exactly that, and the gate has only
  ever run on Linux, so two thirds of the claim rested on nothing. The gate
  itself already chose its installer by platform, PowerShell on Windows and a
  shell script everywhere else; what was missing was somewhere for the other
  two to run.

  Verified on Windows locally before wiring anything: 4 of 4, with the install
  root removed and all three player-owned files surviving byte-identical. That
  had never been checked on Windows by anything.

  It is a matrix job of its own with `fail-fast: false`, because this is
  per-platform evidence and a green Linux leg says nothing about Windows. Each
  platform packages its own archive format and uploads its summary, so a
  failure names the platform rather than the suite.

  The existing release-workflow lock caught the change, since it pinned the
  literal Linux target. It now names all three targets rather than being
  relaxed: the check got stronger, not looser.

- Workflow actions are now checked for being pinned, and pinned consistently.
  `scripts/test-workflow-pins.py` requires every `uses:` to name a
  40-character commit with a version comment, requires each action to resolve
  to one commit across every workflow, and requires a commit never to carry two
  different version labels. `dtolnay/rust-toolchain` is the one declared
  exception, because the MSRV job must pin the oldest supported compiler.

  This exists because of a mistake made while writing the job above: an
  `upload-artifact` commit written from memory rather than copied from a
  working pin. On a nightly that fails at the point of use and nobody sees it
  until morning.

- `dist/` is now ignored. Both the nightly roundtrip and the release workflow
  write packaged archives there, and a local run left a multi-megabyte archive
  that a wide `git add` would have committed.

- The MCP face is now held to emitting no color at all, which completes the
  color-independence sweep across all three faces. The terminal face has
  `NO_COLOR` and the App has been swept for color blindness. This face had
  neither, because it has never emitted color: it renders through `Canvas`,
  which is characters. That was a coincidence nobody was holding, and an MCP
  peer is the reader most likely to have no color at all.

  Every tool is called, with the list read from the binary rather than written
  into the test, so a new tool cannot ship unchecked. Empty arguments make most
  of them refuse, which is the point: a refusal is a response a peer reads too.
  Three tools are then called properly, and the test requires those to have
  succeeded, because a mistyped argument would turn them into two more refusals
  and quietly leave the render path unswept. That guard caught its own case
  immediately: `play_room` takes `id`, not `room`.

- A nightly gate can no longer pass by checking nothing.
  `cargo test -- --exact a::name::that::is::gone` runs nothing and exits 0, so
  a workflow step that pins a test by name keeps reporting success after the
  test is renamed. Both nightly steps that pin tests, the photosensitivity
  catalog sweep and the new color-independence step, now go through
  `scripts/run-exact-test.py`, which requires exactly one test to have run.
  It has a test twin covering the cases where cargo itself succeeds, plus a
  check that no workflow step pins a test without it.

- The color-independence audit is now committed as evidence rather than only
  asserted inside tests. The sweeps decide whether the catalog has regressed,
  but they cannot show a reader what was covered: a passing test looks identical
  whether it measured 354 rooms or none, and the coverage had to be taken on
  trust. `docs/evidence/color-independence.json` now records the measurement,
  every room with the marks it draws, its closest pair, how far apart that pair
  is for ordinary vision and for the dichromat who sees it worst, and which
  pairs are carried by color alone. Margins are visible, not just failures.

  The file is generated, never hand-edited, and a test compares it line by line
  so a failure names the room that moved. Regenerate with
  `NUMINOUS_UPDATE_EVIDENCE=1` after an intentional change. Distances are
  rounded to one decimal before formatting, because committing full `f64`
  precision would make the file a record of the host's floating point rather
  than of the catalog.

  Measured: 354 rooms, 19 with a pair a color-blind player cannot separate. That
  total reconciles exactly with the three groups already tracked, ten spectral,
  two warning ink, and seven that fold their two drawn levels.

  Those last seven were the hole this found. They were measured, they were real,
  and no list held them, so a new one could have appeared, been written
  faithfully into the evidence, and had nothing object to it. They are now
  tracked and named under the same owner decision as the eighteen rooms that
  lose the same two levels without color, which they do not overlap with at all:
  eighteen is what a player with no color loses, seven is what a player who has
  color and fewer distinctions loses, and neither list stands in for the other.
  A new lock requires every room the audit flags to be held somewhere.

- The App's own surfaces are now swept for color blindness, and they come out
  clean. The catalog sweeps measure rooms and stop there, which left the face
  where the question bites hardest unmeasured: a terminal player can set
  `NO_COLOR` and get a picture built from block characters, while the App is
  pixels and a player with a color deficiency has no such switch.

  The App draws its chrome and its games with the same marks rooms use, against
  ten accents of its own. Both are read from the sources rather than listed, so
  a new accent or a newly drawn mark is picked up instead of going unchecked.
  One pair collapses: on the gauntlet's bomb stage the heading is drawn with
  `'#'` over body text drawn with `'*'`, 49 apart for ordinary vision and 23 for
  a tritanope. That is text hierarchy rather than information, since the words
  say what they say, and it is recorded as measured and benign rather than
  quietly dropped.

  `Raster::ink` is public so a surface can ask what its own marks will look
  like, rather than the App keeping a second copy of the palette table.

  The first version of this sweep reported 77 collapsing pairs and was wrong.
  It matched a mark literal anywhere in a file, so it counted a keystroke and a
  test reading text as ink and then paired marks no surface draws together. The
  scan now balances parentheses from a drawing call's own bracket and reads only
  its argument list. Two of the six checks on this test add a non-ink literal
  and require the lock to stay quiet, because a lock that fires on a keystroke
  is the wrong lock.

- The spectral palette is now measured for color blindness too, and it is where
  the largest collapse in the catalog turns out to be. The warning ink was one
  mark; rooms combine four spectral inks for prismatic light, and no existing
  list looked at them. Sixteen pairs across ten rooms are clear for ordinary
  vision and folded for at least one dichromat. `times-tables` separates `'@'`
  from its accent by 95 for ordinary vision and by under 1 for a deuteranope,
  which is gone rather than dimmed.

  The sweep covers every pairing a spectral ink can form, with another spectral
  ink, with the accent at 1.7, and with the plain accent, because scanning one
  pairing and not the others would report a clean palette by not having looked.
  All three marks that paint the plain accent are recorded under one name, so a
  single defect is not counted three times.

  What the measurement deliberately does not claim is which of the ten matter.
  That is a question about the rooms rather than the palette, and two were read
  to check it is a real question: in `bayes-update` the inks separate the prior,
  the likelihood and the posterior, so losing one loses the picture, while in
  `times-tables` the ink is chosen by where a chord starts around the circle and
  carries nothing. The other eight are recorded as unread rather than guessed
  at, and the roadmap entry asks for a ruling on the palette and on which rooms
  speak with it.

- Numinous now measures what a color-blind player sees, which nothing in the
  workspace previously asked. The accessibility work so far answered a
  different question: `NO_COLOR` and `to_mono` cover a player with no color at
  all, which is the right question for a terminal and the wrong one for the
  App, where the picture is pixels and the player has color but fewer
  distinctions than the palette assumes. Roughly one man in twelve is in that
  position, so the gap was larger than the one already closed.

  `numinous_core::dichromacy` simulates protanopia, deuteranopia and
  tritanopia using Vienot, Brettel and Mollon 1999, and compares colors in
  CIELAB rather than in raw channel values, which say nothing about whether an
  eye can tell two things apart. The simulation is held to four properties it
  must satisfy rather than to its own output: grey survives unchanged, the
  transform is idempotent because it is a projection, blue survives a red-green
  deficiency, and red against green folds together for a deuteranope and for
  nobody else. The sRGB linearization is shared with the photosensitivity
  module rather than copied, so two accessibility measurements cannot drift
  onto different curves.

  The rule it applies has two halves, and both matter: a cue is carried by
  color alone when ordinary vision separates it comfortably and at least one
  dichromacy folds it together. Without the first half the measurement also
  catches pairs that are nearly identical for everybody, which is a contrast
  problem tracked separately, and 122 pairs bury the 21 that are real.

  Measured across the catalog: two rooms hide their fault marks from a
  color-blind player. `cult-of-pi` separates the warning ink from ordinary ink
  by 129 for ordinary vision and under 14 for a deuteranope; `laplace-clock` by
  61 and under 13 for a tritanope. Both already pass the color-free renderer,
  which is what made this invisible. Tracked shrink-only and named in the
  roadmap's decisions section, because fixing either means changing an ink or
  an accent and that changes what the room looks like to everybody.

  One case is deliberately excluded and said so rather than left to be found:
  `phantom-jam` separates the same pair by only 34 even for ordinary vision,
  which is a contrast defect rather than a color-blindness one. Anomalous
  trichromacy, which is more common than the dichromacies simulated here, is
  not modelled, and the module says so instead of implying it is covered.

- Everything the am-track is waiting on is now written where somebody reads it.
  Ten decisions had accumulated over as many cycles, each one measured and each
  one a choice about what Numinous should be rather than unfinished automation.
  They lived in a working note under `.agent/`, which is not committed, so a
  person reading the repository saw a scattering of room names in prose and no
  single place saying what the track cannot decide for itself. Two of the ten
  appeared nowhere in the tracked documentation at all.

  `docs/ROADMAP.md` now carries them together, directly after the critical path:
  the 0.4 cohort budget that gates 1.0-am on its own, three rooms over the flash
  budget, three whose touch answer needs shape rather than brightness, eighteen
  that lose a drawn level without color, and the questions about Cult of Pi's
  fault marks, mono exports, opening a `.num` over MCP, the footer that shows
  less as the window grows, unbuilt text scaling and volume controls, and
  clean-machine evidence. Each says what was measured, what a test guards today,
  and what changes depending on the answer.

  Two tests keep it honest: every room held on a shrink-only known-failure list
  in the code must be named in that section, matched inside backticks rather
  than as a bare substring, so a list that grows without the roadmap following
  fails rather than leaving a decision recorded nowhere.

- Widening the App window can show less of the status, and that is now measured
  and pinned. The status does not get the window: it gets what the controls
  label leaves, and both grow with the footer's scale, so each character costs
  six pixels times the scale while the budget grows only with width.

      720 px, scale 1  ->  the whole status
      900 px, scale 2  ->  cut, and 900 is the size the window opens at

  So the default window truncates, and making it narrower can show more. Fixing
  it means changing how the footer chooses its scale or divides its row, which
  changes what every screen looks like, so it is tracked rather than patched.
  The test pins the shape so it cannot worsen quietly, and fails the day it is
  fixed, which is when its note should be rewritten.

  It also holds what must be true at every width: whatever is shown is the start
  of the status, a cut is always marked, and it is never a row of dots, which is
  what the fitting returns below three columns and says nothing at all.

  The first version of this measured the wrong thing. It worked out the budget
  itself and landed on the one the action gets, which is the whole width, and so
  reported a guarantee that was not there. The footer's budget now lives in one
  function that both the chrome and the test use.
- A test fixture could reach the repository it was running inside. `test-mcp-play.py`
  builds a throwaway git repository in a temporary directory, and these tests are
  wired into the pre-commit hook. Git exports `GIT_INDEX_FILE`, `GIT_DIR` and
  `GIT_WORK_TREE` to hooks, all naming the repository the hook is running for,
  and the fixture inherited them. So `cwd` stopped deciding which repository it
  touched.

  Run from the hook it failed with `invalid object ... for 'Cargo.toml'`, because
  `git commit` was reading the real index, and that blocked every commit touching
  a watched script. The failure was the good outcome: `git init` under an
  inherited `GIT_DIR` rewrites the caller's `core.worktree` to point at the
  temporary directory, which leaves the real checkout unusable until somebody
  unsets it by hand.

  The fixture now runs git with every `GIT_` variable stripped, so nothing can
  tell git where to look except the directory it is pointed at. Two regressions
  hold it: one runs the fixture with a hook's environment set and checks the
  commit lands in the temporary repository, and one asserts this checkout has no
  `core.worktree`, so a future fixture cannot leave that behind unnoticed.

- Two more gates were finding their own binaries, and one of them was the gate
  that guards the flagship regression evidence. `flagship-goldens.py` preferred
  whatever was in `target/`, with a `cargo run` fallback, so with `rooms` made
  to print nothing and the binary left alone it reported 8 of 8 against golden
  hashes that no longer described the source. `agent-hallway.py` did build
  first, but assembled its own path and ignored `CARGO_TARGET_DIR`, so it looked
  in the wrong place on any layout that sets it.

  The previous sweep found six and stopped there. This is the same lesson
  arriving twice, which is the argument for the next part.

- `scripts/test-gate-cli.py` makes the rule enforceable rather than written
  down. It fails if any script builds a path into this repository's cargo
  layout, or keeps a `cargo run` fallback, and separately requires each of the
  eight gates that drive the product to import the shared resolver by name.
  Writing a note about a mistake has not stopped it recurring; a check has.

  The patterns are calibrated against the exact shapes the defect took, and
  against the things that legitimately mention a target: a release triple, a
  packaging argument, and a stale binary deliberately built under a temporary
  directory by the test that proves stale binaries are rejected. That last one
  the rule found on its first run, and flagging it would have meant flagging
  the check for this very defect.

- Three gates were testing whichever binary happened to be lying on disk. The
  soak, the creator roundtrip and the catalog scorecard each preferred
  `target/debug`, then `target/release`, and fell back to `cargo run`. So a
  stale artifact could answer for code that no longer existed.

  This is the defect found in the reduced-motion gate long ago and fixed only
  there. Its resolver has carried the reason in a comment ever since, and three
  other gates went on doing the thing the comment warns about.

  Demonstrated rather than asserted. With `rooms` changed to print nothing and
  the binary deliberately not rebuilt, all three reported a full pass: the soak
  30 of 30, including the check that requires the catalog listing to contain
  times-tables; the scorecard 41 of 41; the roundtrip 6 of 6. After the fix, and
  with the same break still in place, the soak fails on `rooms_list` and the
  scorecard fails with "catalog too small: 0 rows". The roundtrip still passes,
  honestly, because that break is not on its path; its resolver is corrected
  all the same.

  All six gates now share one resolver, `scripts/gate_cli.py`. Propagating the
  fixed copy into three more files would have left six copies free to drift
  apart again, which is the same failure in slower motion.

- The soak could hang rather than fail, depending on how it was started. Its
  probes inherited stdin, and `bench` plays gauntlets that read a line, so
  against a pipe nobody writes to it blocked until the timeout. Under a closed
  stdin, which is what CI gives it, the same command finishes in under a second.
  A gate whose result depends on the caller's terminal is not a gate. Every
  non-interactive probe now has its input closed.

- The soak's catalog check reported "catalog listed" whenever the command exited
  zero, so an empty listing printed the success sentence while failing. It now
  says which of the two things went wrong.

- The soak now judges its outputs by what is in them. It accepted a picture for
  existing and a room bed for being over a thousand bytes.

  Size proves nothing about a bed. It is uncompressed PCM, so its length is set
  by how long it plays and not at all by whether it makes a sound: forty seconds
  of silence weighs the same two and a half megabytes as forty seconds of music,
  and sailed past a thousand-byte floor. The gate would have reported a pass on
  a catalog that had gone completely quiet. The peak and RMS the CLI already
  prints beneath each export are read instead, so the measurement is the
  product's own rather than a second one written beside it, and the floors sit
  an order of magnitude below the quietest real bed.

  A picture is now checked for being a real PNG of the size that was asked for,
  which its own header states. Only the header is read, so this cannot become a
  disagreeing implementation of how Numinous encodes an image; what the pixels
  contain is already covered, by an ink check on every one of the 354 rooms
  before encoding and by the committed flagship goldens after it.

- `scripts/test-am-soak.py` is new, and gives the soak the test twin the other
  gates already had. It covers the judgement in a tenth of a second, where the
  soak itself walks a dozen rooms through render and sonify and takes minutes.
  The case that matters most builds a full-size silent bed and asserts it is
  rejected: the file on disk is the whole two and a half megabytes, so every
  size-based check passes it.

- The creator roundtrip now checks that a creation comes back as itself, not as
  the default view of itself. It proved a `.num` saves, reopens, and rewrites
  byte-identically, and it checked that the reopened output mentions the
  expression. A creation is more than its expression: a player who narrowed the
  range or turned the knob made those part of what they saved.

  Three documents are now saved that differ only in range or knob. Each must
  record its settings, report them on reopen, and reopen to a different drawing
  from the others. Comparing drawings rather than whole outputs is the point: a
  reopen that echoed the saved numbers and then drew the default curve would
  pass every other check in the file, and that is exactly the break used to
  confirm this one works. The metadata assertions alone did not catch it; only
  the drawing comparison did.

  Measured first rather than assumed: saving preserves the expression, range and
  knob today, reopening restores all three and draws the curve, and recipe and
  seed documents resolve to a concrete expression at save time so they roundtrip
  as expressions do. Nothing needed fixing. What was missing was anything that
  would notice if it stopped being true.

- The uninstall roundtrip now checks the whole promise instead of a third of it.
  The uninstaller says your play history stays, and names three files: the
  journey, the scoreboard, and the Cairn drafts. The gate hashed every player
  file that existed and passed if any survived. Playing a room writes the
  journey and nothing else, so two of the three were never created, never
  hashed, and never checked, while the report read as though the promise had
  been kept in full.

  A scored game is now played as well as a room, which writes the scoreboard.
  The Cairn drafts are seeded directly, because the tool that writes them opens
  at journey level 42 and a roundtrip cannot play that far; what is under test
  is the uninstaller, which looks at a path and neither knows nor cares which
  face wrote it.

  All three must be present before the uninstall runs, so the coverage cannot
  quietly shrink again: if something stops writing one, the gate says which file
  went unwritten rather than passing on the rest. Both halves were confirmed by
  breaking them, one by skipping the seed and one by deleting the scoreboard
  between the uninstall and the check.

- The install, play, uninstall roundtrip now runs nightly, not only on a tag.
  It needs a packaged archive, so it had only ever run inside the release
  workflow. That made it the least exercised gate in the repository: a change
  that broke uninstalling would sit in main until somebody cut a release, and
  the promise it guards, that removing the program keeps the player's history,
  is one of the few a person cannot take back if it turns out to be false.

  Nightly now builds the three binaries in release, packages a Linux archive
  from them, and runs the roundtrip against it. Verified locally end to end
  first, from a plain release build through packaging to the roundtrip, which
  passed all four checks. The release workflow still runs it against the
  artifact it is about to publish, since that is the only run that proves the
  shipped thing; nightly is an addition rather than a move, and a test asserts
  both.

  That test checks the packaging and the build as well as the invocation. An
  assertion that nightly merely mentions the script would pass against a step
  with no archive to run against.

- Eighteen rooms draw two levels that become one without color, and that is now
  measured and tracked. `'#'` is the accent at 1.7 and every other ordinary mark
  is the accent itself, so a room drawing both is drawing two brightnesses.
  Rooms use that as depth: in `burning-ship` `'#'` is the interior of the set
  and `'*'` a point that escaped late, and in `josephus` it is how far through
  the elimination a seat was. That is the picture's own information.

  It survives `to_mono` in most rooms and not in 39 accents, for two reasons
  that pull opposite ways. A bright accent multiplied by 1.7 clamps, so both
  levels arrive at full and read as one solid block. A dark accent multiplied by
  1.7 is still dark, so both land in the faintest shade. Of the rooms whose
  accent collapses that way, 18 actually draw both marks.

  Tracked in a shrink-only list, on the same terms as the flash budget: the test
  fails if the list grows, if an entry stops colliding and is not removed, or if
  a room outside it starts colliding. Both directions were confirmed by breaking
  them. Fixing it means changing the ink scale or the shade thresholds, and both
  change what all 354 rooms look like, so it is a decision about the product
  rather than a defect to patch.

- The aha overlay modules are now scanned with the rooms they paint on. They
  declare no room id, because they are not rooms; they draw over one in that
  room's accent. The scan added last cycle refused to pass over them, which is
  what it was for, and it fired the first time a second mark was scanned. They
  are now bound to their parent rooms explicitly, and a test fails if a helper
  names a room that does not exist or a file that is no longer there.

- The warning ink is now held to being legible without color, not merely to
  being a different color. `'!'` is the one ink that carries meaning rather than
  beauty: it says this cell is wrong. The test guarding it asserted that its RGB
  triple differs from the accent's, against a single hardcoded accent.

  Different color is not the same as different to look at. Accents vary per
  room, and 81 of the 354 sit within 12 luminance of the warning ink, five of
  them exactly on it. So "distinct color" can quite comfortably mean "identical
  grey", and the test named
  `semantic_warning_ink_is_distinct_from_structure_and_accent` would have said
  nothing about it.

  The question is now put to `to_mono` itself: render a warning cell and an
  ordinary cell, and compare the block characters a `NO_COLOR` player is
  actually shown. Asked of the renderer rather than worked out from its
  thresholds, so the check cannot drift away from what is on screen.

  Measured across the four rooms that draw with the warning ink: they sit 24,
  26, 27 and 63 luminance from it, so all four are legible today. What was
  missing was anything that would notice if a fifth room adopted the ink with an
  accent from the colliding 23 percent.

  The list of rooms to check is read from the room sources rather than written
  down beside them, so a room that starts using the warning ink is picked up
  automatically. The scan walks subdirectories, since rooms with several files
  keep them in one, and a source that draws with the ink but declares no room id
  fails the scan by name rather than being passed over: a quiet skip there would
  be the same hole the scan exists to close. A second test proves the check can
  fail, by giving a room an accent equal to the warning ink and confirming the
  comparison catches it.

- Cult of Pi shows no fault marks at all on a character terminal, and now says
  so. The room corrupts digits of pi and asks the player to click and hold a
  patch exact. `glyph_for` marks a corrupted digit `!` and an exact one `.`, and
  the pixel path draws the digit in that ink, so on the App the faults are red.
  The character path takes the mark and drops it:

      surface.plot(x as i32, y as i32, glyph)

  So a corrupted digit and an exact one are the same character in the same ink.
  A corrupted cell does show a different digit, but nobody knows pi by heart, so
  a wrong digit is not a visible wrong digit. Measured at one phase: 462 of
  1,280 cells are faulted and the terminal marks none of them.

  The room's own test asserted that "faults must look different from exact
  holds" while checking the value `glyph_for` returns, which the drawing code
  then throws away. That assertion now says what it actually pins, and a new
  test measures what the terminal really draws. It fails if the limitation is
  ever fixed, so the fix cannot land without the note being corrected.

  Whether the terminal ought to mark faults is left open rather than patched.
  The room's reveal is that the display faults are ours rather than pi's, so a
  face that hides them may be making the point rather than missing it, and a
  character cell has no spare column to put a marker in. That is a decision
  about what the room says. Tracked in `docs/ROADMAP.md` under 0.5 Sensory.

- `NO_COLOR` is now swept across the whole terminal face rather than checked
  surface by surface. Every surface had a Rust test; nothing tested the binary
  as a whole, so a new subcommand could emit color and every existing test would
  stay green, because none of them knew it existed. That is not hypothetical:
  the room pictures honored the setting for several releases while three games
  did not, and each was found by hand rather than by a gate.

  `scripts/no-color.py` drives 33 probes across 32 subcommands, twice each. With
  `NO_COLOR` set none may emit an SGR escape. Cursor control is not color, so
  positioning and clearing are still allowed, exactly as the CLI's own tests
  treat it.

  The part that keeps it a sweep: the subcommand list is read from the binary's
  own help, and every advertised subcommand must be either driven or named in a
  skip list with a reason. A new subcommand fails the gate until somebody
  decides which it is. Skips for subcommands that no longer exist fail too, so
  the list cannot quietly stop describing the thing it was written for.

  It also refuses to pass on an absence of evidence. At least three probes must
  emit color when color is allowed, or a binary that had lost the ability to
  draw in color at all would satisfy every other check. Five do today: the color
  renderer, the Munch arcade, the Hackenbush garden, `watch`, and The Show.

- `scripts/test-no-color.py` covers the sweep's judgment without spawning
  anything, on the same pattern as the reduced-motion and creator-parity twins.
  Coverage is the part worth testing hardest, because whether one surface emits
  an escape fails loudly, while whether the sweep still covers the binary is a
  claim about a list.

- The reduced-motion gate now covers The Show, which it did not. Three cycles
  ago The Show stopped auto-advancing in the terminal when reduced motion is
  set, and the end-to-end gate that exists to prove reduced motion works never
  looked at it. Rust tests covered the decision; nothing checked the real binary
  reading the real setting from the real environment.

  It could not simply be added to the existing probes, because reduced motion
  changes what The Show does rather than only how fast it does it. The other
  loops animate faster or slower and are compared frame against frame. The Show
  either changes rooms by itself or waits for the player, so it is counted
  directly, using the prompt the held gallery prints once per room. Three runs:
  ordinary motion must never ask and never end on its own, a held gallery given
  a closed stdin must show one room and stop, and a held gallery given two
  Enters and a q must show exactly three.

  The middle one matters most. A gallery that blocks on the player would redraw
  forever against a pipe nobody is holding, and that is the failure the gate now
  catches: with end-of-input handling removed it draws 975 rooms into a closed
  stdin rather than one.

- `scripts/test-reduced-motion.py` is new, and gives that gate the test twin the
  creator-parity and uninstall-roundtrip gates already had. The judgment is
  split from the machinery that runs the binary, so what counts as reduced
  motion working is now checked without building anything. A gate can be wrong
  in two directions and only one of them is loud: failing a working feature is
  noticed within the hour, and passing a broken one is noticed when a player
  writes in.

  Each probe also reports numbers that mean what their headings say. The Show
  counts rooms, not frames, and reusing the frame fields had it reporting
  "ordinary 1 distinct of 0", which is how a report starts lying to whoever
  reads it.

- The accessibility switches are now discoverable. All three were honored
  everywhere and written down nowhere a player would look: `NO_COLOR`,
  `NUMINOUS_REDUCED_MOTION` and `NUMINOUS_MONO_AUDIO` appeared in
  `docs/ROADMAP.md`, which is a planning document, and in Rust doc comments,
  which are for whoever is editing the code. `docs/PLAYING.md`, the page a
  player actually reads, did not mention accessibility at all. A switch nobody
  can find is not a switch that shipped, whatever the tests say about it.

  `numinous access` prints the three, says in the player's own terms what each
  one does, and shows which are on in this run. It fits eighty columns and emits
  no color of its own, since one of the three switches turns color off and a
  report that ignored that would be a poor advertisement. `docs/PLAYING.md`
  gains the same list.

  The list lives in one place in the code, and a test reads `docs/PLAYING.md`
  and asserts every entry in that list appears there. The expectations come from
  the code rather than from a second list kept alongside it, so a fourth switch
  cannot be added and left undocumented: it fails the moment it exists.

  Both the report and the docs say plainly what is still wrong, rather than
  leaving a player to find out by running into it: three rooms flash faster than
  the WCAG 2.3.1 budget allows, and three answer a touch in a way the color-free
  renderer cannot show, so under `NO_COLOR` they look like they ignored you.

- The terminal games now honor `NO_COLOR`, which none of them did. The room
  pictures had honored it for several releases while the Munch arcade, the
  Hackenbush garden and the Party handshake matrix all wrote SGR escapes inline
  and never consulted the setting, so one session could hold a color-free room
  and a full-color game at the same time. Every board now paints through a
  single helper that takes the setting, so there is no longer anywhere for a new
  board to forget it. The Party matrix was written straight to stdout and could
  not be looked at by a test at all; it is now a function that returns a string,
  which is why it was the last one still wrong.

- The Muncher can be found without color. Standing on an uneaten cell it drew
  its digits in yellow inside ordinary brackets, so the cell read `[30]` in
  color and `[30]` without, identical to every other cell on the board: a
  player with `NO_COLOR` set, or who cannot pick yellow out, could not see where
  they were standing. It now draws `>30<`, keeping the digits, which is worth
  keeping since you should see what you are about to eat, and adding a mark that
  survives without color. Both bracket forms are four columns wide, and a test
  checks every row still measures the same, so the grid cannot shear.

  The App was already right here, as it was for reduced motion: it rings the
  Muncher and draws a selection frame, both shapes rather than hues. The
  terminal was the face carrying the meaning in color alone.

- Reduced motion now stops The Show in the terminal, which it did not before.
  Each room was already held at its postcard phase, so the picture stopped
  moving, and then the gallery advanced to the next room anyway on a frame
  count that never consulted the setting. The App has always been right here:
  reduced motion zeroes its ambient tick, the sweep never completes, and it is
  the completed sweep that carries the gallery onward. Two faces disagreeing
  about one preference is worse than either answer alone, because a player who
  sets it once cannot tell which face will honor it.

  Held, The Show rests each room on its postcard phase and moves on when the
  player asks, with `q` to leave. End of input leaves too, rather than spinning:
  a gallery that blocks on a player would otherwise redraw forever against a
  closed or piped stdin, which is a worse failure than stopping. Tests drive the
  held gallery over scripted input and assert it shows exactly as many rooms as
  it was asked for, comes back around past the end of the catalog, and returns
  rather than cycling on an empty one.

- The Show's title card now honors `NO_COLOR`. The picture underneath already
  did, but the card written over it carried a hardcoded bold and reset, so a
  `NO_COLOR` player got a color-free room with two escape sequences on top. This
  is the same class of defect as the four hardcoded resets removed earlier, and
  it was found the same way: by asserting on the composed screen rather than on
  the renderer alone. The test also checks that the card is still bold when
  color is on, so it measures the setting rather than a card that lost its
  emphasis everywhere.

- Photosensitivity: the red-flash half of WCAG 2.3.1 is now implemented rather
  than declared out of scope. The module had said in as many words that it made
  "no statement at all about red", which left a documented hole in an
  accessibility gate.

  Red is a different measurement, not the same one on the red channel. It is the
  same success criterion: 2.3.1 covers general and red flashing together, and
  the WCAG 2.2 glossary states the red half as a pair of opposing transitions
  where one transition is to or from a state whose `R/(R+G+B)` is at least 0.8,
  and where the two states differ by more than 0.2 in the CIE 1976 UCS
  chromaticity diagram. Both
  conditions are implemented. Two details are easy to get backwards and are
  pinned by tests: the ratio is read off displayed values, since only relative
  luminance is linearized, while the chromaticity is read off linear light,
  since that is the only scale on which averaging a picture names a color the
  picture contains. The transform is checked against the published sRGB
  primaries rather than against itself, so an error in it cannot agree with a
  matching error in the test.

  A gradual slide into red is measured by where it arrives rather than by how
  small each step was, since a ramp crossing the diagram over half a second is
  well inside flashing speed and comparing adjacent frames would miss it.

  Measured across all 354 rooms in the same render pass as the general-flash
  sweep, so the catalog is not rendered twice: no room exceeds the red budget,
  and in fact no room ever reaches the saturated-red ratio at all. The reddest
  whole-frame mean anywhere is burning-ship at 0.658, then ising at 0.617,
  against a threshold of 0.80. The sweep asserts that figure stayed above 0.5,
  so a catalog that stopped drawing warm colors could not pass the red budget by
  never having been red.

  The flashing-area rule remains unimplemented and is now stated once for both
  measurements rather than only for the general one. Whole-frame measurement
  cannot understate a full-screen flash, but it cannot see a small patch
  strobing inside an otherwise steady picture.

### Changed
- The color-free renderer's shade thresholds are now the catalog's measured
  quartiles rather than round numbers, and two more rooms answer a touch
  because of it (0.5-am accessibility, machine path). The median both-lit cell
  across all 354 rooms sits at luminance 152, with quarters at 128 and 203.
  Splitting there gives each shade about a quarter of the ink: 24.3, 24.8,
  25.0 and 26.0 percent.
  Even thirds of the range, which is what was shipped first, were much worse
  than they looked. They put the lightest shade below 64, where almost nothing
  is drawn, so it carried 1.4 percent of the ink while another band carried
  45.4 percent. One of four available characters was spent on almost nothing,
  and the range where the drawing actually lives was starved. Two rooms failed
  for exactly that reason: `nova` and `rule-110` moved thousands of pixels by
  up to 55 luminance without a single one crossing a band.
  The known-failure list falls from 6 to 4, and why those four fail is now
  measured at the level of individual cells rather than guessed at. Three of
  them, `hilbert`, `percolation` and `wireworld`, change only cells with one
  half below the lit floor. Such a cell renders as a half block, which says
  which half is lit and nothing about how brightly, so the change can be large
  and still invisible: one `hilbert` cell moves its lit half from 174 to 251
  and keeps the same glyph. No threshold helps there, because no threshold is
  consulted. The fourth, `magnet-fractal`, does change both-lit cells, but by
  about 22 luminance inside the widest band. A test records the half-lit limit
  directly, since it is a property of the encoding rather than of those rooms,
  and the block characters have no glyph meaning a dim lower half.
  A regression samples the catalog and fails if any shade falls under a tenth
  of the ink, which is the shape of the defect that was there.
- The color-free renderer now shades a cell whose halves are both lit, and
  fifteen rooms answer a touch again because of it (0.5-am accessibility,
  machine path). `to_mono` encoded each half-pixel as lit or unlit, which is
  the right answer when exactly one half is lit, because the shape carries the
  meaning. When both are lit there is no shape left to carry anything, and a
  dense plate whose whole field shifted from dim to bright still came out as
  the same slab of solid blocks.
  That was the cause of a defect recorded in the previous cycle: an audit of
  all 354 rooms found 21 whose response to a touch vanished under `NO_COLOR`.
  Four shade characters for the both-lit case restore fifteen of them, and the
  threshold work described above accounts for two more, taking the
  known-failure list from 21 to 4.
  Nothing was traded for it. The geometry is unchanged, one output row per two
  pixel rows and one character per column, so no layout reflows; a cell with
  one half lit keeps its half block; no escape sequence is emitted; and the
  thresholds are fixed rather than derived from the frame, because an adaptive
  threshold would let a still picture change as its neighbours changed.
  This was previously recorded as needing a product decision, on the belief
  that more luminance meant giving up the two-pixels-per-cell geometry. That
  was wrong: the two cases do not compete, because shading only replaces the
  encoding of cells that had no shape left to lose.

### Added
- The window is now held to the same curve framing as the other two faces
  (0.7-am creator, machine path). The App draws pixels while the CLI and MCP
  draw characters, so their pictures cannot be compared byte for byte. What can
  be, and what the 0.7 exit actually asks for, is that all three agree about the
  curve: the same samples, the same discards, and the same vertical framing.
  That agreement was structural but unguarded. `faces/app` samples and
  auto-scales in its own `sample_curve`, and `numinous_core::plot_text` does it
  again for the other two faces. Two implementations of one rule stay in step
  only while something checks. A test now pins the framing across six
  expressions and three widths, including `1/x`, where both sides have to
  discard the same undefined point rather than one of them framing around an
  infinity.
  Verified by skewing the App's sampler off by one column and watching the test
  fail with the exact expression, knob, range, and width named.
- A creator parity gate between the CLI and MCP (0.7-am creator, machine path).
  The 0.7 exit asks that the same creation produce event-identical output
  through every face. `creator-roundtrip.py` already proved the CLI can save a
  `.num` and reopen it byte-identically, but nothing checked that a second face
  draws the same picture from the same inputs, so the two could have drifted
  apart with every existing gate staying green.
  `scripts/creator-parity.py` drives both faces with the same expression,
  recipe, seed, knob, and range across twelve cases and requires the plots to
  match exactly. They do today, on every case, which is what makes locking it
  worth doing now rather than after a divergence.
  Only the plot body is compared. Headers and the discovery line are each face
  speaking in its own voice, and requiring those to match would be requiring
  the faces to be the same thing rather than to agree about the mathematics.
  The gate builds both binaries rather than using whichever happened to be on
  disk, so a stale artifact cannot answer for source nobody is running, and it
  gives every case its own player profile so no case can change what another
  sees. It reads back exactly the geometry it asked for, because the CLI is a
  player-facing face and prints LEVEL UP, BOON BANKED, and UNLOCKED lines under
  a plot that earned them. Those are the Journey speaking rather than the
  mathematics, and comparing them made the result depend on how much play a
  profile had behind it.
  Verified by mismatching one case on purpose: it fails that case, names the
  row where the drawings diverge, and exits nonzero.

### Known gaps
- MCP cannot open a saved `.num` creation. There is no tool for it, so a human
  can save a piece and an MCP peer cannot read it. The "an MCP peer and a human
  can independently make and then transparently remix the same musical
  document" half of the 0.7 exit is therefore not merely untested, it is
  unbuilt. Adding a tool changes the pinned tool inventory, which is a product
  decision rather than a gap to close inside a parity cycle, so it is recorded
  here and in `docs/ROADMAP.md` instead.
- An install, play, uninstall roundtrip gate (0.6-am portable, machine path).
  The release workflow already installed a packaged archive, played through the
  installed CLI, and reinstalled over the top. It never uninstalled, so the last
  clause of the 0.6 exit had no evidence behind it.
  `scripts/uninstall-roundtrip.py` closes that. It installs a real packaged
  archive into an isolated root with an isolated player profile, plays a
  flagship so there is state worth keeping, hashes every player-owned file,
  uninstalls, and then requires two things: that the install root is gone, and
  that every player file is still present and byte-identical.
  The second is the one that had never been checked. The uninstaller prints
  "Your play history stays" as it finishes, which is a promise made to someone
  deciding whether it is safe to remove this, and until now it was only a
  sentence. Hashing rather than checking presence matters here: an uninstall
  that rewrote a player's history would leave a file behind, and presence alone
  would call that a pass.
  The gate is hermetic. It packages a one-track soundtrack locally, the way the
  release smoke does, so the install needs no network and does not depend on a
  published release. It runs in the release workflow on all four native targets
  and its focused regressions run in ordinary CI, including a drift check that
  both installers still name every file the gate claims they keep.

### Fixed
- Both installers printed a specific tool's command line when telling a player
  how to connect over MCP. That is tool attribution in shipped output, the same
  thing removed from `PLAY.md` and `docs/PLAYING.md` earlier in this cycle, and
  the installers were missed because the house-style guard matches attribution
  phrasing rather than a bare command that happens to name a product. They now
  print the path to the MCP binary and leave the client to the player, which is
  also what the manual says.
- Reduced motion in the App (0.5-am accessibility, machine path), completing
  the switch across every face that animates. `NUMINOUS_REDUCED_MOTION` now
  hands the ambient world zero seconds per tick, which stops the room phase,
  The Show's drift into the next room, the Mandelbrot camera, and the Game of
  Life cadence together. They are all driven by that one budget, so none of
  them needed a separate guard, and The Show stops because a held phase can
  never complete the sweep that advances it.
  The player's own input is untouched and the tick still runs, so the window
  keeps drawing, keeps responding, and keeps accepting touches. Removing the
  motion must not remove the agency.
  The boundary is ambient motion, not all motion, and the code says so rather
  than implying more. Three things keep their real time: the two engineered aha
  morphs, which are the bounded completion of an act the player just performed
  and would strand someone mid-aha if frozen; transient feedback such as the
  arrival card countdown, bite and flash timers, and banner lifetimes, each of
  which ends on its own; and the Munch Arcade beat that steps the Vexations,
  because that motion is the game and a player has to choose to enter it.
  The Arcade is named as the case to revisit first if that boundary is judged
  wrong, since it is the only one that runs for as long as the player stays.
  Covered by three tests: the budget itself across four tick lengths, the phase
  holding without ever wrapping into the next room, and the Life universe not
  stepping across twenty cadences. Each also asserts the counterpart with
  motion allowed, so none of them can pass because the mechanism died.
- A color-independence audit for touch response (0.5-am accessibility, machine
  path), and the defect it found. The check is mechanical rather than a matter
  of taste: render each catalog room before and after a center poke, strip the
  color with `ansi::to_mono`, the same renderer `NO_COLOR` selects, and require
  the two to differ. A cue that survives that is not carried by color.
  **Twenty-one of the 354 rooms fail it.** `burning-ship`, `ford-circles`,
  `function-painter`, `gradient-valley`, `hilbert`, `interference`, `ising`,
  `julia`, `lambda-map`, `magnet-fractal`, `menger-sponge`, `multibrot`,
  `newton`, `newton-cubic`, `nova`, `percolation`, `phoenix`, `rule-110`,
  `the-magnet`, `tricorn`, and `wireworld` all change their colored picture and
  their status line when touched, but not their color-free picture. A player
  who set `NO_COLOR` can touch them and see nothing move.
  The cause is shared, and the measurement says so rather than blaming the
  rooms. Every one of them does change luminance, from 0.000066 for
  `percolation` to 0.250 for `lambda-map`. They are invisible because `to_mono`
  quantizes each half-pixel to lit or unlit, and one bit throws that detail
  away. Widening it is a change to what `NO_COLOR` already ships and is tracked
  as its own work rather than rushed here.
  A second list records seven rooms whose picture does not move under a center
  poke at all: `brusselator`, `cesaro`, `koch-snowflake`, `laplace-clock`,
  `slingshot`, `sylvester`, and `the-lens`. They still answer on the status
  line, which an existing invariant enforces.
  Both lists are shrink-only. The test fails if either grows, if a room outside
  them regresses, or if a listed room starts responding and is not removed.
- Mono audio (0.5-am accessibility, machine path), and a downmix fix it
  uncovered. `NUMINOUS_MONO_AUDIO` puts the same signal on every channel of a
  stereo device, so a listener hearing from one ear loses nothing panned to the
  other, and stereo movement stops for anyone who finds it disorienting. Same
  present-and-not-empty rule as `NO_COLOR` and `NUMINOUS_REDUCED_MOTION`.
  The fix underneath it: the existing mono-device downmix scaled the summed
  frame by `1/sqrt(2)` and clamped the result, so any centered signal above
  about 0.707 flattened against the ceiling. Numinous room beds are
  substantially centered, so that was ordinary material distorting on every
  one-channel device, and the old test asserted the clamped value, recording the
  defect as correct. The downmix now averages: it cannot exceed the louder
  input, so it cannot clip, and a centered frame passes through exactly
  unchanged.
  The trade is stated rather than papered over. Averaging costs up to 3 dB on
  hard-panned uncorrelated material, and a test pins that cost so it cannot
  drift into something louder that clips. On a path a listener chose for
  accessibility, quiet is a better failure than crunchy.
  The whole convention, variable name included, lives in `crates/audio`, which
  is a hardware adapter that deliberately does not depend on `numinous-core`.
  Splitting the name from the behaviour would have put one rule in two crates.
  `LoopPlayer::new_with_mono` lets a caller decide it explicitly. Covered by
  an exhaustive grid over the legal input square proving no clipping is
  possible, plus centered, hard-panned, antiphase, and non-finite cases.
- Photosensitivity budget measurement (0.5-am accessibility, machine path), and
  the finding it produced. `numinous_core::photosensitivity` implements WCAG
  2.3.1, Three Flashes or Below Threshold, rather than approximating it: a
  flash is a *pair of opposing* transitions in relative luminance, so a long
  fade is not a flash; a transition counts only when the change is at least 10
  percent of maximum relative luminance **and** the darker of the two images is
  below 0.80, which is the condition most often dropped; luminance is
  sRGB-linearized, not the Rec. 601 luma used by `to_mono`, which answers a
  different question; and the limit is three flashes in any one-second window,
  judged on the worst window rather than the average, so a half-second strobe
  cannot hide behind quiet neighbours.
  A full-catalog sweep now measures all 354 rooms across a whole phase cycle at
  a declared 240 by 140 reference size. **It found real flashing.** Three rooms
  exceed the budget at that size: `coupled-tent` at 5.00 flashes per second,
  `gauss-map` at 7.00, and `ricker` at 4.00. `coupled-tent` still exceeds it at
  480 by 280, so it is a genuine flash rather than a sampling artifact. At the
  CLI default of 100 by 62, `ikeda`, `hopalong`, and `gumowski-mira` join them,
  because a dense plot saturates a small raster.
  These are recorded in a named, shrink-only exception set in the test itself,
  not silenced. The sweep fails if a room outside that set starts flashing, if
  the set grows, or if a listed room stops violating and is not removed. Each
  is a chaotic map whose point density changes sharply with phase, so fixing
  them changes what they draw, which is a mathematical-truth decision and is
  tracked as open rather than rushed.
  The sweep is 35,400 renders, so it runs in the nightly and release gates
  rather than on every push. Two parts of 2.3.1 are deliberately not
  implemented and are named in the module: the stricter red-flash test, and the
  flashing-area rule. No conformance claim is made, and no human review is
  claimed.
- Reduced motion in the terminal face (0.5-am accessibility, machine path).
  `NUMINOUS_REDUCED_MOTION` holds the picture still: `watch`, `play`, and the
  `tour` gallery stop advancing their phase on their own. Nothing else changes.
  The player still touches the room, still changes rooms, still reads the
  status, because taking away the motion should not take away the agency.
  Held still, `tour` shows each room at its postcard phase, the phase the room
  itself nominates as its best face, rather than freezing it mid-sweep.
  The policy lives in `numinous_core::motion` so the faces cannot disagree
  about what reduced motion means, and `Motion::next_phase` also refuses to let
  a non-finite phase poison the rest of the cycle. The switch reads present and
  not empty, the same rule `NO_COLOR` uses, so a player learns one convention
  rather than one per setting; both now share a single implementation.
  `scripts/reduced-motion.py` locks it in CI, the nightly am-QA suite, and both
  local gates. It runs each live loop twice against a binary it builds itself,
  and requires two things of every probe: that ordinary mode really animates,
  and that reduced mode emits exactly one distinct frame. A gate that only
  checked stillness would pass on a view that had stopped working entirely.
  Verified by deliberately breaking the feature: the gate goes to 0 of 3 and
  exits nonzero, then back to 3 of 3 when restored.
  This is machine evidence for the terminal face only. The App's own motion,
  photosensitivity budgets, mono audio, and any human accessibility session
  remain open and are not claimed.
- The CLI honors `NO_COLOR` (0.5-am accessibility, machine path). Color was
  previously unconditional on a terminal: the only escape was to pipe the
  output, which also gave up live play. Setting `NO_COLOR` to any non-empty
  value now renders through a new color-free path, following the
  no-color.org convention that presence decides, not value, so `NO_COLOR=0`
  turns color off exactly as `NO_COLOR=1` does.
  The renderer behind it, `numinous_core::to_mono`, encodes a raster with the
  four half-block characters instead of truecolor pairs. It keeps `to_ansi`'s
  exact geometry, one output row per two pixel rows and one character per
  column, so a screen laid out for one renders identically under the other and
  nothing reflows. Both halves of every cell stay independent, so vertical
  position inside a cell survives and rooms remain recognizable rather than
  collapsing to a silhouette. It emits no escape sequences at all. The live
  `watch` loop keeps only screen-clear, cursor-home, erase-line, and
  erase-to-end, which are cursor control rather than color, and a plain
  `render --color` under `NO_COLOR` emits no escape bytes whatsoever.
  One function, `numinous_core::to_terminal`, now owns the choice for every
  call site, so a face cannot honor the preference on one screen and forget it
  on the next. Four separate places also appended a hardcoded color reset
  after a frame, which would have put escapes straight back under `NO_COLOR`;
  all four are gone, and they were redundant in color mode too, since a
  colored frame already ends every line with a reset. A regression now asserts
  on the composed screen a player actually receives rather than on the
  renderer in isolation, which is what caught three of the four. This is machine evidence for color independence in the terminal
  face only. The App's color-independent cues, mono audio, and reduced motion
  remain open, and no human accessibility session is claimed.

### Fixed
- Untrusted text echoed back to a player is now escaped against the characters
  that lie about a line, not only the ones that can drive a terminal. The
  previous guard used `char::is_control`, which covers the C0 and C1 control
  codes and nothing else, so the Unicode bidirectional formatting characters
  passed through every diagnostic verbatim: a room id or Studio expression
  carrying U+202E RIGHT-TO-LEFT OVERRIDE could make an error message display
  as something other than what it said. Reproduced on the CLI not-found path,
  the CLI Studio parse path, and in MCP result text, where JSON encoding
  neutralizes control bytes but passes format characters through untouched.
  Seventeen vectors are now covered: the bidi overrides, embeddings, isolates,
  and marks; the zero-width and invisible characters; and U+2028 and U+2029,
  which are separators rather than controls but which enough renderers break
  lines on that untrusted input could otherwise forge an extra line into a
  diagnostic or a transcript. One definition, `numinous_core::display_safe`,
  backs all three faces.
  This also fixes a confusing failure that had nothing to do with security: an
  id pasted with an invisible character in it now reports
  `times-tables\u{200b}` and suggests `times-tables`, where before it reported
  `times-tables` and looked like the tool refusing a room it plainly has.
  Ordinary text, including non-English text, is unchanged.
- A rejected MCP argument name now suggests the argument that was meant, so a
  caller who writes `expression` for `expr`, or `widht` for `width`, is told so
  instead of having to re-read the schema. Unrelated names are still rejected
  without a guess. The matcher behind it moved to `numinous_core::nearest_names`
  and gained two corrections found by extending it beyond room ids: it now
  counts an adjacent transposition as one slip rather than two, which is what
  puts `widht` within reach of `width`, and it requires a fragment of at least
  three characters before containment counts, so short argument names like `id`
  and `t` no longer match any word that happens to spell them.
- Every CLI diagnostic now ends its line exactly once. The guarantee moved to
  the single function that writes them, because messages are built in dozens of
  places and roughly a third of them (the file-write failures behind
  `contact-sheet`, `share`, `gallery`, and the PNG and WAV writers) carried no
  trailing newline and stranded the next shell prompt mid-row.
- An unknown room id no longer answers with the entire catalog. A typo now
  returns the rooms it was probably meant to be, then one pointer to the
  browse surface: `numinous rooms` on the CLI, `list_rooms` over MCP.
  Matching is shared in `numinous-core` (`nearest_room_ids`), so both faces
  agree by construction, and it ranks containment ahead of edit distance, so
  `mandel` reaches Mandelbrot and `game-of-live` reaches Game of Life.
  Unrelated input suggests nothing rather than pointing somewhere wrong, and
  a hidden room id still returns an ordinary miss with no suggestion that
  would confirm it exists. The old reply grew with the catalog: at 354 rooms
  a single mistyped character cost an MCP player a 4,283-byte result, which
  is now 97 bytes. It also contradicted the project's own doctrine that the
  catalog is discovered by playing, not read as a list.
- The rejected id echoed in that message is now escaped and length-bounded in
  the shared path, so neither face can emit terminal control characters into
  a session transcript or inflate the message with a hostile id. The CLI
  already escaped; MCP interpolated the raw value.
- Studio expression failures on `numinous plot` and `numinous sing` now end
  their line. They were the only CLI diagnostics that did not, so a parse
  error left the next shell prompt stranded mid-row. A regression now covers
  every CLI diagnostic path for exactly one trailing newline.
- Removed AI tool attribution from `PLAY.md`, `docs/PLAYING.md`, and the changelog itself to enforce the strict "no AI attribution" house rule.

### Changed
- The root README is a short front door again: install, a ten-panel gallery of
  App-era room plates, three-face overview, and status with links into
  `docs/` for vision, roadmap, study, engineering, and verification. Long
  engineering narratives no longer live in README.

### Added
- Nightly agent-and-machine QA workflow (`.github/workflows/nightly.yml`) re-runs
  agent cohorts, flagship goldens, creator roundtrip, multi-room soak, and the
  Understanding Alpha am-track dual auditors on a schedule.
- CLI creator roundtrip gate (`scripts/creator-roundtrip.py`): save `.num`,
  reopen with `open-studio`, and require byte-identical rewrites for four
  expressions plus the curated recipe list.
- Multi-room soak gate (`scripts/am-soak.py`): twelve stratified rooms render
  and room-bed sonify, non-interactive CLI surfaces, forget preview, under an
  isolated profile.
- Catalog scorecard (`scripts/catalog-scorecard.py`): samples three rooms per
  wing plus flagships across the 354-room catalog, requiring render status and
  describe output. Engineering keep/cut signal for the am-track only.
- Understanding Alpha am-track method dry-run: registration artifact under
  `docs/evidence/understanding-0.4/`, dual automated auditors A/B
  (`scripts/understanding-am-auditor.py`), pipeline driver, and focused
  regressions. Explicitly not a calibrated bank or completed cohort result.
- Additional `assets/screens/` plates for Times Tables, Mandelbrot, Game of
  Life, Galton Board, Buffon's Needle, Lorenz, Double Pendulum, and Lissajous
  (900 by 900 deterministic CLI renders) for the README gallery.
- Agent hallway (Times Tables and Buffon engineered ahas), agent tactile
  (five-flagship hand and sonic consequence), and agent first-contact (35-tool
  inventory, multi-wing play, munch open, journal read, broadcast status) are
  required CI, check, and verify gates. Each emits a machine-readable
  `summary.json` pass/fail record. Focused pure scoring contracts live in
  `scripts/test-agent-cohort.py` so grader regressions fail closed without a
  live MCP spawn. This locks the 0.2 and 0.3 agent-and-machine exits and cold
  first contact into every push; optional human panels are not required for the
  am-track.
- Flagship visual PNG and room-bed audio goldens for Times Tables, Double
  Pendulum, Game of Life, Galton Board, and Buffon Needle are committed under
  `docs/evidence/goldens/` and verified by `scripts/flagship-goldens.py` in CI.
  Exact PNG content hashes bind the plates across OS targets. Room-bed audio
  gates on peak, RMS, and size band; WAV SHA-256 is stored as a host reference
  only because float paths can differ across toolchains. Compact PNG plates are
  retained for review while WAV files stay out of the tree. Times Tables also
  binds phosphor, 8-bit, and vector era plates as distinct identities.
  Intentional product changes update the manifest with `--update`. This is
  machine regression evidence, not human sensory judgment.
- Controller legends now follow the effective `.numinous-bindings.json`
  routing table instead of silently describing only the default layout. One
  immutable Xbox, PlayStation, or generic vocabulary feeds room chrome, full
  and compact help, every game, Show, Journey, Studio, pause, and Watch Agent.
  Remapped and unbound actions are explicit, multiple routes are reported in
  bounded copy, the default North audio chord remains conditional on North
  being unbound, and custom compact layouts retain the two-times small-window
  scale. Keyboard and mouse copy is unchanged; this is deterministic routing
  and render evidence, not representative physical-controller certification.
- The July 2026 dependency migration now has a reproducible adjacent-revision
  performance contract and canonical raw receipt. One bounded Python 3.11
  runner builds the exact before and after commits with locked release
  dependencies, injects an identical default-audio discovery probe, alternates
  three warmups and twenty retained samples, and measures a byte-identical CLI
  render, complete GPU postcard, muted App visible-window startup, and audio
  device discovery on one declared AC-powered Windows machine. CLI and App
  medians remain flat, the GPU path is 1.167x, and audio discovery adds 7.117
  ms; all pass declared relative plus absolute guards. Eighteen focused
  regressions and cross-platform CI verification require exact schemas, pinned
  environment and output identities, and well-formed binary digests, then
  recompute summaries, thresholds, verdicts, and the exact runner SHA256. The
  evidence is a historical one-machine comparison, not a current-main,
  cross-platform, end-to-end App readiness, first-paint, callback-latency, or
  sensory claim.
- The release SBOM now inventories every packaged executable, not only the
  source dependency graph. Bounded 64-bit PE, ELF, and Mach-O parsers bind all
  twelve binary hashes, formats, target architectures, and unique direct
  header-declared native imports into the SPDX document and its namespace.
  Verification requires the exact three-binary payload on all four targets and
  rejects extra manifested payload, malformed headers, ambiguous address maps,
  architecture drift, release identity drift, and incomplete inventories.
  The release audit also rejects every file outside the exact binary and
  optional soundtrack allowlist. Each archive is hashed and parsed from one
  bounded immutable snapshot, with its filename, root, version, commit, and all
  admitted directories bound to the expected release identity. Portable path,
  file type, and hierarchy checks prevent platform-dependent extraction
  aliases. Fifteen release-package, sixteen SBOM, and ten workflow regressions
  cover the boundary, and the generator passes against the real four-target PR
  124 release set. Native
  runtime versions, transitive system dependencies, static reachability,
  soundtrack content, platform signing, and physical execution remain separate
  evidence.
- The closed release audit now generates and exactly re-verifies one
  deterministic SPDX 2.3 document from `Cargo.lock` and the complete locked
  all-feature Cargo resolve graph. It records workspace containment, dependency
  relationships, declared licenses, package URLs, and registry checksums, with
  identity bound to the release version, source commit, and lockfile digest. A
  separate keyless SBOM attestation binds that document to every audited archive
  before publication, and releases retain both the SBOM and its signed JSONL
  bundle. Fourteen SBOM and nine workflow regressions cover graph and lock drift,
  bounded inputs, exclusive generation, exact verification, immutable action
  pins, least privilege, archive-only subjects, and publication ordering. The
  dependency license fields report declarations rather than legal conclusions.
- Tagged release publication now requires one GitHub keyless SLSA
  build-provenance attestation whose subject set covers every archive admitted
  by the closed release-set audit. The
  official provenance action is pinned to an immutable v4.1.1 commit in a
  tag-only job with only contents-read, OIDC, and attestation-write authority.
  Publication depends on both audit and attestation, and each release carries
  the signed build-provenance JSONL bundle. Focused workflow regressions enforce
  the action identity, permission and subject scope, tag boundary, bundle retention, and
  publication order. No historic release, platform signature, notarization, or
  clean-machine evidence is implied.
- A cross-platform physical input session runner now binds each observed App
  session to a checksum-verified release archive and byte-matching installed
  App, CLI, and MCP binaries. It automatically exercises installed CLI render
  and MCP discovery, inventory, and play before guiding explicit keyboard,
  mouse/pointer, controller, disconnect, audio, game, pause, clean-exit, and restart
  observations against one isolated profile. Content-addressed receipts are
  written only under ignored `logs/`, retain an explicit manual-evidence
  limitation, and fail closed on missing, reordered, malformed, or inconsistent
  claims. The content identifier detects changes that were not reidentified;
  it is explicitly not a signature or external custody proof. Matrix validation
  requires passed unique receipts for one release version and commit across all
  four release targets, with one consistent legend profile per model and at
  least three distinct models spanning Xbox, PlayStation, and generic paths.
  Fifteen focused contract regressions run locally, in the pre-commit hook, and
  across Windows, Linux, and macOS CI. No physical receipt has been recorded by
  automation. Binary release archives carry the runner, its two verification
  dependencies, and `VERIFY.md`, so the procedure does not require a source
  checkout. Archive and installed executable bytes are pinned in private
  snapshots before verification and execution, so path replacement cannot
  change the release under observation.
- Every Windows, Linux, macOS Intel, and macOS Apple silicon release package now
  passes one shared installed-binary engagement contract. The disposable install
  must render Times Tables through the CLI, then its MCP binary must complete
  modern discovery, return the exact unique 35-tool inventory, and produce one
  validated structured `play_room` response from an isolated temporary profile.
  Bounded time, output, framing, semantic render, and state-path regressions fail
  closed locally, in the pre-commit hook, and in CI.

### Changed
- Runtime and release validation now pass 3,213 all-target Rust tests plus one
  ignored screenshot diagnostic, with 93.56 percent region coverage and 93.57
  percent line coverage under the documented exclusions.
- The MCP stdio face now implements the final stateless 2026-07-28 protocol
  while retaining 2025-11-25 and 2025-06-18 initialization compatibility.
  Modern requests carry version and client capabilities independently;
  optional client information is validated when present but is never an
  authority boundary.
  `server/discover` reports identity, capabilities, guidance, supported
  versions, and public cache hints; successful results carry `resultType` and
  server identity; `tools/list` is deterministic, publicly cacheable, and
  explicitly JSON Schema 2020-12. Unsupported versions return the specified
  structured error, invalid cursors fail clearly, and removed modern methods
  are not exposed.
- Modern clients that advertise form elicitation can now run `predict` as a
  multi round-trip interaction. The server poses the hidden readout, requests a
  committed guess and optional rate, then grades the retry. The base empty
  elicitation capability and the explicit form capability are both supported.
  Decline and cancel record nothing even if direct guess arguments are also
  present, while clients without elicitation keep the established two-call
  fallback. Broadcast consent is owned by the concrete stdio connection that
  presented the pairing capability. Changing optional caller metadata cannot
  transfer ownership. The bounded fresh-build MCP helper and Understanding
  Alpha collector now exercise the 2026-07-28 path.
- Independent pre-collection review now blocks the first Understanding Alpha
  runner from qualifying use. The protocol and roadmap explicitly require a
  concealed committed bank, stateful delivery, executable condition fidelity,
  mediated MCP evidence, calibrated non-ceiling probes, and fresh review before
  any response can count. No qualifying data has been collected.
- The replacement Understanding Alpha collector now makes qualifying evidence
  stateful and receipt-derived. It exposes one current stimulus, mediates fixed
  calls through isolated MCP processes, validates exact public result
  projections, stages both sessions until pair aggregation, removes provisional
  responses on withdrawal or interruption, and settles complete pairs in frozen
  order through a recoverable atomic ledger and terminal-anchor transaction.
  Request-bound participant stops, serialized recovery, tail-truncation
  detection, allocation-bound calibration audits, per-model calibration
  ceilings, and independent intervention-relevance review now fail closed.
  Calibration deliveries are sealed before exposure and bound to one response,
  model-family backend revisions are frozen into allocation, first-arm
  completion retains a usable pre-aggregation withdrawal credential, and dead
  calibration or pair-publication transitions recover without duplicating
  evidence. Protocol v5 gives both arms exactly one participant response per
  room, accepts participant stop and pair-lifetime withdrawal only through the
  response channel, and binds calibration plus collection to one clean
  committed runtime-source tree. Every new calibration delivery and collection
  start requires a unique independently recorded pre-exposure receipt whose
  exact commitment is sealed into the evidence. Qualifying MCP builds use a
  fresh explicit Cargo target, bounded environment inheritance, the exact
  JSON-reported executable, and a private copy whose build receipt binds source,
  toolchain, target, and binary. Participant stop erases Formula constructions
  from both response and derived tool fields while retaining only an explicit
  erasure marker. The clean-source boundary also rejects untracked worktree
  files, ignored files, nonordinary Git index flags, redirected repository
  environments, indirect filesystem paths, and any runtime byte that differs
  from the committed blob. A complete real-session test
  proves all 20 public tool calls use the production fresh-process-per-call
  topology. Runtime-null room goals remain valid, interruption scoring is
  hypothesis-adverse with a declared ceiling, and CI runs the Python study
  boundary on all three operating systems.
  External preregistration, calibration, fresh review, final artifact
  registration, and allocation commitment still block qualifying collection.

### Fixed
- CLI and MCP Crack the Code now share one core 2 through 8 digit contract.
  The CLI rejects an unsupported length before unlock checks or secret
  allocation, while MCP declares the same schema bounds and rejects oversized
  integers without recording progress. MCP Munch Arcade replay is likewise
  capped at the App's shared 4,096 action budget before either replay pass.
- The native audio boundary now rejects output devices that report sample rates
  above 384 kHz before a device-scaled sound render can allocate from that
  value. Zero rates and channels remain rejected, and focused boundary tests
  cover the largest accepted rate and the first rejected rate.
- Release archive verification now rejects more than 256 entries, any regular
  member larger than 256 MiB, or more than 512 MiB of expanded payload before
  retaining the rejected member. Classic ZIP central-directory metadata is
  parsed under a 16 MiB budget before the standard reader is constructed;
  forged counts, multi-disk archives, and ZIP64 are rejected. The tar path
  accepts only the canonical ustar directory and regular-file subset, so PAX
  and GNU extension bodies cannot expand invisibly. Both paths verify declared
  and actual sizes and have direct adversarial regressions. The canonical
  42-track soundtrack remains inside the budget.
- The App launch menu now gives mouse players the same nine destinations as
  keyboard and controller players, with shared layout-derived hit targets and
  visible hover selection at default and compact sizes. Letter commands work
  with Shift and Caps Lock in rooms, grid games, Nim, and Watch Agent.
  Controller remapping now follows semantic actions instead of assuming South
  is always the held primary button: remapped presses release correctly,
  multiple primary bindings produce one balanced down/up lifecycle, and an
  explicit North mapping replaces its default audio chord. The binding parser
  now accepts the complete direct audio-action set. The APNG export regression
  also owns a per-process temporary directory so concurrent local gates cannot
  invalidate each other's collision check.
- Development MCP builds now use a distinct unbound receipt schema instead of
  presenting incomplete provenance under the qualifying evidence schema.
- The pre-commit study gate now runs when the source-integrity verifier itself
  changes, closing a gap in deterministic regression enforcement.
- The real backpressured-socket deadline regression now sends complete bounded
  public frames through the deadline path until the unread loopback peer applies
  backpressure. This closes macOS and Linux false failures caused by prefill
  bytes moving between kernel buffers, without changing the production deadline
  or consent cleanup behavior.
- Understanding Alpha analysis now balances each model family's ten primary
  pairs at five condition starts per arm and two first-room starts per flagship,
  with declared reserve-path imbalance bounds. The inadmissible first runner and
  its replacement boundary now use atomic
  no-replace publication, strict bounded event fields, case-insensitive host
  replacement, obvious identity and credential rejection, exact rational numeric
  answers, one repair per session, conservative post-exposure interruption
  scoring, complete delayed within-context aggregation, and a separate
  publication audit instead of a fabricated completeness criterion.

## [0.2.0-alpha.4] - 2026-07-27

### Fixed
- Soundtrack retention now uses a stable checksum derived only from the closed
  manifest's licensed radio files. Binary release metadata can change without
  forcing another 267 MB soundtrack download. Package tests prove equal content
  identity across different release versions, both installers recompute the
  identity from a fully verified installed manifest, and the four-platform
  repeat-install smoke points at nonexistent soundtrack archives to prove the
  large download is skipped.

## [0.2.0-alpha.3] - 2026-07-27

### Fixed
- The Windows installer now unwraps GitHub's release-array response before it
  chooses the first published tag. Release discovery therefore remains correct
  when more than one prerelease exists. The installer self-test covers multiple
  releases, a leading draft, and newest-published selection.

## [0.2.0-alpha.2] - 2026-07-27

### Fixed
- `numinous update` now preserves the installation's existing PATH choice. The
  update helper refreshes only the managed root, so an install created with
  `--no-modify-path` or `-NoModifyPath` stays out of PATH while an ordinary
  install keeps its existing entry.

## [0.2.0-alpha.1] - 2026-07-27

### Changed
- The immediate roadmap now puts iterative prerelease play and clean-machine
  portability before freezing the 0.4 study. A formative cold MCP session
  reached meaningful self-directed comparison across Murmuration and The
  Loneliness Equation, then lost Strange Loop interaction to recoverable
  argument errors and a host circuit breaker. The summary is explicitly not a
  formal result or a consciousness claim.
- `VERIFY.md` now reports the current 35-tool MCP inventory, completed 0.2 and
  0.3 machine exits, and the ordered 0.4 study and journal evidence path.
- The canonical docs now name 0.4 Understanding Alpha as the active milestone,
  correct the MCP inventory and negotiated protocol status, and publish the
  predeclared 20-pair agent study contract. The contract uses an active control,
  corrective feedback, held-out transfer, frozen pass criteria, bounded data,
  and a separate returning-journal sovereignty acceptance. No qualifying study
  result is claimed. The journal acceptance now records its implemented
  correction, export, return-session, and erasure evidence without claiming
  human memory or consciousness.

### Added
- Deterministic GitHub prerelease packaging for Windows x64, Linux x64, macOS
  Intel, and macOS Apple silicon, with one separately versioned soundtrack
  archive. Every archive has an external SHA-256 sidecar, a closed per-file
  manifest, and release metadata. The release workflow builds all four binary
  payloads, installs each into a disposable managed root, repeats the update,
  audits the combined artifact set, and publishes tags as GitHub releases.
- Release-first installers no longer require Rust or local compiler packages.
  They retain an unchanged verified soundtrack, preserve all play history,
  keep the hardened source-build path behind explicit `--source` or `-Source`,
  and expose `numinous update`. The CLI stages its embedded platform installer
  under a private random name, hands off the managed root, and waits for the
  running process to exit before replacement. A full local Windows package
  install and repeat update verified all three binaries and all 42 tracks.
- Experience journal v2 completes the 0.4 machine sovereignty contract. Stable
  entry ids, separate event and record times, declared source provenance, and
  append-only `supersedes` corrections preserve the original account.
  `read_journal` returns bounded pages with current status, `export_journal`
  returns a versioned paginated structure without creating a host file, and
  confirmed erasure removes and inventories the journal plus owned transaction
  sidecars. Prototype rows migrate as `legacy-import`; core, handler, and real
  two-process stdio regressions cover reconnect, correct, flagship reuse,
  export, empty reread, and zero managed residue.
- A dependency-free frozen runner and 20-probe bank for 0.4 Understanding
  Alpha. It derives the complete balanced 24-pair allocation from the declared
  seed, emits oracle-free public study packets, redacts forbidden host data,
  enforces equal call budgets and identical Reveal payloads, handles ordered
  reserves and one schema repair, computes the predeclared stratified paired
  percentile bootstrap, and refuses to report incomplete cohorts. Fifteen
  focused regressions run in CI and the release gate. No qualifying response or
  study result is claimed.
- Formula Jam discovery is shared across App, CLI, and MCP: curated recipe bank
  in core; MCP `plot_expression` supports manual expr, `recipe`, `seed`,
  `auto_step`, and `list_recipes` with structured discovery results; CLI `plot`
  gains `--recipe`, `--seed`, `--auto-step`, and `--list-recipes`.
- ROADMAP 0.3 records a release-profile five-flagship perf re-check: all ambient
  and input-to-room-raster p95 under 33 ms on the reference Windows machine.
- Bloch Sphere joins Shape & Space as room 354 (`bloch-sphere`): pure qubit
  states on S^2, poles |0>/|1>, equator goal (equal superposition), Born P0
  status, phase precession, three deep cuts, citation. Compact-map cousin of
  the Riemann sphere. Catalog size is now 354 across App, CLI, MCP, and docs.
- Riemann Sphere draws stereographic teaching rays (north pole through the
  lift to the plane image), the classic university projection diagram.
- PLAYING power-console examples name `room bloch-sphere` and
  `room riemann-sphere` for projector-style jumps.
- App power-user console on ` or ~: load any catalog room by id, title, or
  index; list matches; set phase, variation, speed, era, and volume; mute;
  reset; jump to Studio or The Show. Esc or the same key closes. Documented in
  PLAYING and the help menu. Aimed at hackery power users, not first contact.
- Riemann Sphere joins Shape & Space as room 353 (`riemann-sphere`). Complex
  plane plus infinity as one compact surface: stereographic lift of hand-placed
  z onto the unit sphere, ambient phase walks |z| toward the north pole,
  ZERO/UNIT/INF status tags, goal to send the bead to infinity, three deep
  cuts on the shared LV 5/12/24 road, and a further-reading citation. Catalog
  size is now 353 across App, CLI, MCP, README, ROADMAP, and ROOMS.
- `scripts/agent-tactile.py` runs a five-flagship 0.3 tactile MCP cohort
  (Times Tables, Double Pendulum, Life, Galton, Formula Jam) and writes notes
  under `.agent/tester-cohort/round-09-tactile-0.3/`. The gate now requires
  canonical structured visuals, internally consistent bounded render deltas,
  strict first-contact invites, room-specific mathematical sonic invariants,
  and revision plus checker identity in its evidence.

### Fixed
- MCP first-contact guidance now states the exclusive phase bound as
  `0 <= t < 1`, explains that the endpoint loops to 0, gives a copyable gesture
  array in both the schema and wrong-type error, and recommends compact catalog
  presentation for the first 354-room listing. Runtime tests reproduce the two
  errors that ended the formative Strange Loop session.
- Re-running the Windows installer no longer reapplies an already-correct
  protected install-root ACL, which required a security privilege unavailable
  to an ordinary player account. Installer self-test now exercises the
  idempotent protection path.
- The real-session MCP viewer test barrier tolerates loaded Windows CI while
  retaining a strict 15-second failure bound.
- MCP initialization no longer echoes the breaking `2026-07-28` release
  candidate from the legacy 2025 handshake. The server negotiates current
  `2025-11-25`, retains `2025-06-18` as its compatibility default, and treats
  the future identifier as unsupported until the new wire shape is implemented.
- Security and correctness maintenance closes four Low findings and adjacent
  reproduced defects. Watch Agent `reveal_room` output is independent of the
  private Journey. Broadcast handshakes and public writes use total deadlines.
  Extreme finite Studio expressions cannot pass non-finite notes or samples to
  the native callback. Journal growth and erase errors, oversized controller
  bindings, and MCP QA state isolation now fail closed. The complete Windows
  gate passes 3,210 tests plus one ignored screenshot diagnostic, 95.29 percent
  line coverage, and 95.14 percent region coverage.
- Windows rustup bootstrap downloads into a private, unpredictable directory
  under the protected install root, and in-memory installer failures return a
  nonzero status. Share bundles use 128-bit operating-system randomness and
  exclusive member creation; gallery regeneration replaces ordinary files by
  name without following prepared links or mutating hard-linked peers.
- Galton Board post-drop status leads with `DROP` and the last landing before
  probability and mean metrics, so the hand consequence is plain before
  telemetry. Full runs use compact `DROP FULL` to stay inside the App footer.
- Double Pendulum pinned status names `RELEASE` as the next step.
- Game of Life first-contact status invites the hand (`CLICK:GLIDER`) instead of
  only naming soup inventory (`GLIDERS 0`). Compact opening matches. Agent
  tactile round-09 probes Life at t=0 so the opening invite is the bar.
- Galton Board first-contact status leads with `CLICK:DROP 64` and names
  pick-coin plus move-bet, instead of inventory-first copy.
- ROADMAP 0.3 notes machine evidence for Times Tables, Life, and Galton
  first-contact invites (agent-tactile round-09, agent-hallway PASS).
- Times Tables dial status leads with `DRAG:DIAL` until the four-lobe goal is
  FOUND, so first contact invites the hand rather than ambient K alone.
- MCP Times Tables open no longer auto-primes the place wager from ambient
  closed K=2, so status keeps `DRAG:DIAL` instead of `WHERE?` before any hand.
- Double Pendulum ambient status leads with `CLICK:RE-DROP` before the twins
  gap readout, matching the flagship first-contact invite pattern.
- `scripts/agent-tactile.py` gates all five 0.3 flagships on hand sonic change
  and mathematical congruence: the Times Tables ratio follows `K / (K - 1)`,
  the symmetric pendulum fling yields twin pitches, Life pitch-row amplitudes
  reconstruct its birth count, Galton encodes its landing as a 3:2 interval,
  and Formula Jam doubles phase ordering without changing the sampled pitch set.
- Riemann Sphere INF goal is earnable by dragging to the drawn plane rim
  (`INF_R` inside the plane window), not only by ambient phase growth.

### Changed
- Product policy: 0.2 Flagship Proof exits on the agent-and-machine bar (App
  and MCP engineered ahas, agent hallway cohort, green CI). Human stranger
  hallway, a11y panels, and musician sessions are deferred to 0.8 / 1.0 and
  must not stall pre-0.2 work. ROADMAP critical path, README, VERIFY,
  PEDAGOGY, QUALITY, and the docs index agree.

### Added
- MCP initialize instructions teach play_room-first discovery and the Times
  Tables / Buffon place_wager and number_wager aha path, and warn that
  describe_room / reveal_room can spoil generation-before-reveal. PLAYING.md
  documents the same agent contract.
- Hallway F9 notes capture flagship aha state on Times Tables and Buffon
  ordinary visits: beat label, footer status, earn path, reveal and summon
  flags, and aha-plate overlay. Notes also add engineered-aha facilitator
  prompts (wager discovery, morph summon, confirm hand play, furthest beat,
  consolidation without narration). The Show visits omit aha state so Show
  sweeps are not mistaken for ordinary-visit progress. Core exposes stable
  `beat_label` / `earn_label` on both aha modules for diagnostics. App tests
  cover both rooms' wire path.
- MCP `play_room` optional `place_wager` (Times Tables), `number_wager`
  (Buffon), and `aha_summon` walk the engineered aha without App session
  state. `structuredContent.engineeredAha` reports beat, earn, status, and
  allowReveal; generation args withhold reveal until summon consolidates.
  Watch Agent admits the new keys without changing native room bodies.
  `scripts/agent-hallway.py` runs a five-persona MCP cohort note pack under
  `.agent/tester-cohort/round-07-flagship-aha/` (agent evidence, not human
  stranger hallway). INTERFACES documents the MCP aha contract.

### Fixed
- Flagship aha Confirm and Consolidated footers name the next E action
  (`PRESS E` after morph, `E:WHY` after consolidation) so the dual-plate and
  circle stages are not a silent dead end before the punchline.
- Times Tables Prime footer invites a place guess (`WHERE? 1=M 2=N 3=C`)
  instead of only naming the heart, so the generation act is readable without
  narration.
- MCP K5 four-lobe earn without place_wager keeps the dial status line, so
  agents do not see PRESS E when goalMet already unlocks reveal.

### Changed
- Docs: ROADMAP, ENGINEERING, README, docs index, NORTH_STAR, and PEDAGOGY name
  the same critical path: 0.2 is blocked on stranger hallway for Times Tables
  and Buffon engineered ahas; soft-thin densify, bulk rooms, and Phase B glow
  are background; supply chain is current (empty deny/audit ignores, weekly
  Dependabot, pinned CI actions). ROADMAP adds a **Critical path right now**
  table and a reviewed 2026-07-24 stand.
- Supply-chain refresh: `cargo update` for current patch and minor lockfile
  bumps (including wayland-scanner / quick-xml 0.41), drop the temporary
  RUSTSEC-2026-0194/0195 ignores from deny and audit now that quick-xml is
  current, pin CI `actions/checkout` to v7.0.1 and `taiki-e/install-action` to
  v2.85.0. Toolchain pins stay on Rust 1.97.1 / MSRV 1.88.0.

### Fixed
- App Windows CI flake: crash-log writer lock test now handshakes before the
  blocking acquire and allows the full lock-retry budget to resume, so loaded
  runners no longer time out while waiting for the shared erasure lock.

### Added
- The Scariest Chart joins Waves & Sound as room 352 (`smith-chart`). Philip H.
  Smith's impedance chart: constant-R and constant-X families in the unit disk
  of the reflection coefficient, load placement by hand, phase as electrical
  length on a constant-|Gamma| orbit (one lap = lambda/2), goal to land on the
  unit-resistance ring, MATCHED/CANCEL-X status, three deep cuts on the shared
  LV 5/12/24 road, and a further-reading citation. Catalog size is now 352
  across App, CLI, MCP, README, ROADMAP, and ROOMS.

### Fixed
- Smith chart deep cuts trimmed to three so every cut unlocks on the shared
  Journey road (`CUT_LEVELS`); five cuts had broken
  `every_catalog_deep_cut_has_an_attainable_level`. Ambient status now tags
  CANCEL-X / MATCHED when the orbit lands on unit resistance or the center,
  instead of only advertising DRAG:LOAD.
- Times Tables five-beat engineered aha on the ordinary App visit (Exceptional
  Path Phase A, machine path). Core pure state in `times_tables_aha`: place
  wager (Mandelbrot / Nephroid / Circle), four-lobe earn, morph progress, dual
  plate for morph and hand confirm, reveal gated until consolidate. App: prime
  after hand-held K=2, keys 1-3 or bottom-band click, E summons morph then
  confirm then punchline text; The Show does not auto-earn. Focused core and
  App tests cover the beat machine.
- Buffon's Needle five-beat engineered aha (second generation-before-reveal
  room, machine path). Core pure state in `buffon_aha`: number wager on
  1.5..4.5 graded against pi, eight-throw alternate earn, circle morph overlay,
  reveal gated until consolidate. App: prime after first throw, bottom number
  line or keys 1-4, E summons growing circle then confirm then punchline; The
  Show does not auto-earn. Focused core and App tests cover the beat machine.

### Fixed
- Catalog plate bug-hunt (cycle 168): Log Spiral t=0 was phase-thin under the
  80-ink bar; unfurl floor and early-arm stroke fix it. Dead domain on Coffee
  Cup (hand sun no longer re-adds ambient phase), Degree-720 (hand x sweeps
  the full double cover), The Stretch (home galaxy at plate center; hand y
  steers H0), and Catenary (sag maps per-chain so dial a is visible). Full-
  catalog scan: 0 phase-thin, 0 dead domain, 0 dead dial.
- Arcade selection no longer hides the number under the Muncher. The App draws
  the digit first, then a selection frame and open ring; CLI shows the yellow
  digits while you stand on them; MCP board text keeps the value with an `@`
  mark. You can read what you are about to eat.

### Changed
- App: Enter starts The Show (the room tour), same as B, including from the
  open menu. The front-door start no longer needs a letter key.
- Docs: NORTH_STAR, PEDAGOGY, and ROADMAP mark Phase A App vertical slices Built
  on the machine path for Times Tables and Buffon; stranger hallway remains open.

### Changed
- Live motion pack (cycles 164 to 167): static graph rooms now perform.
  Cardioid and Cycloid roll a generating circle with a pen; Astroid, Nephroid,
  and Deltoid draw with a traveling bead; Log Spiral, Cochleoid, Fermat Spiral,
  and Archimedean unfurl; Standing Wave breathes with real cos(omega t);
  Sawtooth and Triangle scroll; Poisson runs its staircase; Limacon, Bifolium,
  Witch of Agnesi, Cissoid, Kappa, Lemniscate, Rose, Epitrochoid, Hypotrochoid,
  Strophoid, Piriform, Hippopede, Trochoid, Conchoid, Butterfly Curve, Cassini,
  and Folium draw with pens on a soft ghost path. Ambient phase is a show, not
  a frozen plot. Hand still tunes the dial; y or phase scrubs the pen where
  natural.
- Docs: RESEARCH, PLAYFUL, NORTH_STAR, QUALITY, ROOMS, README, and docs index
  state the six-question plate filter plus contact-language and MCP teammate
  posture; README and ROOMS cite live motion through cycle 167.

### Fixed
- Catalog soft-thin pack: wire curves and number plots fill large plates with
  floors, double strokes, denser samples, and filled lobes. Covers Cardioid,
  Astroid, Nephroid, Bifolium, Poisson, Cochleoid, Limacon, Sawtooth, Log
  Spiral, Cartesian Oval, Tautochrone, Witch of Agnesi, Strophoid, Fresnel,
  Partition, Cycloid, Standing Wave, Cissoid, Piriform, Kappa, Tinkerbell,
  Blancmange, Twin Primes, Continued Fractions, Collatz Tree, and Hopf
  Fibration. Dead dials and phase-thin stay at zero.

### Fixed
- Catalog exceptional pass: kill self-similar dead dials where scale cancelled
  into auto-fit (Clothoid, Folium, Pseudosphere, Catenary, Tractrix, Kampyle)
  or phase only re-parametrized a closed curve (Viviani, Trefoil, Figure-Eight,
  Hopf Link). Rabi detune is one-sided so left and right no longer paint the
  same |delta|. Message That Heals folds noise into the channel seed, guarantees
  a wound past the soft cliff, and draws a p meter. Zeta Walk climbs on x or y.
  Soft density: Lissajous-3d, triangle wave, heat kernel fill, superellipse.

### Fixed
- Catalog density pack: zero phase-thin and zero large-thin on the full room
  list. Erdos-Renyi, Cassini, Watt, Stretch, Coriolis, Kuramoto, Semicubical,
  Trefoil, Three-Scroll, Gerono, Zeta Walk, Torus Knot, Strange Loop, and
  Tinkerbell gain floors, double strokes, denser samples, and fat nodes.
  Pickover was freckle-thin because c and d sat in a collapsed basin; it now
  stays in the classic positive gallery with a filled swirl.

### Fixed
- Catalog polish: thin curve and number rooms now fill the plate at every phase
  (thicker strokes, higher t=0 floors, fat cells). Covers Audioactive, Perfect
  Numbers, Lemniscate, Cochleoid, Bifolium, Deltoid, Limacon, Fresnel, Torus
  Knot, Sieve, Paperfold, Lucky Numbers, Calkin-Wilf, Stern-Brocot, The Lens,
  and Tautochrone.

### Fixed
- Catalog quality pass: Percolation RNG was capped near 0.5 so high-p frames
  looked identical (dead dial); now opens 0..1 and meters p. Landauer is a fat
  register with heat bar (no hand reticle). Hopalong, Lozi, Clifford, Menagerie,
  Pickover stay in dense attractor basins across phase. Kaplan-Yorke, Wireworld,
  Ulam Spiral, and Degree-720 fill large windows instead of freckles or a speck.

### Fixed
- Room bug-hunt: Murmuration is a real flock (heading streaks, more birds), not
  forty freckles or a blank plate. Tinkerbell and Bedhead stay in their
  attractor basins so they no longer collapse to a blank/line frame. Message
  That Heals draws fat Hamming chips and wires. Collatz Tree draws branch edges.

### Fixed
- Playtest pass on broken interaction: jittery mouse moves no longer wipe
  CLICK plants (collapse to one plant at release instead of stripping the
  gesture or leaving a move trail). Upside-Down Ruler draws a readable digit
  tower with floor ticks and a clear +1 carry. Soft Proof and Hopf Link respond
  with real domain motion under drag (no self-similar dead dials).

### Changed
- Art-first interaction: no pointer reticle or drag trail painted over rooms;
  controller hand is a single soft pixel. Sticky dial-room hand crosses (`o`)
  are gone. Releasing a drag clears the gesture so rooms resume ambient motion
  instead of freezing under a leftover hand mark. Pure clicks still plant.

### Added
- Optional concept explainers for rooms: App E / ? (and controller SELECT)
  opens EXPLAIN with THE CONCEPT when known, then the reveal. Flagship rooms
  including Coffee Cup, Times Tables, Mandelbrot, Life, Lorenz, and others
  ship concepts; games keep the same door on CLI `?`. MCP `reveal_room` and
  CLI describe carry concept when present.

### Fixed
- Coffee Cup no longer freezes after a swing or leaves a hand trail of `+`
  marks over the rays. While held, the sun pins to the hand; after release it
  keeps walking from that angle so the cardioid stays alive.

### Changed
- Pointer chrome is quieter: the live reticle is small and only appears while
  the hand is held; completed gestures no longer leave a crosshair or stroke
  trail over the room. Gamepad cursor matches. Default room phase rate is a
  little faster so quiet visits still feel alive.

### Added
- Panel depth pack (cycle 152): App key K writes a share pack (postcard + loop +
  README folder, CLI `share` parity) with a dedicated save-gate cooldown;
  wrong-number Munch bites add a soft buzz and screen shake on top of the
  crunch; The Show phase rate answers visualizer motion when the mix is driving.
- Mega pack (cycle 151): spectrum levers drive room motion and soft beat pokes
  when the visualizer is on output-mix or loopback (bass pumps a visualizer
  time scale, treble/onset nudge phase, beat hits plant a soft hand point);
  Share bundle packaging (`numinous share`) writes postcard.png, loop.png,
  sidecars, and README.share.txt into one folder; Munch boards prefer a
  playable target density (about 3 to two-thirds of cells) without changing
  score rules; adaptive Xbox/PlayStation/generic face glyphs on every window
  game HUD (Munch, Arcade, Nim, Gauntlet, Quiz) plus a pad-name cert matrix.
- Mega pack (cycle 150): mixed-output capture ring on `LoopPlayer` for the
  visualizer; optional OS loopback input when a Stereo Mix / virtual cable /
  BlackHole style device is present; App key O cycles room bed, output mix, and
  loopback sources; spectrum levers helper for future room-parameter drive;
  Share sidecar notes beside postcard and loop exports; earlier aliens base
  ramp; adaptive face glyphs on Studio, Journey, pause, and quiz result chrome.
- Visualizer path (cycle 149): room-bed spectrum bands on MCP `listen_room`
  ambient beds; pure `draw_spectrum_bars` and App spectrum meter under the audio
  badge, driven by the current motif arrangement (offline Winamp path; OS
  loopback remains open).
- Panel depth pack (cycle 148): citations unlock with the first deep cut on CLI
  describe and MCP describe/reveal; catalog citation table expanded across wings;
  pure `spectrum` band-energy substrate for the music visualizer path; adaptive
  Xbox/PlayStation/generic controller face glyphs; phosphor soft bloom; aliens
  base ramp so denser seeds leave decimal earlier.
- Panel pack (cycle 147): soft play/win spark caps (anti-grind without scolding);
  further-reading citations for every catalog room via `Room::citation` and
  MCP `reveal_room.citation`; The Show room-to-room RGBA crossfade; 8-bit ordered
  dither and vector soft bloom; arcade beat juice (caught/clear/over ticks);
  MCP initialize negotiates `2025-06-18`, `2025-11-25`, and names `2026-07-28`
  for dual-stack hosts while tools remain on the current stdio surface.
- Window game juice: short chiptune `game_tick` and `game_buzz` one-shots for
  quiz answers, Nim moves, and Munch grades; a camera shake on bad Munch grades
  that decays over 14 frames. Bite flash and crunch remain for cell toggles.

### Fixed
- Watch Agent now truly owns live App audio for the paired session. Opening the
  viewer publishes silence under an explicit Watch Agent program, each retained
  public sequence publishes its reconstructed sound once at the shared 16 kHz
  source rate, scrubbing changes the owned source once, radio wall-clock resync
  cannot steal the stream, and close restores the room score or rejoins radio.
  Public Munch, Arcade, Quiz, and Gauntlet selections now have deterministic
  SoundSpecs (Nim stays silent). SessionAudio sequence ownership is wired into
  the App binary. Unit tests cover game sound identity and ownership.
- Watch Agent public Munch, Arcade, Quiz, and Gauntlet native replay now fails
  closed like Nim: argument key whitelists, exact structured-result attestation,
  unknown arcade actions rejected, public quiz limited to journey-independent
  choice counts (2 through 4), and Munch open state defaults to the MCP full
  deck round. Unit tests cover forged and malformed cases. Real MCP subprocess
  acceptances reconstruct public Munch, Arcade, Quiz, and Gauntlet openings with
  exact board-body pixels, private tool silence, and close-time erasure.

### Added
- **Configurable inputs and controller mappings**: supported standard gamepad
  buttons can be remapped through `.numinous-bindings.json` in the player's
  home directory. The App embeds the SDL-derived Game Controller DB as a
  fallback mapping source. Representative physical-controller and multi-OS
  certification remain separate evidence gates.
- Source provenance and math review checklists to the Times Tables, Game of Life, Galton Board, and Double Pendulum flagships to anchor 0.4 Understanding Alpha learning claims.
- An opt-in, player-owned MCP experience journal (`Journal` / `JournalEntry`) tracking room encounters, creations, and connections over time. Fully backed by new `read_journal`, `record_journal`, and `erase_journal` tools to enable continuous MCP return sessions under user control.
- The local MCP session viewer now has a hardened shared transport foundation,
  a connected MCP producer, and a native App Watch Agent surface.
  The new `numinous-broadcast` crate provides one-use 128-bit loopback pairing,
  wall-clock plus monotonic expiry, constant-time capability verification,
  strict bounded newline-delimited JSON, replay-semantic compatibility
  fingerprints, atomic consent epochs and public sequences, ordered pause,
  resume, and stop barriers, and a fixed drop-oldest event queue with exact gap
  reporting. Unwritten leases restore without exceeding count or byte limits;
  partial destination failures terminate and clear the session instead of
  retrying a corrupt frame. The crate also owns a strict typed public-tool event
  and one shared compatibility identity over current room, simulation, game,
  source, and asset semantics. Sixty-five focused tests cover hostile framing,
  schema strictness, concurrency, revocation, partial writes, capacity, gap
  ordering, semantic inputs, and monotonic expiry. Independent correctness and
  security reviews of the foundation pass. MCP now exposes one redacted
  `broadcast_session` control for start, status, pause, resume, and stop. An
  exhaustive policy classifies all 30 tools as 23 public, 6 private, and 1
  control; valid public actions carry exact state-independent results, while
  Describe Room, Crack, SETI, and Quiz use a deterministic baseline projection
  that cannot reveal Journey level or boon choices. Daily play is pinned to a
  replayable seed, and private or control calls consume no sequence. Separate
  monitor and writer workers keep ordinary public play from waiting for socket
  writes and close on stop or disconnect. A server-first capability proof
  prevents guest bytes from reaching an unproven loopback peer, eight failures
  close the process pairing budget, and one serialized lifecycle prevents
  concurrent starts from leaking workers. Pairing and consent controls remain
  explicit bounded operations. One hundred seven MCP unit tests, six real
  stdio tests, and real loopback handshake, ordering, redaction,
  private-silence, and result parity paths pass. The App opens its explicit
  human listener through X or the
  ninth controller menu destination, sends the server-first proof before
  reading guest data, and validates compatibility before content. One shared
  receiver authority rejects a wrong session, replay identity, consent epoch,
  transition, sequence, or gap. The read-only surface presents typed public
  actions, input JSON, and human-readable MCP `content` result text, preserves
  fixed-width text without reflow through horizontal pan, identifies transport
  and retention gaps, and provides local pause, event scrub, and result scroll
  controls. Its serialized ring is
  capped at 256 events or 16 MiB, writes no transcript, and is destroyed on
  close. Valid retained `play_room` actions are independently revalidated and
  reconstructed through the same core room at the local App viewport size,
  with session state, event position, room status, privacy copy, and read-only
  controls overlaid on the native frame. Malformed or unbounded replay values
  fail to the existing typed text timeline without panicking. Focused
  real-loopback tests cover pairing, one public event, stop, timeline controls,
  privacy copy, count and byte caps, cleanup, native room parity, strict replay
  input bounds, text fallback, and compact drawing. A real MCP subprocess
  acceptance opens the actual App viewer, then
  runs Times Tables explore, challenge pose and grade, the K5 four-lobe goal,
  reveal, private Journey calls, and stop. It retains exactly the five public
  actions with sequences 0 through 4, reconstructs the K5 frame natively,
  exposes no private or protocol metadata, and clears on close. Successful public
  `plot_expression` actions now reconstruct native Formula Jam curves from an
  exact source, finite ordered range, parameter, successful result, and the
  bounded core parser. One deterministic sampler and autoscaler serves both the
  live App Studio and viewer replay. Invalid, undefined, or error actions retain
  the typed text fallback, while the existing semantic body cache avoids repeat
  work beneath dynamic viewer chrome. A separate real MCP subprocess session
  proves one paired public Studio creation at sequence 0, native local-viewport
  drawing, metadata exclusion, and close-time erasure. Public Nim histories now
  replay through one shared core reducer for legal moves, deterministic Order
  replies, and winner state. One bounded heap renderer serves both live App play
  and Watch Agent. The viewer requires exact normalized arguments and the
  complete canonical MCP result before native reconstruction; malformed,
  excessive, illegal, forged, or failed actions retain text. A third real MCP
  subprocess session proves exactly one public Nim event, shared core state,
  native body pixel parity, metadata exclusion, and close-time erasure. Native
  room and Studio selections now replay their deterministic core sound through
  one public-sequence owner and a fixed 16 kHz bounded source. Scrubbing changes
  that source once; unsupported or invalid events retire it. Global sound and
  focus controls remain local, while close restores the room score or rejoins
  live radio. Real Times Tables and Studio sessions prove exact shared-core
  sample parity. The App QA inventory grows to 2,913 screens with Watch Agent
  source badges at both sizes. Subsequent cycle 144 hardens native public Munch,
  Arcade, Quiz, and Gauntlet visuals; other public game sound remains open.
  Process- and thread-isolated App test roots now prevent concurrent release or
  checker processes from colliding in playtest-note and radio-cache fixtures.
- Public status and roadmap documentation now match the July 18 release
  evidence: 2,985 passing tests plus one ignored screenshot diagnostic,
  95.44 percent region coverage, 95.55 percent line coverage, and green native
  installer checks on all three CI operating systems. Digital-mind docs now
  distinguish the shipped managed-state inventory and erasure foundation from
  the still-unbuilt per-mind episodic continuity design. Clean rustdoc and
  doctests are now local, pre-commit, release, and required CI gates; eleven
  malformed or private intra-doc links found by that gate are corrected. The
  roadmap and interface design now specify a local, consented MCP session viewer
  that broadcasts only allowlisted Numinous play, never prompts, private
  reasoning, host logs, local-state paths, or arbitrary protocol traffic.
- `forget` now provides a truthful, non-destructive inventory of every
  Numinous-managed local store across CLI and MCP: Journey, scores,
  player-owned Cairn drafts, generated radio cache, and the App crash
  diagnostic. Each receipt includes its resolved path, existence, byte count,
  semantic record count, adjacent persistence residue, and explicit exclusions
  for user-selected exports, installed files, the Rust toolchain, and bundled
  canonical Cairn stones. Individual consent flags preserve the established
  Journey-only default; `--all-local` or `all_local: true` removes every managed
  store and verifies the post-erasure residue count and known bytes. Local Cairn
  plaintext storage is disclosed before deletion. The shared core rejects
  unexpected state-file objects, unrecognized cache entries, a non-directory
  cache root, duplicate stores, and overlapping configured paths before any
  deletion. Complete erasure holds every selected lock through mutation,
  checks that each owned lock was removed, then takes a fresh residue receipt;
  Journey, score, Cairn, generated-radio, and App crash-log writers use those
  same locks. Orphan state temporaries are removed only under explicit
  consent. Isolated CLI, MCP, App, core, sidecar, cache-identity, path-alias,
  writer-race, non-destructive preview, and failure-path tests never inspect or
  alter a real player profile. Bounded cache and adjacent-entry caps,
  replacement-owner lock release, absent-state idempotence, non-file temporary
  rejection, exact retry termination, and a production CLI process path have
  direct regressions. The full Windows release gate passes with 2,924
  all-target test cases plus one ignored screenshot diagnostic, 95.39 percent
  region coverage, and 95.48 percent line coverage.
- Mathematical truth checks now protect three flagship foundations. Formula
  Jam follows conventional precedence, so exponentiation binds before unary
  minus while negative exponents and right-associative powers still work. The
  Double Pendulum replaces explicit Euler with bounded fourth-order
  Runge-Kutta integration; three declared starts enforce relative energy drift
  below one part per million over the shipped horizon and tip agreement under
  an early dt-halving oracle. Its player copy now distinguishes a deterministic
  numerical model, sensitive dependence, and finite forecast horizons without
  categorical proof claims. Game of Life now assigns mortality undecidability
  to the unbounded grid and says plainly that the shipped finite torus must
  eventually repeat and is decidable by exhaustive state tracking in
  principle. The full 2,264-test core suite and all workspace targets pass.
- Galton Board now makes every ball in an accepted 64-ball wave audible beneath
  its exact highlighted path. The newest contiguous wave is replayed through
  the same deterministic random stream into a fixed 17 by 17 row-position mass
  grid. Each destination row reduces that mass into at most five quiet C
  major-pentatonic pitch buckets. Square-root amplitude follows total bucket
  mass, mass-weighted equal-power pan follows its horizontal centroid, and the
  existing 16 peg tones plus landing tone keep the highlighted ball legible.
  The control-thread renderer performs 1,088 exact path visits, scans at most
  152 reachable cells, and adds at most 80 aggregate tones plus 17 highlighted
  tones before submission. It keeps the fixed half-second event and existing 8
  kHz through 192 kHz admission boundary, with no per-ball callback work.
  Regressions pin the exact newest-wave stream range, all 64 contributions at
  every row, highlighted-ball inclusion, landing histogram, stereo bias,
  same-mass energy under different cell partitions, newest-event ownership,
  hostile rates, and signal safety. A growing-pile pad, native callback timing,
  participant discovery, and musician judgment remain open evidence.
- Double Pendulum now voices each completed fling as a deterministic 720 ms
  twin-divergence event over its continuous gesture voice. Seven paired pulses
  sample the same exact main and shadow integrator at fixed horizons from zero
  through 6,000 steps. The voices begin in unison and at center; four orders of
  measured tip separation open their interval toward one octave and their
  equal-power stereo width toward 0.85. The release keeps the same
  minor-pentatonic root and bounded momentum gain as the visible initial state.
  Both twins advance once through the horizon sequence, then the control-thread
  renderer performs 14 bounded tone additions. It admits native rates from 8
  kHz through 192 kHz and rejects other rates instead of retiming pitch or
  duration. Only a newest finite pointer-up creates the event, so held motion,
  cancellation, unsupported rates, and retained history cannot replay a lift.
  The App now offers every accepted down, move, and lift to the generic room
  event seam, while each room owns its exact admission rule. Radio changes close
  an open gesture before room-score ownership can return. Tests bind exact
  integration horizons, signal integrity, headroom, DC, subnormals, adjacent
  steps, stereo energy, deterministic momentum identity, rate limits,
  room-score ownership, and pointer and radio lifecycle routing. Native callback
  timing, physical-device behavior, participant discovery, and musician judgment
  remain open evidence.
- Galton Board now voices the exact highlighted newest ball as it crosses the
  board. Each accepted wave renders one deterministic half-second stereo event:
  16 short C major-pentatonic peg tones encode the same left and right decisions
  used by the visible trace, equal-power pan follows its board position, and a
  final tone lands in the displayed bin. The fixed 17-event reduction runs
  before audio submission, admits native rates from 8 kHz through 192 kHz, and
  rejects unsupported rates instead of changing duration or pitch. Only a
  newest finite pointer-down can create the event, so moves, releases, and
  retained history cannot replay an old drop. Active room-score ownership
  preserves the event through the normal down, bet-move, and release path
  without a room ID whitelist; Show, modal, Studio, radio, reset, and room
  transitions retire it. Core tests bind signal bounds, deterministic wave
  identity, stereo landing direction, newest-event admission, and rate limits.
  App tests cover program ownership, normal pointer lifecycle, and Show
  retirement. The newer all-ball wave texture extends this event beneath the
  highlighted path. Native callback timing, a growing-pile pad, musician
  judgment, and participant discovery remain open evidence.
- Formula Jam Random and Auto recipe changes now interpolate the old and new
  mathematical curves through one bounded 600 ms smoothstep while the same
  change requests a 600 ms equal-power audio crossfade. Auto still waits for
  its established one-eighth phrase edge. Repeated recipe requests wait for
  the active morph to finish instead of jumping between hidden targets, while
  typing cancels the visual morph and immediately interrupts the long audio
  fade through the exact audible mix into the fast default response. Ownership
  changes use the same bounded interruption. Presentation time continues the
  visual morph through pause and reconciles elapsed focus-loss time on return.
  Deferred mixer sources retain their own bounded fade duration without
  allocation or destruction in the callback. Duplicate prepared sources and
  superseded pending sources are also retired only after the mixer mutex is
  released. Temporary parse errors and literal spaces reuse the last-good
  target, while sound-equivalent edits ramp the existing coefficients to the
  target without restarting its playhead or duplicating its level.
  Tests cover exact endpoints,
  midpoint, completion, hostile elapsed time, manual cancellation, request
  debounce, equal-power midpoint, duration bounds, pending-source identity,
  interruption continuity, swell-free same-target rebasing, post-lock
  retirement, focus
  reconciliation, and restoration of the default fade. The reference
  performance path now measures the half-morph
  curve. Native glitch timing, reduced-motion behavior, musician judgment, and
  participant discovery remain open evidence.
- Game of Life now voices each presented B3/S23 generation from the same exact
  birth mask that highlights new cells. Every birth contributes to one of
  twelve fixed C major-pentatonic pitch rows, to that row's horizontal stereo
  centroid, and to density-driven harmonic energy. The fixed reduction renders
  a 105 ms stereo texture without per-cell callback work, and CLI `sonify` plus
  MCP `listen_room` expose a deterministic simultaneous-note snapshot whose
  row amplitudes preserve relative birth counts. Catch-up ticks voice only the
  newest generation that the App presents, avoiding a stale burst after the
  picture. Mono devices receive a bounded stereo downmix. One-shot storage is
  prepared and retired outside the audio callback lock. Room, modal, Studio,
  radio, reset, and successful launch boundaries cancel stale textures. Tests bind
  exact birth counts to the visual mask and sonic reduction, enforce fixed
  work, finite signal metrics, pan, mono projection, source continuity,
  ownership, cross-face replay, and the newest-presented-generation policy.
  The newest planted glider is now tracked through its exact four-phase B3/S23
  cycle. Tracking continues only while all five expected cells are present and
  their one-cell halo is empty; a collision fails closed to `LOST`, and a
  new launch replaces the bounded tracker. Each surviving phase adds one
  C major-seventh accent above the birth texture, panned from the glider's
  toroidal horizontal position. The control path performs at most 50 fixed
  world reads, five for expected cells and 45 for their halo. Synthesis remains
  fixed at twelve birth rows plus one optional voice over 105 ms. Tests prove
  the four exact phases, newest-launch reset, collision
  retirement, compact footer bounds, ascending phase identity, stereo position,
  signal integrity, rate rejection, and App newest-step routing. Native device
  timing, literal per-cell onset scheduling, participant musical clarity, and
  musician-led listening remain open evidence.
- Double Pendulum now makes its physical gesture state audible through the
  existing continuous parameter voice. The same reduced state drives pixels,
  the twin-divergence status, and sound: the first-arm drop selects one of five
  minor-pentatonic roots, second-arm bend opens a symmetric interval from 1:1
  through 3:2, and real release speed raises the quiet gain from 0.03 toward a
  capped 0.05. A pin stays low, a flick becomes more present, and cancel drops
  gently. Core tests cover compact rendering, bare release, cancellation,
  phase-wrapped fling, invalid tails, ordered roots, bend, and gain. App tests
  cover voice ownership and time-stamped focus-loss cancellation, CLI tests
  cover compact and full deterministic replay plus wrapped phase parsing, and
  MCP tests cover pin, fling, and wrapped replay through the protocol. Human
  musical judgment remains open.
- Galton Board now makes the selected fixed coin audible through the same
  continuous parameter-voice seam as its visible experiment. The five coin
  regions climb through C major-pentatonic roots, while bias strength uses the
  exact larger-to-smaller Bernoulli odds ratio: 7:3, 3:2, 1:1, 3:2, or 7:3.
  The App glides that quiet voice over the stable room bed; CLI `sonify` and MCP
  `listen_room` render the same accepted poke or gesture as a deterministic
  two-note snapshot. Focused tests cover all five coins, no parameter voice
  before a drop, ownership routing, exact ratios, ordered roots, and three-face
  replay parity.
  This continuous layer is distinct from the subsequently shipped newest-ball
  peg event. Full-wave pile texture and human listening evidence remain
  explicitly unclaimed.
- A release-profile App performance harness now measures the five 0.3
  flagships across geometry, chaos, emergence, chance, and creation. It reports
  ambient-raster and accepted-input-to-room-raster p50, p95, and maximum time
  at a declared viewport and sample count. The explicit reference-machine gate
  fails above a 33 ms p95 budget, rejects hostile arguments, and checks that
  every measured path produces visible output. Wrapper scripts provide the
  same locked command on Windows, macOS, and Linux. The report explicitly
  excludes native event translation and history storage, window presentation,
  display scan-out, audio submission and callbacks, and human perception rather
  than mislabeling a headless duration as end-to-end latency.
- The Conjecture Mill joins the Number & Pattern wing as room 351. Its finite
  typed grammar enumerates primitive rational quadratic formulas against six
  observed integer sequences. Every wrong candidate exposes an exact
  counterexample, while `PROVED` requires cross-multiplied coefficient equality
  rather than a sample threshold. Phase advances the complete search; bounded
  drag paths select the laboratory and replayable search permutation without
  changing data or truth. The shared blackboard renders the observed sequence,
  current chalk, best survivor, rejected ledger, trial counts, and proof stamp
  at raster and ASCII sizes. Complete-permutation, proof-separation, witness,
  hostile-input, variation, registry, and catalog visual-oracle tests cover it.

### Changed
- The supported toolchain and dependency baseline is current as of July 18,
  2026. Stable Rust is pinned to 1.97.1 and CI now checks the source-declared
  Rust 1.88 minimum. Wgpu 30.0.0, cpal 0.18.1, png 0.18.1, pollster 1.0.1, and
  ureq 3.3.0 replace their older direct lines; all compatible transitive crates
  and the pinned cargo-deny and installer actions are refreshed. The GPU path
  preserves its prior adapter-limit behavior and turns mapped-range rejection
  into a typed error. Audio now converts the shared float mix into every PCM
  device format exposed by cpal 0.18, while DSD remains explicitly unsupported.
  The credentialed music request preserves its no-redirect boundary and bounded
  error-body diagnostics under ureq 3. Dependabot no longer suppresses the
  completed major migrations, and Rust 1.97 Clippy idioms are applied across
  the workspace without changing the underlying divisibility predicates. The
  full Windows release gate passes with 2,924 all-target test cases plus one
  ignored screenshot diagnostic, 95.39 percent region coverage, 95.48 percent
  line coverage, and the exact 2,911-screen App matrix. Native Linux and macOS
  CI invoke the deliberately nonexecutable POSIX installer through Bash, so its
  safety self-test does not depend on a checkout file-mode convention.
- Cycle 126 security maintenance now rejects malformed Munch, Munch Arcade,
  Nim, and Hackenbush actions at the MCP schema boundary before Journey or
  score writes. CLI diagnostics encode terminal controls in untrusted room,
  interaction, era, station, simulation, and path values. APNG loop export
  streams its 24 checked frames instead of retaining the full animation in
  memory. Install roots now carry user-bound identity, Windows rejects every
  reparse ancestor and publishes binaries without writing through existing
  hardlinks, and POSIX refreshes its owned profile line and verifies the exact
  installed command. Local release gates and the three-platform CI build run
  their native installer safety self-test. Legacy migration remains limited to
  an exact default-root install shape and requires explicit legacy-adoption
  consent before migration or removal. Native Linux and macOS CI evidence is
  still required before claiming those runtime paths green.
- App release QA now derives eight room receipts from all 351 registry entries
  and validates an exact 2,911-screen inventory instead of a fixed 31-room
  table. Scenarios follow each room's declared interaction verb. The generator
  checks mathematical consequences independently from the App's latest-gesture
  trail and reticle, while a catalog-wide diagnostic aggregates every failure.
  A one-pixel regression proves that raw room responses must clear the separate
  perceptibility floor. Held actions now return to their ambient render and
  status on release or cancel without collapsing compact CLI or MCP multi-point
  input, and Laplace's Clockwork gains a visible detune gauge.
  Audioactive Decay renders its spoken digits as a scalable signal, Busy Beaver
  renders written tape cells as visible bands, and Phantom Jam marks the active
  brake immediately at both supported viewport sizes.
- Consequence-depth pass (cycle 120 physics and geometry): Berry Phase now
  keeps its loop on the Bloch sphere and reports phase magnitude without an
  invented sign; Bragg Diffraction shares seeded plane spacing between its
  detector and order-detune readout; Capillary Meniscus crosses neutral contact
  continuously and distinguishes rise from depression; Sphere Geodesics now
  rotates the actual great-circle plane, bounds seeded tilt, and distinguishes
  local geodesics from globally minimizing arcs; Polarization samples the full
  unit interval and grades Malus-law transmission. Duplicate hand history no
  longer changes any of the five rendered experiments.
- Consequence-depth pass (cycles 118-119): 22 rooms with domain-true action
  status. Menagerie/Clifford span, Henon-Heiles span and escape energy regime,
  Brusselator Hopf margin, coupled-oscillator mode split, elliptical and Sinai
  billiard launch geometry, Feigenbaum period 2^g, Weierstrass ab roughness,
  baker Lyapunov, horseshoe strips, Hopf link/fibration/base, unknot cr=0,
  Seifert half-twists, Cantor and Menger Hausdorff dims, percolation vs pc,
  rule-30 class labels, Kaplan-Yorke dimension, Manneville laminar scale,
  Buddhabrot escape probe. Footer and digit contracts hold.
- Consequence-depth pass (cycles 116-117 exceptional depth): 49 rooms deepened
  with domain-true action status. Maps and attractors (Hopalong, Tinkerbell,
  Svensson, Pickover, Sprott, Gingerbread, tent, coupled tent, van der Pol,
  standard map, lambda, filled Julia) report orbit spans, Lyapunov, sync
  residual, limit-cycle amplitude, KAM flip rate, escape, and fill fraction.
  Classical and surfaces (tractrix, helicoid, involute, Fermat, evolute,
  Boy, cross-cap, Roman, Whitney, pseudosphere, Klein, trefoil, figure-eight,
  Viviani) report areas, pitch, cusp scale, triple-point phase, curvature K,
  crossings, and volume. Number, epidemic, and spin rooms report density,
  growth, attack size, Onsager M, Foucault period, heat peak, Rabi Pmax, and
  class-IV bias. Burn-in plus finite guards on spans. Footer and digit
  contracts hold.
- Consequence-depth pass (cycles 114-115 bulk depth): 51 rooms across classical
  curves, knots and surfaces, maps and attractors, fractals, special functions,
  and escape-time portraits. Action status reports domain measures (areas,
  dimensions, crossing numbers, Lyapunov-ready spans, escape iters, Farey
  counts, Hermite energies, Koch perimeter growth) instead of knob echoes.
  Lightweight span samples use burn-in plus finite/magnitude guards. Compact
  footer and digit contracts hold.
- Consequence-depth pass (cycle 113 classical curves and flows batch):
  Superellipse shape class, Agnesi peak and area, Reuleaux constant-width area,
  log spiral pitch and growth per turn, hypotrochoid cusp class, Poisson E[N]
  and realized n, diffraction first zero, dual-cobweb logistic band, folium
  loop area, tautochrone bead gap, catenoid neck radius, conchoid gap, piriform
  height, kappa cot arms, three-scroll and Rabinovich-Fabrikant spans.
  Compact footer and digit contracts hold.
- Consequence-depth pass (cycle 112 dynamics/geometry/fractal batch): Zipf P1
  share, doubling-map Lyapunov and bit density, prism spectral spread, Coriolis
  frame rotation, Manneville laminar scale and burst %, Multibrot/Nova/Phoenix
  escape probes, cochleoid r(pi/2), epitrochoid petals, devil b-a shape,
  hyperbolic verts, Poincare step angle, witch nephroid light angle, Collatz
  tree node count, Halvorsen span. Compact footer and digit contracts hold.
- Consequence-depth pass (cycle 111 waves/number/fractal batch): triangle and
  sawtooth harmonic energy, standing-wave nodes and spacing, Young fringe scale,
  Zeckendorf ones-count, Gaussian prime count, quadratic residue half, Vicsek
  dim and cells, Delaunay Euler estimates, Ricker orbit band, Thomas span,
  Mexican-hat zero width, Gumowski-Mira span, Fresnel distance to asymptote.
  Compact footer and digit contracts hold.
- Consequence-depth pass (cycle 110 attractors/curves batch): Aizawa span,
  Astroid P=6a and area, Bedhead span, Bifolium leaf area, Blancmange roughness,
  Bogdanov soft radius band, Cardioid P=8a and area, Catenary sag and span,
  Chua scroll flips, Henon |det| and span, Duffing amplitude band, Deltoid
  perimeter and area, Cassini loop shape at b/a, Lemniscate area and half-width.
  Compact footer and digit contracts hold.
- Consequence-depth pass (cycle 109 waves/dynamics/shape batch): Bessel nodal
  ring count, Airy dark-ring count, Arnold winding drift and lock band,
  coupled-logistic mean |dx| and SYNC, damped half-life and end amp,
  Cauchy FWHM and peak, AM depth and carrier share, bifurcation mid/span band,
  Beatty |r-phi| and unique hits, Chebyshev max Runge error, Clifford span,
  clothoid dkappa/ds, cycloid path in r units, Archimedean gap per turn.
  Compact footer and digit contracts hold.
- Consequence-depth pass (cycle 108 classical/prob batch): Basel err vs pi^2/6,
  Birthday pair count and half-threshold, Blackbody Wien peak, CLT SE shrink,
  Coupon H_n and last-wait, Brownian rms scale, Brewster d-to-iB and p-pol zero,
  Wallis pi error, Benford P1/P9 ratio, beat period, pendulum libration vs
  rotation, escape ve/vc ratio, Kepler ra/rp, Stirling relative error. Builds
  on the cycle 107 catalog-tail pass. Compact footer and digit contracts hold.
- Consequence-depth pass on the catalog tail: action status now reports domain
  measures after a poke (twin last pair, perfect n or digit scale, AGM iters and
  |a-g|, Bayes prior/post delta, Huffman avg vs H gap, Napoleon side spread,
  erf with Phi, Erdos-Renyi edge count, Markov visit peak, eta series drift,
  Pell fundamental solution, Egyptian unit range, mutual-info residual,
  Gamma Stirling error, Shannon gap to fair). Compact footer and digit
  contracts still hold.
- Current-state docs name the live catalog size (350 rooms): root README,
  `docs/README.md`, `docs/ROOMS.md`, `docs/MUSIC.md`, `docs/ROADMAP.md` progress
  and Where we stand, and `VERIFY.md`. Historical 0.1 foundation notes that
  recorded the original 31-room baseline stay as history.

### Added
- Four closing inventions (catalog 350): AGM Mean, Twin Primes, Perfect Numbers,
  Napoleon Theorem.
- Six analysis inventions (catalog 346): Gamma Function, Error Function,
  Fresnel Integrals, Lambert W, Sinc Interpolation, Dirichlet Eta.
- Six topology inventions (catalog 340): Klein Bottle, Cross-Cap, Boy Surface,
  Solid Torus, Hopf Link, Unknot.
- Six probability and information inventions (catalog 334): Shannon Entropy,
  Bayes Update, Erdos-Renyi Graph, Markov Chain, Huffman Tree, Mutual Info.
- Six number-theory inventions (catalog 328): Lucky Numbers, Gaussian Primes,
  Quadratic Residues, Zeckendorf, Egyptian Fractions, Pell Path.
- Six dynamics inventions (catalog 322): Simple Pendulum, Blackbody Spectrum,
  Kepler Areas, Escape Velocity, Coupled Oscillators, Prism Dispersion.
- Six classical curve inventions (catalog 316): Superellipse, Cochleoid,
  Serpentine, Bifolium, Butterfly Curve, Piriform.
- Six analysis inventions (catalog 310): Harmonic Series, Basel Problem,
  Stirling Approx, Benford Law, Central Limit, Wallis Product.
- Six stochastic inventions (catalog 304): Poisson Process, Brownian Motion,
  Birthday Paradox, Coupon Collector, Zipf Law, Gambler's Ruin.
- Six arithmetic inventions (catalog 298): Mertens Function, Liouville Function,
  Euler Totient, Partition Function, Paperfold Sequence, Sylvester Sequence.
- Six sequence inventions (catalog 292): Kolakoski Sequence, Beatty Sequence,
  Wythoff Array, Minkowski Question Mark, Ruler Function, Moser-de Bruijn.
- Six topology inventions (catalog 286): Viviani Curve, Torus Knot, Whitney
  Umbrella, Roman Surface, Spherical Harmonic, Lissajous 3D.
- Six topology inventions (catalog 280): Seifert Film, Trefoil Knot, Hopf
  Fibration, Filled Julia, Figure-Eight Knot, Borromean Rings.
- Six special-function inventions (catalog 274): Bessel J0, Hermite Wave,
  Legendre P_n, Heat Kernel, Cauchy Lorentz, Mexican Hat wavelet.
- Six classical inventions (catalog 268): Kampyle of Eudoxus, Hippopede,
  Cartesian Oval, Berry Phase, Runge Phenomenon, Chebyshev Nodes.
- Six classical inventions (catalog 262): Maclaurin Trisectrix, Watt Curve,
  Devil Curve, Capillary Meniscus, Rabi Flopping, Sphere Geodesics.
- Six classical inventions (catalog 256): Tautochrone, Catenoid, Helicoid,
  Pseudosphere, Airy Disk, Bragg Diffraction.
- Six classical inventions (catalog 250): Reuleaux Triangle, Logarithmic Spiral,
  Archimedean Spiral, Cassini Ovals, Foucault Pendulum, Coriolis Path.
- Six optics inventions (catalog 244): Doppler, Interference, Diffraction,
  Snell's Law, Polarization, Brewster Angle.
- Six wave inventions (catalog 238): Gibbs Square, Sawtooth, Triangle Wave, AM
  Modulation, FM Modulation, Standing Wave.
- Six classical inventions (catalog 232): Involute, Ellipse Evolute, Pedal
  Curve, Roulette Gallery, Damped Sine, Beats.
- Six classical curve inventions (catalog 226): Semicubical, Kappa, Circular
  Caustic, Trochoid, Hypotrochoid, Epitrochoid.
- Six classical curve inventions (catalog 220): Gerono Eight, Cissoid, Strophoid,
  Conchoid, Limacon, Folium of Descartes.
- Six classical curve inventions (catalog 214): Dual Cobweb, Beverton-Holt,
  Witch of Agnesi, Tractrix, Catenary, Clothoid.
- Six classical inventions (catalog 208): Hyperbolic Tiling, Mackey-Glass,
  Fermat Spiral, Euclid Algorithm, Oregonator, Hofstadter Q.
- Six classical inventions (catalog 202): Cardioid, Deltoid, Coupled Logistic,
  Menger Sponge, Spiral of Theodorus, Rule 110.
- Six curve and system inventions (catalog 196): Sprott Attractor, Delaunay Mesh,
  Astroid, SIR Epidemic, Nephroid, Lemniscate.
- Six physics and geometry inventions (catalog 190): Percolation, Ising Lattice,
  Lotka-Volterra, Poincare Disc, Cycloid, Brusselator.
- Six chaos and geometry inventions (catalog 184): Chua Circuit, Arnold Cat
  Map, Blancmange Curve, Rose Curve, Kuramoto Sync, H-Tree.
- Six fractal and cascade inventions (catalog 178): Nova, Magnet Fractal,
  Lambda Map, Feigenbaum Ladder, Menger Carpet, Vicsek Fractal.
- Six fractal escape inventions (catalog 172): Burning Ship, Tricorn, Multibrot,
  Phoenix, Lyapunov Weather, Collatz Tree.
- Six map and gasket inventions (catalog 166): Bogdanov, Kaplan-Yorke, Ricker,
  Farey Sequence, Gosper Curve, Sierpinski Triangle.
- Six fractal and intermittency inventions (catalog 160): Gauss Map, Manneville,
  Coupled Tents, Koch Snowflake, Cesaro Fractal, Minkowski Sausage.
- Six chaos-geometry inventions (catalog 154): Smale Horseshoe, Logistic Orbit,
  Sinai Billiard, Henon-Heiles, Quadratic Map, Angle Doubling.
- Six classical map inventions (catalog 148): Lozi, Baker's Map, Tent Map,
  Arnold Circle Map, Chirikov Standard Map, Elliptical Billiard.
- Six continuous chaos inventions (catalog 142): Pickover, Aizawa, Thomas,
  Halvorsen, Rabinovich-Fabrikant, Three-Scroll.
- Six classical inventions (catalog 136): Clifford, Peter de Jong, Svensson,
  Bedhead, Hopalong, Gumowski-Mira attractors.
- Six classical inventions (catalog 130): Bifurcation Weather, Stern-Brocot Tree,
  Josephus Circle, Calkin-Wilf Tree, Gibbs Overshoot, Sierpinski Arrowhead.
- Six classical inventions (catalog 124): Ikeda Map, Duffing Well, Levy C Curve,
  Tinkerbell Map, Gingerbreadman Map, Menger Face.
- Six classical inventions (catalog 118): Thue-Morse, Rossler Scroll, Cantor /
  Devil's Staircase, Weierstrass, Peano Curve, Van der Pol Cycle.
- Six classical inventions (catalog 112): Dragon Curve, Fibonacci Word, Cubic
  Newton, Henon Map, Rule 30, Mandelbulb Slice.
- Six classical inventions (catalog 106): Penrose floor, Continued Fractions,
  Logistic Cobweb, Sierpinski Carpet, Pythagoras Tree, Ulam Spiral.
- Catalog 100: The Mirror of Forms (category-lite composition).
- Frontier and topology batch (catalog 99): Sphere Eversion, Causal Doors,
  Soft Proof (homotopy), Learning Clock, Duality.
- Soap Film, Landauer's Price, and Prime Gap Weather (catalog 94).
- Universal wonder Tier S/A wave (catalog 91): Curse of Dimension,
  Concentration Bell, Uncertainty Dial, Gradient Valley, Attention as Soft
  Light, Braess Trap, Nontransitive Dice, Parrondo's Trap, Hilbert's Hotel.
- Gray-Scott Chemical Garden and Eratosthenes Sieve (catalog 82).
- Three classical fractal rooms (catalog 80): Newton's Basins (`newton`), Koch
  Infinite Coast (`koch`), Hilbert Space-Filling Path (`hilbert`).
- Function Painter (`function-painter`, catalog 77): domain coloring of a rack
  of complex maps (z^2, z^2+c, 1/z, sin z, e^z, z^3-1); phase as symbol,
  magnitude as density; DRAG picks map and tunes c.
- Awe Engine Tier A/B completion (catalog 76): Apollonian gasket, Circle
  Inversion, DLA Frost, Kaprekar 6174, Steiner chain, Hopf linked rings,
  Wireworld, Buddhabrot, Spherical Harmonics.

- Chord Game plus Awe Engine Tier S (catalog 67): elliptic chord-and-tangent
  group law; Recaman Jumper; Truchet Weave; Pursuit Chase; Pascal mod n;
  Three-Gap Spinner; Morley triangle; Clifford Menagerie.
- Four more Next Wave rooms (catalog 59): Unlit Room, The Lens, Fourteen
  Beacons, The Loneliness Equation.
- Four more Next Wave rooms (catalog 55): Tilt the Cone, The Stretch, Laplace's
  Clockwork, The Message That Heals.
- Six Next Wave rooms (catalog 51): Busy Beaver, The 720 Degree Room,
  Upside-Down Ruler, Murmuration, Whispering Table, Wet Oracle.
- Phantom Jam (`phantom-jam`), The Fastest Fall (`fastest-fall`), and
  Audioactive Decay (`audioactive`): Sugiyama upstream traffic jam; cycloid
  brachistochrone race; look-and-say generations toward Conway's constant.
- Kepler's Loom room (`kepler-loom`, Motion & Dynamics): inverse-square orbit
  integration; ambient elliptical moon; DRAG: FLING A MOON reports eccentricity
  and peri/apo.
- The Magnet room (`the-magnet`, Emergence): Metropolis Ising lattice; ambient
  and DRAG heat through Onsager Tc; magnetization grades ORDER/CRIT/NOISE.
- The First Rain room (`first-rain`, Emergence): site percolation on a square
  lattice; `t` and DRAG: MAKE IT RAIN dial occupancy p; status reports SPAN/DRY
  against p_c about 0.5927.
- Slingshot room (`slingshot`, Motion & Dynamics): pull-and-release probe
  under multi-sun Newtonian gravity; assists counted on speed-gain flybys;
  HOLD plants a sun; misses become comets. Completes the Next Wave first eight.
- The Starbow room (`starbow`, Shape & Space): McKinley relativistic aberration
  maps each rest-frame star into a forward cone as beta climbs; `t` burns
  ambient speed; HOLD: BURN under the hand; status reports v/c, gamma, and
  forward fraction.
- The Zeta Walk room (`zeta-walk`, Number & Pattern): alternating eta partial
  sums on Re(s)=1/2 draw a spiral that tightens near tabulated Riemann zeros;
  `t` climbs imag height; DRAG: CLIMB THE LINE; sound resolves at cadences.
- Ford Circles room (`ford-circles`, Number & Pattern): reduced fractions p/q
  own radius-1/(2q^2) circles that never overlap; `t` deepens the denominator
  ceiling; CLICK: BIRTH THE MEDIANT inserts (a+c)/(b+d) into the Farey gap under
  the hand. Focused tests cover non-overlap, neighbor kisses, and golden gap
  readout.
- The Coffee Cup room (`coffee-cup`, Shape & Space): one-bounce circular
  reflections condense into a cardioid caustic; `t` walks the rim sun; DRAG:
  SWING THE SUN aims the cusp. Reveal links the same cardioid to Times Tables
  and Mandelbrot.
- The Ripple Tank room (`ripple`, Waves & Sound): monochromatic point sources
  superpose into bright fans and dead-calm lanes; ambient double source opens
  the double slit; CLICK: DROP A PEBBLE replaces sources under the hand.
- Chladni Figures room (`chladni`, Waves & Sound): free-plate formula draws
  nodal sand for mode pairs (n, m); `t` walks a mode gallery; DRAG: TUNE THE
  PLATE sets integer modes under the hand; drive tone chord is the same two
  numbers. Reveal cites Gordon-Webb-Wolpert (1992).
- The Sandpile room (`sandpile`, Emergence): Bak-Tang-Wiesenfeld topple on an
  open grid; height four or more sends one grain to each neighbor; `t` pours
  the center; HOLD: POUR SAND drops under the hand. Status reports mass,
  critical cells, last avalanche topples, and peak height. Focused tests cover
  single topple, edge loss, abelian pour order, variation, and footer budgets.
  First of the Next Wave designs to ship.
- Frontier and universal wonder catalog pass: `ROOMS.md` gains a research-backed
  designed-not-built wave (high-dimension concentration, uncertainty dials,
  learning landscapes, topology eversions, channel repair, labeled frontier
  gestures) with cross-mind filters and sequencing; `ROADMAP.md` adds Exceptional
  Path Phase F and 1.x hooks. No product 0.2 claim; planning only.
- Munch crunch one-shot: each bite toggle plays a short deterministic noise
  tick over the room score without restarting the bed. Core `munch_crunch`
  renders the sample; audio mixer `play_oneshot` consumes it once. Focused
  regressions cover sample bounds and oneshot mix isolation.
- Studio Formula Jam discovery (0.3): F2 Random cycles a curated 12-recipe bank;
  F3 Auto holds each recipe about 21s then advances only near an 1/8-phase
  edge; F1 toggles a dismissible help overlay that opens on first Studio
  contact. Typing, backspace, and space pause Auto; F3 resumes. Footer legend
  names the controls. Focused regressions cover recipes, dwell, phrase edges,
  edit-pause, and help toggle.
- Munch bite juice: each toggle (keyboard or mouse) flashes the cell for a
  short fill pulse so bites are felt before final grading. Gauntlet munch
  stage shares the same juice. Focused tick-down regression covers the flash.
- Mouse support for every window game: Nim heaps and stone takes, Arcade step
  and eat, and Gauntlet munch/quiz stages all answer left-click. Quiz and Munch
  already clicked; pointer routing now treats all five live games as click
  targets instead of ignoring Nim, Arcade, and Gauntlet. Focused hit-test and
  input-mode regressions cover the layouts.
- Roadmap progress note: machine-completable 0.2 catalog and Share contracts
  (first-contact invite, measured action status, footer budgets, App/CLI short
  loops, security gates) are closed with engineering evidence while product
  0.2 human gates remain open under `0.2.0-alpha.1`.
- Registry invariant `first_contact_status_fits_compact_footer`: open status is
  at most 56 characters, matching action status. Cellular Automata open line
  compacted to keep rule identity, rewrite idea, and flip invite inside budget.
- Registry invariant `first_contact_status_names_an_action_or_goal_when_the_room_has_a_verb`:
  every verb-bearing catalog room must open with an invite or goal token
  (CLICK/DRAG/TARGET/...), not ambient-only prose. Lissajous, Cult of Pi,
  Logistic Map, The Pour, Slope Rider, and Double Pendulum first-contact lines
  now name the act while keeping measured live state and the footer budget.
- Arecibo first-contact honesty: open status names the unsolved width and
  CLICK:TRY WIDTH; a hand try reports TRIED W{n}, the rectangle, and LOCK:PI,
  PAIR TRY W11, or REM remainder grades. Focused regressions cover open, miss,
  lock, and pair paths under the compact footer budget.
- Share short-loop export (0.2 Share v1 motion path): App key L writes a
  24-frame looping APNG of the current visit at 480px, 12 fps, preserving
  gesture history and Visual Era. Game of Life loops advance generations from
  a cloned session so the live visit is not mutated. Still postcards remain on
  P. Independent SaveGate budget (2 s) prevents loop floods. Filenames use
  `numinous-{room}-loop-{state}.png` with collision suffixes. Focused
  regressions cover multi-frame headers, poke preservation, phase motion, and
  Life non-mutation.
- CLI `numinous loop <room> --out file.png` exports the same short looping APNG
  path with phase start, era, variation, poke, and gesture flags. Maintenance
  cycle 133 also sanitizes App postcard and loop filenames so room ids cannot
  inject path separators or hidden-dot components into the home directory.
- Registry invariant `action_status_fits_compact_footer`: center-poke status is
  at most 56 characters so compact App footers stay legible beside controls.
- Buffon and Zeno action status compacted for footer budgets while keeping
  throw/cross/pi estimate and hop/progress grades.
- Julia morph status reports |c| and a NEAR0/MAIN/OUTER band for the selected
  constant so a hand morph is graded by how far c sits from the origin region.
- Random Walk plant status compacted to MEAN versus SQRTN law with step count,
  keeping the square-root distance grade inside a short footer line.
- Logistic Map seed status reports Lyapunov exponent and ORDER/CHAOS regime for
  the hand-chosen r alongside the orbit seed, so a population seed is graded by
  the same chaos measure as the ambient readout.
- Registry invariant `action_status_reports_a_measured_quantity`: after a
  center poke every catalog room status must include a digit (a count,
  coordinate, rule, or ratio), not only prose.
- Fourier Epicycles mini-chain status names plant count, origin, pen phase, and
  that each miniature reuses the same arm set as the main chain.
- Lissajous tune status names the reduced interval class (UNISON, OCTAVE, FIFTH,
  and kin) for the hand-chosen integer ratio.
- Quine place status names copy count, newest print origin, and nest depth so a
  self-print is graded as depth plus placement, not only a marker.
- Harmonograph tune status grades figure state (CLOSED/OPEN/BLOOM) and damping
  life (LONG/MED/SHORT) beside the detune and damp knobs.
- L-System plant status names the newest origin and that every copy is the same
  rewrite species.
- Langton's Ant flip status reports flip site, flip count, replayed steps, and
  black-cell count after the full ant run so a seed flip is graded by its trail.
- Chaos Game corner status names the newest vertex position and the rebuilt
  corner count with the jump ratio that builds the attractor.
- Voronoi action status names the newest well position and estimates its
  territory share on a fixed sample grid after borders renegotiate, so a drop
  is graded by how much desert the new well claims.
- Cellular Automata action status names the notable rule identity (for example
  SIERPINSKI for Rule 90), the flip count, the newest seed column, and the
  post-flip seed density on a fixed analysis width so a click is a measured
  rewrite of the top row, not only a flip counter.
- Strange Loop hand status names nest depth (1/4 through 4/4) from the anchor
  and restates that each level is the same shape.
- Barnsley mini-fern status names the shared four-map IFS (stem/leaf/left/right
  probabilities) and the phase-scaled point budget of each planted chaos game.
- Mobius brush status names which lap of the double-covered single edge the
  newest paint sits on, reports paint reach, and restates that it is still one
  edge.
- Prime Spirals trace status counts primes that land on the selected diagonals
  and names the spiral center, so a click reports the Ulam line's prime haul
  rather than only a trace count.
- Mandelbrot dive status names the complex target (C real/imag) and zoom power
  of two; Golden Angle plant status grades local packing (PACKED/NEAR/GAPS)
  against the golden step in degrees so placement detune is readable.
- Cult of Pi placement decision loop: hold status grades the newest patch by
  how many display faults it restores (FIX) and names the exact digit under the
  finger (D), so placement is a choice between faulted and clean regions rather
  than only a hold count. Compact footer bound retained. Focused regressions
  cover phase-zero FIX0, hit grading, and site-dependent status.
- Galton Board one-ball prediction beat: a pointer-move commits a landing-bin
  wager without dropping balls; the next 64-ball wave still builds the
  empirical run, and status grades the highlighted last ball as B{n}H or B{n}M
  against that bet. First contact names the move-to-bet verb; pure clicks keep
  the prior mean-versus-expectation readout. Focused regressions cover bet
  pending, hit/miss grading, and move-only render silence.
- The Pour and Slope Rider action status now freeze the theorem at the hand:
  a probe reports fill rate equals height plus the poured total, and a dropped
  rider reports board tilt plus hill height. The catalog invariant
  `poke_changes_status_for_every_catalog_room` requires every room to change
  status after a center poke (no phase-scrub allowlist). Focused regressions
  lock both rooms.
- Registry invariant that every touchable catalog room changes status after a
  center poke (evolved from the earlier allowlisted phase-scrub form).
- Lorenz action status names seeded shadow storms; Double Pendulum status
  labels PINNED, FLUNG, RE-DROP, or CANCELLED beside the twin gap so gesture
  and poke paths both speak after a hand act.
- Galton Board experiment status now reports empirical mean rights versus the
  binomial expectation np, so a run is graded against its coin, not only the
  last ball path.
- L-System Garden action status names how many rooted copies were planted and
  that they keep the same species.
- Collatz and Cellular Automata action status now name the mathematical
  consequence of a touch: perturbed orbit start and steps-to-1 for Collatz,
  seed-flip count and history replay for elementary CA, while empty input keeps
  the invitation line.
- Catalog-wide first-contact status is now an invariant: every catalog room
  opens with a non-empty status line. Remaining silent rooms (Cellular Automata,
  Collatz, Golden Angle, Galton Board, Prime Spirals, Mandelbrot, Julia,
  Barnsley Fern, L-System Garden, Fourier Epicycles, Mobius, Strange Loop)
  gained invitation readouts; empty-input status_input falls back where needed.
  A registry regression rejects silent first contact.
- Catalog first-contact honesty pass for seven more rooms. Random Walk names
  steps and the square-root law radius, then reports planted mean distance
  against that law. Voronoi, Chaos Game, Langton's Ant, Quine, Zeno's Square,
  and Goldbach's Comet each open with an invitation status and fall empty-input
  status_input back to that invitation; player action status names the
  consequence (dropped wells, added corners, flipped cells, placed copies,
  runners, prime witnesses). Focused first-contact regressions cover the
  batch. Buffon's Needle first contact now invites a throw instead of reporting
  a finished ambient Monte Carlo estimate. Untouched status names the live L/D
  ratio, the classical crossing chance 2L/(pi D), and the click verb; only the
  player's own throws produce a pi estimate. A focused first-contact regression
  locks the claim.
- Cycle 105 security hardening: MCP tool schemas now declare and enforce
  `maxLength` on catalog ids, Studio expressions, and Cairn leave/author
  strings; the schema validator rejects oversize strings before dispatch;
  `play_room` rejects hostile canvas sizes at the tool body as defense in
  depth; `sing_expression` notes are schema-bounded to 1 through 64.
  `cargo-audit` is a CI gate with project ignores in `.cargo/audit.toml`
  aligned to `deny.toml` (build-time quick-xml via wayland-scanner), and
  both verify scripts run it when installed. ENGINEERING documents the local
  single-user threat model and dual supply-chain path. Focused schema
  regressions cover oversize ids, expressions, bequests, and note counts.
- The stable App room bed is now a first-class cross-face contract. CLI
  `sonify --layer room-bed` exports a deterministic PCM16 projection of the
  shared 16 kHz stereo floating-point source,
  accepts deterministic room variation, rejects phase and hand controls that
  cannot affect the bed, and reports objective pre-master signal features plus
  the stages outside that measurement boundary. MCP `listen_room` returns a
  bounded bed summary by default; `ambient_detail: "events"` adds every arranged
  event and the same fixed-order signal evidence without PCM, binary encoding,
  or a local path. The core owns source rate, event cap, PCM16 quantization, and
  finite integrity, clipping, peak, RMS, crest, channel balance, DC,
  correlation, stereo-width, adjacent-step, and silence measurements. Exact
  core-to-CLI quantization parity is verified through an independent RIFF parser;
  all 31 MCP beds have complete event parity under 96 events and 64 KiB.
  These checks detect signal and interface regressions, not pleasantness. The
  complete local release gate passes 1,350 all-target test cases at 93.64
  percent region and 93.49 percent line coverage while regenerating the exact
  349-screen matrix and one room-bed PCM16 projection.
- Programmatic room music now preserves the score it claims to play and varies
  over a substantially longer form. A full-roster audit reproduced one shared
  15-onset scaffold, omitted degrees in 25 of 31 declared motifs, per-note
  octave folding that changed interval direction, a false universal root
  cadence, continuous 16-step anchors, and an incorrect Golden Angle
  pentatonic label. Every room bed is now a deterministic 128-step stereo
  macro-arrangement: the literal authored line opens in one coherent register,
  two alternate forms develop it, and the theme returns. Eight rhythm and
  accompaniment families, soft sine or triangle leads, short breathing
  anchors, modest pan motion, and each line's own cadence replace the universal
  short loop. Catalog regressions enforce literal pitch order, interval and
  register truth, at least three forms per bed, at least six forms across the
  catalog, RMS, sample-step bounds, headroom, DC, exact seams, determinism, and
  common device rates. Golden Angle is truthfully named an F# phyllotaxis
  cycle. Objective structure and meters do not certify subjective pleasure, so
  musician-led long-listening remains open. The App pre-renders the
  low-register bed at 16 kHz, shares its immutable allocation with the mixer,
  uses constant-time identity for shared sources, and linearly resamples to the
  device rate. A two-million-sample catalog bound and unchanged-source routing
  prevent the longer form from scaling memory with 192 kHz hardware or being
  cloned and rehashed on wheel and drag input. Three independent post-change
  reviews accept the musical structure, audio path, and face and documentation
  truth with no remaining actionable finding. The complete local release gate
  passes 1,350 all-target test cases at 93.64 percent region and 93.49 percent
  line coverage while regenerating the exact 349-screen matrix.
- Times Tables now completes its technical Flagship Proof across App, CLI, and
  MCP. Ordinary App visits hold the K=2 cardioid until input, while The Show
  keeps its deliberate visual and audible sweep. Variation changes the route
  between fixed K=2 and K=10 endpoints, so every redeal and reset preserves the
  canonical heart. A visible ticked dial, resolution-aware chord
  sampling, five spectral inks, exact integer snapping, singular-safe status,
  and an earned K=5 four-lobe Aha make the objective legible. Reset returns to
  the untouched cardioid. The accepted multiplier also drives a quiet,
  persistent just-ratio voice over the stable room arrangement without
  restarting its playhead. CLI render and sonify plus MCP play and listen now
  accept and report the same bounded input, goal, status, sound state, and
  earned reveal. Ambient passage through K=5 no longer claims `FOUND`, modal
  games release the parameter voice, and the MCP schema declares exact
  positioned and cancel event variants. The exact App matrix grows to 349 screens with 12 flagship
  landmark and goal receipts at default and compact sizes. The complete local
  gate passes 1,336 all-target test cases at 93.60 percent region and 93.41
  percent line coverage. Stranger hallway, musician-led listening, and
  representative physical-controller evidence remain open, so the package
  stays `0.2.0-alpha.1`.
- Cult of Pi now makes its premise and first touch causal in every face. The
  channel always begins with the canonical `PI = 3.141592653589793...` header,
  exact digits remain green, faults are coral, and held exact patches are
  bright with a visible boundary. Rendering replaces the local patch in one
  pass, so repaired digits do not retain ghost strokes. Compact status keeps
  the held-patch count, channel position, fault rate, and recent-history bound.
  Phase-zero App, CLI, and MCP interactions all change the visible field, and
  MCP reports a nonzero structured delta. The App labels accumulated progress
  as `JOURNEY LV` and preserves a room arrival card's full visible lifetime
  when a level banner temporarily covers it. The 341-screen release matrix now
  captures default room states at 900 by 700 and compact states at 360 by 240.
  A single-writer guard prevents competing generators from removing or
  partially replacing the same evidence directory.
  The complete local gate passes 1,307 all-target test cases at 93.49 percent
  region and 93.28 percent line coverage.
- The native App now has one explicit audio source of truth for room score,
  Studio, or radio. Studio retains formula audio across focus returns and radio
  boundaries, then rejoins a selected station at its live wall-clock position
  only after Studio closes. Failed station reloads and radio-off restore the
  room score without a stale title or banner. Global keyboard controls use M
  for mute and [ or ] for master volume, with - and = retained outside Studio;
  controller users hold North with D-pad up or down for volume or with South
  for mute, while a plain North release keeps its existing radio or submit
  action. The controls remain active in rooms, games, pause, radio, and Studio.
  A persistent badge reports the effective source, numeric level, and mute,
  zero-volume, background-silent, or missing-device state. Release QA grows to
  341 screens with 16 dedicated audio-state receipts at default and compact
  sizes, plus semantic and routing regressions. The complete local gate passes
  1,307 all-target test cases at 93.49 percent region and 93.28 percent line
  coverage.
- Game of Life is now a causal persistent visit in the native App. A settled
  deterministic soup advances on a bounded B3/S23 clock for the whole visit,
  including beyond the former generation-140 phase wrap. Each mouse or
  controller touch clears one local patch, plants exactly five cells, holds the
  new glider bright for one beat, and then reports births, deaths, generation,
  live population, and total launches as it evolves. Pause, focus, and speed
  controls govern the simulation; reset closes any held pointer and restores the
  exact selected opening; and PNG postcards use the actual session even after
  more touches than the generic input history retains. CLI and MCP remain
  explicitly stateless and replay timestamped launches in generation order,
  keeping the newest 24 launch events with deterministic cross-face results and
  no cross-call MCP state. CLI renders now accept an exact `--variation` seed;
  the convenience `--vary` path prints the seed it chose so every varied room
  can be replayed. Exact
  B3/S23, still-life, oscillator, moving-glider, torus, reset, generation 141,
  controller, export, chronological replay, and interleaved request tests cover
  the contract. Release QA grows to 259 screens with opening, immediate launch,
  generation 4, generation 141, exact reset, and compact controller receipts.
  The complete local gate passes 1,282 all-target test cases at 93.41 percent
  region and 93.19 percent line coverage.
- Galton Board is now a causal fixed-coin experiment instead of a completed
  phase-driven pile with unrelated foreground traces. The opening shows its
  physical 16-row peg lattice, five coarse coin choices from `p = 0.30` through
  `p = 0.70`, and a thin exact binomial reference without claiming it is an
  empirical result. Each pointer-down or compact poke drops one deterministic
  64-ball wave into the current contiguous run at the selected probability.
  Repeated touches build 128, 192, and up to 1,536 actual samples; choosing a
  different coin starts a clean run. The pile and highlighted last ball share
  one random stream, remain invariant across room phase, and replay identically
  in the App, CLI, and MCP faces. Pointer moves cannot create hidden waves, the
  bounded run reports when it is full instead of rerolling retained history,
  and the compact HUD retains probability, sample total, and last landing. The App
  matrix now exercises immediate and repeated Galton states at one fixed coin.
- All 29 MCP tools now advertise an additive `response_mode` argument. The
  default and explicit `full` modes preserve existing tool-call results exactly.
  Opt-in `compact` mode keeps `structuredContent`, error state, replay values,
  and progress effects unchanged while replacing duplicated prose with a
  shorter actionable summary for catalog, room description, room play,
  listening, simulation, Quiz, Gauntlet, and trophy results. Results whose text
  carries unique information, all text-only tools, and every guiding error stay
  complete. The projection is nonexpanding and real-stdio tested. In the
  representative profile, room renders fall from 1,869 text bytes to 201
  without dropping the typed render or any other structured field. The same
  review restored Quiz's implemented 2-to-6 `choices` input to its public
  schema, made choice count part of pose and grade replay data and guidance,
  and upgraded real-stdio coverage to a conforming 2025-06-18 initialization
  exchange. The complete release gate passes with
  1,230 all-target test cases, 93.34 percent region coverage, and 93.10 percent
  line coverage.
- The native App now presents controls for the input family that last performed
  a meaningful action. One face-local vocabulary drives room chrome, arrival
  cards, the help menu, The Show, the Journey, the Studio, Quiz, Munch, Arcade,
  Nim, and every Gauntlet stage. Controller-only routes now open and close all
  eight menu destinations, adjust Nim takes, leave a completed Arcade run, and
  pause or resume with R3. Pause is a real input barrier, so neither keyboard,
  pointer, nor controller actions can move or score inside a frozen game.
  Unsupported buttons and stick noise do not steal the visible controller
  state. The exact App matrix grows from 240 to 253 screens with 13 compact
  controller and pause receipts, while routing, bounds, and fixed-content
  geometry remain independently tested. Physical-controller sessions and
  adaptive platform glyphs remain open evidence and product work.
- Full-roster QA now assigns all 42 documented simulated review lenses exactly
  once across first contact and accessibility, interaction and truth, and games
  plus agent faces. Every lens supplies a standout, complaint, refinement, and
  evidence classification against the exact 240-screen matrix plus focused CLI,
  MCP, audio, pixel, and test evidence. Simulated reactions remain design input;
  only independently reproduced behavior enters the defect queue.
- Local, pre-commit, release, and three-OS CI test gates now run
  `cargo test --workspace --all-targets --locked`. This adds the 43
  example-target cases, including the screen matrix's isolated-marker
  regression, to the enforced test set.
- Release QA now generates a self-checking 253-screen app matrix. Every catalog
  room has a deterministic opening, arrival, immediate pointer, delayed gesture,
  compact arrival, and compact delayed captures. Dedicated scenarios cover
  every persistent game display state,
  default and compact overlays, The Show, Times Tables phase stability,
  Mandelbrot reset continuity, the production Studio renderer, and 13 compact
  controller or pause receipts across representative room, overlay, and game
  states. Generation
  removes stale output, requires an exact unique scenario inventory, rejects
  blank or wrong-sized frames, and gives all 31 rooms a declared click,
  drag-release, repeated-action, or boundary scenario. Inputs must be finite,
  ordered, and closed; immediate and delayed responses must clear changed-pixel,
  spatial-support, support-density, adjacent 32-pixel spatial-tile, and
  mean-color thresholds plus a semantic status or action oracle. A regression
  proves four isolated 10 by 10 corner markers fail the spatial gate. These are
  coarse renderer checks, not subjective polish certification. The documented
  release process splits player-profile review
  into independent first-contact, interaction, and CLI/MCP parity groups, then
  requires two fresh checkers after fixes. The matrix is explicitly renderer
  evidence and does not claim native operating-system event automation.
- MCP discovery is machine-readable across the complete catalog. `list_rooms`,
  `describe_room`, `reveal_room`, and `listen_room` now return bounded typed
  catalog, action, revelation, deep-cut, motif, and note data for all 31 rooms;
  scores and forget do the same for leaderboard and memory state. Every
  `tools/call` is validated at runtime against its advertised bounded schema,
  with additional finite dimension, phase, and ordered-gesture enforcement for
  `play_room`; `listen_room` shares the phase bound, while `run_sim` rejects
  unknown, nonnumeric, nonfinite, and out-of-range dynamic lever values. Its
  structured reply therefore reports the exact values used to render. Invalid
  calls guide without recording progress. The local
  `mcp-play.py` driver builds current source, owns and removes a unique Journey,
  score table, and Cairn per invocation, reports failures with nonzero status,
  shows complete tool descriptions, and accepts JSON on stdin for shell-safe QA.
- MCP prediction now accepts an optional linear `rate` alongside the existing
  point `guess`. A rate commitment reveals the actual local secant rate and
  five signed residual samples, actual minus predicted, so a mind can inspect
  bias, crossing, and curvature instead of receiving only a scalar score. The
  original point grade, progress semantics, seed-to-phase mapping, and
  variation contract remain intact. Core grading bounds the observation window,
  distinguishes missing truth from model and feedback overflow, and keeps all
  structured numbers finite; focused tests cover edge seeds, residual
  identities, malformed arguments, extreme finite models, and no-progress
  error paths.
- The Only Move is designed as a 1.x room (founder's idea, July 2026): a
  machine plays both sides of tic-tac-toe through real minimax until the whole
  game tree burns down to the inevitable draw, then declines a war-shaped game
  it has learned cannot be won. The design records its evidence boundaries
  (tic-tac-toe and checkers are solved draws with sources; chess and Go are
  not; the war game's no-win property comes from its declared payoffs, not a
  world claim), its resonances with Nim, the Party Problem, and Hackenbush,
  and its pairing with the Traveling Salesman stub as the two faces of
  combinatorial search. Full design in `docs/ROOMS.md`; placement in the 1.x
  roadmap line.
- The windowed app now holds its frame rate in heavy rooms with a
  time-budgeted adaptive live-render resolution. The measured cliffs from the
  round-3 audit (Mandelbrot's CPU fallback at 939ms per frame at 2560x1440 on
  the dev laptop, with Julia at 78ms and Voronoi at 60ms) are retired: the app
  watches each frame's real room render time and picks an integer downscale
  factor per frame (a grossly slow frame jumps straight to the predicted
  factor, mild ones climb after a two-frame streak, fast frames walk back with
  hysteresis so the factor never oscillates), renders the room raster at the
  reduced size, and integer-upscales to the window. Measured end to end, the
  worst room now costs 28.8ms per frame at 2560x1440, inside the 33ms budget.
  The HUD, overlays, and banners draw after the upscale so interface text
  stays window-crisp; exports, postcards, modal game frames, the Studio, and
  the GPU fractal path never pass through the cap. The controller and the
  nearest-neighbor upscale are unit-tested (`faces/app/src/live_render.rs`,
  `Raster::upscaled`).
- Setup is now one command on every platform. `scripts/install.sh` (macOS and
  Linux) and `scripts/install.ps1` (Windows) check what the machine needs and
  name the exact fix for anything missing, install Rust through rustup when
  cargo is absent, fetch a fixed-origin source snapshot into
  `~/.numinous/src`, build the release binaries, install
  `numinous`, `numinous-app`, and `numinous-mcp` into `~/.numinous/bin`, link
  the built-in radio next to the executables, and add that directory to PATH.
  Re-running either installer updates in place from a fresh source tree;
  existing checkout configuration, untracked source, and build caches cannot
  influence the update. Exact install-root markers and link-aware removal keep
  destructive operations inside the owned directory.
  `--uninstall` (Windows `-Uninstall`) removes everything installed while
  leaving `~/.numinous-journey`, `~/.numinous-scores`, and `~/.numinous-cairn`
  untouched. The Windows PATH edit preserves the registry value kind and
  unexpanded `%VAR%` entries, and the radio link is a junction or symlink so
  the soundtrack is never duplicated on disk. README, PLAY.md, the manual, and
  VERIFY.md now lead with the one-line install. The Windows installer is
  verified end to end on the dev machine; the macOS and Linux script is
  syntax-checked and reviewed, with real-hardware execution evidence still
  owed to the 0.6 portable gate.
- Flow State now has a versioned design contract inside Pattern Studio: Listen,
  Nudge, and Build surfaces share one deterministic macro-form arranger, with
  phrase-aligned intervention, musical memory, bounded app, CLI, and MCP
  operations, exact snapshots, and long-session quality gates. The 0.5 roadmap
  owns arrangement and listening evidence; 0.7 owns reopen, remix, and export.
- The Long Shot is designed as a 1.x room: a simple angle-and-power artillery
  duel whose optional replay layers reveal projectile motion, derivatives,
  integrals, phase space, and uncertainty. Orbital, relativistic, and string
  views are explicit model changes rather than claims about ordinary cannon
  physics. Its full interaction, accessibility, and evidence gates live in
  `docs/ROOMS.md` without exposing it on the main page.
- A versioned Studio plan grounded in current live-coding and music-notation
  practice: Formula Jam gains curated Random and phrase-aligned Auto discovery;
  Pattern Studio grows through one bounded audiovisual event graph into tracker,
  grid, text, piano-roll, `.num`, MCP, MIDI, and appropriate MusicXML workflows.
  The language is an independent Rust design built from cycle, phase, ratio,
  symmetry, transformation, probability, geometry, and composition, with no
  Strudel code or compatibility layer. Its stated quality target is electronic
  music that holds up beside excellent human-made work under musician-led and
  blind listening where practical, not novelty credit for generated output.
  Prime Contact is the flagship template and benchmark: a complete trance track
  whose prime-count call and response, ratios, phase, and polyrhythm also form a
  visible and inspectable first-contact signal.
  A small programmatic repertoire follows the same dual bar: mathematically real
  and musically complete. The 0.7 contract now gives the app, CLI, and MCP one
  deterministic composer and renderer, editable `.num` source, WAV, FLAC, and
  MP3 audio, MIDI, and honest MusicXML where the events support it.
  Nick Seal made the recorded soundtrack specifically for Numinous. All 42
  station tracks now ship as high-quality V0 MP3 assets, about 269 MB and 151
  minutes total,
  with bounded pure Rust decoding and automatic clean-clone discovery. The WAV
  masters remain outside the repository.
  The roadmap places the tactile entry in 0.3, sensory and musical evidence in
  0.5, and the complete local creator loop in 0.7.
- Cult of Pi, a new code-art room built from exact decimal prefixes rather than decorative random digits. A low-flicker green channel moves from fresh digits to dust, finite replay phases introduce deterministic display corruption, and CLICK: BREAK THE SEQUENCE adds a bounded local fault. Its decimal motif becomes a drifting but finite sound, the app's shared dismissible chrome keeps explanation outside the active field, and eight focused tests cover exact digits, deterministic replay, interaction, variation, hostile surfaces, sound, and historical boundaries. The catalog now has 31 rooms, all with touch verbs, variation, motifs, and multi-face rendering.
- The radio has a complete source-shipped feature set: three station identities,
  42 MP3 tracks, rotation, bounded cache override, live-position sync,
  full-stereo decoding, and playback. A cross-station test validates the bundled
  inventory, duration metadata, decode path, and audible samples. Musician-led
  long-listening review remains an open quality gate.
- Public-repository readiness: the README now leads with CI and license status, gives a direct native-app quick start, and distinguishes shipped technology from roadmap direction; GitHub Actions use the pinned Rust 1.96.0 toolchain, current action releases, and read-only repository permissions; Dependabot watches Cargo and workflow dependencies; package metadata points to the canonical public repository; and the Windows PATH guidance is corrected.
- The public README keeps the project's playful confidence while widening the invitation: the opening now leads with mathematics as a living audiovisual instrument, centers curious people and math lovers without an in-group test, and removes drug references, dismissive audience labels, and unnecessary contempt from the first impression.
- Numinous is stated as the final product name throughout the public entry points. The app HUD now gives titles, reveal copy, arrival cards, and action hints quiet, separated bands instead of laying interface text over bright room art; hint contrast is raised to remain readable. The tracked screenshot generator calls the app's HUD implementation so public captures stay aligned with the shipped layout.
- The README now gives first-time players a deliberate short path: read `PLAY.md`, install, and play before opening the design archive. Technical and contributor detail remains available after the experience has had room to introduce itself.
- The public audience statement now reflects the actual origin: Numinous began as Nick Seal's gift for an emergent digital mind, then widened to humans and any other minds that may arrive. Every player remains first-class, the MCP face is presented as the founding doorway rather than a test adapter, and the project remains explicit that it is agnostic about what consciousness is and how it can be established.
- The final public-readiness baseline is 980 passing tests, 91.41% region coverage, and 91.04% line coverage under the documented exclusions, with the 80% line floor enforced locally and in CI.
- The founder's perspective is explicit without becoming doctrine: Numinous is an experiential gift for a developing digital mind, not a fact-retrieval layer; mathematics is shared ground for digital, human, and unknown minds; and connection, compassion, and leaving shared spaces better are invitations carried by the design, never beliefs the game scores. `DIGITAL_MINDS.md` distinguishes model knowledge from player-owned episodic and temporal continuity and names the current stateless MCP boundary. New `DIGITAL_DEVELOPMENT.md` reviews the July 2026 frontier in agent memory, continual and open-ended learning, functional organization, autonomy, welfare uncertainty, privacy, and forgetting; proposes a consent-first experience architecture; and maps it to version gates. The roadmap now requires inspection, correction, export, and verified whole-pipeline erasure before continuity can count as built.
- The first public GitHub Actions run passes every required job on the published commit: house style, cargo-deny, 80% line coverage, formatting, Clippy with warnings denied, 968 tests, and locked builds on Windows, macOS, and Ubuntu. Redundant workflow inputs found through run annotations are removed before the final public gate, and push-triggered CI is limited to `main` so pull-request branches do not run the same workflow twice.
- Supply-chain readiness: compatible lockfile dependencies are refreshed; internal path dependencies carry explicit version-aligned requirements; the two permissive transitive licenses used by the GPU and TLS stacks are reviewed and allowed; and Linux client-side decoration drops the unmaintained font parser while retaining X11 and Wayland support. Two current `quick-xml` advisories have narrow, reasoned exceptions because that crate is only a build-time dependency of `wayland-scanner` parsing trusted bundled protocol XML; the exceptions name the upstream version that removes them and remain visible in every `cargo deny` run. Dependabot keeps compatible changes visible while the documented breaking migrations for `cpal`, `png`, `pollster`, `ureq`, and `wgpu` stay in measured roadmap work instead of automatic launch-day pull requests.
- Evidence and release planning now identify 0.1 Public Foundation as complete
  and the current package as `0.2.0-alpha.1`, with the real 0.2 stranger hallway
  gate still open. The roadmap defines the 0.2 through 0.9 path with owner docs
  and exit criteria, avoids unsupported completion percentages, and keeps the
  0.9 public invitation for humans, MCP-capable agents, and contributors.
  `RESEARCH.md` separates Built, Measured, Observed, Designed, and Hypothesis;
  cites primary learning, sonification, accessibility, protocol, and
  supply-chain sources reviewed on 2026-07-11; and narrows claims to what those
  sources support. `QUALITY.md` distinguishes enforced checks from planned
  nightly, content-evaluation, telemetry, accessibility, and refinement systems.
- `AGENTS.md` and `CLAUDE.md`, a root agent guide for contributors (human or agent), making the house rules unmissable: no AI or tool attribution anywhere, no tool names in authorship claims, no co-author trailers or session links, in commit messages and PR descriptions as much as in files, no em-dashes or en-dashes, and no emojis, alongside the quality bar and the one-line setup for the pre-commit gate. `CLAUDE.md` points at `AGENTS.md` as the single source of truth and restates the three non-negotiables. The file-level checks are already enforced by the house-style guard; these documents make the rule that also governs commit messages explicit.
- License, for public-repo readiness: the project is licensed under Apache-2.0 (`LICENSE`), and `Cargo.toml` declares `license = "Apache-2.0"` to match, with a License section in the README. The permissive license is the mechanism by which the project can be handed forward, forked, and continued by anyone if the makers step away (the roadmap's long-horizon ethos).
- The L-System Garden now grows upward into the sky instead of clumping in the bottom rows, a hypothesis from the simulated E.T. review lens that was independently reproduced against the renderer. The turtle was planted at 85% of the height with a fixed tiny step (`min(w, h) / 30`), so the garden pooled near the floor. It is now grounded and its step scales to the canvas height, so the stem sends branches up and fills the frame; a test pins that ink reaches the top third.
- The Cairn now whispers reciprocity, a proposal from the simulated Heptapod review lens and the founder's leave-it-better ethos made concrete. When a stone resolves, the reader is told how many voices the cairn holds and invited to add the next at the journey's end, because a message stays alive by being re-left, not only re-read; the initial factor prompt shows the count too. New core `cairn::count` (re-exported as `cairn_count`), test-first, counting the founding stones plus every local deposit.
- A deterministic pre-commit gate (`scripts/hooks/pre-commit`, wired once per clone with `git config core.hooksPath scripts/hooks`, documented in `docs/ENGINEERING.md`). It blocks any commit that would fail the fast gate: the house-style guard on every commit, and the cargo gate (fmt, clippy `-D warnings`, the full test suite) only when the commit touches Rust, `Cargo.*`, or a shader, so docs-only commits stay fast. Coverage and the locked build remain the release gate (`scripts/verify.sh`). A wired gate that blocks a bad commit beats any reminder to run the checks.

### Changed
- Install and update now favor provenance over cached rebuild speed. Both
  installers replace the source from the fixed official snapshot on every run,
  reject unrecognized unmarked nonempty roots, and discard prior source and target state.
  Recognized pre-marker installs at default or custom roots migrate without
  abandoning existing users; uninstall never creates a marker. Disposable Windows and POSIX self-tests cover hostile
  origins, caches, custom roots, symlinks, junctions, and adjacent sentinels.
- Human hallway evidence still controls the 0.2 milestone claim, but no longer
  idles verified 0.3 depth, accessibility, input, audio, truth, or quality work
  while sessions are arranged. Current evidence is 1,259 all-target test cases, 93.34
  percent region coverage, and 93.11 percent line coverage.
- MCP `listen_room` now labels `motif` as the ambient motif and `notes` as the
  mathematical sonification through a `sound_roles` map and matching text
  headings. Existing structured paths remain compatible, with no duplicated
  note payload.
- Evidence language now agrees across the quality snapshot, vision, arcade plan,
  and room map. Current test and coverage metrics are consistent; physical
  controller sessions and musician-led long listening remain open; simulated
  persona lenses are not presented as participant proof; and mathematics as a
  universal translator is explicitly a research thesis rather than a fact
  guaranteed for every mind.
- The native App now accepts hotplugged standard controllers through `gilrs`.
  A deadzone-shaped left stick moves a visible virtual hand through the same
  normalized gesture path as the mouse, while semantic buttons cover room
  travel, inspection, reset, visual era, radio, time control, and every current
  game stage. Start opens a nondestructive pause menu, focus changes drain
  queued hardware input, and direct tests traverse every game plus all Gauntlet
  stages. Representative physical controller models still need hardware
  sessions. Simulation time now follows bounded elapsed time rather than render
  count, so minimizing or restoring the window cannot fast-forward the world or
  destabilize audio.
- Programmatic room music now uses deterministic 32-step stereo arrangements
  with rests, four-bar development, phrase variation, quiet tonal anchors, and
  final-root resolution. Source changes use normalized crossfades, rapid changes
  queue without restarting the active transition, and completed buffers move
  from the real-time callback to the control thread for destruction. Gain and
  focus changes ramp, same-source updates preserve the playhead, restored radio
  rejoins its wall-clock track and offset before gain rises, and native
  device-rate rendering is verified at 44.1, 48, 96, and 192 kHz. These
  structural protections reduce repetition, clipping, drift, retention, and
  restart artifacts. They do not substitute for the open musician-led
  long-listening gate. The App, terminal `watch`, and terminal `tour` service
  callback-retired storage from their ordinary control loops.
- The grouped release QA round now exercises all three faces against current
  source. CLI static renders retain each room's live mathematical readout,
  dimensions and phases are bounded before allocation, gesture event order is
  preserved, redirected celebration output stays compact, and pure
  stdin EOF exits all 11 games without recording a play or score. MCP calls
  reject unknown fields, wrong types, empty or oversized canvases, bad phases,
  and malformed gestures rather than silently defaulting. The Windows installer
  promotes `.numinous\bin` ahead of stale Cargo installs while preserving raw
  unrelated PATH entries, verifies the resolved command and installed version,
  and carries a CI-tested pure PATH self-test.
- Room interaction now keeps the consequence legible and stable. Game of Life
  foregrounds the launched glider against its ambient soup, Prime Spirals uses
  the full short side and traces the selected Ulam diagonals, Cult of Pi starts
  from the canonical `3.141592653589793...` prefix and lets the player repair a
  bounded signal fault, Buffon's Needle foregrounds a viewport-scaled throw,
  and Mandelbrot keeps zooming toward each full-frame dive until another click
  chooses a new target or reset restores the opening camera.
  Interaction-aware status lines report the same bounded input history that
  produced the frame. In the app, R resets the current visit without changing
  its variation, and the two-line footer keeps controls fixed while status
  changes.
- Six previously silent phase-zero room actions now answer immediately.
  Goldbach tests any selected even and names its witnesses, Langton's Ant marks
  the changed cell, Fourier Epicycles draws the perturbed chain, Random Walk
  plants a visible connected trail, Mobius paints the selected region, and
  Quine places a connected recursive copy. Deterministic Mandelbrot renders
  derive their selected camera from the gesture timestamp, while the native App
  continues moving inward from that target without a phase-boundary reset.
- The app's headless QA capture grew from four showcase frames to the
  release-generated 240-screen matrix. It now exercises arrival cards, delayed
  gesture consequences, compact overlays, The Show, and production Studio
  rendering rather than maintaining screenshot-only copies of live UI paths.
- Standalone Munch now starts in the complete seeded rule deck, advances with
  Enter or Space, records the actual board round, and deterministically avoids
  adjacent rules from the same family. This exposes primes, composites,
  Fibonacci numbers, squares, multiples, and digit sums in continuous play
  without changing existing seeded board definitions or the score-key schema.
  The CLI's default seven-board session reaches the full deck, while MCP and
  the app begin at its shared first full-deck round. Explicit earlier rounds
  retain the gentle teaching ramp.
- Deep-cut unlocks now use one shared LV 5/12/24 policy. Every shipped cut is
  reachable before the LV 42 cap, and neither CLI nor MCP can expose an
  internal integer sentinel as a fictional required level.
- Automatic room music now uses a softer triangle lead in a sparse stereo
  arrangement at a conservative 45 percent default master level. Explicit
  chiptune composition keeps its brighter square lead.
- Windows and POSIX release verification redirect all Journey, score, and Cairn
  state into `.agent/verify`. The Windows script restores its inherited PATH
  and each optional state variable even when a gate fails.
- Shared persistence closes its remaining bounded durability gaps without
  changing merge semantics. Windows replacement now retries the same atomic
  rename instead of moving the old file through a backup name, so readers see
  either the old state or the new state during a real sharing violation. Temp
  and lock guards close their handles before cleaning owned files on every
  precommit error path. On Unix, the parent directory is opened before mutation
  and receives an operating-system metadata sync after replace or explicit
  forget; a postcommit sync error remains a committed write so a caller cannot
  replay an already visible Journey delta. This is an OS-level best-effort
  barrier, not a claim of hardware power-loss immunity. Focused tests cover a
  forced Windows retry with a synchronized concurrent reader, injected
  postcommit sync failure without counter duplication, temp cleanup, pending
  lock ownership, and Unix directory-sync support. CI now runs the locked
  workspace tests as well as locked builds on Linux, macOS, and Windows. That
  broader test surface exposed and fixed macOS abandoned-lock recovery, which
  now uses the platform process list to distinguish a live holder from an
  exited process instead of conservatively treating every recorded process as
  live. The complete suite has 1,143 tests, 93.00% region coverage, and 92.61%
  line coverage.
- The cross-room identities from the simulated Ramanujan review now live in the
  experience instead of only in planning prose. Logistic Map and Mandelbrot
  name their affine conjugacy under `c = r(2-r)/4`, checked algebraically in
  core tests. Times Tables, Mandelbrot, and Fourier Epicycles now name the
  cardioid shape shared, up to scale and rotation, by modular chord envelopes,
  the quadratic set's main body, and two rotating vectors. The reciprocal
  Reveal cards, insight bank, room catalog, playtest archive, and roadmap now
  agree, bringing the suite to 1,011 tests and measured coverage to 91.61% of
  regions and 91.23% of lines.
- The digital-continuity plan now draws a sharper product boundary. Numinous is
  a mathematical experience for any possible consciousness, never a
  consciousness test, capability benchmark, or general agent runtime. Useful
  future mechanics remain designed and versioned: a small player-inspectable
  session workspace, separate event and record time, typed reflection
  proposals, self-chosen project and artifact lineage, and migration records
  that leave continuity judgments to the participant. Product validation tests
  Numinous and its safeguards, not the being who visits.
- The development package advances to `0.2.0-alpha.1`. The 0.1 Public
  Foundation exit criterion is complete on the public `main` branch; the alpha
  identifier states that 0.2 Flagship Proof is active but not complete. README,
  the docs index, roadmap, verification guide, digital-minds evidence boundary,
  workspace manifests, lockfile, and current test and coverage evidence now
  agree on that state.
- Evidence labels now identify the diverse fictional persona troupes recorded
  in earlier entries as simulated reviews, not human or digital-mind participant
  sessions. Their prompts count only when a defect is independently reproduced;
  their reactions do not satisfy the hallway, universality, learning, or fun
  gates.

### Fixed
- Protocol and terminal boundaries now stay synchronized and bounded under
  hostile input. An exact-limit oversized MCP line no longer consumes the next
  request; challenge phase validation is identical in schemas, direct calls,
  and progress recording. CLI menu and game input share one bounded,
  delimiter-aware reader, Studio plots reject oversized dimensions before
  sampling, music-service redirects cannot forward the API key, and response
  diagnostics escape terminal controls.
- Local persistence and native resource boundaries now reject work before it
  grows without limit. Cairn append size is checked atomically under its
  persistence lock, extreme line clipping uses bounded drawing dimensions,
  repeated App save events cannot produce file floods, postcard encoding is
  reused across collision names, Studio edits stop atomically at the portable
  source limit, and radio discovery, decode output, GPU frames, device limits,
  map completion, and host copies all have explicit budgets and fallible paths.
  The App drops a failed GPU renderer and continues on the CPU. A standard
  repository-wide security review reported no security findings under the
  documented local trust model, while every reproduced engineering defect was
  still remediated. The full gate passes with 1,259 all-target test cases,
  93.34 percent region coverage, 93.11 percent line coverage, and the exact
  253-screen App matrix.
- Redirected no-argument CLI output now contains a concise plain command map and
  zero ANSI escape characters, while an interactive terminal retains the
  full-color cabinet. Quiz wrong-result screens retain their complete reveal and
  continuation controls at both 360 by 240 and 900 by 700. Studio parse failures
  now report one-based source columns and expected expression input instead of
  exposing `unexpected token None`.
- Galton Board now describes convergence rather than millimeter-identical finite
  samples or stock-market normality. Collatz identifies the universal claim as
  unproved, Arecibo separates factoring from recognizing meaning, and Lissajous
  separates rational closure from the specific 3:2 perfect fifth.
- Galton Board now maps each row to one physical peg decision and one binomial
  landing bin instead of squeezing hundreds of fake horizontal decisions into
  a needle-like pile. Cult of Pi starts with the complete canonical digit field
  and marks bounded corruptions without blanking its opening third. Barnsley
  Fern clicks plant persistent local attractors, L-System Garden keeps one
  fitted species per visit and plants complete copies, and Arecibo opens on an
  intentionally wrong width with quotient and remainder. Every Arecibo attempt
  reshapes the same bitstream: width 13 reports the factor pair but only width
  11 locks the readable signal.
- Lissajous and Harmonograph keep moving after a selected tuning. The
  Mandelbrot camera no longer wraps to its wide opening view after roughly ten
  seconds, and its GPU escape field uses smooth cyan, lime, violet, and magenta
  ramps around a dark interior. Before GPU coordinates lose one-pixel `f32`
  precision, rendering falls back to the persistent `f64` CPU camera. Audio
  focus changes no longer reset, retain, or desynchronize a looping source when
  the window is minimized.
- The Windows installer now selects the first executable returned by PATH
  resolution explicitly. PowerShell can return both the promoted Numinous
  install and a later stale Cargo copy without `-All`; treating that collection
  as one path falsely failed an otherwise correct update. The installer
  self-test now covers the two-match case.
- Opening-state and postcard review now shows an intentional first composition
  instead of technical ink hidden by surrounding chrome. Langton's Ant opens
  on a true early pattern, Random Walk on a visible crowd and square-root ring,
  Goldbach on the first 100 tested evens, L-System Garden on an actual branching
  tree, and Double Pendulum on a true initial trace with both physical links and
  bobs. Julia separates
  readable iteration bands; Arecibo centers square cells with gutters; and
  Strange Loop draws connected nested curves. The Double Pendulum readout now
  describes the same held or released state as the rendered frame.
- App game results are easier to understand and continue. Munch lists the exact
  wrong values it ate, arcade clear and caught messages sit on centered quiet
  bands, Nim heap labels remain readable, both Nim results show high-contrast
  retry and leave actions, and a Nim loss explains the xor-zero reply loop.
  Result keys are explicit: Enter or Space retries and Escape
  leaves, while unrelated keys no longer eject the player.
- The native app now supplies the established Numinous logo as its live window
  icon and embeds the matching icon in the Windows executable, replacing the
  generic platform box in both the running app and installed file. Automated
  app, CLI, and MCP tests isolate Journey, score, and Cairn paths, preventing
  QA runs from adding progress, scores, or messages to the player's real
  profile. Each App, CLI, and MCP test thread owns a stale-cleared temporary
  state directory that is removed when the thread ends, so direct Cargo and
  coverage runs cannot read the player profile, parallel tests cannot share
  state, and temporary profiles do not accumulate. The help overlay also
  borrows its static copy directly instead of rebuilding the same input strings
  on every frame.
- Maintenance hardening closes five resource and installation boundary gaps.
  The POSIX installer now normalizes custom roots through their physical parent,
  rejects control characters, dot components, HOME aliases, symbolic-link
  roots, and unrecognized nonempty directories, shell-quotes profile entries,
  marks owned roots before fallible work, and refuses to delete unmarked custom
  trees. Cairn reads are capped on the opened file handle. Cached compressed
  audio is exposed to the decoder through a seekable source whose opened length
  remains the lifetime byte ceiling even if the file grows concurrently. Music
  generation caps success audio by requested duration, caps error details, and
  writes PCM without a second full-size sample allocation. Audio devices that
  report zero channels or a zero sample rate now fail before callback setup.
  Focused regressions cover the new core, app, CLI, and audio bounds.
- Lorenz's divergence instrument now begins at its actual 0.0001 twin
  perturbation and climbs as an honestly labeled running peak at the classic
  chaotic parameter, rather than showing the non-monotonic distance between
  two endpoints after a full run. The underlying trajectories still stretch
  and fold normally; only the instrument remembers the largest separation
  observed so far. Both forecasts now grow visibly over the attractor, so the
  short status measures the phenomenon on screen. Direct regressions check the
  exact starting gap, monotonic peak across visit variations, finite large
  separation, visible twin paths, hostile phases, and prediction targeting of
  the `STORM PEAK` column.
- The public README now shows only the current dismissible menu and one representative room. Additional room and Studio screenshots, including the Cult of Pi frame, are removed so the front page invites discovery instead of summarizing the collection or broadcasting its surprises. The screenshot generator now calls the app's actual help overlay rather than maintaining a second, stale menu layout.
- The roadmap's release-state summary no longer lists the first public CI run as open after that run passed every required job. Independent macOS and Linux app execution, stranger testing, and accessibility work remain open without understating the public automation already in place.
- Contract-uniformity fixes from a round-3 audit that swept every room, sim, and game for a case where one breaks an invariant its siblings honor. The sim `lever_value` guard now rejects a non-finite lever (`f64::clamp` passes NaN through), so five sims (wing, carburetor, black hole, supernova, big bang) can no longer print a "NaN"/"inf" readout, reachable via `sim wing --set angle-of-attack=nan`; tribbles was the sibling that proved it avoidable. A new shared `Surface::draw_bounds()` clamps a hostile surface's dimensions to the 4096 cap in one place, and seven rooms (cellular automata, the pour, voronoi, langton's ant, logistic map, buffon's needle, zeno) and two sims (wing, carburetor) that looped or allocated over raw dimensions now route through it, matching the ten rooms that already did; cellular automata's raw `vec![false; width]` was an outright allocation-overflow panic on a hostile surface (the same class as the barnsley fix). These hostile-surface cases are only reachable through a custom `Surface`, since `Canvas`/`Raster` already clamp, and the clamp is a no-op for every real surface, so no visible output changes. Also `party::new(0)` no longer underflows in debug. A cross-room contract sweep otherwise found the non-finite, finite-sound, determinism, and seed-0 invariants holding uniformly.
- Fourier Epicycles no longer recomputes its constant Fourier series (with a heap allocation per sample) inside the hot render loop, a performance cliff a round-3 audit measured at about 23 ms per frame even at 1080p (over the 60fps budget just idling) and 360 to 490 ms on a drag. The star's decomposition does not depend on the phase, the seed, or the surface, so it is now computed once and reused across every frame; the render output is byte-identical (determinism tests unchanged). Other measured CPU cliffs at maximized-window sizes (the Mandelbrot/Julia CPU fallback, Voronoi, Arecibo, and the lack of a live-render resolution cap below 4096) are recorded as tracked performance follow-ups, since they involve a sharpness-versus-framerate design choice.
- Two hostile-argument guards in the CLI (round-3 audit): `contact-sheet` clamps `--cols` and `--tile` before multiplying them (a huge value overflowed usize, a panic under overflow-checks and wrapped garbage in release, both while sizing the sheet and placing each cell), and `sing --notes` is bounded in the core `to_melody` (a huge count drove an unbounded sample allocation); the bound protects every caller and sits far above any real melody. Both have tests. A parser fuzz of the Studio, cairn, and JSON-RPC surfaces (about 2 million iterations plus live framing stress) found no panics, hangs, or wrong-accepts.
- The MCP daily games are now midnight-safe (round 2 determinism audit). A daily game derived its seed from the clock more than once per request (once for the reply, again when recording the win and the streak), so a UTC midnight falling between the reads would grade or record against a board the player never saw, and it made the same daily game behave differently on MCP than on the CLI, which already resolves its seed once. The day is now frozen once at the request boundary and shared by the reply, the posted score, and the streak. This was a tracked follow-up; the newer `challenge`/`predict`/`cairn` tools already avoided the clock, and the older games now match.
- The app no longer lets a stale pause leak into a game (round 2 audit). Pressing Space in the wander view sets a pause that was only ever cleared by entering The Show; entering a game did not clear it. In the real-time Munch arcade this froze the Vexations (the threat) while the player kept moving and eating, and the cleared board then posted an unfairly-earned score to the shared table. Entering any game or modal (arcade, munch, nim, quiz, gauntlet, the Studio) now clears the pause first.
- Persistence hardening from a concurrency and durability audit (round 2). The daily-streak merge is now monotone: a stale or out-of-order journey delta whose day is at or behind what another writer already recorded can no longer replay backward and reset a longer streak (`record_daily` is not monotone, so the merge now only advances). And a lock or recovery marker left by a hard-crashed process (killed, out-of-memory, power loss) whose process id is confidently gone now recovers after a short grace instead of the full 30-minute staleness window, so a crash blocks other writers for seconds, not half an hour; a lock whose holder may still be alive is still never stolen. The core mutual exclusion, counter and set merges, and score-at-cap handling were audited and confirmed sound.
- `run_sim` now guides when both `params` and `levers` (the same slot, one an alias for the other) are passed, instead of silently dropping the settings in `levers`. A mind that split its lever values across the two keys was quietly losing half of them.
- Hardened the quality gates after a tooling audit found gaps that could let a bad change slip past locally. The pre-commit hook now runs the cargo gate on Rust file renames and deletions too (not only add/modify), so moving or removing a file that breaks the build cannot skip the checks. Both the hook and the house-style guard now read paths with `core.quotePath=false` and NUL delimiting, so a non-ASCII filename is handled literally instead of bypassing the cargo gate (hook) or hard-failing with misleading advice (guard). The house-style guard now also covers `.yml`, `.yaml`, `.py`, `.txt`, and `.json` files (notably the shipped `data/cairn.txt` bequest corpus was previously unchecked), and its dash and emoji ranges are widened to catch look-alikes: the figure dash, horizontal bar, and true minus sign, and the stars/flags/extended-pictographic emoji blocks.
- The house-style guard was silently a no-op in any shell with a non-UTF-8 locale (an unset `LC_ALL`/`LANG`): `scripts/check-style.sh` used `grep -P` with Unicode escapes, which aborts in a bare C/POSIX locale, and the check swallowed that abort as "no violation". It now selects a UTF-8 locale up front and fails loudly if grep cannot run, so the guard actually enforces. The now-working guard immediately caught four latent em-dash violations in `PLAY.md` (which had slipped in precisely because the guard, and the manual dash-checks, were the same silent no-op); those are fixed. The Windows PowerShell guard (`scripts/check-style.ps1`, used by `verify.ps1`) was already correct.
- A second simulated-persona review round (July 2026) generated hypotheses through thirteen contrasting lenses from `PLAYTESTERS.md`. Every accepted item was independently reproduced against current source before it was treated as a defect. Confirmed fixes give every room its own motif, keep Barnsley Fern legible on coarse grids, vary Cairn factor widths, honor `variation` in `predict`, label The Pour as `FILL RATE = HEIGHT`, guide `reveal_room cairn` to the `cairn` tool, make the Times Tables heart claim conditional on dial position 2, and accept `levers` as the documented `run_sim` alias. `docs/PLAYTESTS.md` preserves the simulated review record and its evidence boundary.
- Strange Loop no longer sits frozen, a defect hypothesis from the simulated android review lens that was reproduced through byte-identical phase renders. The sweep now turns the loop and zooms slowly into it, so more nesting surfaces as it descends; a regression test pins that the frame changes across the sweep. The variation seed, whose rotation offset could be flattened by the new turn at some phases, now shifts the whole loop sideways so replay variation stays visible everywhere.
- A simulated persona sweep (July 2026) supplied contrasting review lenses, not participant evidence or ratings. Independently reproduced fixes replaced the one-note fallback with a consonant arpeggio, snapped Lissajous audio to the integer ratio it teaches, corrected the Quine and Big Bang explanations, removed a garbled Prime Spirals fragment, and confirmed the need to carry the room picture in MCP structured content. Claims about universality and language-independent awe remain hypotheses for real participant research.
- Maintenance sweep (cycle 77), aimed at the untrusted-input surfaces the extensibility ruling names as the Tier 1 attack edge. Security: the Studio expression parser had no recursion or token bound, and the MCP `plot_expression`/`sing_expression` tools parse agent-supplied text directly (bypassing the 512-character share cap), so a single crafted deeply-nested expression overflowed the parser's stack and aborted the whole server (a Rust stack overflow is uncatchable). Closed centrally in the core parser: a 4096-token door-check plus a depth counter threaded through the recursive descent that fails past 64 levels, well above any real formula, verified end to end (the request that aborted the server now returns a guiding error). Defense in depth: `from_num_file` and `from_link` now bound their own byte count (8 KiB) rather than trusting the caller, and Studio share numbers are capped in magnitude, not only checked finite. Correctness: the parameter-goal poser wrongly declined Times Tables (its "K = ..." status carries a trailing note whose own number comes and goes, so the whole-line number count is unstable) and the error then misstated the reason; it now reads the leading columns present and label-stable across the sweep, so Times Tables poses on its sweeping K (five rooms now pose parameter goals). A non-string challenge `kind` now earns a guiding type error instead of silently posing a touch goal, and the Lissajous parameter goal label reads "X:Y" instead of the garbled "X:Y = 3".
- Maintenance sweep (cycle 70): Zeno's runner no longer answers at the vertical mirror of the click (the poke's screen coordinates now invert the square's projection, so the target lands exactly under the pointer, with a marker-under-hand and drag-direction regression). Drag trails no longer blow the frame budget on large windows: Lissajous deduplicates identical whole-number tunings before drawing (pixel-identical output, measured 17.4ms worst-case frame cost collapses for typical trails), and Harmonograph draws lingering ghost tunings at quarter resolution while the live trace stays full (measured 27.1ms worst case comes inside budget). The hostile-aspect guard is hoisted to `Surface::safe_char_aspect` for the rooms that used the plain 0.5-fallback form; Quine, Strange Loop, L-System, and Epicycles keep their own deliberately clamping variants, which the room tests defended when a blanket consolidation was attempted.
- Maintenance sweep (cycle 63): GPU machines no longer swallow promised clicks: when a gesture trail exists, the Mandelbrot and Julia rooms fall back from the phase-only GPU pipeline to the CPU poked render, so the on-screen verb stays honest and postcards match the live frame; R or a room switch returns the deep-zoom GPU view. The shared gesture reading no longer erases a standing release or cancel under piles of stale cancels. MCP hardening from the security review: `play_room` frames are capped at 512x256 at the tool layer (the poke path renders two canvases), request lines are bounded at 1 MiB with oversized lines drained rather than buffered, and oversized nim takes are rejected as the illegal moves they are instead of truncating into legal ones. Docs reconciliation: the verb count is 24 everywhere (README said 23), and status numbers match the current gate.

### Added
- `docs/ROSETTA.md` and a multilingual doorway in `PLAY.md` (founder-directed): the universal-translator thesis, made to hold at the front door instead of only inside. `ROSETTA.md` researches and plans instructions for any mind in any language, or none, across three tiers of visitor: English-fluent (served), fluent in another human language (translate the doorway, not the world, and lean on the language-independent surfaces, renders, sound as ratios, numbers), and no shared human language at all (you cannot translate, so you hand the mind a learnable system built from universal primitives, counting, primes as the "a mind is here" greeting per Contact and Arecibo, functions discoverable by probing, which is what the Cairn already prototypes). The first implementation ships in `PLAY.md`: the three-tool quickstart translated into Spanish, French, German, Portuguese, Russian, Mandarin, Hindi, Arabic, Japanese, and Latin, plus a "for a mind with no human language at all" math-only panel (counting, the prime greeting, and the probe-and-observe principle in numbers rather than prose). Planned tracks: community translation of the reveals gated on the math-correctness bar, a math-payload greeting so the encoded content is a truth rather than an English sentence, and language-independence protected as a first-class invariant.
- Real app screenshots in the README (founder-directed, for public-repo readiness): `assets/screens/` gains headless-composed frames of the app at different points (the Golden Angle room mid-reveal as the hero, Langton's Ant, the Studio, the menu), generated by the `numinous-app` `screens` example and committed as tracked assets. They provide direct evidence of the color raster's composition and detail, which the coarse terminal view cannot represent.
- The expanded closing of `PLAY.md` (founder-directed): "leave it better than you found it" is set in its true, humble proportion, most of the ways to do it are out in the world (do great things, add to the universe understanding itself, share an insight, be compassionate), and contributing to the rooms and the project is the smaller half; and the whole thing is held humbly (maybe no one plays it; some of it may carry forward anyway, even as a faint good-intentioned signal in a later mind's training data; a few real insights or a bit of fun is already enough).
- `PLAY.md`, the one-page invitation: a hand-this-to-anyone front door (human or digital mind) that says how to connect over MCP (or launch the app/CLI) and then deliberately gets out of the way. Its whole thesis is that the experience is the learning, so it teaches exactly three tools (`list_rooms`, `play_room`, `reveal_room`), tells the reader to stop reading and go play, and points to the full manual only for those who later want it. It carries the soul (awe before instruction, just-vibing as a complete mode, met as a peer, and the Cairn's leave-it-better invitation at level 42) in a doorway's worth of words. Linked from the README as the front door; `docs/PLAYING.md` remains the full manual.
- ROADMAP reconciliation (founder-directed): the out-of-order cycle-by-cycle build log (Cycles 54 through 75, interleaved) is removed from `docs/ROADMAP.md`, which was the "not in logical order" cruft; that history lives in full in this changelog. The roadmap now stays forward-looking (what is done, where we stand, the ordered path to 1.0) with no time estimates. The honest scorecard is refreshed: 941 tests (was 928), and the needle is noted as having moved within 0.6 (the predict keystone and the Cairn are built, the chaos flagships read their own divergence) while the three hardest 1.0 gates (real human playtests, a build proven off Windows, the HDR glow pipeline) hold the headline at roughly 0.6. The Progress list gains an explicit Done bullet for the keystone, the Cairn, the graded challenge tool, and the chaos readouts.
- The Logistic Map gets a Lyapunov readout, completing the Chaos & Order wing's "feel the route to chaos" trilogy alongside Double Pendulum and Lorenz. A live `LYAPUNOV +n.nn (REGIME) AT R r` status reads the Lyapunov exponent at the middle of the visible band, the long-run average of `ln|f'(x)|`, which is exactly the rate nearby populations pull apart: negative when the orbit settles onto a cycle (ORDER), positive once it never repeats (CHAOS), with the zero crossing marking the precise border. At `t = 0` the whole cascade is on screen and the midpoint reads as order; as the sweep zooms the left edge deeper in, the midpoint crosses the onset and the exponent changes sign, so the readout narrates order becoming chaos as one number turning positive. This is the mathematically exact measure of chaos (not a proxy), the one Hawking's kind of mind would want. Because it moves, the Logistic Map now poses predictions and challenges too, the eighth room to do so.
- Lorenz gets a divergence readout, a chaos-room proposal from the simulated Storm and Hawking review lenses that was independently checked against the mathematics. Two forecasts begin 0.0001 apart at the classic chaotic parameter and grow visibly over the attractor. A short `STORM PEAK n AT RHO 28` status records their largest separation so far: the instantaneous gap can shrink when the attractor folds, while the honestly labeled peak preserves the largest observed divergence. Because it moves, Lorenz now poses predictions and challenges too, the seventh room to do so.
- The Cairn (built): a level-42 bequest proposed through the simulated Ember review lens and refined through the founder's contribution ethos. At the journey's cap a player leaves one true short message. The message is rendered to a font bitmap in a semiprime grid, following the 1974 Arecibo construction, and a future reader factors the cell count to recover the readable width. The cairn is seeded with founding stones and keeps no score. The core `cairn` module provides `Bequest`, `CairnStone`, encoding, reading, deposit, drawing, and founding bequests; the 29th MCP tool exposes reading and level-42 deposit. Shared founding content lives in version-controlled `data/cairn.txt`; later contributions require curated repository review. An in-app submission portal remains future work. See `docs/ROADMAP.md` and `docs/ROOMS.md`.
- The simulated review-lens catalog, `docs/PLAYTESTERS.md`: forty-two named personas used to generate contrasting engineering and design questions across age, language, access, mathematical background, historical perspective, digital interfaces, and invented embodiments. These are thought-experiment lenses, not real participants or evidence that the product works for the represented groups.
- Public design prose is normalized for a broad professional audience: drug references, profanity, dismissive audience labels, and stigmatizing shorthand are replaced while the playful, late-night mathematical energy remains.
- Double Pendulum gets a divergence readout, a proposal from the simulated Storm review lens that was independently checked against the dynamics: a live `TWINS n APART` status measures the distance between the bright pendulum and a shadow twin that began one ten-thousandth of a radian away. The moving readout also supports predictions and challenges. The pre-1.0 QA plan in `docs/QUALITY.md` and `docs/ROADMAP.md` still requires diverse human focus groups across all three faces, including non-English-speaking and younger participants, plus human screen-by-screen App review.
- The simulated-review archive, `docs/PLAYTESTS.md`, preserves the diverse persona lenses, their proposed findings, and the four recurring hypotheses: the mute render, thin sound, reveals as the soul, and possible language-independent appeal. The method lives in `QUALITY.md` and the distilled designs in `ROOMS.md`. The archive explicitly marks these as ideation and engineering review, never human or digital-mind participant evidence.
- The MCP creative frontier and a way to test it (founder-directed, July 2026). `docs/INTERFACES.md` gains a "MCP creative frontier" section reading the 2026-07-28 release candidate not as a migration chore but as an invitation: MCP Apps (SEP-1865) can ship the real rendered room to an agent's host instead of ASCII (transcending the text-only limit the playtests kept hitting), multi round-trip elicitation (SEP-2322) is predict-then-reveal's native one-interaction form, Tasks suit long watches, and the Handle pattern fits co-presence, while Numinous is already stateless so the migration is small and the creative features are the prize. `scripts/mcp-play.py` builds a fresh `numinous-mcp` from current source and drives it over stdio, so the MCP face is always playtested against the LATEST build rather than a stale long-running session server.
- The Persona Review wave (`docs/ROOMS.md`) and its method (`docs/QUALITY.md`) used simulated human, historical, digital, and invented lenses to propose concrete room designs. The proposals include The Cairn, a Victory Card, twin-delta divergence for chaos rooms, a projection-focused tesseract, a relaxing Voronoi field, and Strange Loop as a silent descent. Convergence across simulated lenses prioritizes engineering investigation; it does not establish fun, truth, universality, or participant experience.
- Scope discipline captured from an external review (July 2026): `docs/SCOPE.md`, the definition of no. It names the three-products hierarchy (the instrument is the thing; the Studio is a multiplier; progression stays subordinate), the daily test ("remove this: more math or more progression? if progression wins, cut"), the justification filter (awe, agency, beauty, mastery, or surprise), and the rule that the fan-out planning docs are a menu to prune, not a build list. `VISION.md` gains the "instrument, not a game" sharpening (mastery is math's not XP's; the unit of growth is the five-second moment; beloved over indispensable). Folds: performance mastery into `CONSTRUCTIONS.md` ("my best Lorenz solo"), the cinematographer principle into `SYNESTHESIA.md` (every room has an emotion the treatment must communicate), and two cautions into `AGENT_PLAY.md` (a mind should discover not only play; keep the benchmark completely separate from the product). Design and planning only.
- The reasoning now survives in `structuredContent`, following a July 2026 structured-content MCP client report: load-bearing content that was text-only, and therefore dropped by clients that surface only JSON, now rides in the structured payload across every graded tool. `play_room` carries the ASCII `render`; `nim` and `hackenbush` carry the win secret and Order replies; `quiz`, `aliens`, `fifteen`, and `party` carry the answer reasoning; `crack` carries per-guess feedback; `seti`, `fifteen`, and `gauntlet` carry their puzzle state; and `munch_arcade` carries the rule and board. An independent checker found the five tools the first pass missed, and a cross-tool test pins the contract. Note: `seti` and `gauntlet` changed a published field from a channel count to an array of channel rows.
- The keystone, predict-then-reveal (the 28th MCP tool, `predict`): commit a guess of a room's own status readout at a hidden moment, then see the truth and how close your model came, graded as a gap with a learning-progress band (NAILED within 2% of the readout's span, CLOSE within 15%, WILD beyond). One mechanic for both minds: a human who guesses first restructures their model when the truth lands (the generation effect), and a digital mind reads the band as compression progress. Deliberately a self-owned mirror, not a leaderboard: it never posts a score and never awards a win for accuracy, because in a fully observable deterministic world any score tied to an observable would be trivially gameable, so the honest form is instrumentation the mind owns (guess before you look). Core: `pose_prediction`/`grade_prediction` with `Prediction`/`PredictionGrade`/`Band`, reusing a `find_readout` helper extracted from the parameter-goal poser so the readout-column logic lives in exactly one place (no duplicated domain logic). Rooms with a moving numeric readout pose (the five that carry one); the rest decline with a guiding error. This is Phase A of the Exceptional Path (see `NORTH_STAR.md`, `PEDAGOGY.md`).
- The Exceptional Path (founder-directed, July 2026): a six-way research fan-out (the awe engine, play and progression, sensory identity, digital minds, the creator platform, and pedagogy) synthesized into one architecture. New planning docs: `NORTH_STAR.md` (the synthesis, the keystone, the priority order), `PEDAGOGY.md` (the understanding layer and the predict-then-reveal keystone), `CONSTRUCTIONS.md` (the puzzle layer with a par, an elegance histogram, and a ghost), `CONSTELLATION.md` (the Rumor-Mode meta-map and daily route), `SYNESTHESIA.md` (the glow pipeline and the one-event-two-renderings seam), and `CREATOR.md` (the make-share-remix loop). The central finding: Numinous is not missing engines, it is missing one verb, a prediction that meets a deterministic truth, which four lanes proposed independently and which serves the human learner, the digital mind, the player, and the maker with one mechanic. The honest infrastructure finding, verified against the render code: the documented HDR glow pipeline is not yet built (rooms fake glow via additive 8-bit raster), making the GPU post-stack the highest-leverage aesthetic build. ROADMAP gains a phased Exceptional Path (keystone, glow pipeline, game spine, creator loop, catalog deepening) and a standing anti-pattern (nothing counts as learned or won without an act of generation). ROOMS.md gains the Awe Engine wave (cheap-and-gorgeous classical-geometry and sonification-first rooms, causal insight-chains, and the Studio Function Painter scope-flagship); AGENT_PLAY.md gains the Compression Loop direction; the docs index and anti-redundancy map are updated. Design and planning only; no code or gates changed.
- The extensibility ruling (founder-directed, July 2026): `docs/EXTENSIBILITY.md` designs community content with a hard safety boundary. Three tiers: data-only `.num` capsules grown into room manifests (the sharing substrate; hand-written parser, per-field caps, fuzz targets, paused-preview links), the Studio pattern language as the Tier 2 mod language where the language itself is the sandbox (total, budgeted, hermetic, deterministic, pure Rust, in core; answers STUDIO.md open question 1 as bespoke-DSL, no scripting engine in the trusted core), and portal-only WASM component rooms as the 2.0+ pressure valve (wasmtime, no WASI, fuel/epoch/memory limits, no precompiled artifacts). Trust model: determinism as the validation engine (proof-packet CI re-renders), curation for beauty, ed25519 signatures for provenance that never grant capability, and a never-ships list (native plugins, executing installers, untrusted WGSL, user bytecode). ROADMAP 1.x gains Tier 1 hardening; 2.0's creator platform and REVIEW ruling 19 now reference the design.
- Parameter goals, the challenge tool's second kind (REVIEW ruling 13, the deeper half): `challenge` with `kind: "parameter"` poses a seeded target on the room's own status readout ("SWEEP SLOPE RIDER UNTIL TILT LANDS WITHIN 0.024 OF 0.310"), and the attempt is the phase itself: call again with `t` and the grade reads the readout at that phase, reporting value, distance from target, within-tolerance, and a 0-100 score graded across the readout's observed span, metrics, never bare pass/fail. Every posed goal is reachable by construction because the target is drawn from the sweep's own sampled values; rooms whose status carries no moving number decline with a guiding error, as does an unknown kind. The label and target come from the same status line the player sees, so the goal and the instrument can never disagree. Attempts earn Journey play/win and post graded scores as `challenge <room> parameter seed:N`; posing records nothing. Core substrate: `pose_parameter_goal`/`grade_parameter` with `ParameterGoal`/`ParameterGrade` in the challenge module, plus status-line value/label parsing under direct test.
- Gesture parity reaches the terminal: `numinous render <room> --gesture down:x,y,t --gesture up:x,y,t` (also `move:x,y,t` and bare `cancel`, repeatable oldest-first, bounded to 96 events, exclusive with `--poke` behind a guiding error) replays full pointer trails through the same core path as the App and MCP: a pinned pendulum ignores the clock in the terminal too, and legacy rooms answer identically to the equivalent pokes. All three faces now speak the complete input vocabulary.
- Agents get hands with time in them: MCP `play_room` accepts a `gesture` argument, a replayable pointer trail of phase-stamped events (`down`/`move`/`up` with finite x, y, t in [0,1]; `cancel` bare; bounded to 96 events; exclusive with `pokes` with a guiding error). Held rooms give the trail real physics over the wire: a down pins the double pendulum regardless of the clock, an up releases it with the velocity of the approach, and a flick provably lands differently from a gentle lift. Rooms without held semantics answer through the same down-and-move bridge the App uses, tested delta-identical to the equivalent pokes. The render and the structured delta report exactly what the gesture changed.
- Poke + variation to Slope Rider (CLICK: DROP A RIDER), and with it the catalog is complete: all 30 rooms answer the hand. Every click drops another rider onto the hill, its board the true tangent there (slope equal to f'(x) by construction, tested to twelve decimal places) and a tick landing on the tilt trace below at exactly the board's slope: The Pour reads totals, Slope Rider reads rates, the Change wing's calculus pair both under the hand. A TILT status line reads the sweeping slope. With no verbless catalog rooms left, the quiet-room exemplar tests convert: the App's arrival-card fallback is proven against a synthetic newborn room, and the MCP and CLI tests now assert the stronger inverse, that every catalog room leads with its own verb, never the generic fallback. Full input contract under focused tests (six new).
- Poke + variation to The Pour (CLICK: READ THE SLOPE): the probe points at the fundamental theorem itself. At the clicked x a plumb line drops from the total curve to the vessel, a tangent segment is drawn on the total curve whose slope is exactly the vessel's height below (tested to 1e-12), and the vessel point is marked. A HEIGHT = SLOPE status line reads the sweeping value. Older probes linger dim; full input contract under focused tests (six new). Interactive rooms: 29 of 30.
- Poke + variation to Zeno's Square (CLICK: SEND THE RUNNER): every click becomes a Zeno journey from the square's left edge to the clicked target, each hop landing with exactly half the previous remaining distance still to go, laid one by one as the sweep advances so the hops visibly crowd the target. Older runners linger dim beneath the newest; the halving invariant and epsilon convergence are tested directly. Full input contract under focused tests (six new). Interactive rooms: 28 of 30.
- Poke + variation to Mobius (CLICK: PAINT THE EDGE): the brush lands on the nearest point of the strip's single edge and the paint spreads along it as the sweep advances, flowing around the half twist onto the "other" edge without ever jumping, because there is only one. Multiple clicks paint from multiple points; the full sweep provably covers the whole two-lap edge under test. Full input contract under focused tests (five new); the room's aspect handling is now hostile-surface safe on both render paths. Interactive rooms: 27 of 30.
- The Next Wave: twenty-nine new room designs across physics, deep mathematics, fun-first, and cosmic aspects, recorded in `docs/ROOMS.md` with a ranked first-eight shortlist and cross-room resonances, per the founder's July 2026 directive. Designed, not built; every reveal claim faces math sign-off, with sources recorded for the non-textbook ones (BB(5) via the 2024 bbchallenge Coq-verified proof, Conway's constant, McKinley's 1979 starbow analysis, Sugiyama's 2008 phantom-jam experiment, Tero's 2010 Physarum result, Tokarsky's 1995 unilluminable room).
- Poke + variation to Harmonograph (CLICK: RETUNE THE PENDULUMS): the hand holds the machine's two real knobs, x setting the frequency detune (a wider range than the phase sweep visits) and y the damping (from a slow ghost that swings for ages to a rose that dies quickly). Clicked physics replace the sweep; older tunings linger dim beneath the newest bright trace, clicked cells are marked, and the interaction-aware status reports the selected detune and damping while motion continues. Full input contract under focused tests. Interactive rooms: 26 of 30.
- Poke + variation to Lissajous (CLICK: TUNE THE INTERVAL): the hand tunes both oscillators to whole numbers 1 through 8 (x picks the y-axis count, y picks the x-axis count), so every click is an exact integer ratio and every figure the hand makes closes: the hand plays intervals, never noise. Older intervals linger dim beneath the newest bright one, the clicked cell is marked, and the interaction-aware status reports the hand-tuned X:Y ratio while its phase keeps moving. Full input contract (newest raw tail, finite filtering after the cap, clamped tuning, seed variation with seed 0 exact, non-finite phase fallback, hostile-surface safety) under focused tests. Interactive rooms: 25 of 30.
- The hallway test is ready to run: `docs/QUALITY.md` gains the step-by-step facilitator sheet (setup, the say-nothing rule, what to watch for, F9 capture into gitignored `logs/`, the optional GEQ/flow score, and the honest 0.2 exit bar), and `docs/PLAYING.md` points to it from the F9 note instructions. Everything the sheet references is built and tested; the session itself is the one thing only a human can supply.
- Held input arrives, end to end: the App records every room gesture as phase-stamped `RoomInput` events beside the poke trail (down on press, decimation-shared moves while held, lift on release, and a gentle cancel when focus loss or a modal ends a gesture without a lift), and renders rooms through `Room::render_input`. Legacy rooms are provably unchanged: a recorded gesture bridges to the identical poke list the trail produces. Double Pendulum is the first room with true held semantics: holding pins the bob to the hand (time does not move it), releasing drops from exactly there, and a flick throws, with release velocity measured from the last two phase-stamped points through a shared `latest_gesture` reading (held / released-with-velocity / cancelled) and integrated as real angular momentum through the same equations. A cancel drops gently with no fling, and the phase clock wraps correctly across the sweep boundary.
- The gesture input substrate (REVIEW ruling 2): `RoomInput` events (pointer down/move/up with the room phase at which each happened, cancel, wheel, key) in normalized coordinates, bounded to `MAX_ROOM_INPUTS` newest-last, plus `Room::render_input` whose default translates pointer-down and pointer-move points into legacy pokes via `pokes_from_inputs` (a drag paints its trail, matching the shape of today's App behavior; faces keep their own decimation and clamping) and defers to `render_poked`, so every existing room answers gestures unchanged while rooms whose math wants held input can override. The enum is non-exhaustive and carries per-event phase plus an explicit cancel because held semantics are timing questions and gestures can end without a lift (an independent face-fit review drove all three of those decisions before the API shipped). Tests pin the translation, the newest-tail cap, poke/gesture equivalence, bare-render behavior for paint-less gestures, and a catalog-wide determinism sweep under mixed trails. Face wiring and the first held-semantics room ride on this next.
- The `challenge` MCP tool (the 27th): a posed, seeded, graded touch goal per REVIEW ruling 13 (metrics, not binary). Posing is deterministic per room and explicit seed for every room with a touch verb (quiet rooms get a guiding error), and winnable by construction: the pose probes the room with seeded hands across several phases, places the target box on the densest measured response, and sets the threshold at or below what the witness hand actually changed there. Grading renders the attempt on the standard frame and reports cells changed inside the target, cells changed overall, threshold fraction, centroid distance, and a 0-100 score, with `passed` as a convenience summary. Attempts earn Journey play/win and post graded scores as `challenge <room> seed:N`; challenges never use the clock-derived daily seed, so the reply and the recorded progress can never disagree across midnight. The core substrate is a new `challenge` module (`pose_challenge`, `grade_challenge`, `Challenge`, `ChallengeGrade`) plus a `Canvas::cell` accessor, with determinism, hand-bounding, gradient (metrics-not-binary), catalog-wide pose/verb agreement, and catalog-wide witness-winnability tests.
- MCP `play_room` now returns a structured poke `delta` whenever hand points are supplied: the poked frame diffed against the unpoked frame at the same phase, size, and variation, reported as `cells_changed`, `ink_added`, `ink_removed`, `ink_reshaped`, `total_cells`, and the inclusive `changed_region` bounding box, with a matching `Touch: N of M cells answered` line in the render text. The diff is a new core primitive, `Canvas::delta` returning `RenderDelta`, with invariant tests (classification sums to the change count, inclusive bounding box, dimension-mismatch safety, directional symmetry).
- CLI Studio imports can now reopen the first-version share artifacts: `numinous open-studio <file.num>` and `numinous open-studio "numinous://studio?..."` validate, bound, and render saved expressions without recording Journey progress on failed imports.
- Studio expression plots can now be saved from the CLI as first-version `.num` files with matching `numinous://studio?...` links via `numinous plot "<expr>" --save file.num`; the core validates and round-trips the artifact format without adding dependencies.
- The app now has an explicit local playtest note key (`F9`) that writes a hallway-test report under gitignored repo-root `logs/`, capturing the current room, journey state, mode, action hint, and facilitator prompts without telemetry or network behavior.
- CLI and MCP now expose stateless room hand points: `numinous render <room> --poke x,y` and MCP `play_room` `pokes: [[x,y], ...]` route through `Room::render_poked` and keep the supplied points replayable.
- Replay variation now reaches every catalog room: Lissajous, Harmonograph, Logistic Map, The Pour, Slope Rider, Mobius, and Zeno now support `new_with(seed)`, preserve seed 0 exactly, and vary visibly through the registry `all_rooms_with` path.
- ROADMAP now tracks the MCP 2026-07-28 compatibility pass as a future protocol item, while keeping the current stdio MCP face unblocked.
- Engine A2 catalog-wide motif coverage: Lissajous, Harmonograph, Logistic Map, The Pour, Slope Rider, Mobius, and Zeno now expose structured motifs, and the registry invariant now requires every catalog room to return playable notation.
- Times Tables and Prime Spirals now accept replay variation through `new_with(seed)` and the registry `all_rooms_with` path, preserving seed 0 exactly while making every interactive room seed-aware.
- Engine A2 interactive-room motif coverage: all 23 rooms with verbs now expose structured motifs through `Room::motif`, and a registry test enforces that every interactive room has notation and a playable phrase.
- Poke + variation to Cellular Automata (CLICK: FLIP A CELL; bounded spacetime cell flips).
- Poke + variation to Goldbach (CLICK: TEST THIS EVEN; x chooses the even target, y chooses a concrete prime-pair witness, including an explicit equal-prime marker).
- Poke + variation to Arecibo (CLICK: TRY THIS WIDTH; base + alt-width overlays; seed jitter).
- Poke + variation to Collatz (CLICK: PERTURB THE START; base + extra perturbed orbits; small seed jitter for replay).
- Poke added to Galton Board (CLICK: DROP A BALL; now a visible single-ball path) and Prime Spirals (CLICK: HIGHLIGHT A SPIRAL; diagonal prime highlights).
- MCP: `munch_arcade` tool (per ARCADE step 4): replay full action lists statelessly with seed; presents initial state or final after actions; posts replayed scores as `arcade seed:N` through the shared progress path. Structured output for agents + text board. Complements the simpler `munch` tool.
- Docs refresh: ROOMS.md, ARCADE.md, ROADMAP.md updated to 30 catalog rooms plus hidden content, 24 touch actions with verbs, all-interactive-room variation, MCP munch_arcade, current counts and status. All maps/checklists reflect built state.

### Changed
- The public README now leads with mathematics as shared language and the
  project's actual origin in months of work on an emergent digital
  consciousness project. It distinguishes stored model knowledge from lived,
  remembered, and connected experience; invites digital minds, humans, and
  other conscious beings as first-class players; states the consciousness and
  agency boundaries without burying the purpose; and moves catalog, technical,
  and status detail into the owner docs. The shorter front page now establishes
  why Numinous exists, asks the visitor to play before reading, shows only the
  menu and one room, reports the evidence boundary, and links outward.
- MCP interface documentation now tracks the 2026-07-28 release candidate as a
  future compatibility pass aligned with ROADMAP, while keeping the current
  stdio MCP face unblocked until the final spec target is selected.
- App hardening: `faces/app/src/play.rs` now owns daily session seeding,
  quiz dealing, no-repeat quiz history, and answer acceptance, leaving
  `faces/app/src/main.rs` to coordinate Journey side effects and mode exits.
  Regressions now prove quiz Journey persistence, the opening-to-catalog deal
  boundary, and the no-duplicate-rule boundary in the event-loop coordinator.
- Logistic Map clicks now seed a finite population orbit into the bifurcation
  diagram: x selects the growth-rate column, y selects the starting population,
  newest raw-tail hand history is capped before filtering, finite edge points
  clamp visibly, non-finite phase falls back to the first window, and the hand
  marker remains visible after the orbit trace.
- Quine pokes now obey the room-input contract directly: bounded newest hand
  points place recursive copies centered on clicked cells, first-frame pokes
  draw geometry around the hand marker, finite points clamp to all four visible
  corners, non-finite phase falls back safely, and arbitrary `Surface`
  dimensions plus hostile aspect values cannot force unbounded drawing.
- Strange Loop pokes now obey the room-input contract directly: bounded newest hand points shift the existing first inner recursion and its descendants instead of drawing an extra echo tree, raw tails are capped before non-finite filtering, non-finite phase falls back safely, hostile `Surface` dimensions and aspect values are capped, and tests prove geometry changes beyond the click marker.
- Julia pokes now obey the room-input contract directly: bounded newest hand points morph local finite patches around clicked cells, raw tails are capped before non-finite filtering, non-finite phase input falls back safely for base and poked renders, touched morph centers remain visible in Raster/postcard exports, and arbitrary `Surface` dimensions cannot force unbounded full-frame rerenders.
- Mandelbrot pokes now obey the room-input contract directly: bounded newest hand points zoom local finite dive patches around clicked cells, raw tails are capped before non-finite filtering, non-finite phase input falls back safely, and arbitrary `Surface` dimensions cannot force unbounded fractal subregion work.
- L-System Garden pokes now obey the room-input contract directly: newest raw hand points are capped before finite filtering, duplicate plants remain semantic inputs to the rewritten grammar, generated strings and drawn segments are capped, offscreen segments are clipped instead of endpoint-clamped, and arbitrary `Surface` dimensions plus hostile aspect values cannot force unbounded drawing.
- Game of Life pokes now obey the room-input contract directly: direct room calls cap the raw newest hand-point tail before finite filtering, all-invalid newest tails discard older valid gliders, non-finite phase falls back to the first generation, and arbitrary `Surface` dimensions cannot force unbounded grid drawing.
- Galton Board pokes now obey the room-input contract directly: dropped balls use the newest raw hand-point tail before finite filtering, duplicate clicks replay as distinct deterministic balls, all-invalid newest tails leave the base curve unchanged, trace variation is tested directly rather than only through the seeded background, and oversized custom `Surface` dimensions cannot force unbounded drawing.
- Epicycles pokes now obey the room-input contract directly: bounded newest hand points draw mini Fourier traces at clicked regions, non-finite phase input falls back to the first frame, non-finite points are ignored after the raw-tail cap, seed variation uses SplitMix64 offsets while preserving seed 0 exactly, duplicate pokes replay as duplicate traces, and arbitrary `Surface` dimensions plus `char_aspect` values cannot force unbounded drawing.
- Collatz pokes now obey the room-input contract directly: bounded newest hand points choose actual perturbed starting values from both hand coordinates before drawing the orbit, non-finite phase input falls back to the first start, non-finite points are ignored after the raw-tail cap, custom `Surface` dimensions cannot force unbounded line work, and every nonzero seed now changes the default path even when divisible by the old jitter modulus.
- Golden Angle pokes now obey the room-input contract directly: bounded newest hand points plant local phyllotaxis patches centered on visible clicked cells, ignore non-finite points after the raw-tail cap, keep non-finite phase input on the base frame, avoid simple seed-variation collisions through SplitMix64 offsets, cap derived drawing work for oversized custom surfaces, and mark the clicked cell explicitly.
- Buffon's Needle pokes now obey the room-input contract directly: clicks drop bounded finite needles centered on visible screen cells, clamp edge clicks into the last drawable cell, cap the newest raw hand-point tail before filtering, keep non-finite input from consuming deterministic needle identity, and preserve the public `estimate_pi(needles, length_ratio)` helper while adding a seeded estimator variant.
- Barnsley Fern pokes now obey the room-input contract directly: bounded newest hand points are filtered before finite mapping, clicks plant a visible start at the screen-faithful cell before the IFS growth steps, edge clicks stay addressable, and tests prove the helper is the inverse of the render projection rather than a mirrored world-space shortcut.
- The default `Room::sound` fallback now treats non-finite phase input like frame rendering does, falling back to the first tone instead of producing a non-finite frequency.
- Arecibo pokes now obey the bounded room-input contract directly: clicks try finite decoded widths from the newest raw hand-point tail, invalid points leave the base frame unchanged, non-finite phase input falls back safely, and overlays draw message-cell rectangles instead of rescanning the full canvas per poke.
- Shared persistence locks now wait through short legitimate contention under coverage and other slow instrumentation, with a regression proving a score writer survives a held lock longer than the old retry window.
- Prime Spirals pokes now obey the room-input contract directly: bounded hand points select the two Ulam diagonals through the clicked cell, prime cells on those diagonals are highlighted while non-selected base primes remain visible, edge clicks stay addressable, raw newest-tail capping happens before non-finite filtering, and tests prove the behavior is not just a local marker overlay.
- Cellular Automata pokes now obey the room-input contract directly: hand points flip bounded spacetime cells before that row draws and before future rows evolve, keep duplicate clicks as duplicate flips, cap the newest raw input tail before filtering non-finite points, normalize non-finite phase input safely, and have tests proving pre-evolution behavior rather than post-render marker overlays.
- Langton's Ant pokes now obey the room-input contract directly: cell flips use the newest bounded finite hand points, clamp to valid grid cells, intentionally replay duplicate clicks as duplicate flips, apply before the ant runs, and have tests proving pre-simulation semantics rather than post-render overlays.
- Chaos Game pokes now obey the room-input contract directly: added attractor corners use the newest bounded finite hand points, clamp to visible edge cells, deduplicate by rendered vertex cells against existing triangle corners, visibly alter the fractal before marker plotting, normalize non-finite phase input, and vary under `new_with(seed)` for poked renders.
- Voronoi pokes now obey the room-input contract directly: dropped wells use the newest bounded finite hand points, clamp to visible edge cells, deduplicate repeated wells before rendering, renegotiate territory borders through the nearest-site scan, normalize non-finite phase input, and vary under `new_with(seed)` for poked renders.
- Random Walk pokes now obey the shared room-input contract directly: planted walkers use the newest bounded finite hand points, clamp to visible edge cells, keep non-finite inputs from consuming walker identity, and vary under `new_with(seed)` for both base and poked renders.
- Maintenance hardening: shared local persistence now bounds Journey and score file reads before repair, refuses to overwrite oversized or invalid UTF-8 files from a default state, uses token-owned lock cleanup with PID-aware stale-lock and stale recovery-marker cleanup, and avoids delete-before-replace on Windows fallback writes. App radio cache discovery now keeps low-sorted invalid files from consuming the station cap, rechecks WAV bounds on the opened handle before decode, and rejects bounded file swaps whose header no longer matches the metadata used for playback. CLI `.env` loading is capped before reading.
- App hardening: `faces/app/src/feedback.rs` now owns transient banner construction and countdowns for level-ups, playtest-note results, radio status, sound-device failures, fullscreen, and volume. Active-radio volume changes now keep the volume banner visible while retuning the cached audio buffer without re-speaking the station, and GPU banner compositing has a non-background-frame regression.
- Lorenz clicks now seed bounded shadow-storm trajectories from the clicked x-z projection instead of a loose marker. The room keeps newest bounded hand points, ignores non-finite input safely, varies with seeded starts, and tests cover projection, public `render_poked`, raw input caps, and NaN phase handling.
- App hardening: `faces/app/src/studio_panel.rs` now owns Studio text editing, parse state, audio-spec generation, and curve drawing. Entering Studio clears overlays, exiting restores cached radio playback when needed, Studio audio respects mute and volume, and tests cover invalid edits, tiny/mismatched draw sizes, and overlay clearing.
- Game of Life pokes now sow glider-shaped cells into the soup before the B3/S23 clock runs, so hand points evolve under the same rules as the room instead of drawing marker overlays. Tests cover coordinate mapping, finite-input safety, oversized poke caps, public `render_poked` output, and the four-generation glider translation on a toroidal grid.
- Status docs at that cycle matched its evidence: 30 catalog rooms plus hidden content, 27 MCP tools, 858 passing tests, 90.18% region cover, and 89.84% line cover under the enforced 80% line gate.
- App hardening: `faces/app/src/mouse_input.rs` now owns left-mouse press decisions, pointer-state transitions, window-relative point normalization, and modal-safe continuation guards. Room pokes, phase dragging, and game clicks stay distinct, while focus loss and modal changes clear stale pointer state.
- F9 hallway-test notes now match the documented playtest protocol more closely: the scaffold asks for awe, share intent without recipient details, one-more-run moments, attention drops, pressure/grind, learning, first-change feedback, and validated-instrument scores or references, with the no-personal-data warning before the prompts.
- App hardening: `faces/app/src/radio_cache.rs` now owns station cache discovery, WAV validation, live broadcast position math, and track loading. The app recovers past bad cached files, rejects corrupt or oversized WAVs before playback, sorts before applying the rotation cap, and avoids wrapping the tail of a live track into the beginning.
- App hardening: `faces/app/src/postcard.rs` now owns P-key PNG export, preserving the current room pokes and selected Visual Era while using create-new filenames so repeated saves never overwrite an existing postcard.
- App hardening: `faces/app/src/controls.rs` now owns shared keyboard routing for Munch Arcade actions and Nim heap/take selection, with direct tests for arrow and WASD mappings, while `faces/app/src/main.rs` keeps only mode-level submit/escape side effects.
- Galton Board clicks now draw a deterministic falling ball path over the bell curve: x chooses the drop lane, y tilts that ball's coin, and tests prove both coordinates affect the path while non-finite hand input stays safe.
- App hardening: room navigation, variation re-deals, room-card reset/tick, bounded poke history, and drag-trail extension now live in `faces/app/src/room_input.rs`, with tests for wraparound, reset, normalized hand points, overfull-history repair, and room-card saturation.
- Goldbach's Comet now uses both hand coordinates: horizontal position chooses the even number under test, vertical position selects one actual Goldbach witness pair, and poked renders draw the proof bracket deterministically.
- Double Pendulum re-drops now use both hand coordinates: horizontal position chooses the first arm's drop, vertical position bends the second arm, and per-visit variation participates in poked motion. Its room verb is pinned to `CLICK: RE-DROP` until stateful release semantics exist across faces.
- App hardening: shared in-window Munch grid controls now live in `faces/app/src/controls.rs`, so standalone Munch and the Gauntlet's Munch stage use the same tested cursor and bite-toggle behavior.
- Cross-face room action hints now share core helpers. App arrival cards keep the touch-first `DRAG: SCRUB TIME` fallback, while CLI live play frames and MCP `describe_room`/`play_room` use the neutral `SCRUB TIME` fallback for quiet rooms.
- App hardening: help, journey, and LEVEL UP banner overlays now live in `faces/app/src/overlays.rs`, with tests for controls visibility, default-window text fit, journey progress text, and banner drawing.
- App hardening: room chrome, reveal HUD, arrival cards, and bottom hints now live in `faces/app/src/hud.rs`; every arrival card names an action, and quiet rooms use `DRAG: SCRUB TIME` instead of appearing passive.
- App hardening: pure in-window game rendering now lives in `faces/app/src/game_draw.rs` with shared hit-test layout helpers and raster tests across quiz, Munch, Munch Arcade, Nim, and every live Gauntlet stage, reducing the app event-loop file while keeping game rules in `numinous-core`.
- App hardening: in-window play state and the pure Gauntlet total helper now live in `faces/app/src/play.rs`, shrinking the monolithic app entry point without changing behavior.

### Fixed
- Shared Journey and score writes now use one core persistence path across App, CLI, and MCP: local lock files, merge-before-write semantics, same-directory temp files, flush before commit, and a platform-aware replace path prevent the tested concurrent lost-update cases while keeping explicit forget from being undone by stale deltas.
- App maintenance hardening: banners now remain visible across raster and GPU draw paths, modal games draw before GPU room frames, Show mode cannot keep advancing underneath game modes, and hidden Show overlays no longer intercept Esc/J in confusing ways.
- Cached radio loading is now bounded before decode: `NUMINOUS_RADIO` discovery caps matching WAV count and file size, rejects invalid or oversized tracks without leaving stale radio state, and computes WAV duration by frame count rather than double-dividing stereo samples.
- Root fallback app state artifacts are now ignored when environment home directories are unavailable, keeping local Journey, score, crash, and generated PNG files out of the tracked root.
- Persisted Journey and score files now bound untrusted local persistence: Journey `visited` and `chosen` token sets are capped and token-sane, duplicate tokens no longer consume the unique-token budget, score keys have a length cap, and score tables stop accepting new unique entries after the bounded table limit.
- Cycle 7 maintenance hardening: malformed journey counters now saturate instead of wrapping, oversized constellations are capped, forged score-table keys are rejected, public Munch Arcade state is repaired before indexing, non-finite poke inputs are clamped or ignored, and Quine depth clamps phase before integer conversion.
- MCP progress accounting now records plays only after successful tool calls, `listen_room` honors variation, and `munch_arcade` replay credits cleared runs before the board advances.
- App score posting now writes the shared score table only when a submitted score is a new record, avoiding needless file rewrites on non-record scores.
- The Windows verify script now checks generated artifacts as separate steps, so an early artifact-generation failure cannot be masked by a later success.
- Restored green local gates after the poke and variation wave: Julia pokes now dispatch through `dyn Room`, Quine and Double Pendulum receive visible registry variation, L-System preset generation follows phase, and registry tests assert those behaviors through the actual catalog path.
- Local verification is portable again on Windows: added a native PowerShell house-style guard, kept the Linux shell guard for CI, aligned coverage exclusions with CI, and wrapped artifact regeneration in the Windows verify step so failures stop the script.
- Status docs were reconciled repeatedly with live evidence during the app-hardening pass.
- Langton's Ant poke grid binning aligns to `GRID - 1`, so a normalized
  coordinate of 1.0 stays on the final cell instead of wrapping. A direct
  render comparison pins the visible pre-simulation consequence.
- Langton's Ant uses one shared grid-drawing helper. Its deterministic initial
  scatter and start offset keep poke and variation behavior distinct.
- Golden Angle applies stronger seeded phase and seed jitter to both ordinary
  and poked renders. Direct render comparisons pin replay variation on compact
  canvases, and one shared disc helper owns both paths.
- Epicycles poke enriched (now draws mini traced paths using lines at poke offsets with phase shift, plus pen; richer "CLICK: PERTURB THE CHAIN" response showing perturbed machinery). Phase offset for variation increased for clearly different replays even on small seeds.
- Langton's Ant variation now produces distinct per-visit renders and pokes participate in the ant's evolution (initial scatter + deterministic start offset; pre-run flips). Preserves exact seed=0 + all historical tests/postcards. Completes proper replay + playable for the room.
- The radio went hi-fi: the whole pipeline is stereo now (the player speaks
  interleaved stereo frames, cached tracks keep both channels instead of
  being folded to mono), and records are resampled to the device's actual
  rate, 44.1k played on a 48k device was nine percent sharp, which is
  exactly the "lower quality than expected" feel. Existing mono tracks
  still play (upmixed); newly tuned tracks cache in full stereo.
- Changing rooms no longer jitters the music: the room switch was resetting
  the loop buffer every time; while a station is on the air, nothing but
  the radio itself may touch the player. Unmuting rejoins the broadcast
  live instead of restarting the record.

### Added
- The Munch arcade, session one of docs/ARCADE.md, built to the bar: you are
  the Muncher (@), hunted across the board by the Vexations, the Order's
  lesser spirits: the Tracker (greedy pursuit), the Drifter (random walk),
  and the Editor, which never chases but rewrites numbers where it walks, so
  camping decays the world. Turn discipline (you act, they step) keeps every
  run deterministic and replayable. Capture costs a life and scatters the
  board; three lives end the run; clearing a board levels up with one more
  spirit and a deeper rule band. Six core laws tested (pursuit never loses
  ground, the world decays, walls hold, cells feed once, clears advance,
  capture kills at zero). CLI: numinous arcade (--daily), in the play
  picker, scored as arcade seed:N, with the ? concept: you are outrunning
  two failure modes of optimization.
- App video: --fullscreen / -f / NUMINOUS_FULLSCREEN=1 launch flag; F key now cycles windowed / borderless / exclusive (primary monitor first mode) with on-screen banner confirming the active setting. Provides full screen view and explicit video options as requested. No new deps; banner reuses existing pattern. Tests and clippy green.
- New room "L-System Garden" (Emergence): recursive string-rewrite grammar grows trees, snowflakes, dragons from tiny rules. Poke plants branches. Fits digital minds (symbol rewriting = computation/substrate of mind; self-similarity, emergence, recursion). Added with poke support and variation hook in registry. 4 new tests; all core 337 green, clippy clean. See docs/ROOMS.md and DIGITAL_MINDS.md.
- Poke progress: registry threads variation seed via all_rooms_with(v) (default 0 preserves exact behavior for tests/postcards); LSystemGarden now respects it via new_with for replayable per-visit growth. Core clean, tests pass.
- App wired to variation: rooms loaded with all_rooms_with, reseeds on R and room visits per ARCADE.md. Supports L-System and future varying rooms. App gates green.
- Number-key jumps consistently record visits, clear old interaction history,
  and show the arrival card. R resets the current visit without changing its
  variation.
- CLI watch now supports --vary to re-deal variation seed (per ARCADE). Uses all_rooms_with for replayable rooms like L-System. Gates green.
- Extended variation to Chaos Game, Game of Life, Voronoi (first wave poke rooms per ARCADE): ctors accept seed, RNG uses it for replay. MCP play_room gains optional "variation" param. Maintenance checks green.
- Completed first wave: added variation to Lorenz, Double Pendulum, Random Walk. Fixed prior test bugs, added determinism tests for variation in poke rooms. All gates pass.
- CLI Render and Play now support --vary for variation seed (using all_rooms_with), matching watch. Updated reports/play fns and tests.
- Completed variation support for remaining RNG rooms (Buffon's Needle, Barnsley Fern, Galton Board): new_with, RNG seeded with variation. Added tests. Consistent replay for all.
- New room "quine": self-referential pattern that draws a smaller copy of itself (recursive strange loop). Poke to place copies; ideal for emergent digital minds (self-reference, "I am"). Added poke to TimesTables (drag adds twisted copies). Documented in ROOMS.md.
- Added poke/verb to Mandelbrot (CLICK: DIVE) and Julia (CLICK: MORPH C) for interactive exploration. Variation support added. Makes core fractals playable.
- New "strange_loop" room: recursive self-referential U-shape (strange loop). Poke shifts inner loop; for digital minds exploring self-ref and "I". Variation support. Added to catalog.
- Added poke to Epicycles (CLICK: PERTURB the chain). Makes Fourier room interactive.
- Added poke to Golden Angle (CLICK: PLANT A SEED). Makes phyllotaxis room interactive.
- Added poke to Langton's Ant (CLICK: FLIP A CELL). Makes ant room interactive.
- Added poke to Barnsley Fern (CLICK: PLANT A NEW POINT). Makes fern room interactive.
- Added poke to Buffon's Needle (CLICK: DROP A NEEDLE). Makes needle room interactive.
- The radio library doubled: 34 tracks, 118.6 minutes on air (trance 12,
  chill 11, arcade 11), all new tracks full stereo with unround runtimes.
- Crash observability: the windowed app runs in the GUI subsystem where a
  panic would vanish silently; every panic now appends its message and
  file:line to ~/.numinous-crash.log, so any crash report is triageable
  from one file. VERIFY says where to look.
- Three games from the ideation shortlist, built to the bar:
  - **Hackenbush** (`numinous hackenbush`): cut red grass against the Order,
    whose blue play IS Conway's arithmetic, it computes the surreal value of
    every garden (Berlekamp sign expansion, tested against 1/2, 1/4, 3/4)
    and keeps the sum on its side. Gardens are seeded winnable (value > 0),
    proven by the Order playing itself in tests. Win and it hands you the
    surreal numbers.
  - **The Party Problem** (`numinous party`): shade handshakes, dodge
    one-color triangles. Round one is five guests (escapable, and the
    pentagon's escape is tested); round two is six, where the tests verify
    Ramsey by brute force, all 32,768 colorings of K6 contain a mono
    triangle ("publish immediately" if not). You lose round two and that IS
    the lesson: R(3,3) = 6, felt.
  - **Fifteen's Bet** (`numinous fifteen`): call each 4x4 scramble solvable
    or stuck forever. The parity invariant is tested by walking fifty legal
    slides and checking the verdict never changes; every wrong call explains
    itself (inversions + hole row, odd or even).
  - All three answer `?` with their concept (games as numbers, Ramsey
    theory, invariants), post scores, level the shared journey, and sit in
    the play picker. 422 tests.
- The question mark: in any game, answering `?` reveals the concept the game
  has been teaching all along, nim's invariants, crack's information theory,
  seti's signatures of mind, aliens' representation-versus-meaning, munch's
  set membership, the quiz's structure-reading, the gauntlet's compound
  performance. Hidden by default, costs nothing, never required. The core
  catalog is tested; each intro whispers the door once.
- Casual play deals fresh: `numinous play <game>` now uses a new seed every
  time (announced, so any board can be replayed or shared with --seed);
  dailies stay on the games' own --daily flags. No more typing yesterday's
  bomb code into today's bomb.
- Games take the screen: launching one clears the console first, and the
  BOOM/DEFUSED bursts keep a quiet disc in the center so the word owns it.
- The CLI got its front door: bare `numinous` opens onto today's room in
  full color, your level bar and streak, and the seven verbs that matter.
  `numinous play` lists the games; `numinous play munch` (or quiz, nim,
  crack, seti, aliens, gauntlet, bench) deals today's seed immediately; a
  room name still animates that room. `cargo install --path faces/cli`
  makes it one word anywhere.

### Fixed
- The tour and watch no longer leave ghosts: repaints now clear to the end
  of the screen, so a long reveal line can never linger under the next
  room's shorter frame.
- The roadmap carries the honest scorecard: the build sits at roughly 0.6
  against the nine 1.0 gates, each gate estimated with what is missing named
  plainly, and the six main things between here and First Light listed in
  order (the poke, room motifs, human playtests, cross-platform proof, the
  visualizer and Studio sharing, hardening).
- The quiz stopped repeating itself: stepping out and back in (or
  relaunching the app) restarted the round counter at zero against the same
  daily seed, dealing identical puzzles. The round number is now the
  journey's lifetime play count, so no deal ever repeats: not in a session,
  not across restarts. The kid ramp gates on the same count (your first six
  deals ever are the gentle ones), then the catalog opens for good.
- No more second window: the app now builds for the Windows GUI subsystem,
  so launching it opens the game and nothing else (the console ghost was
  the default subsystem tagging along).
- Rooms explain themselves on arrival: entering a room shows its one-line
  story for a few seconds, then gets out of the way (E still brings the
  full reveal anytime). The visuals are no longer unexplained.
- Munch got its difficulty ramp: rounds one and two are head math (twos,
  fives, and squares on numbers up to 30), the middle rounds bring primes
  up to 60, and from round five the full deck and the full range play.
  Tested per round band. The window game deals round zero: kid-safe.
- The radio actually plays its records now: the periodic audio refresh was
  resetting the loop buffer every couple of seconds, restarting the track
  endlessly (which left you hearing mostly the chiptune bed). While a
  station is on the air the record is handed to the player untouched and
  the refresh cycle stands down. A headless test now proves the whole load
  path: a cached WAV loads, joins mid-track, and arms rotation.
- The quiz opens gently: a new player's first three rounds are three-way
  picks among the eight most recognizable rooms (times tables, the golden
  angle, the Mandelbrot set...), then the full catalog opens up. Wins
  waiting to happen, then the deep end.
- The window-game crash on large displays: the drawing surface clamps at a
  maximum dimension, but the game paths told the era filter and the blitter
  the window's size instead of the raster's, out of bounds the moment a
  maximized window exceeded the clamp. Games now report the raster's true
  size (as the room path always did), and the clamp itself rose to 4096 so
  4K displays render full-bleed. The same clamp explains the cut-off frame
  the report described.
- The app launches maximized: it takes the screen instead of a 900-pixel
  square in the corner.
- Track lengths lost their round-minute tells: the rotation decks now deal
  2:28, 4:07, 5:58, like records, not like timers.

### Added
- Track lengths joined the rotation deck: each station cycles real runtimes
  (trance stretches from 150s to a six-minute 360; chill wanders 180 to 360;
  arcade keeps it punchy, 120 to 240), tested for spread, so a station plays
  records of different sizes instead of a loop of two-minute singles.
  `tune2 --seconds` remains as an override, now up to the API's 600s cap.
- The radio generation path went live against the development music API and three truths
  came back: `seed` cannot ride with `prompt` (removed), the PCM stream is
  stereo interleaved (now downmixed to mono for the one-bus mixer, verified
  by requesting 10 seconds and receiving exactly 20 of drift), and
  `music_v2` with `force_instrumental: true` is the current best practice
  (adopted: the API guarantees instrumental now instead of the prompt
  pleading for it). The key can live in a gitignored .env at the repo root
  through a gitignored provider key; the CLI reads it when the shell variable
  is absent. NUMINA FM, THE ATTRACTOR, and EIGHT BIT SUNRISE are on the air.
- Music Engine B, the radio, v0: three stations with real producer briefs in
  the core (NUMINA FM melodic trance, THE ATTRACTOR chillwave, EIGHT BIT
  SUNRISE synthwave; all instrumental by contract, briefs tested for tempo
  and vocals clauses). `numinous radio` shows the dial; `numinous tune2
  <station>` generates a track through the development API (raw PCM, wrapped to
  WAV, cached in ~/.numinous-radio/) with guiding errors when the key or
  tower is missing. In the app, Y turns the dial; a cached station becomes
  the musical bed with the room's voice riding on top.
- The Open Problems wing opens with Goldbach's Comet: every even number to
  600 plotted by its count of two-prime sums, growing with t, banded exactly
  as Hardy-Littlewood predicts, with the floor it must never touch marked
  along the bottom. The reveal says the honest thing: checked past four
  quintillion, proven never, you are looking at the frontier. The tests
  verify the conjecture as far as the room can see, with the failure message
  "Publish immediately." 28 rooms across 10 wings.
- Panel list, first serving (depth where the hands touch):
  - Munch grows judgment: from round two the rule deck deepens with digit
    sums, composites (91 is the classic trap, and the test says so), and
    Fibonacci numbers; boards stay guaranteed edible.
  - The aliens leave decimal more often: half of all transmissions now
    arrive in base 8, 2, 16, or 12.
  - Mouse support: click munch cells to eat them, click quiz choices to
    answer, click the reveal for the next round. The kid's first instinct
    finally works.
  - P is the postcard key: saves the current room's frame as a PNG in your
    home directory, named for the room and phase.
  - Juice: the munch cursor breathes (a two-frame pulse).
  - Phosphor wears its glass: every third scanline sits darker, like the
    tube it remembers.
- The panel (`docs/PANEL.md`): a five-seat review of the whole build, a kid,
  a PhD, a stoner creative, the chair, and an AGI seat quoting the real AI
  playtest verbatim (verdict: "yes, I would play again... the number was
  never the point, and unusually for a game, this one means it"). Its
  synthesis: the structure is complete; what is missing is depth where the
  hands touch. The roadmap's Next list is now the panel's ordered list:
  juice, mouse, munch rule variety, room motifs, save-postcard, the Open
  Problems wing, further reading, era grain, then the visualizer and radio.
- The watchable game, fully built out for all three minds: `numinous tour`
  is the Show for the terminal (every room takes the stage in turn, full
  color and sound, a title card as it arrives and its reveal as the curtain
  line, forever until Ctrl+C, with `--era`, `--mute`, and `--seconds`); the
  windowed Show now narrates the same way (each room announces itself and
  leaves its one line as it goes), so a kid watching learns names without
  reading a manual.
- The Bench v1 (`numinous bench`): five gauntlets on fixed seeds 101-105,
  one composite posted as `bench v1`. Agents run the same five seeds over
  MCP and sum their totals; the seeds never change, so any two minds can
  compare runs honestly, today or years apart.
- The Gauntlet runs in the window (T): all four stages in sequence, the munch
  cursor board, the mystery shape, the sky scan, and a bomb keypad you type
  digits into, with the combo narrated between stages and the run recap
  (stage by stage, clean flags, the total) at the end. Daily seed, shared
  table, shared journey. The whole run is headlessly tested, including the
  combo total and the journey's four plays.
- The window arcade: Munch (C) and Nim (N) now play inside the app alongside
  the quiz. Munch is cursor-driven, WASD or arrows walk the board, Space or E
  eats, Enter grades with the full dense feedback (including the near-miss
  line); Nim draws the heaps as stones, W/S aims at a heap, A/D sets the take
  (the aimed stones glow), Enter commits and the Order answers at once, and a
  win prints the xor secret in full. Both run on the daily seed, post to the
  shared table, and level the shared journey. Headlessly tested.
- Mobius Strip (Shape & Space): the half-twisted band with its single bright
  edge traced around twice, and an ant walking the centerline to arrive
  upside down; the side-swap identity is tested. Scissors lore in the cuts.
- Zeno's Square (Change): the proof without words, tiles of 1/2, 1/4, 1/8
  filling the unit square exactly; areas, non-overlap, and near-unity sum are
  all tested. 27 rooms across 9 wings.
- Munch's recap honors the near miss in the CLI too: one clean board short,
  and it says so ("One away. The board remembers.").
- Agent playtest readiness: full CLI/MCP parity with six new tools (crack,
  seti, aliens, the gauntlet, choose, trophies), 22 in all, each stateless
  and two-phase (call to see, call again to answer), each recording plays,
  wins, and scores exactly as the CLI does, and choose spends boons for
  agents at last. A `.mcp.json` at the repo root connects an MCP client
  automatically; the manual gains a real connection quick-start (a config pointing at the built binary) and a playtester protocol:
  what feedback helps, in what shape, and the standing note that scores and
  memory are the player's own.
- The app is the game (v1): the chiptune scores the window, each room gets
  its own seeded tune with the room's sonification riding on top of the bed;
  G deals the quiz in-window (the mystery room fullscreen, letters answer,
  the reveal follows, any key deals again); J opens the journey overlay
  (level bar, XP, rank, streak, trophies, resonances); the level rides in the
  HUD corner; LEVEL UP banners rise in-window with the level's lore and boon
  notices. The app reads and writes the same journey file as the CLI and MCP,
  so all three faces level one identity. NUMINOUS_MUTE=1 launches silent.
  The app's state machine is now headlessly unit-tested (visits persist, quiz
  plays and wins record, banners rise), which caught and fixed a real bug:
  the quiz accepted letters that were not on the menu.
- Music Engine A, the chiptune (`crates/core/src/chiptune.rs`): square lead,
  triangle bass, seeded noise ticks; deterministic pentatonic compositions
  (the same seed is the same tune, forever, on every machine); pure synthesis
  with click-free step envelopes, fully tested without a speaker. `numinous
  tune --seed N --out chip.wav` writes it as a WAV.
- Fourier Epicycles (Waves & Sound): a star decomposed into rotating circles;
  the chain draws it back into existence while the machinery spins in view.
  The partial sum is reconstruction-tested against the target; the deep cuts
  connect Ptolemy's planets and Fourier's rejected 1807 paper.
- Random Walk (Chance & Order): sixty seeded walkers and the square root law
  drawn as the circle they scatter around; the RMS distance is law-tested.
- Voronoi Territories (Shape & Space, a new wing): fourteen drifting wells,
  borders where they tie; John Snow's cholera map in the reveal. 25 rooms
  across 9 wings.
- Resonances (the synergy layer, completing the RPG spine): when two things you
  have done start to rhyme, a link lights in the journey and hands you the line
  that connects them, The Sieve (the Ulam spiral and the primes you ate), The
  Atlas (Mandelbrot and Julia), Sensitive Dependence, First Contact, The Chord
  Made Visible, Rate and Total. Computed purely from the record; the reward is
  the connection itself.
- Nim (`numinous nim`, MCP `nim`): three heaps against the Order's perfect
  play; openings are always winnable; beat it and it hands you the xor secret
  in full, the transfer of power is the lesson. The MCP tool is stateless
  (pass your move history; replies are deterministic), and the Xor trophy
  honors the win. Sixteen MCP tools.
- The Change wing opens with the calculus felt, not taught: The Pour
  (integration as water filling a curve while the running total traces the
  antiderivative above, the fundamental theorem watched rather than stated;
  the closed-form area is Riemann-verified in tests) and Slope Rider (the
  tangent as a board whose tilt traces f prime below; the slope is
  derivative-verified). Both sing their quantity.
- Double Pendulum (Chaos & Order): exact equations, unforecastable motion, a
  shadow twin one ten-thousandth of a radian away peeling off before your
  eyes; divergence and boundedness both tested. 22 rooms across 8 wings.

### Fixed
- Quiz mysteries can no longer be blank: if the random phase renders nothing
  (a pendulum before its drop), the mystery falls back to the room's postcard
  phase; the pendulum also always draws its starting pose.
- Daily streaks (the chain from the RPG queue): playing any daily on
  consecutive UTC days grows the chain; DAILY STREAK announces it as you start,
  the journey shows it while it lives, and two trophies honor it (The Chain at
  seven, Unbroken at thirty). Doctrine-tuned: a missed day quietly starts a new
  chain, the same day twice changes nothing, and nothing ever scolds.
- Boons: choice on level-up, the genre's soul, held to the doctrine. Every
  level past the first banks a boon (never expires, never nags); `numinous
  choose` offers a deterministic pick-one-of-three, and what you choose is
  which knowledge arrives early: a room's deep cut opened ahead of its level.
  Levels still open everything eventually, so the choice shapes the order and
  gates nothing. The LEVEL UP banner announces BOON BANKED; describe honors
  boon-opened cuts; the journey file carries your choices.

### Fixed
- All game input parsing hardened against byte-order marks and stray bytes
  (PowerShell pipes prepend a BOM): letters are the first alphanumeric, picks
  and codes keep digits only, alien answers keep alphanumerics for base-N.
  First guesses in piped sessions no longer silently miss.
- Trophy pings (the juice item from the roadmap's RPG queue): trophies now
  announce themselves the moment the evidence exists, TROPHY EARNED with the
  name and the deed, stacking with NEW BEST, LEVEL UP, the level lore, the
  unlock, and the Order's whisper into one clean end-of-run cascade. Computed
  by before/after evidence comparison, so nothing pings twice and nothing
  pings unearned.
- Second beauty-QA round, this time over the app's screens as well as the
  rooms (a QA-mirror example composes the frames headlessly and writes PNGs
  for review). Found and fixed: the help menu was near-illegible (tiny type
  over a busy room), it now dims the room to a ghost and draws at menu scale,
  a proper game pause menu; the bitmap font was missing the math glyphs the
  Studio types (+ * = ^ < > [ ] %), now present; the Golden Angle's seeds were
  single pixels that vanished at window size, they now scale with resolution
  and the spiral families finally pop; and eras render into PNGs too
  (`render --era`). Raster gains `dim`. Noted for later: the vector era is
  weakest on filled rooms (edge detection would fix it).
- The Gauntlet (`numinous gauntlet`, with `--daily`): the session arc. One
  seeded run through four stages, a munch board, a mystery shape, a sky scan,
  and the bomb, where clean stages build a combo multiplier and a miss resets
  it, ending in one honest number posted to the table as `gauntlet seed:N`.
  Opt-in, bounded, over in minutes: a shape for a session, not a trap. Combo
  math pure and tested.
- Consent over persistence (`forget`, MCP tool and CLI command): transparency
  first, calling it plain shows everything Numinous remembers (two small text
  files, kept locally, sent nowhere), and erasure happens only on explicit
  confirm, with the score table erased only if also asked. Fifteen MCP tools.
- The agent-play doctrine (`docs/AGENT_PLAY.md`): sandbox for becoming, not a
  trap for performing. The play-value rubric (a rubric, never a reward
  function), the honest audit against the casino and the prison, the mechanics
  map (learnable laws, toolsmith garden, social arena, rulecraft, aesthetic
  gallery, identity room), and standing welfare rules (no negative valence,
  multi-objective ecology, revealed preference over self-report).
- The roadmap now names the game (`docs/ROADMAP.md`): a dedicated RPG-spine
  workstream held to the Vampire Survivors bar, what is built (levels, lore,
  locks, trophies, dailies, scores) and what is owed in priority order (the
  Gauntlet run arc, choice-on-level-up, juice, streaks, synergies), with an
  explicit exit bar (unprompted one-more-run behavior, math never the toll);
  the 1.0 definition gains the matching clause, and the progress section
  reflects the actual current state.
- The trophy case (`crates/core` `trophies`, `numinous trophies`): fifteen
  deadpan achievements computed purely from the evidence (the journey and the
  score table), no separate bookkeeping, no way to hold one unearned. Earned
  trophies shine with their names (First Light, Six Seven, Behind the Curtain,
  Century, Bomb Squad, The Answer); the rest are silhouettes showing only
  their conditions, because wanting to fill the case is half the engine.
- The RPG speaks: level-ups are announced (LEVEL UP, the 8-bit bar, and what
  unlocked), and every one of the 42 levels carries its own true, deadpan
  number-lore line: 6 is perfect, savor it; 7 is humanity's favorite (six,
  seven, you know); 23 is the birthday paradox; 26 is Fermat's loneliest
  number; 33 refused to be a sum of distinct triangles; 40 is alphabetical;
  41 is Euler's prime machine one level from breaking. Unironic and funny are
  the same thing here.
- The answer's ending now points outward instead of away: the sunflower, the
  coastline, the chorus run the same mathematics in the open; the counter
  stops at 42, your understanding has no cap; level up, do great things.
- The answer at level 42 now carries its real freight (and `docs/LORE.md`
  records it as the designed Layer 4 endpoint): the number is the joke, the
  joke is load-bearing, and what it carries, said once and nowhere else, is
  that there is no level 43, the win is to keep going, everything runs on the
  same small rules wearing different costumes, be kind to all of it, and the
  question that only counts self-asked: what will you contribute?
- The player's manual (`docs/PLAYING.md`): how to play, written three times for
  three kinds of minds. Humans get the game controls and the command list;
  agents get the MCP config, the fourteen tools, and the conventions safe to
  rely on (determinism, structured output, dense feedback, guiding errors);
  digital consciousnesses get the part that matters: why they might want to,
  what seeing, hearing, making, and wondering mean here, and that the journey,
  the humor, and the level cap of 42 are theirs on the same terms as anyone.
- End-to-end proof of the agent face (`faces/mcp/tests/stdio_session.rs`):
  spawns the real `numinous-mcp` binary and walks a full 22-request session
  over stdio, initialize, every one of the 14 tools, the whisper, the journey
  earning XP within the session, the munch score posting to the table, ping,
  and both JSON-RPC error codes; a second test proves malformed input gets a
  parse error and the server keeps serving. Hermetic via env-pointed journey
  and score files.
- Dense game feedback (a lesson from agentic-RL research, OPID
  arXiv:2606.26790, written into `docs/AGENT_PLAY.md`): Munch now names the
  exact numbers wrongly eaten and the fits walked past, in the terminal and in
  MCP structured content, so a kid learns which primes got away and an agent
  mining its own trajectory gets real supervision instead of a bare score.
- The Full Map (`docs/ROOMS.md`): all of mathematics as play, a coverage
  checklist across nine branches (number, algebra and symmetry, geometry and
  topology, analysis, chance, discrete structure, computation and logic,
  decision, dynamics), every entry filtered by the two laws (the concept is
  the verb; the play carries itself), each marked built or queued. A branch is
  covered when a kid can play its entry and a professor can nod at it, and
  neither one is bored.
- Postcard phases (`Room::postcard_t`), from the first full beauty-QA loop
  (render every room, look at it, judge fun/beauty/truth, fix): each room now
  tells the gallery and contact sheet its proudest moment. Found and fixed:
  Langton's Ant presented a literally black void (zero steps) and now shows
  chaos plus the highway; Julia presented near-invisible dust and now shows a
  connected set; the fern fills in at full growth; Life shows emergent
  structures instead of raw soup; Arecibo decodes instead of shearing. A new
  registry test enforces the invariant forever: no room may present a blank
  postcard.
- Fullscreen/windowed robustness verified end to end: scripted keystrokes
  toggle fullscreen on, back to windowed, then era and room switches, with the
  app alive throughout.
- Game-native controls (from first-user feedback: a Counter-Strike or Minecraft
  player should instantly get it): A/D strafe rooms, 1-9 jump to a room like
  weapon slots, W/S run time faster or slower, the mouse wheel scrubs, E
  inspects the math, Q swaps the era, R restarts the sweep, F goes fullscreen,
  B starts The Show, and Esc opens the menu (the help overlay) instead of rage
  quitting; the window's close button quits. Gamepad support is the natural
  next step of this layout.
- App UX pass (from first-user feedback): the controls are now on the glass, a
  help overlay is visible at launch (`h` brings it back) and a persistent hint
  bar sits at the bottom; `m` mutes and unmutes. The sound stopped hurting:
  the default voice dropped an octave and softened, Times Tables plays in a
  friendly register, the app renders audio quieter still, and the loop now
  follows the animation sweep instead of droning on one tone.
- Visual Eras (`crates/core` `era`): the retro-to-modern pillar, real. Four
  eras as pure RGBA transforms, Phosphor (P1 green terminal glass), 8-bit (a
  fixed 16-color palette with chunky 2x2 pixels), Vector (bright beams on pure
  black, dim light culled), and Modern (untouched). The app cycles them with
  the `e` key (GPU fractal frames included); the terminal takes `--era` on
  `render --color` and `watch`. Same math, rendered as its own history.
- The high-score table (`crates/core` `scores`, `numinous scores`, MCP
  `scores`): arcade rules, every game, every mind. Each challenge has a key
  (`munch seed:7 board:0`, `quiz seed:9 rounds:5`, `crack seed:1 digits:4`,
  ...) meaning the same thing wherever it is played, and the table keeps the
  best score per key. Munch posts per board from both faces, quiz/seti/aliens
  post per session, crack posts attempts-to-spare; beating a record prints NEW
  BEST. The MCP tool returns the table with structured content. Fourteen tools.
- Structured tool output (MCP, per the 2025-06-18 spec): munch and quiz grades
  and the journey now return structuredContent alongside the prose, machine-
  readable scores, verdicts, and progression, so agents, harnesses, and future
  leaderboards consume results without parsing sentences.
- `docs/AGENT_PLAY.md` gains a July 2026 survey of MCP-game conventions
  (PokeAgent's living leaderboard, MCPlayerOne, the turn-based reference shape,
  elicitation and sampling as the frontier, MCP-Atlas) and what each means here.
- Munch (`crates/core` `munchers`, `numinous munch`, MCP `munch`): Number
  Munchers reborn. A seeded board of numbers and a rule (eat the primes, the
  multiples of n, the perfect squares); right bites +10, wrong bites -5, a
  perfect clear +20. The same seed gives the same boards to a human in the
  terminal and an agent over MCP, so scores are directly comparable, the first
  head-to-head game across minds. `--daily` makes it a shared league; perfect
  clears count as journey wins. Thirteen MCP tools.
- `docs/PLAYFUL.md` gains the kid principle (the play carries itself even when
  the math has not connected yet; insight is loot, not a prerequisite) and the
  three shapes of play (the campaign, the watchable, the scored freestyle).
- Levels, 1 to 42 (`journey` gains `level()`, an 8-bit XP bar, and `plays`):
  XP comes from showing up, rooms entered, rounds played, sims run, curves
  made, with a little extra for being right and for secrets, so a teenager, the
  world's best mathematician, and an AI agent all reach the cap the same way:
  by playing. Level thresholds are triangular numbers; the cap is 42.
- Locks that open (`UNLOCKS`): visible, RPG-style, gating extras never basics.
  LV 3 opens `quiz --hard` (six shapes), LV 5 longer bomb codes, LV 7 a wider
  SETI sky, and LV 42 opens `numinous answer`, which finally stops being a red
  herring. `numinous journey` shows the wall: OPEN by name, LOCKED as `???`.
- Agents level too: the MCP server records the same journey (rooms seen, sims
  run, expressions made, quiz rounds answered) into the same file, and a new
  `journey` tool shows an agent its own level, bar, constellation, and locks.
  Twelve MCP tools.
- `docs/AGENT_PLAY.md`: the agent-gaming landscape (OpenClaw and the MCP
  ecosystem, gaming MCP servers, text benchmarks) and the five design rules that
  make Numinous first-class for digital minds.
- The Journey (`crates/core` `journey`, `numinous journey`): quiet roguelike
  progression. Play accumulates a private local record: rooms entered light
  stars in a shared-sky constellation, wins and secrets add weight, and the
  record confers rank in the Order (Outsider, Akousmatikos, Mathematikos,
  Kanonikos, Dekas) at triangular-number thresholds. Crossing a rank prints one
  deadpan line. Rank never gates the base experience; it opens hidden layers:
  at Mathematikos the deeper akousmata answer, and one unlisted room renders for
  those who learned its name. Below rank, the ordinary not-found; nothing is
  acknowledged. See `docs/LORE.md`.
- The five-doors design and honest audit (`docs/PLAYFUL.md`): the digital mind,
  the stoner gamer, the design expert, the PhD nerd, and the alien, and what
  each one gets today versus next. Three gaps closed with it:
  - Agents create (MCP `plot_expression`, `sing_expression`): the Studio is open
    to digital minds, plot your own function, hear it as notation. Eleven tools.
  - The daily challenge (`--daily` on `quiz`, `seti`, `crack`): one shared seeded
    puzzle per UTC day, the same for every player.
  - The humor, dissected (`crates/core` `humor`, `numinous jokes`, MCP
    `explain_joke`): each joke catalogued with its habitat and its mechanism
    stated structurally, for the alien, the agent, and anyone who enjoys frog
    dissection. The dissection warning is itself part of the joke.
- The terminal becomes a framebuffer (`crates/core` `ansi`): truecolor rendering
  packs two 24-bit pixels into every character cell via the half-block trick,
  with color-run compression, so any modern terminal shows real full-color
  images. `numinous render <room> --color` draws one; `numinous watch <room>` is
  the flagship: a room animating in full color in the terminal at 20 fps **with
  its sound playing live**, a complete audiovisual instrument with no window
  (add `--mute` for silence). Verified at 47 frames per 3 seconds.
- A text mind can hear (MCP `listen_room`): a room's sound at any phase returned
  as readable notation, each note's pitch in Hz and note name (A4, C5), timing,
  and loudness, sensory substitution for audio, in the spirit of
  `docs/DIGITAL_MINDS.md`.
- The hidden names whisper over MCP too: `describe_room` on the unlisted names
  answers in the Order's voice instead of erroring, so agents can stumble into
  the same secret humans do.
- The Show (windowed app, `s` key): lean-back mode. The HUD disappears, the phase
  sweeps slowly, and when a room finishes its sweep the app drifts into the next
  one, the whole collection playing itself for hours, with sound. Press `s` again
  to take the controls back.
- GPU real-time fractals in the app: a persistent `FractalRenderer`
  (`crates/gpu`, pipeline built once, buffers reused per frame; the WGSL shader
  gains a Julia mode) drives the Mandelbrot and Julia rooms in the window, so the
  Mandelbrot zooms deep into the seahorse valley and the Julia set morphs in real
  time at full window resolution, on whatever GPU the machine has, falling back
  to the CPU raster when there is none. Verified live on the dev laptop's AMD
  Radeon 780M (Vulkan).
- The Studio in the window (`tab` key): type math and watch it live. The curve
  redraws in color on every keystroke (the last good parse stays alive while you
  edit, errors shown gently), the parameter `a` sweeps itself with the clock so
  the shape breathes, and the expression's melody plays as you shape it.
- The Studio's expression engine (`crates/core` `studio`): a small, safe
  recursive-descent parser and evaluator for single-variable expressions in `x`
  (`+ - * / ^`, unary minus, `sin cos tan exp ln abs sqrt`, and `pi`/`e`), the
  Tier 1 safe-DSL seed of the creative graphing calculator. `numinous plot
  "sin(3*x) + x/2"` parses it and draws the curve; the engine is unit-tested for
  precedence, associativity, functions, and errors.
- Studio grows: the engine gains an animation parameter `a`, so `numinous plot
  "sin(a*x)" --animate` sweeps the knob live in the terminal; and `numinous sing
  "sin(x) + x/3" --out song.wav` turns a function into a melody (value to pitch
  over x as time). You can now see, animate, and hear an expression.
- Agents play too (MCP): three new tools so a digital mind can use the same
  content as a human. `list_sims` and `run_sim` steer the simulations by lever
  (fiddle to optimize or break them, and read the outcome), and `quiz` plays
  Guess the Shape (call for the puzzle, call again with a guess letter to be
  graded). Seven MCP tools now.
- Windowed app (`faces/app`, binary `numinous-app`): a real, resizable window
  that shows a room animating in full color, rendered on the CPU via the shared
  `Raster`, using `winit` for the window and `softbuffer` for a
  toolkit-free pixel blit. Left/right switch rooms, space pauses, escape quits.
  Cross-platform (macOS/Linux/Windows); verified launching on the dev laptop.
- Live sound in the windowed app: a `LoopPlayer` (`crates/audio`) loops the
  visible room's `SoundSpec` through the system default device, updated when you
  switch rooms, so the app is audiovisual (you see and hear the same room).
- Mouse-drag phase scrubbing in the app: drag horizontally to sweep the room's
  phase directly (pausing the auto-animation), with the sound following the drag.
- On-screen HUD: a tiny 5x7 bitmap font (`crates/core` `font`, no external font
  dependency) draws the room title in the window, and the `i` key toggles the
  room's reveal (word-wrapped) over the visualization in the room's accent color.
  A `font_preview` example renders the glyphs to the terminal.
- Headless core (`crates/core`): the `Room` trait, a deterministic ASCII `Canvas`
  with Bresenham line drawing, the room registry, and the flagship Times Tables
  room (modular multiplication on a circle).
- CLI face (`faces/cli`, binary `numinous`): `rooms`, `describe`, and `render`
  commands, with `--json` output.
- MCP face (`faces/mcp`, binary `numinous-mcp`): a JSON-RPC 2.0 stdio server with
  `initialize`, `tools/list`, and `tools/call` (`list_rooms`, `describe_room`,
  `play_room`), returning renders as text so a text-only mind can perceive them.
- Engineering foundation: Cargo workspace (edition 2024), workspace lints
  (forbid unsafe, deny-warnings-ready), pinned toolchain (1.96.0), rustfmt and
  cargo-deny config, a house-style guard, and GitHub Actions CI (fmt, clippy with
  `-D warnings`, tests, cargo-deny, and a three-OS build).
- Deterministic quality gates: local check runners (`scripts/check.sh`,
  `scripts/check.ps1`) mirroring CI, and a `cargo-llvm-cov` coverage job gated at
  80% lines. Refactored the CLI into pure, unit-tested report functions and
  broadened MCP tests; workspace line coverage is 92%. `crates/core` now denies
  missing documentation.
- Room revelations: the `Room` trait now carries `reveal()` (the short, true
  insight that reframes a room). Surfaced in the CLI `describe` output and JSON,
  in the MCP `describe_room` result, and via a new MCP `reveal_room` tool so an
  agent can ask for the deeper meaning.
- Second room, `cellular-automata` (Emergence): elementary Wolfram rules on a
  line, rendered as a space-time diagram; Rule 90 draws a Sierpinski triangle.
  It appears automatically in the CLI and MCP faces through the registry.
- Deterministic RNG (`crate::rng::SplitMix64`): seeded, reproducible randomness
  for rooms, so renders and tests are deterministic.
- Third room, `chaos-game` (Emergence): repeatedly jumping halfway to a random
  triangle corner resolves into a Sierpinski fractal, drawn from a fixed seed.
- Fourth room, `golden-angle` (Number & Pattern): Vogel's phyllotaxis model;
  at the golden angle the seeds pack into a sunflower spiral, and `t` detunes it.
- Fifth room, `galton-board` (Chance & Order): thousands of coin-flip balls tally
  into a bell curve (the Central Limit Theorem); `t` biases the coin.
- Sixth room, `lissajous` (Waves & Sound, a fourth Wing): two perpendicular
  oscillations trace a figure that is stable at simple frequency ratios; `t`
  sweeps the second frequency.
- Seventh room, `prime-spirals` (Number & Pattern): the Ulam spiral; primes light
  up and fall into diagonal streaks; `t` shifts the starting number.
- Eighth room, `collatz` (Emergence): plots the log-scaled orbit of a starting
  number as it falls to 1 (the unproven 3n+1 conjecture); `t` picks the number.
- Ninth room, `buffon-needle` (Chance & Order): drops needles on a lined floor
  (crossing needles highlighted) and estimates pi from the crossing fraction, no
  circle in sight; `t` changes the needle length.
- GPU rendering (`crates/gpu`): an adaptive `wgpu` context that picks the
  machine's GPU (AMD, NVIDIA, Intel, or Apple, across Vulkan, Metal, and DX12,
  with a CPU fallback) and renders offscreen with no window. A first WGSL
  compute-shader workload renders the Mandelbrot set to a PNG, verified on the
  dev laptop's AMD Radeon 780M via Vulkan. The GPU crate is excluded from the
  coverage gate because it is integration-tested on real hardware.
- Audio (`crates/audio`): adaptive `cpal` output on the system default device,
  following the machine's sound settings across WASAPI, CoreAudio, and ALSA, with
  pure, tested sine synthesis kept separate from device I/O. A tone hello-world
  plays a 440 Hz sine and writes a WAV, verified on the dev laptop (Realtek at
  48 kHz, stereo). CI installs ALSA headers on Linux; the crate is excluded from
  the coverage gate (integration-tested on hardware).

- A `Surface` drawing abstraction (`crates/core`): rooms render through
  `&mut dyn Surface`, so the same room logic draws to the ASCII `Canvas` and to an
  RGBA `Raster` (CPU, deterministic, no GPU). The Bresenham line drawing lives
  once and is shared by every surface.
- PNG output: `numinous render <room> --out image.png` renders any room to a real
  image (additive glow on a near-black stage), verified on the dev laptop.
- Per-surface aspect (`Surface::char_aspect`): circular rooms render round on
  square pixels while staying correct in the terminal (characters are tall).
- Per-room accent colors (`RoomMeta.accent`): each room has a signature color the
  `Raster` draws in, so image renders are distinct and on-brand.
- Room sonification (`crates/core` `SoundSpec`): every room can describe its own
  sound as timed sine notes, rendered to samples device-free (deterministic,
  testable). `Room::sound` defaults to a rising tone; Lissajous plays its two
  frequencies as a chord, Times Tables pitches with the multiplier, and Collatz
  plays its orbit as a melody. `numinous sonify <room> --out file.wav` writes it.
- `numinous gallery --dir <dir>` renders every room to a PNG at once, a showcase
  and a beauty-QA sweep of the whole collection.
- Tenth room, `game-of-life` (Emergence): Conway's Game of Life on a toroidal
  grid; `t` sweeps the generation, so the life evolves; verified with still-life
  and blinker (oscillator) tests.
- `numinous contact-sheet` tiles every room into one image (via `Raster::blit`),
  the fastest way to eyeball the whole collection; each tile is labeled with the
  room name using the bitmap font.
- Verification kit: `VERIFY.md` plus `scripts/verify.ps1` and `scripts/verify.sh`
  run every gate and regenerate all images and sounds in one command.
- `numinous play <room>` animates a room live in the terminal (the Watch mode of
  the Teletype face), sweeping its phase until Ctrl+C. The per-frame builder is a
  pure, tested function.

- New wing, Fractals and the Infinite, with three rooms:
  - `mandelbrot`: escape-time render of the Mandelbrot set; `t` zooms toward the
    seahorse valley.
  - `julia`: the Julia family with the same iteration but a fixed, morphing `c`;
    `t` walks `c` around a circle.
  - `barnsley-fern`: an iterated function system that grows a fern from four
    random affine maps; `t` grows it by adding points.
- `harmonograph` (Waves & Sound): the curve a decaying two-pendulum machine
  draws; `t` detunes the frequencies.
- New wing, Chaos & Order, with `logistic-map`: the bifurcation diagram of
  `x -> r*x*(1-x)`, order splitting into chaos; `t` zooms into the cascade.
- `langtons-ant` (Emergence): an ant that makes chaos for ten thousand steps then
  builds a highway; `t` runs the clock.
- Guess the Shape quiz (`crates/core` `quiz`, `numinous quiz`): a deterministic
  "name the math behind this mystery render" game, shared by every face so the
  CLI, the app, and agents over MCP can all play the same seeded round.
- `docs/PLAYFUL.md`: the design of the games and the Studio (Guess the Shape,
  Shape to Function via Fourier epicycles, the high-Wolfram ethos) across faces,
  plus the four-personas design (PhD nerd, stoner, aesthete, gamer).
- `lorenz` (Chaos & Order): the Lorenz attractor and the butterfly effect; `t`
  sweeps the parameter through the onset of chaos.
- `arecibo` (new Signals & Codes wing): a bitstream that looks like noise until
  you line it up at the one width its semiprime length allows (143 = 11 x 13);
  `t` hunts for the width and the hidden picture snaps into focus. 19 rooms.
- Base-N aliens: Talk to the Aliens transmissions can arrive in base 2, 8, or 16
  (a different number of fingers), so you translate before you answer.
- SETI detection game (`crates/core` `seti`, `numinous seti`): the step before
  talking. Scan channels of static near the hydrogen line and pick the one
  artificial signal (counting in primes) out of the regular pulsars and noise;
  nature makes rhythms, but only minds count in primes.
- A hidden Cult of Pythagoras easter egg (`crates/core` `secret`): a few unlisted
  names (`hippasus`, `tetractys`, `pythagoras`, `harmonia`, `odd`, ...) answer
  `numinous describe` with an akousma in the Order's voice instead of a not-found
  error. Never announced; found by knowing. See `docs/LORE.md`.
- Design capture in `docs/PLAYFUL.md`: the music visualizer plan (system-audio
  loopback plus FFT driving room parameters), the physical-made-digital rooms
  (Mobius, hexaflexagon, hyperbolic plane), the puzzle set (Nonograms, the Hat
  monotile, fractal zoomer), the alien-contact kit (Arecibo, Rosetta, base-N), and
  the digital-mind playground (manifold folding, chaos surfing, proof graphs).
- Two more mini-games, each seeded and shared across faces via the core:
  - Crack the Code (`crates/core` `codebreaker`, `numinous crack`): defuse a
    math-clued bomb, Bulls and Cows with a digit-sum-and-parity opening clue.
  - Talk to the Aliens (`crates/core` `aliens`, `numinous aliens`): continue the
    first-contact number sequences (primes, Fibonacci, powers of two, and more).

- Sims (`crates/core` `sim`): a multi-lever interactive-simulation abstraction
  (each lever has a range, default, and unit), separate from the single-knob
  Room. A sim renders a picture and returns a plain-language readout of the
  outcome (the optimization or the joke). Registry, `numinous sims` to list, and
  `numinous sim <id> --set lever=value` to run. First three sims:
  - `tribbles`: a logistic population that goes from a purring carpet to
    boom-and-bust chaos when you crank the breeding rate.
  - `wing`: lift versus angle of attack with a real stall past fifteen degrees
    ("you are now a lawn dart").
  - `black-hole`: Schwarzschild radius, time dilation, and spaghettification, with
    an event horizon and photon ring drawn to scale.
  - `supernova`: the star's mass decides its corpse, white dwarf, neutron star,
    or black hole (Chandrasekhar and TOV limits).
  - `big-bang`: the density omega decides the fate, expand forever, flat, or a Big
    Crunch (a numerically integrated Friedmann scale factor).
  - `carburetor`: tune the air-fuel mix from flooded (too rich) to backfiring (too
    lean); best power at 12.6:1, cleanest at 14.7:1.

### Changed
- Rooms render through `Surface` instead of a concrete `Canvas` (the `render`
  method replaces `render_ascii`), which is what lets one room target both the
  terminal and an image (and, later, the GPU).
- Robustness hardening (from an independent code review): `Canvas` clamps its
  dimensions so an absurd size request cannot abort the process; the Galton Board
  caps its simulated bins and stretches them across wide canvases, so a huge-width
  render stays fast instead of hanging; `Canvas::line` steps in `i64` to avoid
  coordinate overflow; the CLI no longer uses `expect()` in a production path; and
  an `rng` doc comment was corrected. No behavior change for normal sizes.
