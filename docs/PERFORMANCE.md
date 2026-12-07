# Performance Evidence

Performance claims in Numinous are attached to a named workload, machine,
revision, and measurement boundary. A dependency update is not called neutral
because it compiles. Comparable evidence must exercise the exact revisions on
one machine and retain the raw samples.

## August 2026 Sensory Lift post comparison

The disabled-by-default `gpu-post` feature tests the proposed post stack before
it changes the App. Revision `5282956ab6b55e5b99f704892b640fb36c9e2dc3`
uploads a deterministic sRGB frame, samples it into a full-resolution linear
`Rgba16Float` target, performs a half-resolution bright pass and separable
Gaussian bloom, then tone maps into an sRGB output. An equivalent
single-threaded CPU reference performs the same stages in reusable `f32`
buffers. The emissive input includes sharp beams, and optional PNG previews
make the claimed neighboring glow inspectable. Both paths reuse their
frame-sized resources.

The reference run used the release profile and locked dependencies on an AMD
Radeon 780M through Vulkan. It retained three warmups and twenty samples at
both target sizes. The device boundary covers the five GPU render passes. The
GPU wall boundary additionally covers the prebuilt host frame upload, final
texture copy, map, and tight RGBA output. The CPU boundary covers its complete
post stack through a tight RGBA output.

| Size | GPU device p50 / p95 ms | GPU wall p50 / p95 ms | CPU p50 / p95 ms | Result |
| --- | ---: | ---: | ---: | --- |
| 1920 x 1080 | 2.437 / 2.558 | 8.011 / 9.961 | 36.505 / 38.151 | GPU pass, CPU fail |
| 2560 x 1440 | 3.259 / 4.431 | 12.260 / 13.709 | 74.449 / 83.955 | GPU pass, CPU fail |

The p95 budgets are 8 ms GPU device and 33 ms full boundary at 1080p,
then 12 ms and 50 ms at 1440p. The CPU reference uses the corresponding full
boundary budget.

The full receipt is
[`evidence/sensory-post-spike-2026-08-25.json`](evidence/sensory-post-spike-2026-08-25.json).
It records every sample, output identities, the exact implementation revision
and binary digest, format capabilities, driver, toolchain, power scheme,
budgets, and scope limits. Reproduce the workload with:

```
cargo run --release --locked -p numinous-gpu --all-features --example post_spike -- --warmups 3 --samples 20 --check
```

This clears GPU feasibility on the reference integrated adapter and rejects
the measured single-threaded CPU implementation for production. It does not
claim that every possible CPU implementation fails. The direct presentation
decision is measured in the next section. Display scan-out, cross-platform
behavior, catalog-room aesthetics, accessibility, and preference remain
outside this receipt.

## August 2026 Sensory Lift direct presentation

Revision `b1dd42e9fa50ecd29362b96a3a2f6d7fd52575dc` adds a second consumer of the
same five-pass post stack. It safely creates a real window surface, selects a
compatible adapter and sRGB format, requests FIFO pacing with one frame in
flight, and writes the final tone-map pass directly into the acquired surface
texture. The direct path does not allocate the validator's offscreen output
texture or readback buffer.

The locked release example ran on the same Windows AMD Radeon 780M Vulkan
reference. Each workload used 30 warmups and 120 retained samples. The acquire
boundary reports swapchain wait alone. The render-and-present boundary starts
after acquisition and covers host upload, command encoding, queue submission,
and the queue presentation request. The combined boundary covers both.

| Size | Acquire p50 / p95 ms | Render and present p50 / p95 ms | Combined p50 / p95 ms | Result |
| --- | ---: | ---: | ---: | --- |
| 1920 x 1080 | 13.891 / 15.251 | 2.309 / 2.834 | 16.196 / 17.447 | Pass |
| 2560 x 1440 | 13.142 / 15.339 | 2.984 / 3.671 | 16.021 / 18.378 | Pass |

The combined p95 budgets remain 33 ms at 1080p and 50 ms at 1440p. Neither run
encountered a transient acquisition or suboptimal frame. FIFO acquisition
dominates the combined result, so this is a paced presentation boundary, not an
unpaced throughput claim.

The full receipt is
[`evidence/sensory-surface-spike-2026-08-25.json`](evidence/sensory-surface-spike-2026-08-25.json).
It retains every segment sample, exact implementation and binary identity,
driver, toolchain, window-size contract, budgets, decision, and scope limits.
Reproduce each workload with the commands recorded in that receipt. The general
form is:

```
cargo run --release --locked -p numinous-gpu --features gpu-post --example surface_spike -- --width 1920 --height 1080 --warmups 30 --samples 120 --budget-ms 33 --check
```

