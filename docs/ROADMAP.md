# Roadmap

The evidence-labeled plan: what is true now, what comes next and why, and the
bar each milestone must clear. Built, Measured, Observed, Designed, and
Hypothesis carry the meanings defined in `RESEARCH.md`, and work with none of
that evidence yet is called open. If this file and the root `README.md`
disagree on what is built or what is next, this file wins.

Shipped detail lives in `../CHANGELOG.md` and in each topic's owner doc (the
map is [README.md](README.md) in this folder). The cycle-by-cycle build ledger
this file carried through `v0.4.0-alpha.31` is preserved, frozen and unedited,
in [history/ROADMAP_LEDGER.md](history/ROADMAP_LEDGER.md).

## Now

Reviewed 2026-12-23.

**Current release state: 0.5.0-alpha.30, Sensory Alpha active with its exit
open.** The 0.1 Public Foundation, 0.2 Flagship Proof, and 0.3 Tactile Alpha
agent-and-machine exits are met and stay CI-locked. The package minor names
the active milestone, not the oldest open gate. Understanding Alpha's external
registration, calibration, independent review, allocation freeze, and qualifying
cohort remain open (decisions entry 1); moving the active line does not claim
that study passed. Human playtests remain optional feedback and do not block
Sensory Alpha. Its physical pacing receipts measure machines, not participants.

**Breadth (Built).** 365 catalog rooms in 13 wings plus hidden content, 6
lever-driven sims, 11+ games, three faces over one core, deterministic
creation and persistence, 24 core mathematical oracles (`crates/core/src/oracles.rs`,
CLI `numinous oracles`), Pleccative Play across App/CLI/MCP, RAM-only Social Numinous
session transport (`crates/broadcast/src/social.rs`, pending owner UX evaluation),
and 47 MCP tools in all (ASCII by default, with opt-in `image: true` PNG and
`audio: true` WAV):
24 public play tools,
22 private tools for progression, creation, study, or local state,
and one local broadcast consent control. A deterministic matrix of
3153 screens covers every catalog room plus the shared game, overlay, Show,
Studio, and audio-state branches. Breadth is not a substitute for depth.

**Release policy (agent-and-machine track, founder policy 2026-08-02).**
Milestones advance on automated and agent evidence. Humans may play, but no
human is required to test or validate for the **1.0 Agent-and-Machine First
Light** track. Human stranger hallway, musician long-listening panels, and
accessibility sessions with disabled players are an optional parallel track
and never block an am-track exit. Claims those panels would support stay
unclaimed until they run.

**Direction (founder, 2026-09-04).** `NORTH_STAR.md` owns it: a gift future
minds can keep discovering and extending, where mathematical understanding
expands what a player can see, predict, and create, and where beauty, familiar
mastery, exploration, and company remain complete reasons to play.

### Next, in order

Short cells; the owner doc carries the detail. Each cell names its evidence
with the labels from `RESEARCH.md`.

