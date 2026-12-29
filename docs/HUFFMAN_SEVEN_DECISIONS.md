# Huffman Tree: Seven Decisions Behind the Bars (#569)

**Status:** Built and Machine-Verified (`crates/core/src/huffman.rs`, `crates/core/src/rooms/huffman_tree.rs`, `faces/app/src/input_runtime.rs`), last reviewed 2026-12-29. Optional human and low-vision comparison of the three views and tactile sheet remains open under issue `#569`.

## 1. Bounded Seven-Decision Record (Invariant Under Every View)

`HuffmanRecord::from_weights` records all seven binary merges (`JOIN_COUNT = 7`) over the eight stable symbol letters `A` through `H` inside the original ascending-weight merge loop:

- Final depths, weighted mean code length, Shannon entropy, redundancy gap, and the default unscored bar canvas remain bit-for-bit identical across all 100 tested `(dial, seed)` combinations.
- Every join stores exact active groups before and after the merge (`groups_at_step(0..=7)`), every unordered equivalent minimal pair within `TIE_EPSILON = 1e-12`, and adaptive decimal precision (`2..=6`) whenever distinct weights would otherwise collide under rounded decimals.
- `compare_records(before, after)` identifies the first 1-based merge step whose unordered pair changed across a dial turn or hand drag, along with every symbol whose final code length changed (`changed_depths`) and `mean_delta`/`entropy_delta`/`gap_delta`.

## 2. Four Coordinated Views and Non-Colliding App Controls

All four views derive from one `HuffmanRecord` using the existing committed mark palette (`#`, `=`, `-`, `/`, `\`) so color-independence evidence stays intact:

| View | Visual Canvas (`render_input`) | Text / Step Output |
| --- | --- | --- |
| `Bars` (default) | Original 8 weight bars, 8 depth stems, and weighted mean line | `avg=... H=... gap=...` |
| `TreePanel` | Scaled leaf weight bars plus parent-child `/` `\` edges up to `step`, highlighting active lightest pair, pending pick, and focused symbol `parent_chain` | `render_tree_panel(step)` |
| `BranchExplorer` | Sorted lightest-first remaining active groups `[1]..[k]` as labeled horizontal weight bars, highlighting the lightest next pair, pending pick, and focused symbol's ancestor group | `render_branch_explorer(step, focus_symbol)` |
| `StepTable` | 7-row merge timeline (`1..=7`) with proportional merged weight bars highlighting the active step | `render_step_table()` |

During ordinary App play (`faces/app/src/input_runtime.rs::handle_huffman_key`), `HuffmanCommand` owns only non-colliding keys:

- `,` / `.`: step backward / forward across the 7 merges (`0..=7`).
- `v`: cycle `Bars -> TreePanel -> BranchExplorer -> StepTable -> Bars`.
- `c`: cycle focused symbol (`None -> A -> ... -> H -> None`) to trace exact depth-adding merges (`parent_chain`).
- `1`..`8`: pick two remaining group slots to predict the next merge before revealing it; accepts both exact deterministic replay (`ExactReplay`) and valid tied minima (`EquivalentTie`) with an explicit explanation.
- `i`: toggle dial-change comparison showing the first diverging merge step and changed code lengths after a hand drag.
- `z`: reset to the unscored `Bars` view.

Global App shortcuts (`q`, `m`, `n`, `p`, `e`, `r`, `k`, `j`, `l`, `w`, `s`, `a`, `d`, `u`, `f`, `h`, `x`, `y`, `b`, `o`, `[`, `]`, `-`, `=`, `0`, `9`) and modal overlays remain untouched.

## 3. Local Tactile Diagram and Separate Key

`render_tactile_diagram(record, step, width_mm, height_mm)` emits a monochrome high-contrast SVG diagram (solid branch `0`, dashed branch `1`, circle leaves `A..H`, square merges `J1..J7`) paired with a separate plain-text key (`separate_key`) only when the requested sheet preserves every parent-child link with `>= 10.0 mm` node separation, `>= 10.0 mm` link length, and `>= 12.0 mm` margins. Undersized panels fail closed with `TactileLayoutError`.

Every tactile artifact carries provenance `machine-link-check-only (does not certify human tactile or screen-reader accessibility)`. Machine link preservation and parity tests are kept strictly separate from human tactile and screen-reader outcomes.

## 4. Verification and Planted Negative Controls

Unit tests in `crates/core/src/huffman.rs`, `crates/core/src/rooms/huffman_tree.rs`, and `faces/app/src/input_runtime.rs` verify:

- 100 `(dial, seed)` replay combinations with bit-exact preservation of depths, weighted mean, entropy, and original bars.
- Picture/text next-merge parity across every step `0..7` and all four distinct `HuffmanView` canvas renders.
- Dial perturbation detection across `[0, 1]` naming the exact first diverging merge step and changed symbol code lengths.
- Equal-weight ties (`[0.125; 8]` and three-way ties) accepting equivalent minimal pairs while close-decimal near-ties (`0.1251` vs `0.1252`) auto-widen precision and reject non-minimal pairs.
- Planted negative controls: bars-only unanswerable attribution, right-depth-for-wrong-reason merge chains, sibling swaps, undersized tactile sheets (`40mm x 30mm`), false links, rejected valid ties, picture/text drift, and unverified human accessibility claims.