This selects direct `wgpu` surface output as the production candidate for the
full Sensory Lift. The disabled App `gpu-post` feature now feeds its real room
rasters through that renderer, while explicit recovery retains the default
software path on failure. The next gate is still a closed Windows, macOS, and Linux physical set before
promotion. The Windows pair on the reference laptop exists as a named
candidate at an earlier revision; all three pairs at the frozen revision
below remain. The receipt stops when the queue
presentation request returns and does not include compositor work, display
scanout, input latency, human perception, or room aesthetics. The 1440p client
area was exact but extended beyond the reference machine's 2256 x 1504 desktop.

## App platform proof contract

The `sensory_platform` example closes the portable runtime half of that next
gate without overstating hosted runner timing. It renders the same deterministic
Times Tables room, input feedback, room chrome, audio badge, spectrum meter, and
Modern Era transform used by the App, then passes those bytes through the
production frame fitter, recovery state machine, and direct surface presenter.
The receipt binds the source frame twice by SHA-256, the running executable,
revision when available, adapter class and driver, negotiated sRGB format and
FIFO mode, every presentation outcome, and raw acquire, render-and-present, and
combined samples.

The existing Windows, macOS, and Linux build matrix runs the portable class and
retains one JSON artifact per operating system. That class proves only that the
exact production boundary completed on the recorded runtime. Its timing field
is always `informational-only`; a hosted software adapter is useful portability
evidence and is not physical GPU performance evidence.

Run that same correctness boundary locally with:

```
cargo run --locked -p numinous-app --features gpu-post --example sensory_platform -- --out sensory-app-platform.json --check
```

The physical class is deliberately harder to invoke. It requires a locked
release build outside GitHub Actions, an integrated or discrete GPU, a full
revision, named machine and OS version, AC power, at least 30 warmups and 120
retained samples, zero skipped and suboptimal frames, and an explicit p95
budget. Only the declared 1920 by 1080 at 33 ms and 2560 by 1440 at 50 ms
contracts qualify, and the window manager must grant the exact requested client
area. A 1080p reference command has this form:

```
cargo run --release --locked -p numinous-app --features gpu-post --example sensory_platform -- --out sensory-app-windows-1080p.json --width 1920 --height 1080 --warmups 30 --samples 120 --physical --machine "MACHINE" --os-version "OS VERSION" --power-state ac --revision FULL_COMMIT_SHA --budget-ms 33 --check
```

Each passing physical receipt is still a candidate for one named reference,
not a universal performance result. Promotion needs a reviewed physical set at
both target sizes for Windows, macOS, and Linux. Compositor completion, scanout,
input latency, and perceptual quality remain outside both classes.

**Windows pair, 2026-09-02, named reference only.** On the Framework 13 AMD
Radeon 780M laptop (Windows 11 Pro 10.0.26200, AC, Vulkan, FIFO sRGB), the
production App presenter passed both declared sizes at revision
`17262777d65f5d1b7d29d9a544534febe7850ba1`. Combined
acquire-through-present-request p95 was 17.842 ms at 1080p against 33 ms and
17.830 ms at 1440p against 50 ms. Both runs kept the exact requested client
area, 30 warmups, 120 retained samples, and zero skipped or suboptimal frames.
The 1440p window again extended beyond the 2256 by 1504 desktop. Receipts:
`docs/evidence/sensory-app-windows-1080p-2026-09-02.json` and
`docs/evidence/sensory-app-windows-1440p-2026-09-02.json`. This does not
replace macOS or Linux, and it does not promote the feature.

**WSL2 is not a Linux physical reference.** Ubuntu 24.04 on this same laptop
can open a WSLg window, and Vulkan can name the 780M as
`Microsoft Direct3D12 (AMD Radeon(TM) 780M)` through Mesa Dozen. wgpu 30 hides
that adapter because Dozen reports Vulkan conformance 0.0.0.0, and the
production presenter then falls back to software. Even if Dozen were forced
on, it is a D3D12 translation of the Windows GPU, not native Linux `amdgpu`.
A Linux cell in the closed set still needs a real Linux Vulkan/Metal-class
surface stack.

