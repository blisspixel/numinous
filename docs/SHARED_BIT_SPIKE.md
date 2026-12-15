# Shared-Bit Euclidean Tensor Geometry Spike

**Status (reviewed 2026-12-15).** Built and Measured: exact core mathematical
oracle and interval mapping in `crates/core/src/shared_bit.rs`, wired into
`crates/core/src/oracles.rs` (`shared-bit-half-perimeter`). Decision: **do not
ship a forced Studio `.num` capsule or new Studio editor in this slice**
([#525](https://github.com/blisspixel/numinous/issues/525)). `ROADMAP.md` is
the status authority.

## Mathematical invariant (Built and Measured)

Source: [Euclidean geometry in the asymptotic spectrum of tensors](https://github.com/openai/math/blob/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Euclidean-geometry-in-the-asymptotic-spectrum-of-tensors-November-24-2026/paper.pdf) (November 24, 2026).

- Two planar points `A, B`: baseline modeled cost `d(A, B)` (`1.0` on the unit
  segment `A = (0, 0)`, `B = (1, 0)`).
- Three planar points `A, B, C`: modeled cost equals half the triangle
  perimeter `0.5 * (d(A, B) + d(B, C) + d(C, A))`.
- Collinear interior points `C = (t, 0)` for `0 < t < 1`: modeled cost stays
  `1.0` (`ratio = 1.0`, zero extra modeled cost) while `C` remains strictly
  distinct from both `A` and `B`.
- Duplicate endpoints `C = A` or `C = B`: modeled cost is also `1.0`, but
  `is_duplicate_point` explicitly separates duplicate endpoints from distinct
  interior points (`is_distinct_zero_extra_point`), locking the distinction
  between "same cost" and "same point".
- Equilateral apex `C = (0.5, sqrt(3)/2)`: modeled cost rises from `1.0` to
  `1.5`, an exact `3:2` ratio (just perfect fifth via `shared_bit::interval_voice`
  returning a `ParametricSound` voice).
- All 6 permutations of `(A, B, C)` match within `1e-12`, and the triangle
  inequality lower bound `half_perimeter >= d(A, B)` holds across all finite
  planar grids.

**Scope boundary:** this is an idealized asymptotic tensor-spectrum cost model.
It is not physical network throughput, not latency, and not a simulation of
tensor contractions.

## Honest Studio playability evaluation

Issue `#525` sets an explicit ship bar: *"Ship nothing if a sketch feels like a
chart with sound instead of an experience"* and *"Research/design spike, not a
promise to implement a new Studio editor."*

Evaluating the current Studio expression substrate (`STUDIO.md`, `crates/core/src/studio.rs`)
against the intended experience:

1. **Audio seam mismatch:** Studio's 2D `kind=field` expressions can plot the
   iso-cost field `0.5 * (1 + sqrt(x^2 + y^2) + sqrt((x - 1)^2 + y^2))`, but
   field playback sings only a 32-note arpeggio along the real axis `y = 0`. It
   cannot hold the baseline `1:1` segment tone and continuously open a `3:2`
   perfect fifth as a movable point `C` leaves the segment.
2. **Visual and interaction mismatch:** Studio graphs and fields have no
   draggable planar point `C` over segment `AB` with a live triangle `ABC`.
   Approximating `C = (cx, cy)` with two numeric sliders on a graph of cost vs
   `x` produces literally a chart with sound rather than a direct geometric
   encounter.
3. **Post-play reveal mismatch:** Bundled Studio `.num` experiments open
   directly into the formula editor with no task-completion boundary to hold the
   explanation until after the player makes `C` join for zero extra cost and
   then adds `+0.5`.

## Decision and next bar

- **Kept in core:** `crates/core/src/shared_bit.rs` preserves the exact,
  zero-dependency mathematical oracle, comprehension distinction helpers,
  `1:1 -> 3:2` `ParametricSound` interval prototype, fixed-fixture unit tests,
  and the `shared-bit-half-perimeter` entry in `crates/core/src/oracles.rs`.
- **Not shipped in Studio:** no new Studio editor, no forced `.num` capsule, no
  symbolic math dependency, and no new ambient motion or flashing are added in
  this slice.
- **Promotion bar:** revisit as a playable encounter only when Numinous adds a
  shared interactive 2D point-placement surface (or dedicated room) capable of
  showing segment `AB` and triangle `ABC` directly, gliding `ParametricSound`
  from `1:1` to `3:2` with keyboard movement and a reduced-motion/quiet path,
  and gating the explanation after play.
