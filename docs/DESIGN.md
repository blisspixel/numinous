# Design

How Numinous feels, moment to moment, and the rules that keep it feeling that way.

**Status (reviewed 2026-10-03).** This is the experience specification, not a
claim that every element below ships in the current alpha. Built: the native
app, CLI, MCP face, catalog, Show, deterministic room voices, four Visual Eras,
Studio expression surface, PNG postcards, short APNG loops, exact file and link
reopening through App arguments and drops, the local Gallery, the doorway
rules in **Voice** below, and the chrome rules in **Interface rules** below.
Room changes fade through the stage; drag dials and Studio knobs use
critically damped springs. Sound shares articulation, reverb, limiting,
persisted source levels, and room-change washes. Designed: longer video
export, operating-system URL registration, the community creator platform,
the complete audio architecture, and Listen, the music display below.
The window stays dark. A light chrome table is checked for contrast and is
not a theme the App offers.
`ROADMAP.md` is the status authority.

## The design pillars (and how to obey them)

### 1. Awe before instruction
The room opens on something worth touching, without requiring a lesson first.
Explanation is available whenever the visitor wants it, including before a
first touch. It is a choice, never a reward for a wager or a level. A room
should invite curiosity through its first few seconds of play; whether it
actually creates awe is something to learn from its visitors.

### 2. Everything is an instrument
The instrument should make meaningful visual relationships available through
sound as well. Mathematical ratios and timing can be encoded exactly;
consonance, tension, and pleasantness depend on the listener and the mapping.
Sound must not claim that a pleasant interval proves a proposition. Keep mute,
structured sound facts, and visual alternatives available. `SOUND.md` owns the
sonification design; `RESEARCH.md` records the evidence and its cultural limits.

### 3. Toy → puzzle → revelation (the three layers)
Every room should support three layers. You can enter or leave any available
layer directly; they are not a required sequence.

- **Layer 1, TOY (mandatory).** Pure sandbox. Grab things, turn dials, no goal, no fail state, no words. Just cause and effect that's fun to poke. This layer alone must justify the room.
- **Layer 2, PUZZLE (optional).** A small, self-contained challenge: "make the
  shape close on itself," "find the rule that draws a triangle," "tune it to a
  perfect fifth." A concrete goal and visible feedback invite investigation.
  Never mandatory, never blocking.
- **Layer 3, UNDERSTANDING (optional).** Start with a short explanation, then
  make notes, derivations, assumptions, and primary references directly
  available where authored. A brief connection can change how someone sees a
  room; a serious mathematical treatment should let them examine why. Neither
  requires completing the puzzle. [Study](STUDY.md) owns the content depths,
  current coverage, and access contract.

The App's seven staged experiments follow this separation. Free play is the
default. **U** or the Cabinet's **EXPERIMENT** entry chooses the prediction or
observation path; **Enter** advances a connection only when it is earned.
Leaving that path retains its calls and earned progress for the current visit.
**E** or the controller's Inspect action opens study independently.