**Frozen revision and the 2026-10-02 native attempt.** The set builder
requires one package version and one revision across all six receipts, so the
alpha.16 Windows pair above cannot enter a set recorded at a later revision.
The earlier closed-set attempt was frozen at `v0.4.0-alpha.31`, revision
`eedf450d337e890221139aff54e59a61967b4d91`, and all six receipts, Windows
included, were to be recorded there. The first macOS attempt at that revision, on
an Apple M1 Mac mini (macOS 27.0, Metal, `Bgra8UnormSrgb`, FIFO), refused at
both sizes because the console session was locked: every acquire was skipped,
the probe stopped after 121, and no sample was retained. winit reported the
exact requested client area at window creation at both sizes, including 2560
by 1440 on a 1920 by 1080 display, but no frame reached the screen, so whether
that area holds while visible is unobserved. Receipts:
`docs/evidence/sensory-app-macos-1080p-refused-2026-10-02.json` and
`docs/evidence/sensory-app-macos-1440p-refused-2026-10-02.json`; the verifier
rejects both. The Linux reference, an NVIDIA DGX Spark (GB10, Ubuntu 24.04
aarch64), was not attempted: its only X server belongs to the login greeter,
so no user session can own a window, and the build needs the ALSA, udev, and
xkbcommon development packages CI installs. Recording needs an unlocked Mac
console, a logged-in Spark desktop with those packages, and an idle Windows
machine, each at the frozen revision. This records the historical attempt,
not qualification of the current release. Before promoting the current post
stack, freeze its candidate revision and collect the complete set there;
do not mix the historical Windows pair or refused macOS attempts into it.

After recording both sizes on each operating system, build the closed set with
the six explicit receipt paths:

```
python scripts/sensory-platform-set.py build --out .agent/sensory-app-physical-set.json windows-1080p.json windows-1440p.json macos-1080p.json macos-1440p.json linux-1080p.json linux-1440p.json
```

The independent verifier rechecks the complete receipt schema, physical GPU,
release profile, full revision, machine and power facts, exact client area,
source determinism, raw segment arithmetic, nearest-rank summaries, and p95
budget. It requires exactly one 1080p and one 1440p result per operating system,
the same machine, adapter, and executable within each pair, identical composed
source bytes across operating systems at each size, one release identity, and
at least two distinct physical adapters. The canonical manifest binds the raw
receipt hashes and the validator source hash. Recheck a retained set with:

```
python scripts/sensory-platform-set.py verify .agent/sensory-app-physical-set.json windows-1080p.json windows-1440p.json macos-1080p.json macos-1440p.json linux-1080p.json linux-1440p.json
```

This proves that the six candidate receipts form the declared set. It does not
broaden any receipt beyond its named machine or add authority for compositor,
scanout, input latency, perceptual quality, or accessibility claims. Its hashes
bind content and detect mismatches; they do not authenticate an operator or the
reported capture conditions.

### Post-stack photosensitivity requirement

Promoting the GPU post stack also requires the post-stack flash sweep at the
frozen candidate revision, beside the six physical timing receipts above. The
post stack's bright-pass bloom and tone-map exposure alter the presented frame
relative to the CPU raster, so the CPU sweep alone does not certify post-stack
frames. Run:

```text
python3 scripts/run-exact-test.py --package numinous-gpu --features gpu-post --lib --ignored \
  post::tests::post_stack_frames_stay_within_the_photosensitivity_budget
```

The test renders each catalog room's automatic cycle on CPU at 240 by 140,
passes every frame through `SensoryPostRenderer::process_rgba` on an available
hardware or software fallback adapter, measures whole-frame and regional
general and red flashes across 1x through 8x, writes
`.agent/qol/post-stack-flash.csv`, and refuses to pass when no adapter is
available. Record the adapter name beside the result, because floating-point
detail differs across adapters. At the frozen candidate revision, no catalog
room may exceed the whole-frame flash budget unless it carries an explicit
decisions entry in `docs/ROADMAP.md`. HDR output surfaces remain out of scope
while presentation targets sRGB.

Measured on `NVIDIA GeForce RTX 4090` (Vulkan, DiscreteGpu) across every
catalog room at 1x, 2x, 4x, and 8x: zero whole-frame general or red flash
violations (peak whole-frame general rate 3.0/s on `the-magnet` at 8x; peak
whole-frame red rate 0.0/s). On the regional screen, 24 rooms exceeded 3/s
general (zero red): 23 already present in `KNOWN_OVER_FLASH_AREA` plus
`ising` at 8x (5/s), with `the-magnet` peaking at 15/s at 1x, while six rooms
from the CPU baseline dropped within budget after tone mapping. Re-run at the
frozen Sensory Lift promotion revision before promoting the post stack.

## July 2026 dependency migration

The migration is the adjacent revision pair below. The after revision includes
the dependency updates and the compatibility changes required by those updates,
so this evidence measures the complete migration commit. It does not isolate a
single library as the cause of a timing change.

- Before: `b47303d742c795540eb08a9c0e70a7e391a47978`
- After: `301eac6943fb44ff00316c7b0994e8d8cc505455`
- Machine: AMD Ryzen 7 7840U class Windows laptop, 64 GiB, AC power
- GPU path: AMD Radeon 780M through Vulkan
- Audio path: Realtek stereo output at 48 kHz
- Build: each revision's locked dependencies and pinned Rust toolchain, release
  profile, incremental compilation disabled
- Sampling: three warmups and twenty retained samples per revision, in
  alternating AB and BA order