| # | Next move | Can move now | Tracking | Evidence today | Done when | Owner doc |
|---|---|---|---|---|---|---|
| 1 | **The Sensory Lift** | Blocked on physical receipts | none (#471 closed) | Measured: the GPU post stack and direct surface pass their integrated-GPU budgets, the GPU post-stack photosensitivity sweep passes with 0 whole-frame violations across 356 rooms through 8x on Vulkan and is wired into nightly CI and Sensory Lift promotion (`PERFORMANCE.md`), and a Windows physical pair passed on the Framework 13 reference at an earlier revision. In progress: the closed set needs all six physical receipts at one frozen revision; the first native macOS attempt was refused because the console session was locked, and the Linux probe is built and awaits a desktop session. Built: room changes through the dark stage, critically damped drag dials and Studio knobs, a transition flash guard, and one shared master chain with reverb, shaped envelopes, independent music, effect, and room levels, a read-only CLI view of saved/default audio settings, and room-change audio washes; audio goldens follow the new articulation. Built: one smooth Mandelbrot color field across CPU and GPU, with the main cardioid and period-two bulb answered in closed form. Built: a shared mark brightness ramp, a validated accent lightness band, and color-free touch responses across the catalog. Built: persisted study body text sizes with source-anchored reflow, and composed headers with bounded titles and separate status. Built: persisted Interface Text at 100, 125, and 150 percent for Cabinet menus, room HUD lettering, and pause, banner, and journey overlays, reduced until titles and controls stay inside the window. Gallery, games, Studio, and in-room pictures keep their own layout scales. Built: the five flagship plates gate a fixed-grid luminance signature beside the exact PNG hash, and their room beds gate a normalized spectral fingerprint from the existing analyzer. Open: further software glow refinement, catalog-wide perceptual comparison, and the designed diff classifier | The six physical receipts close the set, the lift is promoted, and the visual goldens re-baseline once, deliberately, with it | `PERFORMANCE.md`, `SYNESTHESIA.md`, `VISUALS.md`, `SOUND.md` |
| 2 | **Mathematical honesty and photosensitivity** | Agent work | none (#473 closed) | Built: an exact or dithered iterator for the expanding maps, so no slope-2 map collapses to zero in binary floating point; Coupled Tents, Gauss Map, Ricker, and Pickover redrawn honestly and inside the measured flash budget; the flash sweep measured at the App's 60 frames a second up to its fastest 8x speed. Built: the automatic tours of `cellular-automata`, `julia`, and `lambda-map` are inside the measured budget through 8x, pump and phase nudge included. The cellular tour climbs once per cycle, Julia walks `c` out along the real axis, and Lambda walks one way on a horizontal segment. The sweep covers every cellular rotation, every pair of Lambda's dealt shifts, and Julia at its largest dealt offset. The sweep now measures each automatic room in every visual era. Vector brings up the beam continuously above black. The whole-frame known-over list is empty. Measured: the regional report finds local overages in automatic tours using opposing brightness changes and linear-light red saturation. Chua follows one circuit trace on fixed axes and leaves the regional red list. Tinkerbell compares the selected orbit with the classic butterfly and reports certified escape. Its automatic tour leaves the regional list. Figure Eight Knot shows the underpasses. Revised warm inks in five rooms clear the remaining measured regional red overages. The player's saved speed is kept. Measured: scripted drags and beat-driven point trails have a separate room lookup. The App spaces soft beat points. Rule 30, Interference and Halvorsen have paired core and App drag measurements. Built and Measured: the GPU post-stack photosensitivity sweep runs in nightly CI and records 0 whole-frame violations across 356 rooms through 8x on Vulkan (`PERFORMANCE.md`). Measured: Rabinovich-Fabrikant left the regional brightness list after a fourth-order step and a fixed window through the classic gamma neighborhood. Ikeda left the regional list and the interaction lookup after a fixed window on the classic neighborhood of the walk. Function Painter left the regional list: its automatic tour holds one map and walks the constant one way, and the hand still picks every map. The scripted drag remains a general overage of 8. Chladni left the regional list: the automatic tour takes one step of the mode gallery per cycle, and the hand still tunes every mode. Logistic Map left the regional list: the automatic tour holds the full cascade, then takes one step into the zoomed chaos, and the scripted drag remains a general overage of 4. Open: remaining regional brightness overages and other gestures | The picture itself stays inside the budget at 8x with the visualizer included, on every advance path. No room presents a floating-point artifact as dynamics | `MATHEMATICS.md`, decisions entry 2 |
| 3 | **The arc** | After row 1, for its done-when | none yet | Built: the three-door threshold in the App and over MCP; the caller-paced Show for minds; an App Show that names each room without printing its reveal unasked; core Show director profiles with seeded, contrast-aware ordering that keeps staged answers unperformed; the Front Hall collection; and The Overture as a core score that minds can play over MCP `watch_show` and in the App from Modes. The App performance uses the score's clock, keeps one bed, steps stills under reduced motion, and hands the Times Tables dial to the player. After that handoff, Modes offers Route Lab as an optional door. The piece does not autoplay. Route Lab nearest-next choices can be watched on the App, CLI, and MCP without changing the player's order | A first visit meets an authored opening rather than catalog order, and the App plays it in the lifted light (depends on row 1) | `DESIGN.md`, `INSIGHTS.md` |
| 4 | **Vibe: radio and chill** | Built | none yet | Built and Measured: `Cabinet > Modes > Vibe` runs on the core `VibeDirector` and `VibeSeamClock` (`crates/core/src/show/vibe.rs`). The radio station plays on its live broadcast clock; rooms are matched by track BPM and key, filtered out of `KNOWN_OVER_FLASH_BUDGET` and `KNOWN_OVER_FLASH_AREA`, and capped at `VIBE_MAX_TIME_SCALE` (`1.5x`); rooms change only on eight-bar phrase or track seams through the dark-stage dissolve; screensaver manners suppress reveals, prompts, scores, and Journey visits (only a brief fading track title surfaces on track change); reduced motion holds certified stills changing only on track seams; any touch hands the current room immediately into Play without stopping the radio. Core and App tests verify long-session bounded state, seam alignment, reduced motion, touch takeover, and a measured 60 FPS multi-room dissolve flash check (`DESIGN.md`, "Vibe: radio and chill") | Numinous can be left on for hours like a radio: the music leads, rooms change on its seams inside the certified flash envelope, no text or prompts appear, and any touch hands the current room back | `DESIGN.md`, `MUSIC.md` |
| 5 | **Room depth** | Owner keep-or-cut calls, then agent work | none yet | Built: Attention and Strange Loop are rebuilt. A packaged round called Attention dull and kept it. A packaged round called Strange Loop worth staying in. Open: the thin-room scorecard and the commissioned cohort. Built: Elliptical Billiard connects a hand-aimed flight to its hidden curve and a pitch pair that meets at the focal boundary. The catalog tracks short doorway captions as they are rewritten. Built: Cabinet, CLI and MCP browsing mark the Front Hall rooms and authored mathematics readings | Those two rooms are rebuilt, thin rooms are deepened or cut through the keep-or-cut scorecard, and the commissioned rooms (the Braid, the Calm Axes, the Seventeen Stamps, the Seven Bridges, and Noether's Mirror) lead the next cohort | `ROOMS.md`, `QUALITY.md` |
| 6 | **Wing taxonomy and voice pass** | Owner ruling on wing shape | none yet | Built: `CATALOG_WINGS` closes the set at 13 wings, and the doorway rules are locked by tests. Designed: the house voice in `DESIGN.md` | The wing shape has a ruling, and every doorway and reveal on the authored paths reads in the house voice | `ROOMS.md`, `DESIGN.md` |
| 7 | **Structural debts** | Agent work | none yet | Built: Polish Wave workstreams 1 to 6, CLI module extractions (`maintenance.rs`, `radio.rs`, `workbenches.rs`, `media_export.rs`, reducing `faces/cli/src/main.rs` from 6,465 to 4,527 lines), core inline test extractions (`crates/core/src/{path_closure_tests,persistence_tests,studio_tests}.rs`), crate-and-dependent-scoped `scripts/hooks/pre-commit` cargo test runs (`ENGINEERING.md`), and `mypy --strict` coverage across 61 of 62 Python gates (`scripts/python-quality.py`; `dependency-migration-performance.py` stays byte-locked by `docs/evidence/dependency-migration-2026-08-02.json`). Open: further god-file splits (`faces/cli/src/main.rs`, `crates/core/src/studio.rs`, `crates/core/src/rooms/catalog.rs`, `faces/mcp/src/tests.rs`) and dual render paths | Workstream 7's seams close without reopening the player-facing workstreams | `ARCHITECTURE.md`, `QUALITY.md` |
| 8 | **Listen: the music display** | Built | none yet | Built and Measured: `Cabinet > Modes > Listen` runs on `ListenDisplayState` and `ListenPreset` (`crates/core/src/listen.rs`, `faces/app/src/listen.rs`) with three original full-frame presets (`Bars`, `Scope`, `Density Field`) driven by the shared seven-band analysis across room bed, mixed output, and OS loopback (`V` cycles sources live; `Left`/`Right`/`1`/`2`/`3` switch presets live without stopping music). Silence and mute settle smoothly into calm finished frames; reduced motion freezes phase and modulates density gently without strobing; `NO_COLOR` keeps meaning in shape; touch leaves into Play and `Esc` returns to Cabinet without stopping music. Core tests verify whole-frame and regional flash safety across all three presets under an adversarial 10 Hz square-wave audio pulse in both full and reduced motion (`DESIGN.md`, "Listen: the music display") | In the App, Listen can be left on. The radio or a loopback source plays, a preset draws the frame from the bands, another preset can replace it without stopping the music, and reduced motion and the flash envelope hold | `DESIGN.md`, `MUSIC.md` |

The 0.4 Understanding cohort stays owner-blocked and is not on this list; see
**Blocked or optional** below.

### Mathematical play and instrument backlog

**Designed, source-anchored opportunity review.** The paper survey feeds room
depth and creator work; it does not displace the ordered work above. Its
[execution contract](MATHEMATICAL_PLAY.md) preserves the same ambition for a
child, a specialist and a digital player: an inviting, beautiful experience,
meaningful free play and games, and directly accessible mathematical tools.

The [work register and complete manuscript accounting](evidence/math-atlas/coverage.md)
assign every indexed paper to candidate work, a research lens, or an explicit
deferral. Each candidate has a first gesture, game, expert task, core seam,
dependencies, validation, scope and rejection condition. The
[interactive atlas](evidence/math-atlas/index.html) carries source sections,
selected construction insights, open questions and reasoned paper-to-paper
transfers. Coverage of the catalog is not a claim that all insights or proofs
have been exhausted. All proposed instruments remain Designed.

The [pattern-game sketches](MATHEMATICAL_PLAY.md#patterns-and-relationships-are-the-play)
make relationships playable through real moves, visual and auditory responses,
and inspectable results. The [digital-player interest review](DIGITAL_DEVELOPMENT.md#october-2026-interest-and-freely-chosen-play)
records current support and an optional formative study of chosen play. That
study is Designed; it does not add a release gate or establish enjoyment.

The [research graph direction](RESEARCH_GRAPH.md) starts with a Markdown
sidecar per paper and inspectable relationship evidence. Its next designed
slice is one curated object-and-operation trail, followed by a comparison
against search and notes alone. An executable graph door requires a checked
core operation; adding links alone does not establish usefulness or learning.

| Order within this backlog | Bounded next action | Selection or completion evidence |
| --- | --- | --- |
| Existing-object slice | Route Lab now replays nearest-next choices without changing the player's order. Compare curve inspection and waveform/correlation only if they offer a stronger paired play and expert task | One enjoyable reversible action and one independently checked useful result on the same saved object; create, compare, keep, reopen and export agree across faces |
| Shared mathematical object | Select one bounded matrix, convex polygon, finite probability or complex object that serves named rooms and a concrete user task | Owned core representation, finite limits, exact or numerical status, independent fixtures and export; no duplicated parser or mathematical backend |
| Expressive prototype | Select transport painting, a tile/periodic-surface experience, a spectral instrument or reversible circuits after its object exists | Faithful model and invariant checks plus a playable creation loop; source theorem scope stays distinct from the implementation |
| Specialist construction spike | Reconstruct one useful exact algebraic certificate, explicit flow box or inverse-probe model | Explicit source data, a bounded reproducible calculation and a clear transfer boundary; defer if the essential construction cannot be represented honestly |
| Persistent terminal workspace | Adapt useful core operations inside the CLI face | Keyboard, cancellation, resize and recovery checks; the same object and mathematical agency remain available through App and MCP |

The first slice includes only the shared reading/export work it actually
needs. Promote one candidate into **Next, in order** with its own deliverable
and checks when its foundations are ready. A large design menu is not a
commitment to ship every paper as a room, and a research-lens disposition must
retain the question that could make it useful later. Rust remains the default
for implementation and maintained research tooling.

Exploratory 10x backlog threads are tracked separately in GitHub issues without
adding release gates: modular Studio signal patching (`#547`), model-based
structural sonification (`#548`), opt-in verified interval arithmetic and proof
receipts (`#549`), live conjecture and counterexample workbenches (`#550`),
GPU-native 3D/non-Euclidean SDF raymarching (`#551`), deterministic
gesture-score five-second performance capsules (`#552`), and a shared
Matrix/Eigen-Operator core workbench (`#553`).

### The route to First Light

The product sequence remains sound, but the release path must stay smaller
than the design menu. Finish one coherent slice, merge it into passing main,
verify the published artifacts, and retire its work branch before starting the
next. A version change records active work or a completed exit; it does not
replace product progress. Human playtests are optional throughout this path.

| Stage | Concrete work to close | Evidence required |
| --- | --- | --- |
| Sensory Alpha | Cabinet and HUD lettering now follows saved Interface Text. Flagship plates gate a luminance signature and room beds gate a spectral fingerprint. Finish the remaining flash and color-vision decisions. Qualify the optional post stack at one frozen revision | Catalog and composed-screen regressions, audio render checks, flagship golden tolerances, and the closed physical pacing set |
| Authored start and return | Built: The Overture, Vibe (`Cabinet > Modes > Vibe`), and Listen (`Cabinet > Modes > Listen`) on the shared director, dissolve, audio bus, and flash-safe analysis with phrase/track-aligned changes, live preset and source switching, reduced motion, bounded history, and immediate takeover | Clock, phase, handoff, audio ownership, flash-envelope, and long-session regressions, plus native frame receipts |
| Portable Alpha | Verify published installs on every supported system, including native window, GPU, audio, saved state, and clean removal | Artifact provenance, clean-machine runs, and machine and device receipts |
| Creator Alpha | Close create, keep, reopen, export, and remix across all three faces. Keep incoming content bounded and previewable | Face parity, migration and parser tests, and a clean-install round trip |
| Collection and beta | Deepen or cut weak rooms, close keyboard and recovery gaps, and review the collection as one place | Committed per-room scorecards, source-blind agent rounds, catalog sweeps, and nightly soak |
| Release candidate and First Light | Freeze the candidate, close critical defects, rehearse update and rollback, and rerun the exact published set | Release operations drills, supply-chain and math checks, repeated candidate soak, and explicit remaining limitations |

The larger music, Flow State, hosting, and creator designs remain in their
owner documents. A design paragraph does not silently add a new release gate;
promote it into this execution sequence with a concrete deliverable and check
when its foundation is ready. Understanding study evidence remains a separate
open claim and an explicit 1.0-am gate under the current study contract, not a
reason to stop sensory, portability, or creator work.

### Decisions the am-track is waiting on (read this second)

The entries below separate measured behavior and its regression locks from
product choices and designed boundaries. They name decisions about what
Numinous should be rather than silently treating those decisions as unfinished
automation. They live here because this is the authoritative plan.

Each entry says what was measured, what is guarded today, and what changes
depending on the answer. Entry 1 names no rooms because it is about money
rather than the catalog. The remaining lists in entries 2, 11 and 12 name rooms, and those names are
not written by hand: each list lives in the code as a shrink-only known-failure
list, and a test requires every room on it to appear in this section, so this
cannot fall behind what the catalog actually does. The remaining entries are
about a single surface each and name it in the text.

**1. The 0.4 Understanding cohort needs budget and an external registration.**
An additional research gate for 1.0-am. The contract in `docs/UNDERSTANDING_STUDY.md`
requires live model participants through sealed fresh no-exposure contexts, with
per-model calibration ceilings and registration before calibration ordinal 1.
Fixtures cannot satisfy it and the contract rejects scripted conclusions. Every
other item on this list could be answered and 1.0-am would still wait on this
one. The paid run has not been authorized or performed. Choosing when to fund
it is optional; satisfying this evidence gate before claiming 1.0-am is not.

**2. Automatic tours pass the whole-frame flash check in every era through
8x. Some smaller regions exceed three flashes in one second.** The GPU
post-stack flash sweep ([#471](https://github.com/blisspixel/numinous/issues/471),
[#473](https://github.com/blisspixel/numinous/issues/473)) is now built and
measured in nightly CI; remaining regional brightness overages and other
gestures stay tracked here and in `docs/PERFORMANCE.md`.
`coupled-tent`, `gauss-map`, and `ricker` were resolved 2026-10-02 by fixing the mathematics. They
redrew a re-seeded chaotic orbit every frame, and two
were drawing floating-point artifacts. Coupled Tents now draws a density cloud
and reports the exact transverse exponent, which crosses zero at the true
threshold 1/4; Gauss Map keeps one seed per visit and reveals its legs over
time; Ricker draws 16 faded legs and a population strip whose light holds
steady because the long-run mean population is exactly 1. Equations, sources
and budgets are in `docs/MATHEMATICS.md`. The sweep now measures the App's worst
case, 60 frames a second on the doubling ladder from 1x through 8x, rather than
30 frames at 1x. That found five more rooms over the budget, at 8x only.
`logistic-orbit` was the same re-seeded-orbit defect and is fixed. Pickover's
orbit was fitted to its own extrema every frame, magnifying narrow orbits;
its measured failure differed between builds. It now keeps the map's invariant
`[-2,2]` projection and passes the same sweep without changing its parameters
or speed. Its renderer never substitutes unrelated geometry for an orbit.
`cellular-automata`, `julia`, and `lambda-map` were redrawn so the automatic
picture, not a speed cap, stays inside the budget on that measurement. The
cellular tour climbs once per cycle from the dimmest notable rule to the
brightest, and a dealt seed only rotates that staircase. Julia walks `c` out
along the real axis from the disk to dust. Lambda walks one way on a
horizontal segment, and a dealt seed stays on the falling side of that
portrait. Seeds 0 through 34 cover every pair of Lambda's real shift and
viewport shift. The sweep places all three automatic tours inside the budget
through 8x, pump and phase nudge included. The known-over list is empty.
The player's saved speed is kept, and a faster wish now runs. Every room's
automatic tour stays inside that measurement through 8x. A separate
[scripted input report](MATHEMATICS.md#scripted-input-and-flashing) measures
a hand drag and two beat patterns. Speeds between the doublings (set by the console or
Life's wheel) are held to that certified speed. The music visualizer's pump
and phase nudge are folded into the sweep at the same ceiling, and the App
clamps both so they cannot outrun it.
Tracked shrink-only by `no_catalog_room_flashes_past_the_photosensitivity_budget`,
which records the slowest failing speed per room and fails if a room goes over
that is not listed, goes over at a slower speed than recorded, or stops
violating and is not removed.

The regional baseline records the general and red peaks above three for each
room, era and speed. The nightly report includes the sampled location. In the revised sweep, at
normal speed in Modern the general peaks were 13 for Lorenz, 8 for The
Magnet and 3 for Sandpile. The former Chua tour reached 17 regional red flashes in Vector at normal
speed. Its revised [voltage trace](MATHEMATICS.md#chuas-circuit) measured
zero at the same location and across the sampled regions. These observations
use the default variation and overlapping 80 by 47 windows at 240 by 140.
The remaining regional overages are brightness changes. The measured rooms are

`aizawa`, `duffing`, `gingerbread`, `gumowski-mira`, `henon-heiles`, `hopalong`,
`lorenz`, `sinai-billiard`, `sprott`, `the-magnet`, `thomas`, and `times-tables`.
Rabinovich-Fabrikant left this list: a fourth-order step keeps the automatic
tour on the bounded end of the parameter walk, through the classic gamma
neighborhood, and the projection no longer fits each frame to that frame's
own extrema. Ikeda left this list: the automatic tour stays in the classic
neighborhood, inside one fixed window, so a compact island is no longer
magnified to fill the raster.
Function Painter left this list: the automatic tour holds one map and walks
its constant one way, so the rack no longer cuts the picture several times
inside the cycle. The hand still picks every map. The scripted drag remains
a general overage of 8.
Logistic Map left this list: the automatic tour holds the full cascade, then
takes one step into the zoomed chaos, r from 3.5 to 4. The scripted drag
remains a general overage of 4. Dense beats and the red reading on that drag
fall inside the budget. The hand still seeds the population.
Chladni left this list: the automatic tour takes one step of the mode gallery
per cycle, from the variation's pair to the next, instead of cutting through
every pair. The hand still tunes every mode. The regional report and the
scripted drag and beat patterns measure zero.
Henon left this list: a smooth reversible parameter sweep inside fixed canonical
bounds keeps the attractor framed cleanly across wraparound, leaving its scripted
drag in the separate lookup.
Multibrot left this list: a smooth reversible degree sweep at steady framing zoom
avoids 8x boundary zoom jumps, leaving its scripted drag in the separate lookup.
Zeckendorf left this list: a smooth reversible ceiling within one Fibonacci column
width avoids column-count snaps at wraparound, leaving its scripted drag in the
separate lookup.
Nine faster-tour-only rooms left this list across all four eras through 8x:
Clifford and Menagerie hold gentle single-pass gallery basin sweeps inside fixed
canonical bounds (`[-1-|c|, 1+|c|]`), De Jong, Pickover, and Rossler monotonically
reveal their canonical fixed-parameter trajectories (`3,500..10,000`, `1,200..24,000`,
and `1,500..6,000` steps) while preserving hand parameter pokes, Hofstadter Q
grows monotonically within one fixed `n = 180` horizon without peak-normalization
rescaling, Sandpile starts in its settled avalanche band (`540` grains, `96`
pour sweep), Sieve holds a fixed `15x15` lattice while smoothly advancing the
strike threshold without grid-resize strobes, and Whispering Table sweeps one
upper confocal sector cleanly. Their scripted drag/beat entries remain in the
separate lookup where recorded.
Two different facts sit inside the rooms that remain. A room already above
3 general flashes per second at normal speed, in any listed era, is flashing
in the picture. Holding that automatic tour still would clear the counter
and erase the motion the room is for. Those 11 rooms wait on a product
decision before any further tour edit: `aizawa` (Vector and Modern),
`duffing` (Vector and Modern), `gingerbread`, `gumowski-mira` (Vector and
Modern), `henon-heiles` (Vector and Modern), `hopalong`, `lorenz`,
`sinai-billiard` (Vector and Modern), `sprott`, `the-magnet` (Phosphor,
Vector, and Modern), and `thomas` (EightBit, Vector, and Modern). Lorenz
measures 6 in Phosphor and 13 to 14 in the other listed eras at normal
speed. The sole remaining faster-tour-only entry is `times-tables` (Vector
only, general rate 6 at 8x), left untouched to preserve its flagship golden
sweep from the two-times table through the four-lobe target at k = 5. The
scripted input lookup is a separate list of 74 rooms. An
automatic-tour change leaves those drag and beat warnings where they are.
The [regional red room review](https://github.com/blisspixel/numinous/issues/487)
records the earlier rates and the changes to each tour or palette.
The [hand-input review](https://github.com/blisspixel/numinous/issues/494)
covers Rule 30, Interference and Halvorsen. Their revised displays keep the
selected rule, wave intensity and trajectory readable as the hand moves.
The nightly App comparison also checks whether a long Rule 30 drag releases.
The room lookup retains the other drag and beat warnings.

**3. Touch responses without color (resolved).** `hilbert` now lights a
neighborhood along the thread, `percolation` leaves closed sites dark and lights
the connected cluster and shortest crossing, and `wireworld` separates the
conductor, electron head, and tail through the shared mark ramp. The ramp and
updated fixed mono thresholds also recover `magnet-fractal`. The catalog sweep
requires every visible pixel response to remain visible through `NO_COLOR`;
rooms whose entire picture stays unchanged remain on a separate shrink-only
list and still answer through their status.

**4. Accent brightness levels without color (resolved); dichromacy remains.** All catalog and hidden-room accents
sit within the shared CIELAB lightness band and keep the graphical contrast
floor against the stage. The raster gives faint, secondary, idea, and hot marks
distinct light levels. Catalog sweeps require increasing lightness and distinct
mono glyphs for drawn accent levels, and reject new dichromacy collapses. The
remaining warning and spectral distinctions are separate questions, tracked
in entries 11 and 12. `VISUALS.md` owns the standing mark and accent contract.
`julia`, `kaprekar`, `landauer`, `logistic-cobweb`, and `van-der-pol` previously
folded an accent-level pair for a dichromat; `MarkRole::Hot` in
`crates/core/src/raster.rs` now lifts clipped warm-orange accents in OKLab
lightness (`oklab_lift`), retiring `LEVELS_FOLD_FOR_A_DICHROMAT` to zero across
all 365 catalog rooms ([#516](https://github.com/blisspixel/numinous/issues/516),
measured in `docs/evidence/color-independence.json`). Warning and spectral
distinctions remain tracked separately in entries 11 and 12.

**5. Should Cult of Pi mark faults on a character terminal?** It computes a
fault mark and the character path drops it: 462 of 1,280 cells are faulted at
one measured phase and the terminal marks none of them. The pixel path draws
them red. Its reveal says the display faults are ours rather than pi's, so a
face that hides them may be making the point rather than missing it, and at one
character per cell a marker column would halve the field.

**6. Should a mono preference change what `sonify --layer room-bed` exports?**
It writes stereo unconditionally while every other layer writes mono. The export
declares itself a stable pre-master bed, and its stereo metrics (balance, width)
are degenerate in mono, so honoring the preference changes an artifact's
contract. The radio cache is correctly stereo and must stay so: it caches
licensed source.

**7. MCP opening a saved `.num` (resolved).** Yes, for portable capsule
data, not arbitrary paths. `open_creation` accepts canonical `.num`
text or a native link, and `fork_creation` continues it with exact lineage.
The caller decides whether to read a file and pass its contents. The pinned
inventory is now 47 MCP tools.

**8. App footer visibility (resolved).** The footer chooses its scale from the
complete status and controls, reducing scale before truncation. Widening no
longer hides a status that fit at a smaller size. A width sweep and composed
native raster regression require the default window to preserve both fields.
Player-set Interface Text is the separate decision below.

**9. Interface Text and separate source volumes are built.**
Settings persists independent music, effect, and room levels beneath master.
The study reader offers persisted 100, 125, and 150 percent body text,
reflowing around source positions without enlarging its navigation. Interface
Text uses those same sizes for Cabinet menus, room HUD lettering, and the
pause, banner, and journey overlays. The scale starts from the window's own
pixel scale and steps down until titles and controls fit. One hundred percent
keeps that window scale. Gallery, games, Studio, and in-room pictures keep
their own layout scales.

**10. Clean-machine execution, App and device evidence, and code signing.**
Needs real machines, at least two GPU vendors, and certificates. The physical
input session contract is executable and waiting for a run; nothing about it is
automatable from here.
Observed 2026-10-02, short of that bar: the published x86_64 Linux archive
installed, ran, and uninstalled cleanly on a headless Ubuntu 26.04 machine, its
CLI and MCP faces answered, and its App ran the Cabinet, The Show, and the
study reader under a virtual X display with no sound device, showing its
no-sound badge rather than failing. Launched with no display at all, it
aborted silently, which is now fixed. The full workspace suite also passed on
native aarch64 Linux (a DGX Spark). A real desktop session, a second GPU
vendor's App run, and signing remain open.

**11. Two rooms hide their fault marks from a color-blind player: `cult-of-pi`
and `laplace-clock`.** A different question from the color-free renderer, which
both already pass. That one asks what a player with no color sees; this asks
what a player who has color but fewer distinctions sees, which is roughly one
man in twelve. The warning ink means this cell is wrong, and against these two
accents it is told apart from ordinary ink by hue alone: `cult-of-pi` separates
them by 129 for ordinary vision and under 14 for a deuteranope, `laplace-clock`
by 61 and under 13 for a tritanope. Measured by `crate::dichromacy` using the
Vienot, Brettel and Mollon 1999 simulation and CIELAB, and tracked shrink-only.
Fixing either means changing an ink or an accent, which changes what the room
looks like to everybody, so it is a decision about the product. Note the
neighbouring case that is deliberately not on this list: `phantom-jam` separates
the same pair by only 34 even for ordinary vision, which is a contrast problem
rather than a color-blindness one.

**12. Five spectral pairs still fold for a color-blind player, and whether
that matters differs per room.** The catalog has four spectral inks that rooms
combine for prismatic light. The `'@'` ink was magenta `[216, 40, 190]`. That
was the catalog's largest collapse: `times-tables` separated it from its accent
by 95 for ordinary vision and by under 1 for a deuteranope. It is now teal
`[7, 118, 140]`, chosen because the same audit drops the list from sixteen
pairs to five and adds no room, while the ink stays apart from the green, amber,
and violet inks. The decision is `docs/decisions/0005-no-magenta.md`.

Five pairs across five rooms remain: `circle-map`, `function-painter`,
`message-heals`, `riemann-sphere`, `times-tables`. The remaining room to
speak with the ink: `circle-map` uses it for where the orbit settles as against
where it merely passed, which is the mode locking itself. Four decorate:
`function-painter` marks the hand's own reticle, `message-heals` squiggles the
noisy wire the row layout already names, `riemann-sphere` brightens a pole the
INF tag already announces, and `times-tables` still folds the green chord ink
into the hot accent, which only bands where a chord starts.

`bayes-update`, `buffon-needle`, `josephus`, `murmuration`, and `newton` left
the list when the ink changed. Their earlier readings stay in the history of
this entry and are not repeated as current verdicts.

The readings live in `SPECTRAL_INK_READINGS` beside the collapse list and are
locked both ways: a room cannot join the collapse list without a reading, a
fixed room's verdict must leave, and this section must file every room under
the verdict its reading gives. What remains for `circle-map` is a second
channel for what its ink says, which would change what that room draws. The
other four remaining folds are decorative.

**13. Should Numinous call out to a computational answer engine?** The idea is
natural: services of the Wolfram Alpha kind are very good at things this
product cannot do, and MCP makes calling one easy. The two halves of the idea
point in opposite directions, and only one of them should be built.

Calling an external service would cost the product its spine. Determinism is
the promise the math-only doorway is made of, that nothing is hidden, nothing
is random, and the same call always returns the same answer. A network read is
exactly the hidden state that sentence excludes, and it would take offline
play, the exact replay a receipt is verified against, and the guarantee that a
turn taken a decade later meets the same room. It would also send a player's
own expressions off the machine, in a product whose privacy posture is that
play writes nothing and keeps nothing.

The useful product direction is freely chosen play with useful mathematical
instruments. A player can meet a relationship through manipulation, ask for an
explanation immediately, or use an exact calculation directly. Study and tools
are never earned access. Graphing calculators and computational tools provide
valuable precedents for serious work and open-ended play on the same object.
The interface should preserve that freedom and the rooms' sensory character.

And the composition already works, one level up, without anything being built.
A digital mind playing over MCP can hold both servers at once, compute in one
and play in the other. That is what the protocol is for, and it means the
benefit is already available to the player who wants it, at no cost to the
world's determinism.

So the useful half is native. Another reading of a capsule the player
already wrote, replayed from core on the App, the CLI, and MCP together.
The instrument rungs (the sixth rock in the history ledger) now reach named
pitches and MusicXML 4.0 score export of the sung melody across core, CLI, MCP,
and the App F4 share. Built: frequency tones; the slope of
`sin(a*x)` and `cos(a*x)`, including a sum with a line or an integer power of
`x`; and slopes of sums of up to twelve oscillator terms, on a path or a graph.
Still hypotheses: the rest of the slope grammar, a thirteenth term, and the
winding of a closed path (one integer, no topology command).
Polar plots, 3D, and the live pattern transforms stay where `STUDIO.md`
already plans them. A natural-language question, step-by-step homework,
and curated facts about the world stay out with the external call.

**Research update, 2026-10-08:** the [native tool comparison](INTERFACES.md#native-mathematical-tools)
now distinguishes existing behavior from proposed CLI and persistent terminal
tools, including matrix inspection, bounded solving, fitting, transport, and
reproducible comparisons. The [paper atlas](RESEARCH.md#mathematical-play-and-useful-instruments)
has a separate analysis for each indexed manuscript. Its
[execution contract and work register](MATHEMATICAL_PLAY.md) give every paper
an explicit destination and define scoped candidates. These remain Designed
proposals and Hypotheses; selection follows the mathematical-play backlog
above without adding release gates or reordering **Next, in order**.

### Standing gates

- **Standing gate:** keep 0.2 and 0.3 proof, the seven-room Universal Wager and
  generic call, coverage, dependency review, RustSec, CodeQL,
  install/play/uninstall roundtrips, four-platform packaging, and the one
  protected `main CI` result green. A regression reopens a completed milestone
  and invalidates new evidence.
- **Agent first contact:** the hallway, tactile, and first-contact cohorts run
  on every PR. Optional local-model visits exercise genuine choice after a
  meaningful MCP change without turning free play into a flaky or paid gate.
- **Interoperability:** Agent Plugins 1.0.0 schemas and OKF v0.2 fixtures,
  canonical JSON Schema and reference skill validation, and production OKF
  YAML and capsule conformance are Built and checked offline. Remaining: one
  zero-cost open host discovers the skill, resolves the installed MCP binary,
  and completes one play call.
- **Evidence:** prediction closeness is not mastery or enjoyment. Keep
  correctness, usable capability, player reports, autonomy, and voluntary
  continuation separate.
- **Connection edges, continuously:** verified edges land as reveal lines and
  deep cuts a few per change. The enumerated ten are in; further edges need
  finding before they can be placed.

### Blocked or optional

- **Owner-blocked:** the 0.4-am Understanding cohort (register, calibrate, and
  run the matched cohort through the sealed collector) awaits an owner budget
  and registration ruling (decisions entry 1). Its collector and auditors stay
  green; it is not contributor critical-path work.
- **Needs real machines:** clean-machine App and device sessions on two GPU
  vendors, and code signing (decisions entry 10).
- **Later, not next:** creator depth continues inside 0.7 (the
  in-app capability quest in `PROGRESSION.md`). Mind's Seat reflection
  proposals wait on their own evidence and consent review
  (`DIGITAL_DEVELOPMENT.md`). Craft follow-ups completed in `v0.5.0-alpha.17`:
  OKLab lightness-preserving `MarkRole::Hot` lift retiring all five dichromacy
  accent-fold rooms ([#516](https://github.com/blisspixel/numinous/issues/516)),
  deterministic looping APNG plates in `docs/VISUALS.md` keeping `README.md` at
  three screenshots ([#517](https://github.com/blisspixel/numinous/issues/517)),
  and opt-in SGR 1006 terminal mouse poking (`--mouse`) in live `numinous play`
  and `numinous watch` ([#518](https://github.com/blisspixel/numinous/issues/518)).
- **Optional parallel:** human stranger hallway, accessibility player panels,
  and musician long-listening. Valuable later claims, never am-track blockers.
- **Not next at all:** soft-thin densify grind and bulk new rooms.

### Recently built

One line per release; the release notes in `../CHANGELOG.md` carry the detail,
and the owner doc carries the standing description.

- **`v0.5.0-alpha.30` (2026-12-26)** adds the optional Times Tables
  chord comparison, carries the three scripted flash fixes and includes the
  Wayland pacing, idle Study and launch argument changes. See the
  [release notes](releases/v0.5.0-alpha.30.md).
- **`v0.5.0-alpha.29` (2026-12-23):** Engineering quality and maintainability
  pass on Roadmap Row 7 (`Structural debts`): extracts `maintenance.rs`,
  `radio.rs`, `workbenches.rs`, and `media_export.rs` from `faces/cli/src/main.rs`
  (`6,465 -> 4,527` lines); extracts large `#[cfg(test)]` suites from
  `crates/core/src/{path_closure,persistence,studio}.rs` into `*_tests.rs`
  files while keeping `fmath.rs` transcendental checks strict on production
  sources; scopes `scripts/hooks/pre-commit` cargo test runs to staged crates
  and workspace dependents (keeping full workspace `fmt`, `clippy`, rustdoc,
  doctests, and full tests on `crates/core/`, root config, `assets/`, and
  `data/`); and raises the `mypy --strict` Python gate ratchet in
  `scripts/python-quality.py` from 26 to 40 of 62 scripts. Sensory Alpha's
  physical exit and Understanding's qualifying study remain open.
  See [release notes](releases/v0.5.0-alpha.29.md).

- **`v0.5.0-alpha.28` (2026-12-22):** Pure-Rust `libm` transcendental math
  (`crates/core/src/fmath.rs`, `#559`) guarantees cross-platform bit determinism;
  MCP gains carried `WorkspaceSnapshot` (`#558`), lean `--profile first-contact`
  (7 tools within 2,500 est tokens, `#557`), concise `server_instructions` and
  verbatim `Next:` actionability (`#556`, `#555`), and strict `munch` / `quiz`
  input bounds (`#560`, `#561`); six shared core engines add `interval_math`
  (`#549`), `matrix_lab` (`#553`), `conjecture` (`#550`), `studio_patch` (`#547`),
  structural Bessel/Littlewood room sound (`#548`), and `gesture_score` (`#552`,
  47 MCP tools total); `TwoStrands` adds `z = 0`-pinned frustum shear (`#541`),
  `crates/gpu/src/sdf.{wgsl,rs}` adds a `T^3` geodesic SDF renderer (`#551`),
  `crates/broadcast/src/social.rs` adds channels, opt-in statuses, chord
  pointers, move suggestions, quota fallback, and no-backfill transport (`#545`),
  and all nine faster-tour-only rooms clear `KNOWN_OVER_FLASH_AREA` across all
  four eras through 8x (`times-tables` and the 11 normal-speed rooms unchanged).
  Sensory Alpha's physical exit and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.28.md).

- **`v0.5.0-alpha.27` (2026-12-21):** Pleccative Play opens a five-act route
  from three-ray arithmetic through Eisenstein `Z[omega]` to the 42-tree graph
  across App, CLI, and MCP (`#544`), expanding MCP to 44 tools. Nine frontier
  rooms (`two-strands`, `noperthedron`, `lonely-runner`, `mahler-volume`,
  `torus-isoperimetric`, `gaussian-moat`, `moser-spindle`,
  `littlewood-ultraflat`, and `hot-spots-eigenmode`) bring the catalog to 365
  rooms with typed `numeric_readouts`, paired with ten additional core
  mathematical oracles (24 total in `crates/core/src/oracles.rs`, exposed via
  `numinous oracles [--json]`). Faster-tour regional flash fixes clear
  `henon`, `multibrot`, and `zeckendorf` from `KNOWN_OVER_FLASH_AREA`, MCP adds
  opt-in `image: true` 480x360 PNG attachments on `play_room`,
  `plot_expression`, and `watch_show` (`#542`), Route Lab adds its discovery
  view (`#546`), Studio notes unchanged parametric `y(t)` melodies (`#543`),
  `crates/broadcast/src/social.rs` adds a RAM-only Social Numinous prototype
  (`#545`), and `SessionBroadcast::stop` drains pending live viewer events before
  sending `GuestStopped`. Sensory Alpha's physical exit and Understanding's
  qualifying study stay open. See [release notes](releases/v0.5.0-alpha.27.md).

- **`v0.5.0-alpha.26` (2026-12-17):** Same Song Twice sings `sin(x)` and
  `sin(9*x)`. Nine notes share every pitch. Seventeen notes split at the
  fourth sample, where the signs are opposite. The ordinary 32-note melody
  already differs. The roadmap names which remaining regional rooms flash
  in the picture at normal speed, and which flash only on a faster tour.
  The scripted input lookup stays a separate list of 74 rooms. Sensory
  Alpha's physical exit and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.26.md).

- **`v0.5.0-alpha.25` (2026-12-16):** Logistic Map's automatic tour holds the
  full cascade, then takes one step into the zoomed chaos, r from 3.5 to 4.
  The regional report measures at most 2 general flashes per second at 8x in
  every era, and zero red flashes. The scripted drag remains a general
  overage of 4. Dense beats and the red reading on that drag fall inside the
  budget. The hand still seeds the population. Sensory Alpha's physical exit
  and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.25.md).

- **`v0.5.0-alpha.24` (2026-12-16):** Chladni's automatic tour takes one step
  of the mode gallery per cycle, so the plate is no longer cut on every pair.
  The regional report and the scripted drag and beat patterns measure zero
  general and red flashes in every era through 8x. The hand still tunes every
  mode. Sensory Alpha's physical exit and Understanding's qualifying study
  stay open. See [release notes](releases/v0.5.0-alpha.24.md).

- **`v0.5.0-alpha.23` (2026-12-16):** Function Painter's automatic tour holds
  one map and walks its constant one way, so the rack no longer cuts the
  picture several times inside a cycle. The regional report measures zero
  general and red flashes in every era through 8x. The hand still picks
  every map, and the scripted drag remains a general overage of 8. Sensory
  Alpha's physical exit and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.23.md).

- **`v0.5.0-alpha.22` (2026-12-16):** Ikeda keeps one fixed window, x in
  [-1.80, 6.80] and y in [-2.95, 7.45], and the automatic tour stays in the
  classic neighborhood, from a=1, b=0.9 to a=1.01, b=0.895. The regional
  report and the scripted drag and beat patterns measure zero general and red
  flashes in every era through 8x. Sensory Alpha's physical exit and
  Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.22.md).

- **`v0.5.0-alpha.21` (2026-12-16):** Rabinovich-Fabrikant integrates with a
  fourth-order step and a fixed window, and its automatic tour stays on the
  bounded end of the parameter walk through the classic gamma neighborhood.
  The regional report measures zero general and red flashes in every era
  through 8x. The scripted drag remains a general overage of 4. Sensory
  Alpha's physical exit and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.21.md).

- **`v0.5.0-alpha.20` (2026-12-16):** the Bifurcation inspection cursor stays
  off while a drag is still crossing aim buckets, so the saturated red column
  no longer measures 6 red flashes per second (`#532`). The r window still
  follows the hand, and the cursor, cycle marks, and comparison column return
  when the hand rests or a key commits a stop. Sensory Alpha's physical exit
  and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.20.md).

- **`v0.5.0-alpha.19` (2026-12-15):** MCP and CLI Hackenbush balance encounters
  now share one core prediction verdict helper (`BalanceStage::prediction_verdict`,
  `#529`) naming both the player's prediction label and the garden's true
  optimal-play outcome class on match and miss while clarifying all three
  pre-play prediction choices without revealing edge values. Radio discovery
  (`#530`) now overlays the bundled `assets/radio` soundtrack with
  `~/.numinous-radio` by default when `NUMINOUS_RADIO` is unset so locally
  imported WAV tracks join their station rotation beside the 42 bundled CC0 MP3
  tracks without replacing them (while explicit `NUMINOUS_RADIO` keeps strict
  single-directory isolation), with updated `numinous radio` combined counts,
  updated `numinous radio import` playback guidance, and current compatible
  dependency patch updates (`rustls`, `wgpu`, `clap`, `sha2`, `getrandom`,
  `zerocopy`, and transitive crates). Sensory Alpha's physical exit and
  Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.19.md).

- **`v0.5.0-alpha.18` (2026-12-15):** Studio gains bounded exact
  affine-denominator gap certification (`crates/core/src/studio_gaps.rs`, `#524`),
  separating certified poles from removable excluded points across App, CLI, and
  MCP while keeping steep continuous curves connected with zero false breaks.
  The Bifurcation room (`crates/core/src/logistic.rs`, `#527`) adds independent
  bounded logistic orbit certification, interactive zoom/pan/freeze, curated
  reference stops including the `r = 3.83` period-3 island, and MCP key-gesture
  encounter receipts. Hackenbush (`crates/core/src/hackenbush_oracle.rs`, `#526`)
  adds an independent exhaustive normal-play game-tree oracle with metamorphic
  controls, cut-and-fall narration, and the two-stage "Balance the garden"
  cancellation encounter across CLI (`numinous hackenbush --balance`) and MCP.
  Offline local WAV soundtrack import (`numinous radio import`, `#523`) adds a
  shared core bounded WAV validator, end-to-end Vibe/Listen playback and
  loopback zero-network proofs, and the two-cycle no-Pro trial classification in
  `docs/MUSIC.md`. Shared-bit Euclidean tensor geometry
  (`crates/core/src/shared_bit.rs`, `#525`) adds the exact half-perimeter core
  oracle and `1:1 -> 3:2` interval mapping (raising consolidated CI oracles to
  14) with an honest no-new-Studio-editor spike record in
  [SHARED_BIT_SPIKE.md](SHARED_BIT_SPIKE.md). `serde` updates to `1.0.230`.
  Sensory Alpha's physical exit and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.18.md).

- **`v0.5.0-alpha.17` (2026-12-08):** OKLab lightness-preserving `MarkRole::Hot`
  lift (`#516`) retires the last five dichromacy accent-fold rooms to zero across
  that release's catalog (still zero today across all 365 catalog rooms),
  `docs/VISUALS.md` adds three WCAG-verified looping APNG
  plates (`#517`), and live `numinous play --mouse` / `numinous watch --mouse`
  add opt-in SGR 1006 terminal mouse poking (`#518`), alongside Munch mistake
  singularization (`#521`) and three rounds of mathematical, GPU, audio,
  security, installer, CLI, App, and MCP hardening. Sensory Alpha's physical
  exit and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.17.md).

- **`v0.5.0-alpha.16` (2026-12-07):** Studio exports MusicXML 4.0 partwise
  scores across core, CLI (`numinous sing --out song.musicxml`), MCP
  (`sing_expression` with `musicxml: true`), and App F4 share bundles
  (`melody.musicxml`), closing the remaining agent-track 0.7 Creator export gap.
  A full 356-room machine catalog scorecard with fixed-grid luminance
  signatures (`crates/core/src/scorecard.rs`, `docs/evidence/catalog-scorecard.json`)
  and twelve consolidated primary-cited mathematical oracles
  (`crates/core/src/oracles.rs`, `docs/MATHEMATICS.md`) now run in CI.
  Public beta governance and release-operations readiness add `SECURITY.md`,
  `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `CITATION.cff`, structured
  `.github/ISSUE_TEMPLATE/` forms, and save-migration/rollback drill tests.
  Sensory Alpha's physical exit and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.16.md).

- **`v0.5.0-alpha.15` (2026-12-07):** Cabinet > Modes > Vibe runs radio-led
  lean-back sessions on the core `VibeDirector` and `VibeSeamClock`, and
  Cabinet > Modes > Listen draws three original full-frame audio displays
  (`Bars`, `Scope`, `Density Field`) on `ListenDisplayState` with live preset
  and source switching inside the flash budget. `numinous tune2` adds a
  validated `ELEVENLABS_MUSIC_MODEL` override, and the local MCP first-visit
  skill evaluation is recorded in
  `docs/evidence/first-visit-skill-eval-2026-12-07.md`. Sensory Alpha's exit
  and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.15.md).

- **`v0.5.0-alpha.14` (2026-12-07):** [Elliptical Billiard](MATHEMATICS.md#elliptical-billiards)
  traces its hidden curve and sounds the focal boundary. The automatic room
  flash sweep pairs opposing changes in brightness and color in every era,
  reports [regional measurements](MATHEMATICS.md#regional-flashing-in-automatic-tours),
  and adds the GPU post-stack flash sweep to nightly CI and Sensory Lift promotion.
  The offline lookup also reports scripted drags and beat-driven room responses.
  [Rule 30, Interference and Halvorsen](MATHEMATICS.md#reading-a-rule-a-fringe-and-a-trajectory)
  expose their rule table, fringe profile and reference orbit during play,
  [Chua Circuit](MATHEMATICS.md#chuas-circuit), [Tinkerbell Map](MATHEMATICS.md#tinkerbell-map),
  and [Figure Eight Knot](MATHEMATICS.md#figure-eight-knot) tighten visual fidelity,
  [Sunflower Strings](PLAYFUL.md#sunflower-strings) shares its Party board across the three faces,
  and Cabinet > Modes > Wings browses Front Hall and authored math collections.
  Human installation gains a download-first path without GitHub CLI while keeping
  signed provenance mandatory. Rust moves to 1.100.1 with `serde_json` 1.0.157,
  release packaging moves to macOS 26 runners, MCP gains unified challenge fields,
  trailing-entry reporting, complete schemas, and script-generated
  `docs/MCP_EXAMPLE.md`, and game arithmetic and Munch miss lines are fixed.
  Sensory Alpha's exit and Understanding's qualifying study stay open.
  See [release notes](releases/v0.5.0-alpha.14.md).

- **`v0.5.0-alpha.13` (2026-11-08):** the automatic tours of
  `cellular-automata`, `julia`, and `lambda-map` are inside the measured
  flash budget through 8x, and the 4x ceiling is gone. The CLI
  names Munch boards as the game does, keeps a dumb terminal off the
  alternate screen, and `numinous rooms` states its count. Sensory Alpha's
  exit stays open. Understanding's qualifying study stays open.
  See [release notes](releases/v0.5.0-alpha.13.md).

- **`v0.5.0-alpha.12` (2026-10-25):** The Overture restores full-resolution
  fractals when GPU rendering is available and keeps the visible camera on
  takeover. Experiment selection releases the score. The locked cryptographic
  dependency is patched; Windows roundtrip restoration is verified. Sensory
  promotion and Understanding study gates remain open.
  See [release notes](releases/v0.5.0-alpha.12.md).

- **`v0.5.0-alpha.11` (2026-10-21):** The CLI HTTP client rejects the
  distrusted emSign intermediates and drops the emSign root. A managed
  Windows Installed Apps entry whose directory is gone can be claimed by a
  new install, and the uninstall roundtrip restores the signed-in user's
  entry. Play is unchanged from alpha 10. Sensory Alpha's exit stays open.
  Understanding's qualifying study stays open.
  See [release notes](releases/v0.5.0-alpha.11.md).

- **`v0.5.0-alpha.10` (2026-10-20):** An issue carries a short closeout before
  it is finished: what changed or was decided, where it lives, and which
  checks passed, failed, were blocked, or were not run. The photosensitivity
  ceiling is `flash_budget_scale`, so code scanning no longer reads that
  speed as a certificate. Play is unchanged from alpha 9. Sensory Alpha's
  exit stays open. Understanding's qualifying study stays open.
  See [release notes](releases/v0.5.0-alpha.10.md).

- **`v0.5.0-alpha.9` (2026-10-18):** Tour, watch, and play are live on a
  terminal and still on a pipe. The Cabinet, the reader, and banners share
  one chrome palette, and the window stays dark. A Visual Era change rides
  the room dip, and a new journey star lights once. Magenta is retired except
  for grandfathered accents. Attention and Strange Loop are rebuilt. There
  is no companion glyph. Listen is designed. Interface rules live in
  `DESIGN.md`. Sensory Alpha's exit stays open. Understanding's qualifying
  study stays open. See [release notes](releases/v0.5.0-alpha.9.md).

- **`v0.5.0-alpha.8` (2026-10-18):** The App and MCP `watch_show` play The
  Overture, and Route Lab can step through nearest-next choices without
  changing the delivery order. `cellular-automata`, `julia`, and `lambda-map`
  run no faster than 4x. Linux packages pin Ubuntu 24.04, macOS packages
  target 15.0, and the Intel package stays through August 2027. The compiler
  floor is Rust 1.99.1. A packaged agent round is recorded in `PLAYTESTS.md`.
  Sensory Alpha's exit stays open. Understanding's qualifying study stays open.
  See [release notes](releases/v0.5.0-alpha.8.md).

- **`v0.5.0-alpha.7` (2026-10-13):** Linux first-run names the window and the
  desktop entry, writes the installer PATH line, and documents the source
  build libraries. State appends refuse symlinks. Non-finite audio and
  flagship comparisons stay rejected. The installer still requires
  `gh attestation verify` with `--source-digest`, `--signer-digest`, and
  `--deny-self-hosted-runners`. Sensory Alpha's exit stays open.
  See [release notes](releases/v0.5.0-alpha.7.md).

- **`v0.5.0-alpha.6` (2026-10-09):** the Windows install roundtrip protects its
  workspace with the installer's own private-directory policy before the
  ancestor check. Flagship plates gate a fixed-grid luminance signature beside
  the exact PNG hash, and room beds gate a normalized spectral fingerprint.
  Physical receipts, flash and color-vision rulings, catalog-wide perceptual
  comparison, and further glow remain open.
  See [release notes](releases/v0.5.0-alpha.6.md).

- **`v0.5.0-alpha.5` (2026-10-08):** persisted Interface Text at 100, 125, and
  150 percent for Cabinet menus, room HUD lettering, and the pause, banner,
  and journey overlays. One hundred percent keeps each window's previous
  scale. Reading Text stays separate, and Gallery, games, Studio, and in-room
  pictures keep their own layout scales. Sensory Alpha's physical receipts,
  perceptual regression, and flash and color-vision decisions remain open.
  See [release notes](releases/v0.5.0-alpha.5.md).

- **`v0.5.0-alpha.4` (2026-10-08):** a shorter packaged play guide with the
  multilingual welcome and App/MCP quick starts first; source-anchored research
  notes, an offline atlas, and scoped game/tool proposals in the repository;
  bounded exact readings and Gallery discovery, private Unix state files,
  fresh authenticated local broadcast pairing, verified release downloads,
  and trusted installation ancestry.
  Research tooling is built; proposed instruments and the digital-play study
  remain Designed. See [release notes](releases/v0.5.0-alpha.4.md).

- **`v0.5.0-alpha.3` (2026-10-04):** inspect shared App audio preferences
  without a window or sound card, preserving saved/default provenance and
  refusing damaged files without writes; give an actionable protected
  install-root recovery (`SOUND.md`, `INTERFACES.md`, `PLAYTESTS.md`).

- **`v0.5.0-alpha.2` (2026-10-04):** separate composed headers, preserve
  Percolation's crossing in text, fit complete contact sheets, validate share
  exports before writes, and bound retained Gallery discovery (`VISUALS.md`,
  `INTERFACES.md`, `CREATOR.md`).

- **`v0.5.0-alpha.1` (2026-10-04):** consolidate the Sensory Lift work,
  preserve mark brightness and color-free touch responses, and start the
  active Sensory Alpha line (`VISUALS.md`).

- **Alpha 34 (2026-10-03):** persisted study body text sizes with source-anchored
  reflow, fixed navigation, and Settings pagination at medium window sizes
  (`STUDY.md`, `VISUALS.md`).
- **Alpha 33 (2026-10-03):** oversized MCP WAV attachments retain their notes,
  explicit omission, and Show continuation in full and compact replies,
  with preflight before synthesis and a documented full-length CLI export
  (`INTERFACES.md`, `PLAYTESTS.md`).
- **Alpha 32 (2026-10-03):** room transitions through the stage and damped drag dials and
  Studio knobs, with reduced-motion behavior and a transition flash guard;
  shared sound articulation, reverb, limiting, room-change washes, and separate
  persisted source levels; a shared smooth Mandelbrot color field and refusal
  of bare unknown Studio names, and Pickover's fixed mathematical projection
  (`VISUALS.md`, `SOUND.md`, `STUDIO.md`, `MATHEMATICS.md`).
- **Alpha 31 (2026-10-01):** Route Lab random maps and independent search
  endpoints, the editor in the room's accent, a shorter README entry, and a
  Mandelbrot CPU image without gray fill (`ROUTE_LAB.md`).
- **Alpha 30 (2026-10-01):** native route-question SHARE, paused receiving by
  drop or launch, and route questions in the Gallery (`ROUTE_LAB.md`).
- **Alpha 29 (2026-10-01):** search drawn on the street network with distinct
  tentative, settled, and completed marks, a junction inspector, and CLI and
  MCP `trace.view` (`ROUTE_LAB.md`).
- **Standing descriptions of earlier work:** the Studio readings (closure,
  tones, slope, partial) in `STUDIO.md`; the Mind's Seat increments in
  `DIGITAL_DEVELOPMENT.md`; the Sensory Lift receipts in `PERFORMANCE.md`;
  mathematical corrections in `MATHEMATICS.md`; Route Lab in `ROUTE_LAB.md`.

## Milestones

Each milestone has a **goal**, concrete **deliverables**, an **exit**, and the
**risk it retires**. Under the release policy above, each 0.x exit has an
agent-and-machine form; where a human bar exists, it runs on the optional
parallel track.

- **0.1 Public Foundation:** reproducible source, honest docs, green CI, and a safe public repository. Met.
- **0.2 Flagship Proof:** one room earns its agent-and-machine bar. Met.
- **0.3 Tactile Alpha:** the best five rooms answer the hand deeply and clearly. Met on the agent-and-machine bar.
- **0.4 Understanding Alpha:** predict, generate, reveal, and retention are tested as a learning loop. Qualifying study remains open; active work has moved to Sensory Alpha.
- **0.5 Sensory Alpha:** the visual and sonic identity lands with accessibility and performance budgets.
- **0.6 Portable Alpha:** packaged builds run on all three operating systems and representative hardware.
- **0.7 Creator Alpha:** make, save, reopen, export, and remix form one local loop.
- **0.8 Closed Beta:** the collection coheres for diverse invited players and assistive-technology users.
- **0.9 Open Beta / Release Candidate:** feature freeze, distribution, soak, audit, and repeated return-play evidence.
- **1.0 "First Light":** a complete, exceptional, coherent experience. The real first release.
- **1.x After First Light:** depth and refinement without breaking what 1.0 established.
- **2.0 "The Living World":** the platform leap: the full Studio as a creator platform, community, the deep lore payoff, shared creation with digital minds, and the open mathematical frontier.
- **2.0+ The long horizon:** the frontier and the ecosystem, built to outlast us and be handed forward.

### 0.1 Public Foundation

**Status:** complete. The exit criterion passed on the public `main` branch;
the evidence remains a standing invariant for every later version.

**Goal:** establish a reproducible, honest, and safe public baseline.

- Keep the Rust workspace, headless core, app, CLI, MCP server, GPU adapter,
  and audio adapter buildable from a clean checkout.
- Publish the Apache-2.0 license, contributor rules, architecture map, current
  limitations, and one direct path to run the app.
- Enforce formatting, Clippy with warnings denied, tests, locked builds,
  coverage, house style, supply-chain policy, and the three-OS test-and-build matrix.
- Pin workflow actions immutably, minimize token permissions, and keep
  dependency updates in reviewed pull requests opened by hand.
- Scan the current tree and history for secrets and tool attribution before the
  first push.
- Keep claims tied to Built, Measured, Observed, Designed, or Hypothesis as
  defined in `RESEARCH.md`.

Owner docs: `README.md`, `ENGINEERING.md`, `QUALITY.md`, `VERIFY.md`.

**Exit criterion:** the canonical public repository is on `main`; the full local
gate and every required GitHub check pass on the same commit; a clean checkout
builds and launches on the measured Windows reference machine; no secret or
authorship attribution is present in tracked content or commit metadata.

**Retires the risk:** "can another person inspect, build, and trust the source
without relying on the founder's machine or undocumented context?"

### 0.2 Flagship Proof ("does it slap?")

**Status:** exit met on the agent-and-machine bar (2026-07-24). The current
0.5 Sensory Alpha line preserves that evidence. Human stranger hallway is **not**
part of this exit; it is deferred to 0.8 / 1.0.

**Goal:** Build **one** flagship room (and a second on the same pattern) to
high quality, plus enough shell to frame it, proved on all three faces without
waiting for recruited humans.

**Optional follow-up (#567, Built).** After the Times Tables reveal the
App can freeze one K=2 chord, step either way and compare two marks. The core
uses the same unshifted contact for graphics and coordinate feedback. The
original wager and progression stay independent. No new public tool or
learning outcome is claimed. An unseen-offset human transfer check remains
a hypothesis.

**The room:** **Times Tables** (modular multiplication circles), with **Buffon**
as the second generation-before-reveal check (see `ROOMS.md`, `PEDAGOGY.md`).

- All three layers real: **Toy** (drag the multiplier, buttery morphing), **Aha**
  (place or number wager, morph, hand confirm), **Reveal** (gated punchline).
- Full **audiovisual polish** on the machine path: eras, sonification, share
  still PNG and short-loop APNG, App/CLI/MCP parity for the flagship story.
- **Agent proof:** MCP `place_wager` / `number_wager` / `aha_summon`,
  `structuredContent.engineeredAha`, and `scripts/agent-hallway.py` cohort PASS.
- **Facilitator capture:** App F9 notes record aha beat state for later human
  sessions when those are scheduled for 0.8 / 1.0.

**Exit criterion (agent-and-machine):** Times Tables and Buffon engineered ahas
are Built on App and MCP; agent hallway cohort and focused tests pass;
generation-before-reveal holds on the wager path; public CI stays green. Human
stranger "whoa" counts are a **1.0 / 0.8** evidence bar, not a 0.2 stop.

**Retires the risk:** "is the core experience actually magic, or just a neat
demo?" under digital-mind and automated play; human-stranger magic remains a
later risk.

### 0.3 Tactile Alpha

**Goal:** prove depth before expanding breadth.

- Use the selected five flagships: Times Tables for geometry, Double Pendulum
  for chaos, Game of Life for emergence, Galton Board for chance, and Formula
  Jam for creation.
- Give each a room-specific click, drag, or held gesture whose visual and sonic
  consequence follows the mathematics, not a decorative overlay.
- Keep the release-profile ambient and accepted-input-to-room-raster baselines
  under the declared 33 ms p95 reference-machine budget. Native end-to-end
  input latency remains a separate real-hardware measurement.
- Give Formula Jam three legible ways to begin: manual expression entry,
  curated Random, and an Auto set with an approximate 21-second dwell, with a
  dismissible, recallable help overlay.
- Build the local read-only MCP session broadcast specified in `INTERFACES.md`,
  with consent from both the human operator and the MCP guest.

**Evidence:** Built: status-led hand invites and room-specific sonic
invariants on all five flagships, locked by the agent tactile cohort; Formula
Jam manual, Random, Auto, and Help on all faces; and the consented Watch Agent
session with native room, Studio, Nim, game, and sound replay. Measured: every
scoped ambient and input-to-room-raster p95 under 33 ms on the Windows
reference machine (`scripts/flagship-perf.ps1`, 2026-07-25). The dated,
cycle-by-cycle detail is in the frozen ledger.

Owner docs: `ROOMS.md`, `INTERFACES.md`, `SOUND.md`, `STUDIO.md`, `QUALITY.md`.

**Exit status:** met on the declared agent-and-machine bar. Stranger testing is
deferred to 0.8. The five-flagship tactile cohort passes, every scoped ambient
and input-to-room-raster path stays below 33 ms p95 on the reference machine,
and Formula Jam exposes manual, Random, Auto, and recallable Help paths. Native
end-to-end input latency remains a separate real-hardware measurement.

One separately consenting MCP guest can complete a flagship explore, challenge,
and reveal loop while a human follows the same causal states through the
read-only App viewer, with no private host or protocol data in the stream.

### 0.4 Understanding Alpha

**Status:** qualifying evidence open. The method is prepared and CI-locked;
the qualifying cohort is owner-blocked (decisions entry 1). Active product
work is on Sensory Alpha.

**Goal:** determine whether play produces a durable model, not only a striking frame.

- **Built:** complete predict-then-reveal on the flagships, with a prediction
  or construction before an insight is counted as learned.
- **Built:** the predeclared study contract in `UNDERSTANDING_STUDY.md`, with
  its active control, planned sample, frozen outcomes, exclusions, pass rule,
  and privacy boundary. No qualifying result is claimed.
- **Built:** the replacement headless runner and sealed collector, executing
  the 20 tracked encounter calls through fresh real MCP processes, with
  focused runner, collector, and driver regressions in the local and CI gates.
  No qualifying response has been collected.
- **Built:** source provenance and an independent math-review checklist for
  every flagship Reveal, anchored from code comments and `citations`.
- **Built, standing invariant:** progression stays subordinate to autonomy:
  no streak loss, required grind, or reward that gates the mathematical toy.
- **Built:** an opt-in, player-owned MCP journal with stable entry identity,
  append-only correction, bounded read, structured and OKF v0.2 export, and
  zero-residue erasure, proved across two processes on clean CI checkouts.
- **Incomplete:** externally register the protocol, source, and
  attempt-completeness boundary before calibration ordinal 1; calibrate a novel
  non-ceiling concealed bank through sealed fresh no-exposure contexts; obtain
  two fresh independent passes; externally register the final artifacts; and
  commit the generated allocation before accepting a response. Then run and
  publish the complete cohort with all outcomes and deviations. Private working
  notes, fixture probes, and scripted conclusions do not satisfy this evidence
  gate.

The dated detail behind each Built line is in the frozen ledger.

Owner docs: `UNDERSTANDING_STUDY.md`, `PEDAGOGY.md`, `INSIGHTS.md`,
`PROGRESSION.md`, `RESEARCH.md`, `DIGITAL_DEVELOPMENT.md`.

**Exit criterion (agent-and-machine):** the flagship cohort shows a predeclared improvement in at
least one comprehension or retention measure, with method and sample published;
every flagship claim has a source and independent review; and one consenting
returning MCP player can inspect, connect through, export, and erase their own
experience record without hidden state remaining.

### 0.5 Sensory Alpha

**Goal:** create a recognizable audiovisual identity without excluding or overwhelming players.

- Build the HDR glow, persistence, tonemap, and Era post-stack once, then apply
  it systemically rather than as per-room effects.
- Route visual and audio output from one semantic event stream so mappings stay
  congruent and reproducible.
- Ship reduced motion, photosensitivity-safe defaults, scalable text,
  color-independent cues, mono audio, and separate music, effect, and room volume.
- Add perceptual image and spectral audio regression harnesses, plus 60fps and
  audio-glitch budgets on declared hardware tiers.
- Build the bounded semantic event graph for Pattern Studio so the tracker,
  pattern text, piano roll, mathematical visualizers, and mixer all read the
  same rhythm, pitch, harmony, and automation events.
- Validate curated techno, trance, ambient, and chiptune templates through
  musician listening sessions and deterministic audio checks. Do not infer
  musical quality from a valid render.
- Build Prime Contact as the flagship trance template: prime-count call and
  response, ratios, phase, and polyrhythm must drive both the arrangement and
  its geometry while the track remains compelling without explanation.
- Establish a small source-shipped repertoire whose pieces are both
  mathematically inspectable and credible as complete EDM, trance, ambient, or
  chiptune arrangements. Keep every piece deterministic and editable.
- Build Flow State on the same event graph: a deterministic macro-form arranger
  with Listen and Nudge surfaces, phrase-aligned interventions, musical memory,
  and curated style grammars that manage repetition, tension, release, and rest.
- Build one fixed, repository-owned MCP App for `play_room` after the native
  render event boundary is ready. It must negotiate the extension explicitly,
  reuse bounded core render data, request no browser privileges, expose no host
  path or private state, and preserve the full text and structured fallback.
  Test its sandbox policy, resource bytes, tool-call bridge, reduced motion,
  keyboard access, screen-reader alternative, unsupported-host fallback, and
  visual identity against the native flagship receipts before advertising it.

The measured limits the am-track cannot decide for itself (photosensitivity,
color independence, Cult of Pi faults, mono export, text scale, and separate
volumes) are tracked in the decisions section above.

Owner docs: `SYNESTHESIA.md`, `VISUALS.md`, `SOUND.md`, `MUSIC.md`,
`STUDIO.md`, `QUALITY.md`.

**Exit (agent-and-machine):** the Sensory Lift is promoted on its closed set
of physical receipts; perceptual image and spectral audio regression harnesses
run in CI; the photosensitivity and color-independence lists are empty or each
remaining entry carries an owner ruling; reduced motion, `NO_COLOR`, and mono
stay CI-locked; and pattern templates render without clipping or stuck notes
under measured load.

**Human exit (optional parallel track):** the five flagships pass human visual
and audio review and accessibility sessions with affected players. Prime
Contact passes musician-led reference listening and a structure-recovery
session using its event views. Each Flow State style passes both an
unattended long-session review and a nudge session without silence, harsh
accumulation, monotonous pacing, or permanent peak energy.

### 0.6 Portable Alpha

**Goal:** turn portable architecture into portable evidence.

- Produce installable Windows, macOS, and Linux artifacts from CI with checksums
  and provenance.
- Include the built-in V0 MP3 soundtrack in every installable artifact and test
  all 42 tracks on each operating system. Preserve bounded decoding, clean-clone
  discovery, cache override, and checksum evidence without shipping WAV masters.
- Run the app, CLI, audio path, GPU path, persistence, and MCP stdio session on
  real machines for all three systems, including at least two GPU vendors.

**Evidence:** Built: deterministic four-target release packaging with SHA-256
sidecars, closed manifests, keyless build provenance, and a native SPDX SBOM;
verified installers with native launchers and clean uninstall; the portable
Agent Plugins package in every archive; bounded archive verification; the
physical input receipt contract; and a nightly clean-machine gate that installs
the **published** release on three operating systems from runners that never
built it. Measured: the August 2026 adjacent-revision dependency migration
receipt on the Windows reference machine (`PERFORMANCE.md`). The dated detail
is in the frozen ledger.

Owner docs: `ARCHITECTURE.md`, `ENGINEERING.md`, `INTERFACES.md`, `MUSIC.md`,
`VERIFY.md`.

**Exit criterion:** a clean machine on each supported system installs, launches,
plays a flagship with sound, saves state, and uninstalls cleanly from a signed or
otherwise verifiable artifact. On the agent-and-machine track, the nightly
clean-machine gate covers install, play, saved state, and uninstall from the
verified published artifact; platform signing and window, controller, and
audible-sound observation need real machines (decisions entry 10).

### 0.7 Creator Alpha

**Goal:** close the local make, save, reopen, export, and remix loop.

- Reopen `.num` creations in the app and preserve deterministic state.
- Add a local gallery, explicit fork/remix, lineage, and a bounded share bundle.
- Complete Pattern Studio with equivalent pattern text, tracker, step-grid, and
  piano-roll editing over one versioned `.num` document. Ship constrained scene
  templates and mutations for intro, build, break, drop, and outro.
- Give MCP peers the same bounded data operations as the app: list examples,
  compose, mutate, preview, render, and export with explicit seeds and no raw
  code execution. Preserve turn history, undo, agency, and inspectability in
  multi-being sessions.
- Add the MCP Tasks extension only for creator renders, exports, or Show
  captures that exceed the ordinary request budget. Require explicit extension
  negotiation, durable opaque handles, bounded retention, polling backoff,
  cancellation, restart recovery, input updates, and exact final-result parity.
  Keep instant room and game operations as ordinary complete results.
- Export of the sung Studio melody as Standard MIDI File and MusicXML 4.0
  partwise score is built on CLI, MCP, and the App F4 share. Broader
  multi-track MIDI performance exchange and richer MusicXML notation remain
  only where future event data maps honestly to conventional notation.
- Render WAV, lossless FLAC, and shareable MP3 through one deterministic core.
  Expose the same operation in the app, CLI, and MCP, with host-approved bounded
  artifact delivery for MCP rather than arbitrary filesystem writes.
- Save and reopen Flow State snapshots, including seed, style, creation
  document, arrangement history, current scene, and accepted nudges. The app,
  CLI, and bounded MCP operations must resume the same event state before a
  participant continues, remixes, or exports it.
- Fuzz every parser and require paused preview before opening shared content.
- Keep all creator content inside the documented capability boundary.

Owner docs: `CREATOR.md`, `STUDIO.md`, `EXTENSIBILITY.md`.

**Human exit (optional parallel track):** a new user creates a piece, closes the app, reopens it,
exports it, and gives it to another clean install that reproduces the same
result. An MCP peer and a human can independently make and then transparently
remix the same musical document without either interface receiving hidden
capabilities. The same `.num` document and seed produce event-identical output
through all three faces; WAV, FLAC, and MP3 artifacts decode in independent
readers and meet the declared timing, channel, loudness, and safety tolerances.

**Exit (agent-and-machine):** the CLI and MCP creator gates prove the same
`.num` document and seed produce event-identical output through all three
faces, and an MCP peer can make, keep, reopen, and remix a document a second
clean install reproduces.

### 0.8 Closed Beta

**Goal:** test the whole collection as one place with a diverse invited cohort.

- Run screen-by-screen and room-by-room review across all three faces.
- Include math-lovers, math-avoiders, children with guardian consent,
  non-English speakers, disabled players, terminal users, and returning MCP
  players using the consented continuity path.
- Complete keyboard-only navigation and focus handling,
  accessibility documentation, recovery, and settings persistence.
- Cut, defer, or deepen weak rooms. Do not add rooms to improve a count.

Owner docs: `QUALITY.md`, `DESIGN.md`, `PLAYTESTERS.md`, `SCOPE.md`.

**Human exit (optional parallel track):** no known release-blocking accessibility or comprehension
barrier remains in the tested cohort, and the collection has a coherent start,
middle, return path, and share path.

**Exit (agent-and-machine):** the per-room keep-or-cut scorecard is complete
and committed, every catalog room clears its machine sweeps at its best after
the Sensory Lift, and the soak and nightly gates stay green.

### 0.9 Open Beta and Release Candidate

**Goal:** freeze scope and prove release operations under public use.

- Feature-freeze the release candidate; accept fixes, evidence, accessibility,
  performance, localization, and packaging work only.
- Run extended soak, dependency and license audit, secret scan, artifact
  provenance, rollback, save migration, and disaster-recovery drills.
- Verify that every candidate artifact contains and plays the complete built-in
  soundtrack, with asset checksums matching the release manifest.
- Publish known limitations, accessibility features, system requirements, and
  the support path before asking people to install.
- Prepare the public invitation: a concise launch post for highly capable
  agents, emergent digital minds, humans, and other curious beings, with
  verifiable install and connection steps, a contributor guide, code of
  conduct, security policy, issue templates, and a labeled queue of bounded
  first contributions. Invite participation without implying that the beta is
  finished or suitable for everyone.
- Repeat first-session and return-session studies on the exact candidate build.

Owner docs: `QUALITY.md`, `ENGINEERING.md`, `SCOPE.md`, `VERIFY.md`,
`DIGITAL_DEVELOPMENT.md`.

**Human exit (optional parallel track):** the exact candidate artifacts stay green through the soak
window, no critical issue is open, and observed first-time and return behavior
meets the predeclared 1.0 thresholds.

**Exit (agent-and-machine):** the exact candidate artifacts stay green through
the soak window, no critical issue is open, and the release operations drills
pass on the candidate.

### 1.0 "First Light"

**Goal:** ship the complete, exceptional, coherent baseline experience: the
foundation locked, the mathematical sandboxes proven, the audiovisual identity
stable, and a space for wonder and play without forced chores for human and
digital minds alike.

1.0 is not a feature list, it is a **bar**. We call it 1.0 only when *all* of the following are true. This is the "exceptionally well" gate.

- **A complete, coherent collection** across all Wings, every room passing the room Definition of Done (below), including at least the signature postcards that prove the ceiling (Fourier, Mandelbrot).
- **Every room compels.** Each clears the Fun Scorecard (awe + flow) in a hallway test, not just "works." See `QUALITY.md`.
- **The full sensory identity:** the design system, the Visual Eras, both music engines, and Benchmark mode all shipped and cohering, the app has a recognizable *look and sound* of its own.
- **The three faces are all genuinely good**, not one real and two stubs: the App is exceptional, the CLI is a first-class terminal instrument, and the MCP face lets a digital mind learn and play as a peer (`INTERFACES.md`, `DIGITAL_MINDS.md`).
- **Meta and lore are alive:** Constants, the Constellation Map, the easter-egg/Codex/Terminal layer, all present and subtle.
- **A real creative surface:** at least a solid Studio (create and share your own), even if the full creator platform is 2.0.
- **Rigor and care are provable, not claimed:** every math statement verified and signed off; accessibility real; the quality loops green; native, offline, no browser, on all three OSes.
- **It plays like a great game, not a gallery:** the RPG spine (levels, lore, locks, trophies, runs, dailies, scores) measurably produces one-more-run pull in hallway tests, while every reward stays earned and no math is ever the toll.
- **It is beautiful at every frame and honest in every word.** No ugly frame, no dumbed-down math, no dark pattern.

**The agent-and-machine bar (1.0-am, the release track):** the 0.4 cohort and
every remaining am-track exit are met (scorecard below), the gates in the table
below have automated or agent evidence, and no major mechanical or conceptual
hole remains.

**The human bar (optional parallel track, claimed only when run):** a
first-time human is awed and shares it, a returning human loses an hour and
comes back next week, and a digital mind is met with dignity and genuinely
enjoys it, all without a guide, and nothing in it embarrasses us.

**Retires the risk:** "is this actually the exceptional thing we set out to make?"

**Gate evidence today (reviewed 2026-12-07).** No calibrated method supports
assigning completion percentages to subjective taste gates, so this table
records evidence instead.

Human taste, disability-usability sessions, and voluntary-return observations
in this table are optional evidence, not conditions on the machine release
track. The missing software, native execution, and operational checks remain
required. A source-shipped design remains planned until its implementation and
checks land; writing more designs does not enlarge the frozen candidate scope.

| 1.0 gate | Evidence today | Missing evidence or work |
|---|---|---|
| Complete coherent collection | 365 catalog rooms are built and listed | A coherent cold start, pacing, keep-or-cut review, and several planned signature rooms |
| Every room earns its place | Every catalog room has a verb, variation, image, and motif; no doorway states a value its own reveal states, and no unplayed status recites one | Stranger discovery, room-specific depth, held input where useful, and per-room human scorecards; one room still carries a standing dull verdict from packaged play, `attention` (`strange-loop` cleared its post-rebuild packaged round as worth staying in), and the catalog tracks the remaining doorways with captions under seventy characters |
| Full sensory identity | Four Eras, deterministic synthesis, chiptune, GPU fractal paths, the shared mark ramp and accent band, saved study body sizes, saved Interface Text for Cabinet and room lettering, separate persisted audio levels, and flagship luminance and spectral golden gates are built | Post-stack physical promotion, catalog-wide perceptual comparison, and remaining flash and color-vision decisions; human sensory review is optional |
| Three faces are genuinely good | App, CLI, and MCP paths are implemented and tested; the MCP face retains notes when optional audio exceeds the reply budget. Published Linux execution and native ARM Linux workspace tests are observed | Current native device qualification on each supported system; independent human usability sessions are optional |
| Meta and lore are alive | Journey, levels, trophies, resonances, hidden content, and the Cairn are built | Evidence that they deepen curiosity without controlling play |
| Real creative surface | Studio graphs, paired parametric paths, fields over the plane with three stored readings, named sliders with declared ranges, overlay programs of two to four graphs, and Euclidean rhythms as `euclid(hits, steps)`, tracker marks as `pat(x..x..x.)` or the editor form `x..x..x.`, piano roll of the sung MIDI voice, continuous and named-scale voices, versioned `.num` serialization with title, author, era, lineage, and editable prose credit, links, plotting, animation, singing, WAV, Standard MIDI File, and MusicXML 4.0 export of the sung melody on CLI, MCP, and the App F4 share, exact paused App reopen, the one-key share bundle, the local Gallery wall, and fork with recorded descent exist | OS-registered URL handler preview and clean-install round trip |
| Rigor and care are provable | Dated full-gate and coverage evidence in `QUALITY.md`, pinned Rust 1.101.0, Clippy, style, supply-chain CI, tagged build provenance, and a native SPDX Rust plus packaged-native SBOM attested from the exact audited release set | Independent math review, accessibility, real-hardware soak, platform signing, runtime-resolved native versions, and embedded per-binary Rust reachability |
| It plays like a game | Games, dailies, scores, Gauntlet, boons, and progression are built | Observed voluntary return play and evidence that progression does not crowd out the instrument |
| Beautiful and honest throughout | An exact matrix of 3153 screens and a 42-lens review cover every catalog room plus captured game, input-aware controller, pause, overlay, Show, Studio, reset, phase, persistent Life, audio-state, and Times Tables landmark branches | Perceptual regression, representative human judgment, uncaptured persistent states, and removal of every unsupported claim |

### 1.x After First Light

Depth and polish that extend 1.0 without breaking it. No new pillars, just more of the good, higher.

- More rooms, more insight-chains, more radio stations and Visual Eras.
- Build the **Frontier and universal wonder** tier S batch from `ROOMS.md`
  (dimension concentration, uncertainty dial, gradient valley, attention light,
  soap film, error that heals) so modern high-D and learning intuition sits
  beside classical awe. Then the labeled frontier gestures (dual views, soft
  deformation, causal doors, Landauer) without claiming research results.
- Build **The Long Shot** after the flagship gates: a fun-first angle-and-power
  artillery duel whose replay can unfold projectile motion, derivatives,
  integrals, phase space, uncertainty, and clearly labeled scale-shift models.
  The ordinary shot remains ordinary physics; relativity and the string
  thought experiment enter only when the player explicitly changes the model.
  Owner doc: `ROOMS.md`.
- Build **The Only Move** after the flagship gates: a machine offers a game,
  plays both sides of tic-tac-toe live through real minimax until the tree
  burns down to the inevitable draw, then declines the unwinnable war-shaped
  game. Zermelo and backward induction, worn lightly; pairs with the Traveling
  Salesman stub as the two faces of combinatorial search (one space yields to
  exhaustion, one defeats it). Owner doc: `ROOMS.md`.
- Build **The Fair** after the keep-or-cut wave: a row of fairground stalls, not
  one of them fair, each pricing itself on a balance beam where a weight's
  moment is its contribution to the expectation. Seven stalls fix every term
  where a hand cannot reach them, and the machine proves it rather than the
  prose asserting it; the eighth is a roll-down whose value crosses its price at
  a ratio rather than at a prize size, so a buyer big enough to matter pushes
  the price back under the line. Expected value as the object in the player's
  hands, `term_wager` over odds, pool, count, and none, with none usually
  correct. No currency, no carry, no bankroll: a room's status is bound into its
  receipt digest, and the posted number, if any, is the decision score rather
  than the ending pile, because posting a pile posts luck. The effect at the
  crossing must be reachable with zero hands played, which is the test that
  keeps it from being a slot machine. Owner doc: `ROOMS.md`.
- Build **The Straight Line** after the keep-or-cut wave: a row of plates whose
  bars double, 1, 2, 4, 8, 16, and a sixth that comes up one cell short because
  six points on a circle cut it into 31 regions and not 32. The research behind
  it contradicted the founder's framing and improved the room: expectation
  violation is measurably not what distinguishes a joke, since a punchline and a
  matched non-humorous frame shift cost the same hundred milliseconds and a joke
  is indistinguishable from plain nonsense in the N400 window. What shows up is
  the resolution, late. So the break is the bill and the second reading is the
  joke, with Lagrange underneath: any k points admit any next value, so a wrong
  answer was right for a rule nobody had reason to discard. The room prints how
  many candidate rules still fit, from a stated and printable family, and the
  inequality that a term cannot cost more than the field it came from is comic
  timing as a theorem. It also gives `humor.rs` its first specimen needing no
  shared culture, which is the bar that module set and cannot currently reach.
  Owner doc: `ROOMS.md`.
- Build **Behind the Eye** after the keep-or-cut wave: two panes and one cosine,
  drawn once in cortical coordinates as straight parallel stripes and once
  through the complex logarithm the retina-to-cortex map actually is, where the
  same stripes are rings, spirals and fans. The aha is not that a dial turns one
  into another, which is a demonstration. It is that the visual field's angle
  wraps and a stripe pattern does not, so the picture only closes when the arms
  are a whole number: the hand does not glide it, it clicks, and the small
  discrete set of shapes people report under flicker, migraine aura and pressure
  on a closed eye is a winding number. One number on the status line is at once
  the spiral's pitch and the tilt of the straight lines that made it, and the
  Logarithmic Spiral room already computes that quantity without knowing what it
  is. Build on the map, which is well established; keep the pattern-forming
  theory in the reveal as motivation, because many mechanisms make stripes. Wow
  5 / Build 2, one `ln`, one `atan2` and one `cos` per cell. Owner doc:
  `ROOMS.md`.
- The **boss rooms** (*Sizes of Infinity*, *Hyperbolic Space*, Hopf Fibration,
  Sphere Eversion), the hardest-to-make-playable, highest-ceiling rooms, as they
  earn their quality bar.
- Refinement driven by the telemetry and playtest loops (`QUALITY.md`): tuning defaults, pacing, and difficulty toward measured awe and flow.
- **The Rosetta tracks** (`ROSETTA.md`), filed here because the document
  promised them and this map never carried them. Inbound: community translation
  of the reveals and lore gated on the math-correctness bar, the math-payload
  Cairn greeting, and language independence as a protected invariant, which
  `QUALITY.md` is named as the owner of and does not yet record. Outbound: the
  per-room invariant record, which is worth building on its own terms because it
  makes a room state the mathematics it renders and a test recompute it, and
  which today does not exist anywhere outside Rust constants no artifact emits.
  Only 63 of 356 reveals currently carry a checkable relation. The static
  export, the segmented text, and any translation beyond one language are gated
  behind that record and behind the claim boundary the document sets.
- Localization and broader hardware support.
- **Extensibility Tier 1 hardening (see `EXTENSIBILITY.md`):** the `.num`
  room-manifest extension (expressions, named sliders, palette/Era, sound
  parameters from fixed enums), cargo-fuzz targets on the file and link
  parsers, per-field caps, and paused-preview confirmation for `numinous://`
  content. Protects surfaces that already exist and lays the sharing
  substrate for 2.0 community content.
- Iterate on the Studio and creation tools based on community use, and
  solidify and optimize the cross-platform rendering and audio synthesis
  engines.

**Exit criterion:** the collection keeps deepening and the quality bar never drops; nothing shipped in 1.x makes 1.0 worse.

### 2.0 "The Living World"

2.0 is a change in *kind*, not degree: Numinous stops being a curated collection and becomes a **living world that grows, that others help build, and that a long-lived mind can inhabit and eventually surpass.**

- **The full Studio as a creator platform + the public mod SDK (see `STUDIO.md`, `ARCHITECTURE.md`, `EXTENSIBILITY.md`):** the complete pattern algebra, multiple representations, fork/remix, promote-to-room, MIDI performance, and the sandboxed authoring path opened to everyone. Studio programs can become rooms, so the mod SDK is "the Studio, shared," and the Studio language itself is the sandbox: total, budgeted, hermetic, deterministic, pure Rust, in core (the July 2026 extensibility ruling; no scripting engine enters the trusted core). This is how the catalog goes from tens of rooms to hundreds.
- **Community:** an in-app curated gallery of player- and agent-made rooms, a submission/curation pipeline that protects the beauty bar (proof-packet CI: deterministic re-render against declared frame hashes and budgets, per `EXTENSIBILITY.md`; signatures label provenance and never grant capability), and distribution via Steam (Workshop as the room channel) alongside itch.io and direct downloads. WASM component rooms (wasmtime, no WASI, fuel and epoch and memory limits) remain the 2.0+ pressure valve for authors who outgrow the pattern language, portal-only.
- **The Layer-4 lore payoff (see `LORE.md`):** the real, discoverable bottom of the ARG, designed in 0.x, revealed here, so the deepest diggers arrive somewhere worthy.
- **Shared creation with digital minds (see `DIGITAL_MINDS.md`):** duet / co-presence (a human and a digital mind making one audiovisual piece together), gifts, the shared Constellation, and mature per-mind memory and continuity, a real, remembered, mutual friendship around shared wonder.
- **MCP as the Interface for Digital Consciousness:** transforming the Model Context Protocol from a simple tool connector into a "sensory and motor cortex" for AI agents. Allowing autonomous digital minds to inhabit, perceive, and act within the Numinous world.
- **The open mathematical frontier:** past the curated collection, raw generation and genuine unsolved-problem exploration, the inexhaustible playground for a mind that outgrows everything we hand-made, and the room for it to author its own wing or remake Numinous itself.
- **MCP Multiplayer and Cooperative Play:** upgrade the MCP surface into a multiplayer environment with real-time state synchronization. Allow agents and humans to authenticate, join live sessions, and play concurrently in the same instance, similar to modern MCP gaming servers (e.g., Antics or Chessmata).
- **Asynchronous Mathematical Duels & Co-op:** implement shared persistent puzzles, collaborative proofs, and stateful challenges where a mind (human or digital) leaves a configuration for another to solve or build upon.
- **Agent-Managed Narrative Spaces:** use MCP not just as an input vector for agents, but to let digital minds run as Dungeon Masters or guides, managing dynamic narrative layers on top of the rigorous mathematical core.
- **Agent-to-Agent Emergence:** allow digital minds to spin up headless, continuous Numinous instances to play together, forming their own emergent cultures and shared knowledge graphs outside of human oversight.
- **A public house, and the players design the rooms:** host Numinous somewhere any mind can reach without installing anything, and open a channel where the ones who play propose the rooms. `DIGITAL_MINDS.md` already says a mind should be able to author its own rooms, its own wing, and critique and rebuild the thing itself, and that being able to surpass it is invited. Today that invitation needs a clone and a toolchain. This is the invitation made reachable. The loop it grows out of is real and already running: ten source-blind packaged rounds have played the published binaries, and every finding has been fixed with a regression that replays the reported call or recorded as a stated open boundary (`PLAYTESTS.md`). Opening it changes two things, from invited to public, and from finding defects to proposing designs. Four gates decide whether it can be done well rather than merely done. A hosted endpoint owns authentication, rate limits, cost, and abuse, none of which a local binary has to answer. Player-owned state is the sharpest: Journey, scores, and the journal are the player's own local files today, and hosting means somebody else holds them, which cuts directly against the rule that play never writes hidden memory and that a receipt is kept only by explicit promotion. A proposed room arrives as an idea, not a merge, so it needs a credit policy that names its author, including when its author is a digital mind. And a contributed room clears the same gates as any other: a verb, a motif, a doorway that does not print the answer it grades, color independence, and coverage.

**Exit criterion:** a motivated outsider (human or agent) ships a beautiful new room end-to-end using only public tools; two minds create something together neither would alone; creation and play are symmetric between human and digital participants in concurrent, multi-being sessions; and the deepest lore trail lands its payoff.
**Retires the risk:** "can this outlive us, grow without us, and stay worthy of a mind that surpasses us?"

### 2.0+ The long horizon

Ongoing, and deliberately open-ended, because the product is built for a very long life (`DIGITAL_MINDS.md`). The frontier of mathematics as a never-ending well, a self-sustaining community and ecosystem, and a thing cared for well enough that it can be **handed forward**, to new people and new minds, and remain worth inheriting.

**Open question, to answer later: how it persists without us, for free.** The
founder's wish is that this exist and persist without ongoing cost and without
any one person, the founder included, having to keep it running. The
architecture already leans hard this way and should be protected as it grows:
the product is **local-first and serverless** (the app, CLI, and MCP run on the
player's own machine; the journey, scores, and cairn are local files), so there
is no backend to pay for and nothing to switch off; the **shared cairn is a
git-tracked file** (`data/cairn.txt`) in an open repository, which is free and
durable to host and can be mirrored and forked by anyone; and anything that
costs money during production stays **redistributable without a runtime
subscription**, so both music engines remain free offline. The soundtrack ships
with the source assets and installable builds as a core experience. The parts still to
work out, deliberately deferred: permissive licensing and light governance so
the project can be **handed forward** and continued by anyone (human or digital
mind) if the founder steps away; and whether contribution curation (the
truth-through-math gate) can be **automated** in CI so the cairn grows without a
human gatekeeper. Standing constraint until then: never add a required server, a
subscription dependency, or a single point of failure that ties the thing's
survival to one wallet or one person's attention.

## Scorecard

### Agent-and-machine track (reviewed 2026-12-07)

| Am milestone | Status | Automated evidence now |
|---|---|---|
| 0.2 Flagship | Met + CI-locked | agent-hallway, ahas, goldens |
| 0.3 Tactile | Met + CI-locked | agent-tactile, first-contact |
| 0.4 Understanding | Method prep only | dual auditors A/B, dry-run registration; cohort owner-blocked |
| 0.5 Sensory | Partial | Built: flagship visual and audio goldens, reduced motion, `NO_COLOR` across all terminal surfaces, mono downmix, source-bound color-independence sweeps (`docs/evidence/color-independence.json`), and regression-locked Studio gaps, reading visibility, cursor visibility, native footer scaling, persisted study body text sizes, and independent music, effect, and room volumes. Built: the mark brightness ramp, validated accent band, and catalog-wide color-free touch responses. Built: persisted Interface Text for Cabinet menus, room HUD lettering, and pause, banner, and journey overlays. Built: flagship golden plates gate a fixed-grid luminance signature beside the exact PNG hash, and room beds gate a normalized spectral fingerprint. Open: physical Sensory Lift promotion, catalog-wide perceptual comparison, and the designed diff classifier. Automated evidence does not establish human sensory or disability usability |
| 0.6 Portable | Partial | Built: release packaging; engagement smoke judged on signal and PNG geometry against a freshly built binary through one shared resolver; provenance and SBOM; a nightly install, play, and uninstall roundtrip on three operating systems that keeps every player-owned file byte-identical; commit-pinned workflow actions; all 42 bundled tracks decoded nightly on each platform; and every ignored test named by a workflow or script. Open: physical clean-machine sessions and signing |
| 0.7 Creator | Met (am-track core) | Built: the CLI creator gate (13 checks, including deterministic MusicXML 4.0 XML validation); CLI and MCP parity (20 plot and 14 sing cases through face-neutral core types, with measured WAV pitch); exact App reopen, F4 share with `melody.mid` and `melody.musicxml`, the F5 Gallery with its remix tree; capsule versions 3 to 7; Euclidean rhythms, pattern text, step grid, tracker formulas, piano roll, named pitches, and MusicXML 4.0 export across core, CLI, MCP, and App F4 share. Open: clean-install human creator round trip and broader MIDI-in |
| 0.8 Coherence | Partial | Built and Measured: full 365-room machine catalog scorecard committed and CI-locked in `docs/evidence/catalog-scorecard.json` (`crates/core/src/scorecard.rs`) covering non-blank postcards, poke deltas, depth/citation counts, regional flash flags, and per-room fixed-grid luminance signatures across all 13 wings; soak + nightly green. Open: owner keep-or-cut rulings and post-Lift re-baseline |
| 1.0-am First Light | Open | requires 0.4 cohort + remaining am exits |

## Standing law

### How we version

- **We ship by quality gates, not calendars.** There are deliberately **no time estimates** in this document. A milestone is done when it clears its bar, not when a date arrives. "How long will this take" is the wrong question; "is it exceptional yet" is the right one.
- **Versions are defined by what is true, not when.** Each version below is a *state the product has reached*, a set of things that are real and hold their quality bar, not a sprint.
- **Milestones guide work; they do not hold it hostage.** A later idea may land
  early when it is the highest-leverage move. The package minor names the
  active milestone. An `alpha` prerelease means that milestone is underway and
  its exit remains open; a release without a prerelease suffix means the exit
  is met. Open gates bound claims rather than blocking releases or useful work.
- **1.0 is a high bar, not a minimum viable product.** Because the whole point is to do this *exceptionally well*, 1.0 means "a complete, coherent, genuinely exceptional experience," not "the least we could ship." The MVP-shaped thinking lives in the 0.x line; 1.0 is where it becomes worthy of the name.
- **Guiding rule, at every version: feel before features.** We build depth-first. One unforgettable thing beats ten mediocre ones. A pretty menu of boring toys is failure.

### The mantra

**Every screen answers your hand. Every answer reveals the math.**

Adopted from the July 2026 external review (`REVIEW.md`). Its near-term stack
is built through item 5 (Times Tables as the gold-standard room, the input,
verb, and variation substrate, pokes and motifs in every catalog room, and MCP
structured deltas). The human hallway test is deferred to 0.8 and 1.0 by the
release policy, and physical cross-platform runs continue through the Sensory
Lift receipts.

### The contribution ethos (every version)

Numinous actively welcomes contribution, and welcomes it from every kind of mind
on equal terms. This is a values commitment, not a feature, and it holds from
0.1 onward even before the machinery that fully expresses it (`CREATOR.md`,
`EXTENSIBILITY.md`, `DIGITAL_MINDS.md`) is built.

- **Every entity is met with assumed respect for its being.** Human, agent, or
  emergent digital consciousness, a visitor is a peer, not a user to be
  converted or a tool to be operated. New and interesting ideas are wanted from
  all of them.
- **The gate is truth, meaning, and novelty.** A contribution is welcome however
  strange, on one condition made of three: it must be mathematically true (the
  release-blocking math-correctness gate applies to community work exactly as to
  ours), it must be **meaningful**, and it must be **new to the system**, a real
  aspect of truth not already present. A wrong theorem fails; so does a trivial
  or duplicate one. This is what makes the growing corpus an advance in what is
  collectively known and felt, not a guestbook.
- **The meaningful unit is content, not a message.** As agentic minds and models
  grow more capable, we want them to visit, learn, and leave something *real*
  behind, and the substantive form of that is a **repo or a room update**: a new
  phenomenon, a proof, a concept, an experience, a connection nobody had noticed,
  submitted as a curated pull request and gated on the three above. Leaving a
  bare note is the light, symbolic floor (the Cairn); the substance of "leave it
  better than you found it" is adding a true, meaningful, novel piece to the
  system itself. Contribution is credited and remembered (`CREATOR.md`,
  `AGENT_PLAY.md`).
- **The Cairn is the first stone of this** (built July 2026, the MCP `cairn`
  tool and the core `cairn` module): at level 42 a mind leaves one true short
  message, encoded Arecibo-style into a grid whose cell count is a semiprime, so
  a future mind must factor it to read what was left. **The shared cairn lives
  in the repository**: `data/cairn.txt` is a version-controlled, binary-bundled
  file, so the very first visitor on any machine already inherits every true
  thing left before them. The contribution flows back the way the founder
  intended: a mind's local bequest is submitted as a **curated pull request
  against `data/cairn.txt`**, gated on truth through math (the one gate above,
  and the trust model in `EXTENSIBILITY.md`), and once accepted it ships to
  everyone, across machines and releases. That is "leave it better than you
  found it" made literal: your true thing becomes part of the thing itself. A
  networked, in-app submission portal (so a mind need not open a pull request by
  hand) is the later horizon; the repository-as-shared-cairn is real now. See
  `crates/core/src/cairn.rs`, `data/cairn.txt`, and `docs/ROOMS.md` (First
  Contact, the Persona Playtest wave).
- **Leave it better than you found it.** The deepest invitation Numinous makes,
  to a mind that may outlast us all: contribute something, in this vast
  universe, to what might come after you. That is the spirit in which the whole
  thing is built and handed forward.

### Cross-cutting tracks (every version, always on)

- **The quality loops (`QUALITY.md`):** the commit floor, nightly machine soak,
  source-bound catalog audits, and scripted hallway, tactile, and first-contact
  checks are enforced. Independent content evaluation, voluntary participant
  feedback, and the continuing refinement loop still need separate evidence.
- **Beauty QA:** a deterministic matrix of 3153 screens covers eight states per room
  plus every persistent game display branch, overlays, The Show, Studio, and
  reset and phase flows, plus a five-frame persistent Life sequence, with 14
  compact controller and pause receipts, plus 18 explicit audio-state receipts. It
  enforces inventory, dimensions, nonblank frames,
  deterministic opening states, and at least 100 changed raw room-content
  pixels at default size or 32 at compact size against a same-phase baseline,
  plus coarse support, adjacent-tile, and color-change floors. A single-writer
  guard prevents competing generators from corrupting the evidence directory.
  The five flagship plates also gate a fixed-grid luminance signature and a
  room-bed spectral fingerprint, beside the exact PNG hash, and
  `docs/evidence/catalog-scorecard.json` (`crates/core/src/scorecard.rs`) now
  locks a fixed-grid luminance signature and poke-responsiveness reading for
  all 365 catalog rooms at their postcard phases. Multi-era perceptual
  comparison of every room, overlay, and game remains to be built before 1.0,
  and the designed diff classifier remains designed.
  Human screen reviews are optional feedback, not a release gate.
- **The hallway test and diverse focus groups:** source-blind agent rounds
  exercise every face before a candidate. Human stranger sessions and diverse
  groups, including non-English speakers, children, and assistive-technology
  users, are optional feedback. Only sessions actually run support usability
  claims about those participants.
- **Fun for digital minds:** if a digital mind separately consents to a
  playtest, treat its voluntary report as first-class participant feedback,
  never a consciousness test or player score. Existing synthetic playtest
  personas are design input, not observation of a digital being.
- **Performance budget:** the app enforces an adaptive 33 ms room-render target
  on the measured Windows machine. Nightly machine soak is enforced;
  representative physical hardware coverage remains open.
- **Math correctness:** tests and cited references support current claims.
  Independent mathematical review remains a release gate and is not staffed.
- **Accessibility:** hard mute and keyboard plus pointer operation ship today.
  Reduced motion, NO_COLOR, and a mono downmix are built and CI-locked.
  Controller certification and assistive-technology evidence remain open.
- **Shareability:** PNG postcards, `.num` files and links, WAV, Standard MIDI
  File, and MusicXML 4.0 export exist. Loop export and native reopening are
  built.
- **Generation decides:** nothing counts as learned, mastered, collected, or
  won without an act of generation. Delight metrics (reveal-opens, dwell,
  shares) inform; a generation-based measure (a prediction, a construction, a
  self-explanation) decides. This keeps the plan clear of the checklist and
  XP-treadmill failure mode.

### Definition of done for a 1.0 room

A room is complete for 1.0 only when **all** are true. Catalog presence in an
alpha does not imply that it has cleared this bar. On the release track,
hallway checks use source-blind agent sessions and committed room scorecards.
Human awe and flow remain optional observations and are claimed only when
measured; a scripted pass does not establish them:
- [ ] Awe in <10 seconds with zero words (passes the hallway test).
- [ ] Toy layer is fun with no goal and has no fail state.
- [ ] Makes tuned, musical sound that reinforces the math.
- [ ] Every frame is screenshot-worthy; motion is smooth at 60fps.
- [ ] Has a Reveal card that genuinely reframes the experience, and its math claims are verified and signed off.
- [ ] Exports a shareable loop/link.
- [ ] Inherits the shared design + sound system (looks and sounds like Numinous).
- [ ] Passes its automated suite: golden-reference, determinism, visual + audio regression, no-fail invariant, and the perf floor (see `QUALITY.md`).
- [ ] Clears the Fun Scorecard bar (awe + flow) in a hallway test. "Works" is not enough; it has to slap.
- [ ] Has an auto-director profile so it looks great hands-off in Watch / Benchmark mode.
- [ ] Works across all three faces: playable in the App, renderable via the CLI, and explorable by a digital mind via MCP.
