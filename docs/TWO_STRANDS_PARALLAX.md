# Two Strands, One Shadow: Off-Axis Depth Parallax (#541)

**Status:** Built and Measured (`crates/core/src/rooms/two_strands.rs`), last reviewed 2026-12-28. Direct human visual comparison of bounded off-axis parallax versus ordinary rotate/slice controls remains open under issue `#541`.

## 1. Mathematical Model (Invariant Across Every View)

`TwoStrands` evaluates two 3D trajectories on `u in [0, 1]` with zero dependence on the viewer's position:

- `strand_a(u) = (sin(tau * u + shift), 0.72 * sin(2 * tau * u + shift), +0.65 * cos(3 * tau * u + shift))`
- `strand_b(u) = (sin(tau * u + shift), 0.72 * sin(2 * tau * u + shift), -0.65 * cos(3 * tau * u + shift))`

From the aligned front view (`vx = 0, vy = 0`), orthogonal projection `(x, y, z) -> (x, y)` collapses both curves onto the exact same Lissajous shadow to machine precision (`disparity_2d < 1e-12`), while their modeled 3D Euclidean separation remains `|2 * z_a(u)|` (mean separation `0.83`).

## 2. Off-Axis Frustum Shear vs Rotate and Slice Baselines

To keep the screen-plane frame fixed instead of disguising rigid rotation as depth, `two_strands` exposes four explicit [`ViewMode`] projections over the same frozen phase and lighting:

| Named State | Mode | Focal Frame Drift (`z = 0`) | Depth Separation Cue | Movement Needed? |
| --- | --- | ---: | --- | --- |
| `center` | `OffAxisParallax { vx: 0.0, vy: 0.0 }` | `0.000` | Coincident planar shadow (`gap2d = 0.000`) | None |
| `peek-left` / `peek-right` | `OffAxisParallax { vx: +/-0.36, vy: 0.0 }` | `0.000` | Linear horizontal depth disparity `dx = -2 * vx * z_a` + painter's depth ordering | Optional discrete key or drag |
| `peek-up` | `OffAxisParallax { vx: 0.0, vy: +0.36 }` | `0.000` | Linear vertical depth disparity `dy = -2 * vy * z_a` + painter's depth ordering | Optional discrete key or drag |
| `rotate-side` | `RotateBaseline { yaw: 0.36, pitch: 0.18 }` | `> 0.01` | Rigid SO(3) rotation baseline; `z = 0` frame also foreshortens | Optional discrete key (`v`) |
| `slice-xz` / `slice-yz` | `SliceXz` / `SliceYz` | Orthogonal slice | Static side/profile views exposing full `+/-0.65` depth amplitude directly | None (`1` / `2` keys) |

Any genuinely planar 2D point (`z = 0`) maps identically to itself under `project_frustum_shear`, so off-axis shear never fabricates depth for a 2D plot.

## 3. Controls, Reduced Motion, and Provenance

- **Bounded keyboard and pointer controls:** `a`/`d`/`w`/`s` (`h`/`j`/`k`/`l`) or drag apply bounded off-axis shear clamped to `MAX_VIEW_OFFSET = 0.65`; `0`/`r` (or bottom-left poke) resets to aligned `center`; `1` and `2` open static `X-Z` and `Y-Z` slices; `v` toggles between off-axis shear and the SO(3) rotation baseline; `p` freezes phase.
- **Reduced motion:** `TwoStrands::render_with_motion` respects `Motion::Reduced` (`NUMINOUS_REDUCED_MOTION`), holding un-poked frames completely still across phases while keeping discrete peeks, static slices, and exact 3D coordinate readouts (`coordinate_reference`) fully accessible.
- **No camera or biometric data:** Every comparison report carries provenance label `deterministic-synthetic-viewpoint` and replays identically via `NamedViewState::to_inputs()` without an App, camera, or sensor state.

## 4. Verification and Planted Negative Controls

Unit tests in `crates/core/src/rooms/two_strands.rs` verify:

- Exact shadow coincidence at `center`, exact linear disparity `dx = -2 * vx * z_a`, `dy = -2 * vy * z_a`, zero `z = 0` focal-frame drift under off-axis shear, non-zero frame drift under `RotateBaseline`, zero clipped samples at `64x24`, and identical named-state replay through `Room::render_input`.
- Reduced-motion stillness across phases with full discrete slice/peek availability and exact 3D coordinate reference output.
- Six planted negative controls in `validate_comparison_report`: collapsed flat parallax, focal-frame drift on an off-axis peek, 3D sample mutation, clipped geometry, broken reduced-motion static completeness, and non-synthetic biometric provenance labels.