The full canonical receipt is
[`evidence/dependency-migration-2026-08-02.json`](evidence/dependency-migration-2026-08-02.json).
It retains every sample, binary digest, output identity, environment field,
threshold, and recomputed verdict. The receipt also binds the exact recorder and
verifier source by SHA256.

| Workload | Before p50 / p95 ms | After p50 / p95 ms | Median change | Result |
| --- | ---: | ---: | ---: | --- |
| CLI request | 17.240 / 21.839 | 17.640 / 28.052 | +0.400 ms, 1.023x | Pass |
| GPU postcard | 545.612 / 633.035 | 636.489 / 813.576 | +90.876 ms, 1.167x | Pass |
| Audio device discovery | 10.413 / 12.289 | 17.530 / 20.456 | +7.117 ms, 1.683x | Pass |
| App visible window | 46.689 / 86.706 | 45.171 / 65.609 | -1.518 ms, 0.967x | Pass |

The comparison uses median gates because desktop scheduling produced isolated
tail outliers that are visible in the retained p95 and maximum samples. A
workload fails only when its after median exceeds both its relative guard and
its small absolute guard. This prevents a few milliseconds of fixed device
discovery cost from masquerading as a product-scale regression while still
blocking material slowdowns.

| Workload | Relative guard | Absolute guard |
| --- | ---: | ---: |
| CLI request | 1.25x | +5 ms |
| GPU postcard | 1.25x | +50 ms |
| Audio device discovery | 1.50x | +10 ms |
| App visible window | 1.35x | +20 ms |

The GPU migration added 16.7 percent to this complete one-shot postcard path,
which remains inside the declared 25 percent comparison guard. Audio device
discovery added 7.1 ms. The muted App process-to-visible-window boundary
remained flat, as did the byte-identical CLI render. The window appears before
the App initializes audio and later subsystems, so these measurements do not
establish the migration's effect on end-to-end App readiness.

## Verification and reproduction

Receipt verification is fast, deterministic, cross-platform, and runs in the
local and CI gates. On Windows:

```
python scripts/dependency-migration-performance.py --verify-receipt docs/evidence/dependency-migration-2026-08-02.json
```

On macOS or Linux:

```
python3 scripts/dependency-migration-performance.py --verify-receipt docs/evidence/dependency-migration-2026-08-02.json
```

Recording new historical evidence requires a Windows desktop, default audio
output, working GPU adapter, AC power, Git, Python 3.11 or newer, and both
commits' Rust toolchains. All temporary checkouts, targets, profiles, and output
stay under the ignored `.agent/` directory:

```
python scripts/dependency-migration-performance.py --record .agent/dependency-migration-performance.json --work-dir .agent/dependency-migration-performance --warmup 3 --samples 20
```

Generation checks out the two exact commits as detached worktrees, injects one
identical audio discovery probe, builds four locked release targets per
revision, alternates executions, closes each App window cleanly, writes the
receipt outside cleanup-owned scratch, and removes only its marked worktrees.
The verifier requires the exact three-warmup, twenty-sample Windows reference
contract, strict per-workload fields, pinned machine, toolchain, output, and
device identities, well-formed retained binary digests, and the exact runner
bytes. It recomputes every summary, guard, and verdict from the retained samples.

## Evidence limits

This is one Windows reference-machine comparison, not a cross-platform or
population benchmark. The GPU path includes process startup, adapter discovery,
dispatch, readback, and PNG encoding, not steady-state frame pacing. The audio
path stops after default output configuration discovery and does not measure
stream startup, callback latency, drift, glitches, or listening quality. The App
boundary stops when its native top-level window becomes visible, before audio
initialization, and does not claim end-to-end readiness, first paint, display
scan-out, sound, input latency, or human perception. The CLI boundary includes
process startup and one deterministic render.

The receipt is tracked evidence, not a signed laboratory attestation. Its
verifier detects malformed structure, pinned environment or output identity
drift, and inconsistent derived results. It cannot independently prove that a
coherent set of timing samples or binary digests was observed rather than
replaced. Review and Git history provide the durable integrity record. A
stronger provenance claim requires an external signed timestamp or measurement
witness.

Current `main` contains substantial work after the measured migration commit,
so these numbers close the historical migration evidence item rather than
describing current release performance. Current flagship raster evidence lives
in `QUALITY.md`. Physical Windows, macOS, and Linux performance, device soak,
and sensory latency remain separate roadmap work.

## Standing migration rule

Every future direct major dependency update must name adjacent before and after
revisions, preserve equivalent workloads and outputs, use release builds with
locked dependencies, alternate enough samples on one declared machine, retain
raw samples and binary identities, explain every material change, and keep the
receipt verifier in CI. Platform-specific dependencies additionally require
the appropriate native hardware run before a release claim expands to that
platform.