Patterns and relationships are themselves material for play: align rhythms,
break a symmetry, preserve an invariant, or find a counterexample. A challenge
should arise from changing a real mathematical object and noticing its response.
Seeing, hearing, and inspecting that response are complementary ways in. The
[research-derived game sketches](MATHEMATICAL_PLAY.md#patterns-and-relationships-are-the-play)
make this direction concrete while preserving free exploration and useful work.

### 4. Emergence is the star
Prefer rooms where a **stupidly simple rule** produces **stunning complexity**, and make the simplicity *legible*, the visitor must be able to see/feel how little input created how much output. That gap is the product. Show the rule plainly (a single slider, a single equation-free statement) so the output feels impossible. **Voice**, below, holds the doorway to that statement.

### 5. Beautiful by default
- Every frame is screenshot-worthy. If you pause at a random moment and it isn't gorgeous, fix it.
- Motion is always smooth (target 60fps; 120 where the display allows). Beauty lives in the animation, not just the still.
- Restraint over spectacle. Negative space. One idea per screen.

### 6. Made to be shared
Every session can leave the app. One-tap **Share** captures a still or a short loop (PNG and APNG are built; longer video is designed) or a `numinous://` link / `.num` file that reopens *your exact configuration* in the installed app (native, no browser). Watermark is a single tasteful glyph. The dream: a Numinous clip goes viral on its own aesthetic merits, math smuggled inside.

## The aesthetic direction

**One sentence:** Ryoji Ikeda's restraint × Teenage Engineering's playfulness × 3Blue1Brown's clarity, on a near-black stage.

**The law under every frame: meaning lives in shape and lightness; hue is a
second voice.** A room says what is true with where marks are and how bright
they are. Color may repeat that meaning, sharpen it, or make it beautiful, but
it never carries meaning alone. The reason is built, not hypothetical: the
Phosphor Era maps every pixel to green luminance, so anything a room says only
in hue is erased for every player who chooses that Era, not only for players
with fewer color distinctions. `VISUALS.md` owns the mark vocabulary that
carries this law into pixels.

- **Canvas:** deep near-black (`#0a0b0f`-ish), never pure black. The math glows *on* the dark.
- **Color:** each room owns **one** signature accent that glows; supporting values stay monochrome. Color encodes real state (pitch, phase, iteration count), never decoration, and always as the second voice beside shape or lightness. A shared palette across rooms keeps the whole product coherent. The palette is validated for contrast and color-vision deficiency as part of the 0.5 gate; the measured limits are in the roadmap's decisions section.
- **Type:** preserve the Cabinet's cartridge lettering and compact room HUD,
  with a separate case-preserving reading surface for longer prose and
  mathematical notation. Numbers and variables must retain their exact
  spelling. [Visuals](VISUALS.md) owns the App reader's bundled fonts,
  wrapping, scrolling, and linear-equation limits.
- **Line & glow:** additive blending, subtle bloom, anti-aliased everything. Think "lit from within," not "flat UI." Phosphor persistence (motion writes light) and a live instrument readout are part of the target look; the luminous sample lattice in `SYNESTHESIA.md` stays an Era-level candidate until a blind beauty review.
- **UI:** near-invisible until needed. Controls fade in on hover/approach and recede while you watch. The math is the interface.
- **Motion:** eased, physical, continuous. Nothing snaps. Dials glide on critically damped springs, so they settle without overshooting to a value the player never chose. Room changes dip through the stage, a short fade to the near-black stage and back with the sound washing under it, never a hard cut. Reduced motion holds each room at its best still phase, keeps touch answering, and never shakes the screen.

## Visual Eras: the look *progresses* (retro → modern)

The minimalist glow above is Numinous's **native** look, but it is not the *only* look. Numinous carries a set of **Visual Eras**, skins that re-render every room (and, as designed, re-voice its audio) in a different graphics epoch. This does three jobs at once: it gives the app **variety** so it never feels same-y across a large catalog; it delivers pure **retro joy** (8-bit, CRT, chiptune, catnip for exactly our audience); and it quietly tells a story, *the history of computer graphics is the history of humans trying to make math visible*, from the phosphor terminal to the GPU. That lineage is the Wolfram/computational-universe thesis, felt.

**The eras (roughly chronological; vector scopes, from 1958, predate the 8-bit home raster):**

| Era | Look | Audio voice | Status |
| --- | --- | --- | --- |
| **Phosphor** | Green-phosphor terminal, character-cell rendering, cursor blink | Bleeps / modem tones | Look built; voice designed |
| **Vector / Oscilloscope** | Glowing wireframe lines on black, phosphor persistence, no fills | Pure analog sine/saw tones | Look built; voice designed |
| **8-bit** | Chunky pixels, a strict ~4-color palette, CRT scanlines + curvature + glow | Chiptune (square/triangle/noise) | Look built; voice designed |
| **16-bit** | Richer pixel palette, dithering, sprite-era polish | FM synth (Genesis/SNES flavor) | Designed |
| **Blueprint** | Graph-paper grid, drafting lines, annotations, ink-on-cyan | Soft mechanical pencil/pen | Designed |
| **Modern (native)** | The minimalist additive-glow system above | The tuned house synth | Look built; voice designed |

**Three ways they're used:**

1. **Skins (player choice).** Flip the whole app into any era at any time, including, as designed, the audio. "Numinous in 8-bit with chiptune" is its own delightful mode, and a *distinct set of shareable clips* from the same rooms.
2. **A history told as ceremony (the meta-thread).** Every era is free from the start; progression never gates one. The historical order is a story the eras tell, and **Constants** (see the Cabinet section), where they appear, celebrate that history rather than unlock it.
3. **Native era per room/wing (variety by default).** Some phenomena have an obvious home era, so the collection has built-in visual variety even before you touch a skin: *Game of Life* and *Cellular Automata* are gorgeous in **8-bit**; *Lissajous* and *Fourier* belong on the **oscilloscope**; *Straightedge & Compass* wants **Blueprint**; *Mandelbrot* sings in **modern glow**. Each room ships with a "native" era and inherits the rest for free.

**The target rule that keeps this coherent:** rooms describe face-neutral math,
accent color, motif, and sound intent in the core. Faces render that shared
meaning into their own medium. The current app and CLI implement four Visual
Eras above the shared room contract; the fuller theme-relative render and voice
system remains design work. See `ARCHITECTURE.md`.

> Design guardrail: an era is a *lens on the same beauty*, never an excuse for an ugly frame. Every era gets the same beauty-QA bar. Retro means lovingly-crafted CRT, not lazy pixels.

## The audio direction

Sound is a first-class citizen with its own art direction, not an afterthought.

- **Musical, not sonified-raw.** Map math to **tuned** pitch (quantize to scales/just intonation) so exploration sounds like music, not a Geiger counter. The default scale should make "wrong" inputs sound *interesting*, not painful.
- **Consonance carries truth.** When numbers align (integer ratios, closed curves, resonance) it should sound *resolved*; when they don't, gently tense. The ear learns the math.
- **One coherent sonic palette** across rooms (a shared synth voice, reverb, master bus) so the whole app sounds like one instrument, the way it looks like one place.
- **Ambient by default, expressive on touch.** Left alone, a room breathes a calm generative drone. Touched, it becomes an instrument you're playing.
- **Always mutable.** A prominent, respectful mute. Beauty must survive silence (for the library, the office, the 2am room where someone's asleep).

## UX & interaction principles

- **Zero-friction entry.** No account, no tutorial wall, no settings gauntlet. Open, choose from the Cabinet's text menu, and you are playing in under 3 seconds.
- **Discovery over instruction.** Like *The Witness*: you learn what a control does by using it, not by reading a tooltip. Affordances are visual (a dial *looks* draggable).
- **Direct manipulation.** You touch the math itself (drag the point, bend the curve), not an abstract slider elsewhere, wherever possible.
- **No dead ends, no fail.** In toy mode you can't lose or break anything. A **reset** is always one tap and always graceful.
- **Reversible everything.** Undo/scrub where it makes sense. Encourage fearless poking.
- **Respect the flow.** Keep action hints and readouts quiet. Longer explanation
  opens only by request, holds room time and accepted input history, and returns
  to the room or Cabinet page that opened it.
- **Progressive depth.** Explain, Notes, and Mathematics are direct choices.
  State missing content plainly. Legacy notes are not a completed treatment,
  and reading creates no completion score. The surface stays clean for players
  who want only to explore.

## Interface rules

The frame around the math. Rooms and games stay playful. The chrome around
them is one quiet instrument: polished, short, and the same on every face.
Retro but modern is already literal. The Visual Eras tell the history of
graphics, and the frame does not invent a second look. `VISUALS.md` owns the
pixels. `INTERFACES.md` owns how each face behaves.

**Two kinds of color.** Room art is truecolor. It belongs to the mark ramp
and to that room's accent. Chrome does not borrow the accent. The Cabinet,
the reader, HUD lettering, banners, game boards, and CLI text use
`chrome::Role` in `crates/core/src/chrome.rs`. The window paints
`Appearance::Dark` only. `Appearance::Light` is the contrast check for a
theme the App does not offer: the App stays dark only. There is no
appearance setting.

| Job | Terminal | App, on the dark stage |
| --- | --- | --- |
| accent | cyan, SGR 36 | Identity `#4effff` for the mark. Selection is the same hue, calmer, for focused text |
| success | green, SGR 32, beside a word | Success |
| warning | yellow, SGR 33, beside a word | Warning |
| error | red, SGR 31, beside a word | Danger |
| info | blue, SGR 34, beside a word | Info |
| muted | dim, SGR 2 | TextMuted |

A 16-color terminal has one cyan, so identity, selection, and focus share
it. Surfaces have no 16-color form. Every chrome color sits beside a shape,
a letter, or a word. The magenta guard that rejects a new room accent also
rejects every chrome token, in both appearances. Magenta itself is retired
in `docs/decisions/0005-no-magenta.md`. Grandfathered room accents stay until
a shrink-only move can repaint them with the Sensory Lift.

**Voice.** The Voice section below holds for doorways and reveals. Chrome
copy is shorter still: one name per thing, warm, and exact. A refusal names
what was refused and leaves a nonzero status. Progression never counts a
thing that did not happen.

**Motion.** Causal and continuous. A room change dips through the stage, and
a Visual Era change rides that same dip. A journey star that is new climbs
once and then stays lit. On a terminal, `tour`, `watch`, and `play` take the
alternate screen only when stdout is a terminal and `TERM` is not `dumb`,
and each frame is one synchronized update. A pipe, a file, or `TERM=dumb`
gets one still postcard and the title, then the command exits, and it does
not light a star. Reduced motion,
`NO_COLOR`, and `TERM=dumb` stay as `INTERFACES.md` records them.

**Width.** 60 columns is a normal terminal width. Grouped help wraps to the
terminal, or to `COLUMNS` when stdout is not a terminal.

**No companion glyph.** γ stays a Constant in the lore. The Cabinet, the
journey screen, rooms, Watch, the Show, and MCP do not draw a character
beside the math. See `docs/decisions/0006-no-companion.md`.

**Left for the maintainer.** Player state still lives in the `~/.numinous-*`
files rather than the XDG directories. Moving those files is a migration of
its own, and it is outside these rules.

## Modes: Watch, Play, Create

The same room meets you in three postures. A player slides between them freely; each is a complete way to be here, and each targets a different person (and a different moment).

- **Watch (lean back, minimal interaction).** A room, or a playlist of rooms, runs itself as generative art with a soundtrack. Zero input required. This is the "put it on the big screen and just look" mode: a live math visualizer, a screensaver that is actually beautiful, a VJ backdrop, an ambient companion while you work. **This is the mode that opens the door.** A newcomer glances at a friend's screen, sees this, and says, with no irony at all, "wait, *math* is doing that?" It is also the primary sharing engine (every Watch session is a clip waiting to happen) and where the built-in radio (see `MUSIC.md`) does its best work.

- **Play (grab the dials).** The default posture and the three-layer model (Toy → puzzle → revelation). You touch the phenomenon directly and it responds in sight and sound. Described throughout this doc.

- **Create (make your own).** **The Studio**, below. For the person who stops consuming and starts building.

Design consequence: every room must be gorgeous and self-sustaining with **no** input (Watch), delightful *with* input (Play), and *expressible as a pattern* so it can live in the Studio (Create). Build all three affordances into the Room contract from the start (see `ARCHITECTURE.md`).

### Benchmark / "The Show" (the maxed-out Watch)

Watch mode has a headline form: a full-screen, self-directing, never-repeating audiovisual **performance** designed to be left running for hours. This is the "lava lamp for math lovers," the thing you put on the big screen at a party and lose track of time watching. It earns the name "Benchmark" in two senses, and we lean into both:

- **It is a show.** An internal auto-director (a VJ with taste) moves through rooms and transitions on its own: it settles into a phenomenon, finds its most beautiful configuration, slowly explores the parameter space, dives into a fractal, morphs a curve, lets a Game-of-Life colony bloom, then dissolves to the next, all beat-matched to the current radio station or the generative score (see `MUSIC.md`). Never the same twice (seeded, generative), never a hard cut, never a dull stretch. Pacing is engineered like a DJ set: builds, drops, breathers.
- **It is a benchmark.** In the demoscene spirit, it deliberately flexes the machine, layering the heaviest, most gorgeous GPU work the hardware can sustain, and it can display an optional, tasteful on-screen readout of what it is actually computing (iterations/sec, particle count, GPU headroom, current phenomenon, the live equation). That readout is both a genuine "look what your rig can do" flex and a subtle lore/insight surface. It auto-scales quality to hold the 60/120fps floor (see `VISUALS.md`), so it looks maximal on a beast and still smooth on a laptop.

Design requirements it imposes on everything else: every room must have an **auto-director profile** (what "beautiful, evolving, hands-off" means for it, what to sweep and how slowly), and must degrade quality gracefully under the benchmark's load balancer. It is also the single best sharing and marketing engine in the product, a Benchmark session is an endless supply of clips, and the readout makes those clips legibly *about math*.

### Vibe: radio and chill (Built)

Vibe is Watch with the music in front (`Cabinet > Modes > Vibe`). Put it on
while you work, read, or wind down, the way you would put on a radio. A station
plays its tracks through, and the screen answers the music with a slowly
changing gallery of rooms, a math screensaver that listens. Nothing asks
anything of you.

- **The music leads.** The radio's stations (`MUSIC.md`), and later a Flow
  State session, are the source. The core `VibeDirector` chooses each next room
  from the active track's parsed BPM and key (`vibe_track_profile`) against the
  per-room tempo and key features in `numinous-core`, while the live output mix
  paces phase smoothly inside `VIBE_MAX_TIME_SCALE` (`1.5x`).
- **Changes land on the music's seams.** `VibeSeamClock` changes rooms on
  eight-bar phrase seams or track boundaries, through the dark-stage dissolve,
  never mid-phrase.
- **Screensaver manners.** No reveals, doorway text, prompts, scores, or
  Journey progress. The track title surfaces briefly on start or track change
  and fades away completely. History is bounded so the session can run for
  hours without accumulating state.
- **Certified flash envelope.** `vibe_room_eligible` excludes near-static rooms
  and every room on `KNOWN_OVER_FLASH_BUDGET` or `KNOWN_OVER_FLASH_AREA`, and
  a core regression test measures a multi-room Vibe sequence with dark-stage
  dissolves across all three stations at 60 FPS on both whole-frame and
  regional flash screens. Reduced motion holds each room's certified still and
  changes only on track boundaries.
  [Scripted input and flashing](MATHEMATICS.md#scripted-input-and-flashing)
- **The hand is always welcome.** Any touch takes the current room immediately
  into Play without stopping the music; Esc returns to the Cabinet without
  stopping the music, and `R` / `]` switch stations or skip tracks inside Vibe.

### Listen: the music display (Built)

Listen is the Watch form you leave on because the picture is the music
(`Cabinet > Modes > Listen`). The reference is a Winamp visualization plugin:
one analysis of the sound (`numinous_core::spectrum`), and a preset that draws
the whole frame from it (`crates/core/src/listen.rs`). You switch presets
(`Left`/`Right`, `A`/`D`, or `1`/`2`/`3`) while the music keeps playing.
Numinous draws its own presets.

Vibe, above, stays a gallery of rooms that the radio paces. The meter that
already ships stays a meter. It sits under the audio badge, and on the mixed
output or a loopback capture it can quicken a room and plant a soft beat. In
Play and in the ordinary Watch, the room remains the picture. In Listen the
display is the picture.

- **What it hears.** The three sources the visualizer already has: the room
  bed, the mixed output, and an operating-system loopback when one is
  present (`V` cycles sources live without stopping playback). The radio is the
  ordinary source. Loopback is how the display can answer music that is playing
  outside Numinous.
- **What it draws.** Three original full-frame Numinous presets driven by the
  shared seven-band analysis: **Bars** (seven damped frequency columns with
  peak caps), **Scope** (harmonic waveform oscilloscope using live audio tap
  samples when present), and **Density Field** (two-dimensional band-driven
  interference field). A later shelf may offer catalog rooms as presets, with
  the mix driving parameters those rooms already understand. Listen does not
  load third-party visualization plugins.
- **Manners and flash envelope.** No reveals, prompts, scores, or Journey
  progress. A preset/source/track label surfaces briefly on change and fades
  away completely. Silence and mute settle smoothly into a calm finished frame.
  Reduced motion freezes oscillation phase and answers level with gentle
  brightness and density smoothing without strobing. Bounded slew rates keep
  every preset inside the certified whole-frame and regional flash envelopes,
  verified in core tests under an adversarial 10 Hz square-wave audio pulse in
  both full and reduced motion. `NO_COLOR` keeps meaning in shape. Any touch
  leaves into Play without stopping music; Esc returns to the Cabinet.
- **Where it sits.** `Cabinet > Modes > Listen`, beside Watch and Vibe. MCP
  `listen_room` stays the tool that hears a room. It is not this mode.

## The Studio (the creative canvas)

The creator tier, and the thing that makes Numinous a tool people *live in*, not just a gallery they visit. Think **an expressive graphing calculator**, crossed with an independently designed **mathematical live-coding environment**, crossed with a shader toy.

- **Live-code sight and sound at once.** You write terse **patterns** (see `MUSIC.md`, Engine A3) that drive geometry and audio from the *same* expression. Change a number, the visual and the music both shift, instantly, no recompile. The feedback loop is sub-second, which is what makes it feel like an instrument and not an IDE.
- **A ladder, not a cliff.** The surface is a friendly expression box ("type `sin(x)` and watch it sing") that a curious newcomer can enjoy in ten seconds. Underneath, it goes as deep as raw WGSL shaders and full pattern algebra for people who want it. Same tool, radically different ceilings.
- **Everything should become shareable and reproducible.** A current Studio
  graph or paired path can be saved as a bounded `.num` file and matching link,
  then reopened exactly through all three faces. The App opens a paused preview
  and can share a postcard and MIDI; Gallery and fork operations retain remix
  lineage. Longer video export and promotion into community rooms remain later
  creator milestones.
- **The point of it all:** this is where "math is fun, non-ironically, seriously" stops being a slogan and becomes something a person *did with their own hands*. Consuming beauty is good; making it is the conversion that sticks.

The current Studio foundation is the bounded expression engine used by the app,
CLI, and MCP face. Built-in rooms are native Rust implementations today. The
future pattern language may become an additional room-authoring surface after
its resource and compatibility contracts are proven. See **`STUDIO.md`**.

## The Cabinet (the shell / hub)

The connective tissue between rooms. Its front door is deliberately a dark,
opaque, cartridge-era text screen, not a modern dashboard or a wall of cards.

- Four large category choices open short Modes, Games, Settings, and Controls
  lists. **EXPLAIN** opens the current room's reader, and **EXPERIMENT** appears
  when that room offers a staged path. A deliberate Quit row is reachable from
  the front page. Compact windows show three adjacent choices at a time.
- A fixed arrow, single-letter shortcuts, a wide 7 by 7 cartridge face, and
  generous negative space preserve the directness of an NES or SNES command
  menu. Desktop type grows in whole pixel steps with the viewport, including
  descriptions and the command legend.
- Rooms remain grouped into **Wings** by theme (see `ROOMS.md`). The design
  named six: *Emergence, Waves & Sound, Infinity & Fractals, Number & Pattern,
  Shape & Space, Chance & Order.* The catalog files its rooms under 13 wings
  today, and the shape of that taxonomy awaits a ruling (the roadmap's next
  moves). Discovery of those places belongs inside play, not in a crowded
  front page.
- Gentle **meta-progression** keeps Constants as a light, optional thread,
  purely for the joy of the set and never as a gate.
- The **Watch** mode lets Numinous wander as generative art. A future live room
  gallery can be an in-world destination, but it must not replace the readable
  text front door.

## Voice

How Numinous speaks: the doorway (the one-line description a player can read
before any play, through `describe_room`, the arrival card, and the Cabinet),
the reveal, and the copy around them. The tone is the one `VISION.md` sets:
reverent about the mathematics, irreverent about ourselves, short, warm, and
confident. The doorway is a door, not a summary: it names the question and
what is strange about it, and leaves the answer for the room.

**Built: rules tests already enforce on every doorway**

- **Name the question and the strangeness, never the call.** A staged room's
  doorway may not print the answer it grades, and no doorway asserts another
  room's reveal (`no_doorway_sells_a_staged_rooms_answer`).
- **Never print a number the reveal repeats.** The door promises the
  explanation comes later and only if asked
  (`no_doorway_prints_a_number_its_own_reveal_repeats`).
- **Describe the mathematics; leave the verb to the face.** Colon-caps lever
  fragments such as `DRAG:` are banned, and each face writes its own Action line
  for the input it can actually receive (`no_blurb_carries_a_lever_note_fragment`).
- **A doorway that sends you to the dial has a dial that moves**
  (`a_doorway_that_names_a_phase_dial_has_one`).
- **Short doorways are counted, not quoted.** The catalog measures how many
  doorways fall under seventy characters
  (`the_short_doorway_count_is_measured_rather_than_quoted`).
- **A count agrees with its number.** Prose counts route through
  `numinous_core::counted`, and counts and versions in the docs are locked to
  live data (`ENGINEERING.md`).

**Designed: what the voice pass holds the catalog to next**

- **Equation-free at the door.** Pillar 4 asks for a single equation-free
  statement. A formula belongs to study and the Studio, where its variables
  keep their spelling; the uppercase arrival card cannot keep them.
- **No protocol words for a human.** A lever note such as "t turns the clock"
  names a variable the App never shows. Say what changes in the player's
  terms, or leave the verb to the face.
- **Strangeness before classification.** "A curve that looks the same at every
  scale" before "equiangular"; the name can come in study.
- **Exact and humble reveals.** Say "nobody can prove this" as readily as
  "look". A reveal may be cheeky; its mathematics is never rounded into a
  lie-to-children.
- **Fit the door.** The arrival card holds about three lines. A doorway that
  needs more is carrying two ideas.

Worked examples. Each "before" is the catalog text in alpha 31; each "after" is
a Designed rewrite, not yet in the catalog.

| Room | Before | After | The rule |
|---|---|---|---|
| Logarithmic Spiral | "Equiangular growth r = a e^{b theta}." | "A curve that grows without changing shape: zoom toward its center and it looks the same at every scale." | Equation-free; strangeness before classification |
| Golden Angle | "...at the golden angle they pack into a flawless sunflower, and a nudge shatters it. t detunes the angle." | "...at the golden angle they pack into a flawless sunflower, and a nudge shatters it." | No protocol word; the verb belongs to the face |
| Rule 110 | "Wolfram's Turing-complete elementary CA." | "One row of cells, one rule about each cell's two neighbors. Watch structures form, travel, and collide." | The question and the strangeness, not the answer |

A reveal held to the same bar. The Golden Angle reveal says "Sunflowers,
pinecones, and pineapples all use this exact angle, about 137.5 degrees." A
plant does not grow an exact irrational angle; phyllotaxis approximates it. The
honest line keeps the wonder: "Sunflowers, pinecones, and pineapples grow
close to this angle, about 137.5 degrees."

## The anti-patterns list (paste this above your monitor)

- No required equation before play.
- No silent interaction.
- No fail states in the toy.
- No ugly frame.
- No forced text.
- No compulsory lesson or test.
- No hard cut, no snap, no beep.
- Keep play beautiful and let the visitor choose the depth of explanation.
