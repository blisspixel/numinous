# The Studio

The creative canvas: an expressive graphing calculator fused with a live-coding
instrument and a shader toy. You type a little math, and it instantly *draws*
and *sings*. This is the "Create" posture (see `DESIGN.md`), and it is a core
part of the experience rather than a bonus feature.

**Status (reviewed 2026-12-15).** Built: the current source includes a bounded
expression parser and evaluator, graph and paired parametric plots,
deterministic continuous or scale-quantized melody mapping, an editable app
panel, CLI and MCP operations, `.num` plus link round trips on all three faces,
exact app reopen (launch argument, dropped file, or link), the F5
Gallery wall with its remix tree, fork with recorded lineage on the App and
the terminal, the F4 naming step with title, signature, and prose credit, F6
pitch-map selection, and explicit App parameter controls. App knobs glide on
critically damped springs; reduced motion applies them immediately. The saved
creation, postcard, and sound use the exact knob value throughout the glide. The same melody
can leave as WAV, Standard MIDI File type 0, or MusicXML 4.0 partwise score:
CLI `numinous sing 'sin(t)' --out song.mid` (or `song.musicxml`), MCP
`sing_expression` with `midi: true` or `musicxml: true`, and the App F4 share
as `melody.mid` and `melody.musicxml`.
MIDI is 12-TET keys plus pitch bend of leftover cents over plus or minus two
semitones; the file declares that range as Registered Parameter Number 0;
overlapping envelopes become one voice at a time. Large note-to-note intervals
are preserved. Absolute note times round to 960 ticks per second; the last
valid source note wins when starts share a tick. Declared duration and trailing
silence remain, while the native waveform does not. The share README names
these limits. Parse diagnostics use one-based source columns and name
the expected expression input across every face. Two-oscillator parametric
paths report an independently checked closure when opened: a period, or an
explicit aperiodic, including the half-period position-only trap. The App
Studio status names that caption. Lissajous can open the first Returning
home capsule; PageDown walks the family, then Closing voices. That trial is the first Returning
home capability slice (`PROGRESSION.md`); it does not gate play. Fields over the plane now ship: `y`, `z`, `i`, `re`, `im`, `arg`, and `conj`
draw a character plate with a stored reading. Height and phase sing that
reading along the real axis; the zero reading is a proof and stays silent.
Named sliders now ship: extra identifiers besides `a` bind a
value and a declared range, and capsules write version 6 only when they are
present. A bare unknown name such as `zzzzz` is refused, including when wrapped
in parentheses; a parameter belongs in a formula such as `sin(b*x)` or `b*x`.
The shared parser enforces this for plots, melodies, capsules, and links.
App Tab selects a slider, Up/Down steps it, Home restores 1 when
that is in range. Overlay programs now ship: type `sin(x) & cos(x)` for two
to four graphs on one window; capsules write version 7 only when more than
one graph is present. Every overlay graph sings in WAV; MIDI stays the first
curve. Euclidean rhythms ship as
`euclid(hits, steps)`: 1 on a hit, 0 on a rest, at most 64 steps. Overlay
layers them. An integer 0/1 graph also has a pattern-text view, `x` on a
hit and `.` on a rest, and a numbered step-grid reading the App draws as
cells. Tracker marks are a formula: type `x..x..x.` or `pat(x..x..x.)`.
The sung MIDI voice also reads as a piano roll, pitch over time. Saved,
opened, and forked creations carry the
[readings](#readings-closure-tones-slope-and-partial) below. The sung melody
exports as WAV, Standard MIDI File type 0, and MusicXML 4.0 partwise across
CLI, MCP, and the App F4 share. When a parametric remix keeps the sung `y(t)` coordinate identical across
edits (`x(t)` changed alone), Studio explicitly notes that the melody stays
unchanged; `plot_expression` also supports opt-in `image: true` for a 480x360
PNG alongside ASCII. Two-node readout-to-phase Studio signal patching ships in
`crates/core/src/studio_patch.rs` (`numinous patch`), enforcing the 60 FPS
photosensitivity budget across coupled room trajectories. Clock-locked 60 FPS,
up to 300-frame gesture performance capsules ship in
`crates/core/src/gesture_score.rs` (`numinous score`, MCP `gesture_score`) with
frame-exact ASCII/RGBA digests, WAV stem extraction, and attributed
mid-performance forks without disk I/O during rendering. Designed, not built:
MIDI-in, raw shader authoring, and
community rooms. `ROADMAP.md` is the status authority.

CLI and MCP plot and melody calls resolve through core `PlotRequest` and
`SingRequest` types. Those types own curated discovery, expression parsing,
the default `[-tau, tau]` window, the default `a = 1` knob, bounds, and the
undefined-function refusal. All three faces use a 32-note default melody. A
face still owns transport parsing and presentation, but it does not resample or
reinterpret the formula.

Graph and overlay drawings preserve sampled undefined gaps in the App and text
preview, and ordinary graph melodies keep original grid indices so skipped
samples leave silent time in WAV, MIDI, and MusicXML rather than compressing
the melody. A finite sample on its own is still drawn; two samples separated by
an undefined column are not joined. In addition, core runs a bounded exact
affine-denominator gap certifier over each open interval `(x_i, x_{i+1})`:
quotients whose denominator reduces within the AST budget to `c1 * x + c0`
(`c1 != 0`) with a certified root strictly inside `(x_i, x_{i+1})` are
classified as either a certified pole (numerator certified nonzero) or a
removable excluded point (numerator certified zero, such as `(x-a)/(x-a)`),
breaking both plot segments and note connections across the gap while steep
continuous curves such as `tanh(100*(x-a))` and logistic sigmoids remain
connected with zero false breaks. Non-affine denominators whose interval
enclosure contains zero, or expressions past the work budget, report
unresolved intervals honestly without fabricating a proved pole. App, CLI, and
MCP all read the same core gap report. The App puts the slope
and partial [readings](#readings-closure-tones-slope-and-partial) before
navigation context, and a long formula's editing row keeps its tail and
insertion cursor visible without changing its source.

**Parameter correction (from v0.4 alpha 18):** fresh App formulas use the same default `a = 1` as
their melody. Up/Down change `a` by 0.25 per press; Home restores 1. Controller
Up/Down and Reset use the same actions and honor the effective button bindings.
The displayed parameter drives drawing, live melody, postcards, saved capsules,
and MIDI. The gallery clock does not change it. A deliberate change starts the
new melody; held keyboard repeats and unchanged resets do not retrigger it.
Values must remain finite with `|a| <= 1e12`. A step beyond those bounds
preserves the creation and its playback state.

Opened creations retain their exact window and `a` across text edits,
invalid-draft repair, pitch-map changes, and leave/return. A parameter edit
changes only `a`, starts a remix, and preserves the window and parent link.
Imported values are not rounded onto the quarter-step grid. Recipes intentionally
restore the default window and `a`; a curve morph is used only when the old
and new numerical settings match. Auto retains its approximate 21-second dwell
and presentation-clock edge, with an audio crossfade. That clock does not
establish a musical phrase boundary. Continuous parameter sweeping still needs
a dedicated audio transport before it can be offered as one changing experiment.

## Bundled experiments

Start with a bundled creation when you want something to explore before writing
an expression. [PLAY.md](../PLAY.md) explains how to open these by id in the App,
CLI, or MCP without a host file. Each family has a short guide with questions
and suggested changes.

| Family | `family` | Ids |
|---|---|---|
| [Returning home](experiments/returning-home.md) | `returning-home` | `full-return`, `almost-home`, `same-place`, `another-ratio` |
| [Shape and scale](experiments/shape-and-scale.md) | `shape-and-scale` | `circle-to-ellipse`, `uniform-circle` |
| [Three readings](experiments/three-readings.md) | `three-readings` | `simple-zero`, `a-pole`, `the-circle`, `the-bowl` |
| [Named sliders](experiments/named-sliders.md) | `named-sliders` | `extra-knob`, `live-ratio` |
| [Overlay](experiments/overlay.md) | `overlay` | `the-parts`, `the-sum` |
| [Euclidean rhythms](experiments/euclidean.md) | `euclidean` | `tresillo`, `three-against-five` |
| [Two voices](experiments/two-voices.md) | `two-voices` | `closing-voices`, `shorter-window`, `wandering-voices` |
| [Named pitches](experiments/notes.md) | `notes` | `major-triad`, `octave-climb` |
| [Sampling](experiments/sampling.md) | `sampling` | `same-song` |

## Shipped formula vocabulary

The current expression language is deliberately small and total:

- Values: one input written as `x` for a graph or `t` for a parametric path,
  the adjustable parameter `a`, extra named sliders such as `b` or `p`, and
  constants `pi` and `e`. A field adds `y`
  and `z` for the sampled point and `i` for the imaginary unit.
- Operators: `+`, `-`, `*`, `/`, and right-associative `^`, with parentheses
  and conventional unary minus.
- One-argument functions: `sin`, `cos`, `tan`, `tanh`, `exp`, `ln` (also `log`), `abs`,
  `sqrt`, and `floor`. A field adds `re`, `im`, `arg`, and `conj`.
- Two-argument functions: `mod(left, divisor)`, `min(left, right)`,
  `max(left, right)`, and `euclid(hits, steps)`.
- Tracker pattern: `pat(x..x..x.)`, or the editor form `x..x..x.`. `x` is a
  hit and `.` is a rest. Overlay rows: `x..x..x. & x.x.xx.x`.
- Named pitches: `note("c e g")`. Letters `c` through `b`, optional `#` or
  `s` sharp and `b` flat, optional octave `0` through `9`, default 4. A rest
  is `.`. The sample is the MIDI number, wrapping like `pat`.

`mod` uses Euclidean remainder, so a finite result is nonnegative even when
`x` is negative. `min` and `max` do not hide an undefined argument.
`euclid(hits, steps)` places `floor(hits)` onsets, clamped to the step
count, as evenly as possible among `floor(steps)` steps. The sample at `x`
is 1 when step `floor(x) rem n` is an onset and 0 when it is a rest. A
request with fewer than one step, or more than 64, is undefined.
`pat(x..x..x.)` writes those onsets as tracker marks, `x` a hit and `.` a
rest. The editor form `x..x..x.` is the same graph, and overlay rows use `&`.
`note("c e g")` writes named MIDI pitches as that graph: the sample is the
MIDI number, a rest is `.`, and the voice sings those pitches rather than a
0/1 height map. The sung MIDI voice of that graph also reads as a piano roll: time across,
pitch up, the same `x` and `.` alphabet.
A comma is
part of the grammar only where a two-argument function expects it, and wrong
arity errors name the missing separator or closing parenthesis with a one-based
source column. The curated bank includes stepped, wrapped, clamped, and
thresholded examples using this vocabulary. The App help overlay names it, and
the CLI and MCP descriptions point at the same core grammar.

A graph remains one source such as `sin(a*x)`. A parametric path is exactly one
atomic pair such as `x(t)=cos(3*t); y(t)=sin(2*t)`. The pair shares one bounded
time window and knob, draws both planar coordinates, and sings `y(t)`. A missing
coordinate or a graph mixed with a pair is rejected. A field is one source that
uses `y`, `z`, `i`, `re`, `im`, `arg`, or `conj`, or that is saved with a 2D
window and a reading. It draws a character plate: phase (where the value
points), height (how big it is), or zero (where it is nothing, with a third
answer when the cell cannot be decided). Height and phase sing that reading
along the real axis; the zero reading is a proof and stays silent. The named
pitch maps are
`continuous`, `chromatic`, `major`, `minor`, and `pentatonic`.

## Readings: closure, tones, slope, and partial

Built. A creation can carry a reading of its own formula, computed by core
from the source and identical on every face. A reading never replaces the
source: the capsule, the postcard, the text preview, CLI `sing`, and
`melody.mid` stay the player's source. No reading grades the player or gates
play, and a picture is never the proof.

Where the readings appear:

- **MCP:** `save_creation`, `open_creation`, and `fork_creation` return them in
  `structuredContent` as `closure`, `tones`, `slope`, and `partial`.
  `plot_expression` and `sing_expression` do not.
- **CLI:** `numinous open-studio <.num or link>` prints them.
- **App:** the Studio status line names closure and the slope. The App draws a
  slope or first-term curve beside the whole, and Enter plays the tones; a
  paused reopen stays silent.

**Closure.** A parametric path whose coordinates are two harmonic oscillators
reports an independently checked period, or an explicit aperiodic, including
the half-period trap where position returns and velocity reverses. In
Returning home, `full-return` has period `12`, `almost-home` has none,
`same-place` is the half-period position-only trap, and `another-ratio` has
period `1`; an unseen `8/5` construction reports period `5`. An overlay of two
harmonic oscillators reports kind `voices`: each graph's ideal cycles in the
window, and a common period when the model has one. `closing-voices` counts 12
and 17 cycles on a period of 12. `shorter-window` keeps those formulas on
`[0, 1]`, so the counts are `1` and `17/12` while the period stays 12.
`wandering-voices` reports `12*sqrt(2)` and no positive common period. The
least period is exact: frequencies 2 and 4 have period `1/2`, and
commensurate square roots keep a period. Closure is the only period claim any
reading makes. Exact radical simplification has a fixed work budget shared by
App, CLI, MCP, and project previews. A frequency whose exact arithmetic exceeds
that budget reports an unsupported closure reading; it does not substitute an
approximate period or reject an otherwise valid creation. Ordinary plotting
and numerical play remain available. Exact partial readings follow the same
bounded arithmetic boundary.

**Tones.** When closure names two frequencies, they sound as sustained sines.
Frequency `1` is 110 Hz, and each other named frequency is 110 Hz times its
cycles per unit time: Full return sounds `1` and `17/12` beside period `12`,
and Almost home sounds `1` and `sqrt(2)` beside no period. On a path the texts
are `x_frequency_text` and `y_frequency_text`; on an overlay each voice has
`frequency_text`. `sqrt(2)` is never replaced by a nearby ratio, and the
half-period caption stays a caption. A graph, a field, a sum, or any other
unsupported creation invents no tones.

**Slope.** An open graph `sin(a*x)` grows a second curve `a*cos(a*x)`, and
`cos(a*x)` grows `-a*sin(a*x)`, including the `x*a` and spaced forms. A sum or
difference of those with a line and non-negative integer powers of `x` grows
the sum of the derivatives: the opening formula `sin(a*x) + x/3` grows
`a*cos(a*x)+1/3`, `x^2` grows `2*x`, `x^2/12 - 1` grows `x/6`, and a constant
term drops out. The App plots both curves on one vertical axis, so a larger
slope stays taller, and sings both through the graph pitch map. CLI and MCP
report `slope basis=symbolic source=...`. Samples of the rewritten source are
checked against an independent slope wherever both are defined.

These have no slope reading from this rule: `sin(x)`, `cos(x)`,
`cos(2*a*x)`, `x*x`, `0.5*x`, `x/a`, a power of anything other than `x`, a
negative or non-integer power, a product of two curves, a parenthesized sum
inside a product, named sliders such as `sin(b*x)`, `tan`, `ln`, `sqrt`,
`abs`, fields, paths, and overlays. `floor`, `mod`, `min`, `max`, `euclid`,
`pat`, and `note` are refused anywhere in an expression: `slope=refused` on
the CLI and MCP, and silence in the App.

**Partial.** A graph that sums two to twelve oscillators, or a parametric path
whose coordinates are sums of one to twelve oscillators with at least one a
sum, shows its first signed term on the same frame as the whole (on a graph,
the same vertical axis) and sounds one tone per recognized frequency through
the same 110 Hz map. The stored terms add back to the player's expression:
parentheses preserve the reading, subtraction stores signed terms, source
order chooses the first term, and a repeated frequency sounds once. CLI and
MCP report `partial basis=sum`. A thirteenth term, a product, a field, an
overlay, an unsupported speed, and a drawn path have no partial reading. On a
graph, a supported slope takes precedence. Exact irrational frequencies are
never replaced by nearby rational values.

**Hypothesis, not built.** Later slices may extend the slope to `sin` of a
more general argument, `exp`, products and quotients of non-constant factors,
and named sliders, only where the rewrite is exact; a general power stays
out, and the secant label is the later reading. A closed path may later report
how many times it winds the origin, one integer on all three faces, with no
topology command. A thirteenth oscillator term may follow. A drawn path turned
into coefficients, a series command, and an infinite sum stay out, and the
Fourier sketch below stays a sketch. Player evidence remains open for the
built readings as well as the hypotheses.

The [native tool direction](INTERFACES.md#native-mathematical-tools) compares
proposed inspect, calculate, compare, and export operations with what already
ships. The [paper survey](RESEARCH.md#mathematical-play-and-useful-instruments)
supplies concrete play and expert-use candidates. Both are research directions;
the shipped vocabulary and readings above remain the implementation boundary.

## The one-liner

> **A live, forgiving audiovisual math playground where one bounded program
> can be both a shape and a song.**

Three useful points of comparison:
- **Desmos / a graphing calculator**: type `y = sin(x)`, see it, drag the numbers, add sliders. Instant, visual, tactile, fun.
- **Strudel / TidalCycles**: write terse patterns (`note("c e g")`, euclidean rhythms), layer them, transform them live, and hear generative music evolve.
- **ShaderToy**: for the deep end, write a field over the whole plane and get domain-colored functions, SDFs, and raymarched worlds.

Numinous brings these ideas into one native, offline instrument. Its particular
bet is that **sight and sound can come from the same expression.** Whether that
bet produces a better creative experience must be demonstrated through use and
listening tests, not claimed from the design alone.

## Why it is a pillar

- It is where **"math is fun, non-ironically, seriously" stops being a slogan and becomes something a person made with their own hands.** Consuming beauty (Watch) and poking it (Play) are great; *creating* it is the conversion that sticks.
- It is the deepest expression of **everything is an instrument**: the whole of math becomes a playable, performable surface.
- It is intended to become an **authoring layer for the wider world**. Built-in
  rooms are native Rust today. A bounded pattern language can become a second
  authoring path only after it satisfies the safety and compatibility contracts
  in `EXTENSIBILITY.md`.
- It is **infinitely replayable and endlessly shareable**: every creation is text plus deterministic parameters, so it exports as a clip and a `.num` file / `numinous://` link (native, no browser, see `ARCHITECTURE.md`). All three faces speak the portable loop today: the CLI saves, opens, sings, and forks capsules (`plot --save`, `open-studio`, `sing`, `fork`, lineage recorded); MCP saves, opens, and forks the same data without host filesystem access; and the App reopens a saved capsule exactly (launch argument, dropped file, or link, paused until confirmed), walls it in the F5 Gallery with its remix tree, forks it with one keystroke, and names and signs shares in the F4 naming step, including the sung melody as `melody.mid`.

## The core idea: one program, two senses

This is the thing that makes the Studio special and not just "Desmos next to a music app."

A single bounded program is bound to **both** the visual channels **and** the
audio channels at once:

| The expression describes | Drives visually | Drives audibly |
| --- | --- | --- |
| A value over time | position, height, hue, size | pitch (quantized to a scale) |
| A rhythm / sequence | points appearing, pulses, motion | note onsets, drums |
| A ratio | a stable curve, a closing loop | a musical interval |
| A field over the plane | domain color, brightness | height or phase along the real axis |

So when you write a euclidean rhythm, you *see* the beats land and *hear* them at the same instant, from the same code. When you tune a ratio to close a Lissajous curve, it resolves into a consonant chord as it closes. The synesthesia (see `SOUND.md`) is not decoration bolted on; it falls out of the language by construction.

## The ladder: friendly surface, deep floor

The Studio is a ramp, not a cliff. Same tool, radically different ceilings.

- **Level 0, the graphing calculator.** `y = sin(x)`. It draws, glowing, and it sings the curve. A curious newcomer is delighted in ten seconds. This is the whole onboarding.
- **Level 1, draw a path.** `x(t)=cos(3*t); y(t)=sin(2*t)` draws and sings a Lissajous figure. The exact parametric pair, pitch map, and named sliders are built. Draggable numbers, polar, and 3D representations remain planned.
- **Level 2, mathematical patterns.** `euclid(3,8)` is built: a graph of onsets, overlayable, mixed in WAV, with MIDI on the first curve, readable as pattern text `x..x..x.`, and as a numbered step grid the App draws as cells. Type `x..x..x.` or `pat(x..x..x.)` to write those marks as the formula itself. `note("c e g")` is built: named MIDI pitches as the same kind of graph, with `.` a rest, sung as those pitches and readable as a piano roll. Live transforms (`rev`, `fast`, `slow`, `every`, `degrade`) remain planned. The pattern should drive sound and geometry together. Now it is an instrument and a generative visual at once, algorithmic techno you can see (see `MUSIC.md`).
- **Level 3, fields and shaders.** Write an expression over the whole plane for domain coloring and SDFs, or drop into raw **WGSL** for full control (see `VISUALS.md`). Now it is a shader toy with a soundtrack.

A player can stop at any level and have made something real and beautiful.

## Target: Studio programs can become rooms

The planned architecture adds a second authoring path without replacing the
native one:

- **The planned Studio path:** a room expressed as total, budgeted patterns.
  This is not a shipped untrusted-code surface.
- **The current Rust `Room` trait:** reviewed first-party Rust, with targeted
  WGSL where measurement justifies it. Every shipped room uses this path.

Both paths should eventually produce the same bounded face-neutral rendering,
interaction, motif, and sound concepts. That convergence is a design goal, not
a claim about the current catalog.

## The interface (fun, interactive, visual)

- **Live, no run button.** You type and it is already happening. Sub-second feedback is the whole point; it must feel like an instrument, not an IDE (see `ARCHITECTURE.md`).
- **Direct manipulation.** Drag points on the curve, scrub any number by dragging it, tweak auto-generated sliders and knobs. Touch the math, not a form.
- **Forgiving, never punishing.** Incomplete or "wrong" input degrades gracefully into something that still looks or sounds interesting; errors are gentle inline nudges, not red walls. You are encouraged to poke fearlessly (a QoL invariant, see `QUALITY.md`).
- **Multiple representations, one switch.** Graph, parametric, polar, 3D, domain-colored field, and a pattern timeline, flip between how the same expression is shown.
- **Beautiful by default.** Output inherits the full visual system and Visual Eras (see `VISUALS.md`), so even a one-line doodle is screenshot-worthy and can be flipped to 8-bit CRT.
- **Remix culture.** A gallery of example creations you can **fork** and mangle, plus templates. Learning by remixing, not by reading docs.
- **Promote to a room.** A "make this a room" button turns your creation into a shareable, Cabinet-ready room, and snapshots it into Watch / Benchmark rotation.
- **Perform it.** MIDI-in and tempo-sync so the Studio is a live audiovisual instrument you can play for an audience (see `MUSIC.md`).

## Two Studio instruments

The Studio should open with a choice between two related surfaces. Both compile
to the same bounded event graph, so a rhythm seen in one view is the rhythm heard
and edited in the other.

### Formula Jam

Formula Jam grows the expression surface already in the app. It keeps manual
entry, then adds two discovery controls for players who do not know what to type:

The shipped editor accepts one graph or one exact `x(t)=...; y(t)=...` pair.
The graph uses its saved x window and independently fits its sampled y range.
The pair uses a saved t window and fits its finite sampled path with equal
coordinate units on both axes. It stays centered within the available view;
circles stay round and a `4*cos(t), sin(t)` ellipse keeps its 4:1 ratio. Terminal
plots account for the assumed cell proportions. This is a fit to the view, so
uniformly enlarging a whole path can produce the same picture. CLI and MCP
also report the sampled coordinate ranges. Undefined samples leave gaps, and
an isolated finite sample remains a visible point. F6 cycles the same five pitch
maps the CLI and MCP expose. A saved pair reopens paused with its exact source,
window, knob, pitch map, era, and lineage. The first edit begins a remix while
retaining its chosen window and knob, just as for a graph. A return to an
untouched creation keeps its preview and identity. The optional
[Returning home](experiments/returning-home.md) capsules offer a repeating path,
an ideal irrational contrast, a deceptive shorter return, and a period-1
starter to retune.

- **Random** chooses a complete expression from a curated recipe bank and
  restores the default window and parameter. The chosen expression remains
  visible and editable, so discovery can turn into understanding.
- **Auto** plays the recipe bank as a calm audiovisual set. Its target dwell is
  about 21 seconds per expression, followed by a presentation-clock edge.
  Changes request an audio crossfade and use a curve morph when the old and new
  numerical settings permit it. Any edit pauses Auto; F3 resumes it. Musical
  phrase alignment remains future transport work.
- **Help** is a dismissible overlay, never permanent text over the artwork. It
  names the available formula vocabulary and controls and returns with F1.
  Examples within the overlay and reduced-motion recipe transitions remain
  design work.

Random and Auto are not a substitute for authoring. They are an invitation into
it: watch something compelling, inspect the expression that caused it, change
one number, and make it yours.

The current App implementation requests a 600 ms audio crossfade for each
admitted Random or Auto recipe. When the old and new programs are graphs with
matching windows and parameters, curve values interpolate with smoothstep
between their exact expression trees for the same duration. An active visual
morph must finish before another recipe request is admitted. Typing cancels
the visual morph and interrupts the long audio fade from its current audible
mix into the default fast response. Invalid intermediate text and literal spaces
reuse the last-good sound, and equivalent edits preserve its playhead without
duplicating its level.
Presentation time advances the visual morph through pause and reconciles
temporary focus loss on return. Reduced-motion
preference wiring, native glitch measurements, participant discovery, and
musician-led transition review remain open.

### Pattern Studio

Pattern Studio is the music-making surface. It takes inspiration from tracker
workflows, TidalCycles, and Strudel without copying their code or requiring
their syntax. It should be approachable as a toy and deep enough for a real
techno or trance set.

- Six clear musical roles open by default: drums, bass, chords, arpeggio, lead,
  and atmosphere. A beginner can mute, solo, swap a pattern, and turn a few
  meaningful controls before learning any notation.
- Pattern text, a Game Boy-style tracker, a step grid, and a piano roll are
  equivalent views of one event graph. Editing any view updates the others.
- Curated scenes cover intro, build, break, drop, and outro. Mutations stay
  inside declared key, scale, voice role, energy, density, and spectral limits.
  Randomness should preserve musical intent, not merely produce novelty.
- The visual stage offers a cycle spiral, event grid, piano roll, scope, and
  spectrum, then adds Numinous views in which harmony, rhythm, phase, and ratio
  become geometry. Every view reads the same timed events that feed the mixer.
- A short help overlay and playable trance, techno, ambient, and chiptune
  templates let someone start from sound rather than documentation.

The comparison with Strudel is not a replacement claim. Numinous aims at a
different center: native and deterministic playback, direct manipulation for
newcomers, mathematical geometry as a first-class output, and the same bounded
creation document for digital minds and humans.

Numinous does not use Strudel code. It does not copy, adapt, embed, link, or
vendor Strudel. The implementation and language are designed independently in
Rust from mathematical first principles.

Those first principles are cycle, phase, ratio, symmetry, transformation,
probability, geometry, and composition. A cycle may become a rhythm, orbit, or
animation. A ratio may become an interval or a closed curve. A transformation
may act on notes and shapes through the same bounded operator. This shared
formal vocabulary is the universal-language aspiration. It is not a claim that
one musical tradition is universal or that mathematics erases cultural
difference.

The musical ambition is intentionally high: Pattern Studio should be capable of
EDM and trance that stands beside excellent human-made tracks on groove, sound
design, arrangement, tension, release, and replay value. That is a target, not a
current claim. It is earned only through musician-led reference sessions, blind
listening where practical, and repeated evidence across seeds and systems.

### Flow State

Flow State is the easiest way into Pattern Studio: start a mathematically
structured electronic piece, let it develop, and choose how much to take part.
It is a mode of the same event graph and arrangement engine, not a separate
player or a folder of prerecorded loops.

It has three progressive surfaces:

- **Listen:** one action starts a complete, indefinitely developing session.
  Controls fade away so the mathematical stage remains unobstructed. Any key or
  pointer movement brings them back.
- **Nudge:** five legible controls, energy, tension, brightness, density, and
  strangeness, shape what happens next. Changes enter on a musical boundary so
  participation feels intentional rather than disruptive.
- **Build:** the full tracker, pattern, grid, piano-roll, scene, and mixer views
  open on the piece that is already playing. Nothing is thrown away when a
  listener becomes an author.

The arranger must make songs, not loop soup. A deterministic macro-form moves
through establishment, build, break, release, recovery, and either an outro or
a renewed arc. Style profiles for trance, techno, ambient, chiptune, and later
electronic forms define harmonic language, sound roles, transition grammar,
energy range, and typical phrase lengths. Eight, sixteen, and thirty-two bar
memory lets a motif return with meaningful change. Curated mathematical
operators provide variation inside that grammar, while novelty limits prevent
random jump cuts, constant maximal energy, and endless accumulation.

A snapshot captures the seed, style profile, creation document, arrangement
history, current scene, and every accepted nudge. The same snapshot must reopen
at the same musical state in the app, CLI, or MCP face, then remain available
for replay, editing, remix, or export. MCP operations stay bounded and explicit:
start, inspect, nudge, snapshot, stop. No participant receives a hidden edit or
an unrestricted execution path.

Flow State earns release only when long unattended sessions retain shape and
breathing room, short nudge sessions remain coherent, and saved sessions replay
without event drift. Every curated style and adversarial seed set must avoid
silence, clipping, stuck notes, harsh accumulation, and monotonous pacing. The
final judgment still belongs to musician-led listening, including whether the
result is worth leaving on and whether a small intervention feels musically
consequential.

### Flagship template: Prime Contact

Pattern Studio should open with one finished example, not an empty sequencer.
**Prime Contact** is a trance track whose musical logic is also a first-contact
signal:

- a clear four-on-the-floor pulse establishes shared time before the piece asks
  the listener to decode anything;
- prime-count phrases such as 2, 3, 5, 7, 11, and 13 shape call and response,
  accents, phrase lengths, and the visual transmission;
- simple frequency ratios establish consonance, then phase and polyrhythm add
  tension before the drop resolves them;
- every counted event appears in the tracker and as geometry, so a listener can
  hear, see, inspect, and mutate the same pattern;
- the arrangement still has to work as excellent trance if nobody notices the
  mathematics. The pattern is structural depth, not a substitute for the song.

The aspiration is shared legibility, not a claim of universal taste. Counting,
ratio, recurrence, and symmetry offer a plausible meeting place for digital
minds, humans, and unfamiliar intelligent beings. Listening and playtests decide
whether the invitation is actually felt.

Prime Contact begins a small built-in repertoire rather than standing alone.
Each included piece needs a distinct electronic style, a real mathematical
structure that can be inspected in the event views, and a complete arrangement
that holds up without explanation. The repertoire is source-shipped and
programmatic, so it works offline, varies from explicit seeds, and remains
editable rather than becoming a folder of opaque recordings.

## One creation document

Manual text, tracker edits, templates, and MCP calls must produce the same
versioned document. The first pattern form should be intentionally small:

```json
{
  "version": 1,
  "seed": 42,
  "tempo": 136,
  "key": "A",
  "scale": "minor",
  "tracks": [
    {
      "id": "kick",
      "role": "kick",
      "pattern": "x...x...x...x...",
      "instrument": "deep-kick",
      "level": 0.8
    }
  ],
  "arrangement": [
    { "bars": 8, "scene": "intro", "energy": 0.25 },
    { "bars": 16, "scene": "drop", "energy": 0.85 }
  ]
}
```

The actual schema lives in core and carries strict bounds for tempo, tracks,
events, duration, polyphony, gain, and evaluation work. MCP should expose a
small composable set of operations: list examples, compose, mutate, preview,
render, and export. It accepts data, not executable code. Every operation takes
an explicit seed, reports the resulting document, and remains reproducible.

The native `.num` document is authoritative. WAV is the simple render baseline,
FLAC is the lossless listening and archive export, and MP3 is the compact sharing
export. MIDI is the broad performance exchange. MusicXML is useful for pitched
material that maps honestly to staff notation, but it should not pretend that
filter automation, timbre, or every percussion gesture is a score. Those stay
in `.num` and the tracker view.

All three faces call the same core composer and offline renderer:

- the app offers create, preview, save, reopen, and export without leaving the
  Studio;
- the CLI accepts a template or `.num` document, an explicit seed, and an output
  path for deterministic WAV, FLAC, MP3, MIDI, or appropriate MusicXML;
- MCP exposes the same bounded compose, mutate, preview, and render operations,
  returning the document and an artifact or resource through the host's agreed
  storage path. It never accepts an arbitrary filesystem write outside that
  capability.

Format parity means the same document and seed produce the same musical events
everywhere. Encoders may differ in representation, but decoded duration,
channels, sample rate, event timing, and declared loudness remain within tested
tolerances. Every lossy or notational export names what it cannot preserve.

## Musical quality gate

"It makes music" is not the bar. Before Pattern Studio earns its milestone:

- representative sessions render deterministically with no clipping, stuck
  notes, discontinuities, or unbounded voices;
- style templates pass musician listening sessions against declared reference
  qualities such as groove, phrasing, bass and kick separation, harmonic
  coherence, tension, release, and transition quality;
- each style has a curated seed set broad enough to catch empty, harsh, muddy,
  or monotonous output, with failures retained as regression cases;
- loudness, peak headroom, spectral balance, phrase boundaries, and render cost
  have automated checks, while taste remains a human judgment;
- co-creation records who changed what, supports undo, and never hides a
  mutation behind a claim of collaboration. Every participant can inspect,
  edit, fork, export, or leave the session.
- Flow State passes an unattended long-session review and an interactive nudge
  review for every curated style. Its arrangement must breathe, remember, and
  resolve without degrading into loop repetition or permanent peak energy.
- Prime Contact passes both sides of its brief: blind listeners rate it as a
  compelling trance track, and informed listeners can recover the declared
  prime structure from the event views without a prose explanation.
- WAV, FLAC, and MP3 exports decode successfully in independent readers, and the
  app, CLI, and MCP produce event-identical renders from the same `.num` document
  and seed.

## A few things you could make in one sitting

- **A blooming sunflower:** one polar line using the golden angle, seeds spiral out and plink in an even rhythm; detune the angle and watch and hear it fall apart.
- **A techno loop you can see:** a euclidean bass pattern drives a Lissajous figure that pulses on the beat, tune the frequency ratio and the figure locks as the chord resolves.
- **Your name, drawn by circles:** feed a drawn path to the Fourier operator and a chain of epicycles redraws it while playing its own spectrum.
- **The Riemann zeta function:** one expression, domain-colored, its zeros lighting up along the critical line, humming.

The target demonstrated by these examples is that familiar rooms should become
expressible in a few lines of the same language. That compactness must be
proven by the future pattern implementation, not assumed from the design.

## Sharing and safety

- **Native sharing:** a creation is text plus deterministic parameters, exported as a `.num` file / `numinous://` link that reopens it exactly in the app, a signed postcard, and a share bundle. Save, reopen, gallery, and fork all ship on both faces; the animated clip export is the piece of this promise still to land (see `ARCHITECTURE.md`, `ROADMAP.md`).
- **Sandboxing (important):** community Studio code is untrusted and must run sandboxed, no filesystem, no network, resource/time limits, GPU work through the safe pipeline only. This is a hard requirement for the mod SDK and a `QUALITY.md` concern (fault injection and fuzzing of untrusted patterns).

## Roadmap position

- **0.3 Tactile Alpha:** Formula Jam gains curated Random, phrase-aligned Auto,
  and the dismissible playable help overlay.
- **0.5 Sensory Alpha:** the shared semantic event graph drives audio and the
  first mathematical visualizers. Flow State adds the deterministic macro-form
  arranger and Listen and Nudge surfaces, with mixer, accessibility,
  performance, and listening evidence.
- **0.7 Creator Alpha:** Pattern Studio, the versioned `.num` schema, equivalent
  tracker, grid, text, and piano-roll views, save and reopen, MCP creation, MIDI
  and appropriate MusicXML export, WAV, FLAC, and MP3 rendering, local gallery,
  Flow State snapshots, and fork/remix form one loop across the app, CLI, and
  MCP.
- **1.x:** first-party room authoring moves onto the same safe Studio substrate
  where it is a good fit.
- **2.0:** the Studio becomes the bounded community creator platform described
  in `EXTENSIBILITY.md`.

## Open questions
1. Bespoke DSL vs. embedding an existing scripting host (Rhai/Lua) with a pattern layer on top: ANSWERED (July 2026, see `EXTENSIBILITY.md`): bespoke, grown from the existing expression engine. The Studio language itself is the sandbox: total, budgeted, hermetic, deterministic, pure Rust, in core. No scripting engine enters the trusted core.
2. How much raw WGSL to expose at Level 3, and how to sandbox it safely for community sharing: ANSWERED for now (see `EXTENSIBILITY.md`): first-party and locally-authored only; untrusted GPU work goes through the safe pipeline exclusively.
3. Live-eval performance: keeping sub-second feedback while an expression drives both a heavy visual and real-time audio.
4. Which familiar pattern ideas justify independent implementation, and which
   would make the language less clear than the direct-manipulation surface.
   No Strudel code is used. Numinous implements its language independently.
