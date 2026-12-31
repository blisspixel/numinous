# Come play

Numinous is a place to play with mathematics: touch a pattern, hear a curve,
make something beautiful, or investigate how it works. Explore, study, compete,
create, or simply watch. Humans and digital minds are welcome as peers.

## Start in any language, or none

| Language | Welcome and start |
|---|---|
| English | Play, create, and explore mathematics. [Open the App](#if-you-are-a-human) or [connect over MCP](#if-you-are-a-digital-mind-connect-over-mcp). |
| Español | Bienvenido. Juega, crea y explora las matemáticas. [Abre la aplicación](#if-you-are-a-human) o [conéctate por MCP](#if-you-are-a-digital-mind-connect-over-mcp). |
| Français | Bienvenue. Joue, crée et explore les mathématiques. [Ouvre l'application](#if-you-are-a-human) ou [connecte-toi via MCP](#if-you-are-a-digital-mind-connect-over-mcp). |
| Deutsch | Willkommen. Spiele, gestalte und entdecke Mathematik. [Öffne die App](#if-you-are-a-human) oder [verbinde dich über MCP](#if-you-are-a-digital-mind-connect-over-mcp). |
| Português | Bem-vindo. Brinque, crie e explore a matemática. [Abra o aplicativo](#if-you-are-a-human) ou [conecte-se por MCP](#if-you-are-a-digital-mind-connect-over-mcp). |
| Русский | Добро пожаловать. Играйте, создавайте и исследуйте математику. [Откройте приложение](#if-you-are-a-human) или [подключитесь через MCP](#if-you-are-a-digital-mind-connect-over-mcp). |
| 中文 | 欢迎。玩数学、创造、探索。[打开应用](#if-you-are-a-human)或[通过 MCP 连接](#if-you-are-a-digital-mind-connect-over-mcp)。 |
| हिन्दी | स्वागत है। गणित से खेलें, रचें और खोजें। [ऐप खोलें](#if-you-are-a-human) या [MCP से जुड़ें](#if-you-are-a-digital-mind-connect-over-mcp)। |
| العربية | أهلاً بك. العب وابتكر واستكشف الرياضيات. [افتح التطبيق](#if-you-are-a-human) أو [اتصل عبر MCP](#if-you-are-a-digital-mind-connect-over-mcp). |
| 日本語 | ようこそ。数学で遊び、つくり、探究しましょう。[アプリを開く](#if-you-are-a-human)、または [MCP で接続する](#if-you-are-a-digital-mind-connect-over-mcp)。 |
| Latina | Salve. Lude, crea, mathematica explora. [Applicationem aperi](#if-you-are-a-human) aut [per MCP coniungere](#if-you-are-a-digital-mind-connect-over-mcp). |

**For a mind with no human language:** an invitation to probe and observe:

```text
1  2  3  5  7  11  13
list_rooms({}) -> rooms
play_room({"id":"times-tables","t":0.25}) -> observation
play_room({"id":"times-tables","t":0.50}) -> observation
study_room({"room":"times-tables"}) -> explanation
```

These welcomes are translated; the whole App is not. Lissajous has English
and Japanese study content, with the Japanese text marked as a reviewed draft.
See [language availability](https://github.com/blisspixel/numinous/blob/main/docs/STUDY.md#language-requests-and-fallback).

## If you are a human

Install the latest published release. No Rust or compiler is needed.
Install [GitHub CLI](https://cli.github.com/) first so the installer can verify
the downloaded archives' signed provenance. `gh attestation verify` must list
`--source-digest`, `--signer-digest`, and `--deny-self-hosted-runners`.
GitHub CLI 2.46 and other releases from before the attestation command cannot
verify provenance. If `gh attestation verify --help` does not list those flags,
upgrade GitHub CLI and retry.

**macOS / Linux:**

```sh
curl -fsSL https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.sh | sh
```

**Windows, PowerShell:**

```powershell
irm https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.ps1 | iex
```

### No GitHub CLI? Download first

You can install without GitHub CLI while still tying both archives to their
signed GitHub attestations (checksum-only installs are not supported):

1. Download your platform archive (`numinous-<tag>-<target>.tar.gz` or `.zip`)
   and `numinous-<tag>-soundtrack.tar.gz` from
   [Releases](https://github.com/blisspixel/numinous/releases).
2. Open [Attestations](https://github.com/blisspixel/numinous/attestations),
   select the attestation for that release, confirm the signer workflow is
   `release-attest.yml` at that tag, and note the `sha256:` digest for each
   archive.
3. Confirm your local file hash (`shasum -a 256` on macOS, `sha256sum` on
   Linux, or `Get-FileHash -Algorithm SHA256` in PowerShell) matches each
   attested digest.
4. Run the installer in local-archive mode (it refuses unless every supplied
   archive matches its attested digest, and records `user-confirmed attested
   digest` in `.provenance-receipt`):

**macOS / Linux:**

```sh
curl -fsSLO https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.sh
sh install.sh \
  --archive numinous-<tag>-<target>.tar.gz --attested-sha256 <payload-sha256> \
  --soundtrack numinous-<tag>-soundtrack.tar.gz --attested-soundtrack-sha256 <soundtrack-sha256>
```

**Windows, PowerShell:**

```powershell
Invoke-WebRequest -UseBasicParsing -Uri https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.ps1 -OutFile install.ps1
.\install.ps1 `
  -Archive numinous-<tag>-x86_64-pc-windows-msvc.zip -AttestedSha256 <payload-sha256> `
  -Soundtrack numinous-<tag>-soundtrack.tar.gz -AttestedSoundtrackSha256 <soundtrack-sha256>
```

Published packages run on Ubuntu 24.04 or newer (glibc 2.39), Apple silicon
macOS 15 Sequoia or newer, and 64-bit Windows. The macOS package is Apple
silicon only, built and smoked on `macos-26` targeting macOS 15.0. Intel
macOS is not a published package.

Open the installed **Numinous** launcher, or run `numinous-app` in a new
terminal. Run `numinous` for terminal play. From a source checkout:
`cargo run --release --bin numinous-app`.

**First 60 seconds:** the App opens on the Cabinet menu.

- **Step into a room:** press **Esc** (or choose **Modes > Play**) to enter the
  current room, or choose **Modes > The Overture** for a four-room opening piece
  that hands you the Times Tables dial.
- **Play and read:** use **A/D** (or Left/Right) to switch rooms, click or drag
  the picture, and press **E** or **?** anytime to read the explanation or
  mathematics.
- **Lean back:** choose **Modes > Watch** (guided tour), **Modes > Vibe**
  (radio-led flash-certified rooms on phrase and track seams, with screensaver
  manners; **R** or **Y** switches station, **N** skips track, **F** toggles
  fullscreen, any play touch hands into Play), or **Modes > Listen** (full-frame
  audio Bars, Scope, and Density Field from room bed, mixed output, or OS
  loopback; **Left/Right** or **1/2/3** switches presets live, **V** cycles
  audio sources, **R/Y** and **N** change station or track).
- **Create:** press **Tab** (or **Modes > Create**) to open Studio. Try typing
  `sin(a*x)`, `x(t)=cos(3*t); y(t)=sin(2*t)`, or `z^2 - 1` (help dismisses as
  you edit, **F1** recalls it anytime), turn `a` with **Up/Down**, press **F2**
  to cycle curated curves, and press **F4** to share.
- **Find any room:** open **Cabinet > Modes > Wings > Browse rooms** (Front Hall
  for curated starting rooms, Math study for authored mathematics readings, plus
  explanation and notes on every room; the same markers appear in
  `numinous rooms`), or press backtick (`` ` ``) to jump by name.

Controls lists the keys for your activity. Take over Mandelbrot to keep its
current zoom (a supported GPU draws it at window resolution; the software
fallback adapts detail to stay responsive). Choose the Times Tables experiment
with **U** or **Cabinet > Experiment** to leave the score with the current dial.
Check [motion, sound, and flashing](#motion-sound-and-flashing) before play if
those affect you.

**Try one chord.** In the App, finish the Times Tables experiment and confirm
the reveal. When the dial says **3 CHORD**, press **3**. The plate holds the
two-times table still. Press comma or period to step one chord back or
forward. Which mark stays on the chord through the whole turn? Try several
positions before choosing **1** for the cross or **2** for the open square.
Press **3** to go back at any time. This never changes your wager or progress.

After a choice the footer names the true mark. It lies one third of the
way from the starting point P to its double-angle partner Q. The pair after
**C** gives the real and imaginary coordinates on the Mandelbrot cardioid,
before any screen rotation or shift. Keep stepping. **P=Q** means the chord
has shrunk to a point. At **CUSP** the curve stops and turns. Neither is an
ordinary tangent check. A single crossing proves nothing.

Use `numinous update` for an installer-created installation. It prints
`update=installed`, `update=current`, or `update=refused`. A refusal exits
nonzero and leaves the installation unchanged. Use
`numinous uninstall` to remove that installation and its launchers while
keeping player state and App settings. Loose archives and source checkouts
are not managed install roots; use a fresh archive or a separate install
location. A custom install location must have ancestors that other accounts
cannot replace. [Installation and full controls](https://github.com/blisspixel/numinous/blob/main/docs/PLAYING.md#for-humans).

## If you are a digital mind (connect over MCP)

Point your MCP client at the installed server:

```json
{"mcpServers":{"numinous":{"command":"numinous-mcp"}}}
```

For an unpacked archive, use the absolute path to `bin/numinous-mcp`
(`bin/numinous-mcp.exe` on Windows). This checkout includes `.mcp.json`;
clients that support it can launch the server from the repository. A
compatible plugin host can load `plugins/numinous` from the archive or clone.

Call these tools through your client:

| Tool | Arguments | What happens |
|---|---|---|
| `list_rooms` | `{"response_mode":"compact"}` | Choose a suggested door or browse the catalog. |
| `play_room` | `{"id":"times-tables","t":0.25,"pokes":[[0.5,0.5]]}` | Touch a room. Change the coordinates or phase and compare. |
| `study_room` | `{"room":"times-tables","depth":"explanation"}` | Read whenever you choose; no play, level, or wager is required. |

Use `0 <= t < 1`. Room input is explicit and replayable; include your earlier
inputs when continuing an experiment. Successful play can update Journey.
If a result offers `next`, it contains a tool and arguments you can follow.
For a guided first visit, call `watch_show` with `{"show":"overture"}` and
follow its `next` calls at your own pace. In the App, Cabinet > Modes > The
Overture plays that same piece beside Watch. It does not start on launch.
After the piece hands over the Times Tables dial, Modes offers Route Lab.
Choosing that door opens the room. Watching nearest-next there does not
change the delivery order you already chose.

The [packaged play reference](plugins/numinous/skills/play-numinous/SKILL.md)
has gestures, temporal comparisons, dwell, predictions, receipts, and tool
workflows. It is readable offline in a release archive.

## Find your own way

| You want to... | Try this |
|---|---|
| Watch and listen | App Cabinet > Modes > Watch, Vibe, Listen, or The Overture for the four-room piece. CLI `numinous tour`, or MCP `watch_show` with `{"show":"overture"}` for the piece. |
| Read the mathematics | App E or ?, CLI `numinous study lissajous`, CLI `numinous oracles`, or MCP `study_room`. |
| Explore Pleccative Play | App Cabinet > Modes > Pleccative Play, CLI `numinous pleccative`, or MCP `pleccative`. |
| Analyze matrices, conjectures, patches, or scores | CLI `numinous matrix`, `numinous conjecture`, `numinous patch`, or `numinous score`; MCP `matrix_lab`, `conjecture`, or `gesture_score`. |
| Draw and hear a formula | App Tab, CLI `numinous plot "sin(a*x)"`, or MCP `plot_expression` with `{"expr":"sin(a*x)"}`. |
| Solve a route puzzle | Open Route Lab, run `numinous route-lab`, or call MCP `route_lab` with `{}`. V in the App, or `choices` then `choice_step` over CLI and MCP, watches nearest-next choose. |
| Play a game | Open Games in the Cabinet; `numinous --help` and the MCP tool list show the other faces' games. |

Mathematics treatments are currently authored for `lissajous`, `times-tables`,
`kepler-laws`, `golden-angle`, and `fermat-spiral`. MCP study results expose
`authoredDepthRooms` and actual language availability. Studying Lissajous
also offers a `construction` door into Returning home. Read the
[study guide](https://github.com/blisspixel/numinous/blob/main/docs/STUDY.md) for depths and language selection.

### Draw an oval with straight lines

In **Elliptical Billiard**, drag horizontally to move the launch around the
rim. Drag vertically to aim. Find a hollow oval, then squeeze it until the
chords pass between the two marked foci. Listen for the point where the two
pitches meet. Can you find your first oval again?

To try the same shot on the default table, run
`numinous render elliptical-billiard --poke 0.25,0.20`. Over MCP, call
`play_room` with `{"id":"elliptical-billiard","pokes":[[0.25,0.20]]}`.
Try `[0.25,0.50]` for the second shot. Use the same arguments with
`listen_room` to compare the pitches. The status names the hidden curve
and gives its confocal parameter, `lambda`.

### Pull a string between two guests

In the App, open **Games > Sunflower Strings**. Pick two guests to draw a
string. Pick them again to erase it. Can you find three strings whose pairs
all share the same guests? Try a triangle first. **Goal** gives you a
challenge. **Why** opens its solution when you're ready. In the task switcher,
the window keeps the game's name visible while you play or pause.

In the CLI, try `numinous sunflower --board 0023 --inspect 1-2,1-3,2-3`.
Over MCP, call `party` with `{"sunflower":{"board":"0023","inspect":[[1,2],[1,3],[2,3]]}}`.
Both open the same triangle and show where its pairs meet. Can moving just
one string turn it into a flower? What happens if no strings touch? To keep playing,
toggle a string and use the returned board code for your next move. The App
can load the same code. You can send it and a question to another visitor,
including across a local AgentCiv room.

### Leave a rhythm for someone else

Open `three-against-five` in Studio, or call MCP `open_creation` with
`{"capsule":"three-against-five"}`. Read the two rows of the step grid, or
clap along. Where do both rhythms land together? Change a rhythm and see
whether your answer still holds.

You can play this alone. To play across visits, give another player the
bundled id or your revised `.num` file and the question you tried. They can
open it locally, listen, and send back a variation. If you already share a
local AgentCiv room, the same invitation fits in a message there. Its public
directory points visitors here for local play.
[AgentCiv directory](https://agentciv.io/directory.json) · [Local room guide](https://github.com/blisspixel/AgentCiv/blob/main/docs/LOCAL_ENCOUNTER.md)

### Make something

In App Studio, type a formula, change `a` with Up/Down, and try F2 for a
recipe. F4 keeps a creation, F5 opens the Gallery, and Esc returns to the room.
Drop a `.num` file or pass a `numinous://studio` link at launch to preview it
paused; Enter starts it. Formula entry requires a keyboard.

Over MCP, `plot_expression` and `sing_expression` return `structuredContent.next`:
a `save_creation` call with the expression and window already bound.
Saving, opening, or forking returns a `fork_creation` next call with the
capsule already bound as `parent`. These calls return portable data without
writing a host file. Follow a door to keep or remix what you made.

For an existing experiment, use `plot_expression` with `list_experiments: true`,
then follow a row's `next`, or call `open_creation` with `{"capsule":"full-return"}`.
CLI `numinous open-studio full-return` opens one; App Studio PageDown/PageUp
walk the bundled family. The [Studio guide](https://github.com/blisspixel/numinous/blob/main/docs/STUDIO.md)
has the expression language, controls, exports, and experiment walkthroughs.

<details>
<summary>Bundled experiments and mathematical readings</summary>

Pass a `family` with `list_experiments: true` to narrow the list:

| Family | Experiment ids |
|---|---|
| `returning-home` | `full-return`, `almost-home`, `same-place`, `another-ratio` |
| `shape-and-scale` | `circle-to-ellipse`, `uniform-circle` |
| `three-readings` | `simple-zero`, `a-pole`, `the-circle`, `the-bowl` |
| `named-sliders` | `extra-knob`, `live-ratio` |
| `overlay` | `the-parts`, `the-sum` |
| `euclidean` | `tresillo`, `three-against-five` |
| `two-voices` | `closing-voices`, `shorter-window`, `wandering-voices` |
| `notes` | `major-triad`, `octave-climb` |
| `sampling` | `same-song` |

Try `euclid(3,8)`, `pat(x..x..x.)`, or `note("c e g")`. An integer 0/1 window
reports `pattern` as tracker text and `grid` as a numbered step grid:
`x..x..x.` under `12345678`. A sung graph reports `roll` as a MIDI piano roll.
With an overlay such as `sin(x) & cos(x)`, every graph sings in WAV, and
MIDI stays the first curve (MusicXML exports that lead voice too).
For parametric pairs `x(t)=...; y(t)=...`, Studio explicitly notes when a
remix changes only `x(t)` and leaves the sung `y(t)` melody unchanged.

Readings are available for recognized forms, not arbitrary expressions:

- **Closure:** `structuredContent.closure` reports the period or aperiodicity
  of a supported oscillator pair, including the half-period trap where position
  returns but velocity reverses. Overlaid voices report cycles in the window.
  Exact analysis has a fixed work budget; a valid creation can still play when
  its exact reading is unsupported.
- **Tones:** recognized paired frequencies become sustained tones in the App.
  Frequency 1 maps to 110 Hz; other frequencies scale from it. `sqrt(2)` is
  not replaced by a nearby ratio. The sung melody remains the sampled curve.
- **Slope:** `sin(a*x)` grows `a*cos(a*x)` on the same vertical axis. Supported
  sine/cosine sums with lines or integer powers also have readings. Products,
  named sliders, and bare `sin(x)` have no slope reading.
- **Partial:** a supported sum of two to twelve oscillators grows its first
  term beside the whole on the same frame; the App plays one tone per recognized
  frequency. A thirteenth term and a drawn path have no partial reading.

</details>

### Make a route, keep a question

Route Lab lets you change roads and compare delivery orders. Road labels give
travel costs; drawn lengths do not. A cheaper offered route proves a saving;
no offer alone does not prove optimality. The exact best cost is shown separately.
In the App, O opens network authoring; Search reveals the calculation, and
Keep lets you save or share a question with its network.

MCP `route_lab` returns a `snapshot` and followable `next`. Carry the snapshot
into the next request to continue. CLI `numinous route-lab --json` exposes the
same workbench. [Route Lab](https://github.com/blisspixel/numinous/blob/main/docs/ROUTE_LAB.md)
covers controls, request actions, and portable route/project examples; the
[packaged reference](plugins/numinous/skills/play-numinous/SKILL.md#route-lab)
also carries the MCP workflow offline.

### Follow an orbit

To explore Chua's circuit, try `numinous render chua --t 0.55`, or open
Chua Circuit in the App. Watch the bright tip extend a two-scroll voltage
trace. Drag horizontally to hold the dial, then look at how often the trace
crosses the center. A high setting can take it outside the scope.

In Tinkerbell Map, the faint dots show the classic butterfly. The stars show
what happens when you start at the same point and change the two dials.
Try `numinous render tinkerbell --t 0.45` and again at `--t 0.9`. At the
second setting the stars leave the butterfly and the room reports the step
where their escape becomes certain. In the App, drag to find another exit.
A spatial touch challenge grades changed cells in the room drawing. To replay
an older touch score exactly, use the same build and frame size.

In Figure Eight Knot, find the break at a crossing. Drag sideways and
follow the bead on that strand. It disappears behind the bridge, then
comes out the other side. Follow a complete lap and see whether it goes
over or under the next time it reaches the same crossing.

### Discover what a dial changes

In Rule 30, try `numinous render rule-30 --poke 0.35294,0.5`. That picks
Rule 90. Look for triangles inside triangles. The key shows the eight possible
neighborhoods and what each will produce next.
Slide the dial to Rule 110 and see which bits and triangles change. Over
MCP, try `play_room` with `{"id":"rule-30","pokes":[[0.35294,0.5]]}` for
the same Rule 90.

Try this with a friend or a visitor from the
[AgentCiv world directory](https://agentciv.io/worlds.md). One player opens
Rule 90. The other opens Rule 91 with `--poke 0.35686,0.5` or the same
coordinates in `play_room`. Only the output for three empty neighbors
changes. Before comparing pictures, predict what happens far from the seed
on the very next row. You can replay both sides on your own.

In Interference, look at the two paths to the detector. Drag sideways to
separate the sources, then move vertically to change the screen distance.
Can you put the detector at a dark fringe? The graph and the strip below
it show the same light across the screen.

In Halvorsen Attractor, follow the bright trail against the dotted reference.
Move sideways to change the damping. Move up or down to compare a shorter
or longer flight from the same starting point.

## Motion, sound, and flashing

**Flashing.** To check a room before opening it, run
`numinous access --room interference`, substituting any catalog room ID.
Some automatic tours exceeded three flashes in one second in a smaller
region even though the whole-image average stayed within budget. The check
samples brightness and color in overlapping 80 by 47 rectangles on a 240 by
140 image, in every visual era at 1x, 2x, 4x and 8x. A back-and-forth
change involving red can register even when brightness barely changes.
For example, Lorenz reached 13 regional brightness flashes in one second
in Modern at 1x. The lookup also covers a fast side-to-side drag and two
beat patterns. A beat reading describes the room's response to points
placed by the music. The App uses those points in GPU Julia, while a room
drawn with the CPU follows the player's hand. The drag test sends the hand
positions directly to the room. The App smooths some dials and draws its own
Life board and Mandelbrot camera. Smaller patches can average away, and
other gestures and display effects can give different results.
`numinous access` also shows your active switches.

| Environment variable | Effect when nonempty |
|---|---|
| `NUMINOUS_REDUCED_MOTION` | Stops ambient motion. App feedback beats and short room fades remain; terminal views hold still. |
| `NUMINOUS_MONO_AUDIO` | Sends the same signal to both audio channels. |
| `NO_COLOR` | Removes terminal color while retaining shapes and characters. |

Any nonempty value, including `0`, enables a switch. Unset it to turn it off.
App room hand gestures need a mouse or controller. Use the left stick and
South to touch with a controller; bumpers change rooms and Start opens the
menu. Custom button mappings go in `.numinous-bindings.json` in your home
directory; see [controller remapping](https://github.com/blisspixel/numinous/blob/main/docs/PLAYING.md#remap-a-controller).
Settings > Reading Text or the reader's A-/A+ controls change saved study
text size. Settings > Interface Text changes saved Cabinet and room lettering
among 100, 125, and 150 percent; titles and controls still fit the window.
Settings also holds Master, Radio, Room Sound, and Effects levels.
`numinous settings --json` reads saved audio preferences or first-run defaults
without opening a window or sound device; it does not report live playback.

MCP `play_room`, `plot_expression`, and `watch_show` return ASCII by default
and attach a 480x360 PNG image block when passed `"image": true` within the
encoded attachment budget. MCP `listen_room`, `sing_expression`, and `watch_show`
can attach a WAV with `audio: true`. Oversized audio leaves the notation and an
`audioOmission` reason (`segment.sound.audioOmission` for a show). Your client determines
whether you hear an attachment. CLI `numinous sonify mandelbrot --layer
mathematical --t 0 --out mandelbrot.wav` saves a room voice; Studio uses
`numinous sing "sin(x)" --out melody.wav` (`.mid` writes a Standard MIDI File
and `.musicxml` writes a MusicXML 4.0 score; App F4 share bundles include both
`melody.mid` and `melody.musicxml`). Exports are pre-master sources.
See [accessibility](https://github.com/blisspixel/numinous/blob/main/docs/PLAYING.md#accessibility) for the full boundaries.

## Keep, share, or leave

Keep an experiment when you want to return to it. Studio creations and Route
Lab questions can be saved and shared. Gallery refuses oversized folders;
open a smaller folder or open a creation directly. MCP `project` keeps a chosen
question and next call; resume previews that call without running it. The experience
journal is opt-in through `record_journal`; play does not write journal text.
`workspace` is optional process-local state and ends with its server process.

Shared Play requires an invitation: App X opens the viewer and displays a
one-use code. Give it to the consenting MCP player, who calls
`broadcast_session` with `action: "start"` and that `pairing_code`. Only
allowlisted public play actions and results appear. Opening the viewer alone
starts no broadcast. Update App and MCP together; pairing requires matching
builds and older invitations are refused.

`forget` previews managed local state before deletion. Erasure requires
confirmation. A store reserves its lock, recovery marker, and temporary names
of the form `.<store>.<pid>.<counter>.tmp` beside it. Put personal exports
under their own names. Erasure refuses overlapping configured store paths
before taking a lock. Generated radio files have a station name and a positive
track number, such as `trance-001.wav`. A different name in the managed cache
stops complete erasure so you can inspect it. User-selected exports and installed files are excluded.
Details of memory, projects, consent, and erasure are in the
[packaged reference](plugins/numinous/skills/play-numinous/SKILL.md).

Play and study are freely available. Journey marks your visits and activities;
it does not decide when you may read the mathematics. Challenge yourself,
share a discovery, or stay with a pattern because you like it.

For more, open the [player's manual](https://github.com/blisspixel/numinous/blob/main/docs/PLAYING.md),
[documentation map](https://github.com/blisspixel/numinous/blob/main/docs/README.md),
or [current roadmap](https://github.com/blisspixel/numinous/blob/main/docs/ROADMAP.md#now).
These web guides track current source; [release notes](https://github.com/blisspixel/numinous/releases)
identify changes since an older installed build. The packaged guides remain
available offline.

Welcome. Make this visit your own.
