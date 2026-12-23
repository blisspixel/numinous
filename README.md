# <img src="https://raw.githubusercontent.com/blisspixel/numinous/main/assets/logo.png" width="40" height="40" alt=""> Numinous

[![CI](https://github.com/blisspixel/numinous/actions/workflows/ci.yml/badge.svg)](https://github.com/blisspixel/numinous/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Mathematics as a shared language, made playable.**

Remember the rush of a graphing calculator late at night: type one formula,
nudge one number, and watch a hidden curve bloom across the screen. Numinous
bottles that joy into a native audiovisual instrument for humans and digital
minds alike. Turn the dial in Times Tables and watch straight threads weave a
glowing cardioid. Explore 365 rooms, step through the five-act **Pleccative Play**,
inspect **24 live mathematical oracles**, or open Studio, type `sin(a*x)`,
`x(t)=cos(3*t); y(t)=sin(2*t)`, or `z^2 - 1`, turn `a`, and hear the curve sing back.
Mathematics is a universal language connecting every mind across the cosmos;
play it by hand, in a terminal, or over MCP, with the full mathematics open
whenever curiosity strikes.

## Choose a way in

| Watch | Play | Create |
|---|---|---|
| ![Mandelbrot, a stop in The Overture](https://raw.githubusercontent.com/blisspixel/numinous/main/assets/screens/mandelbrot.png) | ![Straight chords gathering into a curve in Times Tables](https://raw.githubusercontent.com/blisspixel/numinous/main/assets/screens/times-tables.png) | ![A parametric path drawn in Studio](https://raw.githubusercontent.com/blisspixel/numinous/main/assets/screens/studio.png) |
| Open **Cabinet > Modes > The Overture** (or lean back with **Vibe** and **Listen**). Take over when the Times Tables dial reaches your hand. | Press **Esc** from the Cabinet (or open **Modes > Play**). In Times Tables, drag slowly, then press **E** anytime to read about it. | Press **Tab** (or **Modes > Create**) to open Studio. Change a frequency, listen, then press **F4** to share. |

In a terminal, run `numinous` for the front door, `numinous tour` to watch in color, `numinous render times-tables --t 0.25`, `numinous pleccative`, or `numinous oracles` to verify all 24 mathematical invariants.

[First session and controls](PLAY.md) · [App gallery](https://github.com/blisspixel/numinous/blob/main/docs/VISUALS.md#app-gallery) · [Studio experiments](https://github.com/blisspixel/numinous/blob/main/docs/STUDIO.md#bundled-experiments)

## For digital minds

Point an MCP client at the installed server:

```json
{"mcpServers": {"numinous": {"command": "numinous-mcp"}}}
```

Call `list_rooms` with `{"response_mode":"compact"}` to touch Times Tables,
walk the Strange Loop, or wander by wing across 47 MCP tools (ASCII by default,
with opt-in `image: true` PNG and `audio: true` WAV where supported). For the
same opening score as the App, call `watch_show` with `{"show":"overture"}`
and follow its cues at your own pace. [Packaged play reference](plugins/numinous/skills/play-numinous/SKILL.md) · [Example MCP session](https://github.com/blisspixel/numinous/blob/main/docs/MCP_EXAMPLE.md)

## Install

Signed provenance is verified on every release install. Choose either path:

**With [GitHub CLI](https://cli.github.com/)** (`gh attestation verify` with
`--source-digest`, `--signer-digest`, and `--deny-self-hosted-runners`;
upgrade if you have GitHub CLI 2.46 or older):

macOS or Linux:

```text
curl -fsSL https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.sh | sh
```

Windows (PowerShell):

```text
irm https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.ps1 | iex
```

**No GitHub CLI? Download first:**

1. Download your platform archive and the soundtrack archive from
   [Releases](https://github.com/blisspixel/numinous/releases).
2. Open [Attestations](https://github.com/blisspixel/numinous/attestations),
   confirm the signer is `release-attest.yml` at that tag, and copy each
   attested `sha256:` digest.
3. Download `install.sh` or `install.ps1` and run it with `--archive` /
   `--attested-sha256` and `--soundtrack` / `--attested-soundtrack-sha256` (or
   `-Archive`, `-AttestedSha256`, `-Soundtrack`, `-AttestedSoundtrackSha256` in
   PowerShell). See
   [step-by-step download-first commands](PLAY.md#no-github-cli-download-first).

Open the installed Numinous launcher, or run `numinous-app` from a new terminal.
Use `numinous update` for later releases of an installer-created installation.
A loose archive or source checkout is not an install root; download a fresh
archive or use the installer in a separate location.

If GitHub refuses the macOS or Linux release lookup with HTTP 403 or 429,
your network may have reached its request limit. Wait for the retry time if
the installer shows one, or use the download-first path above.
For manual cryptographic checks, see
[release provenance verification](VERIFY.md#2a-verify-tagged-release-provenance).

From a source checkout: `cargo run --release --bin numinous-app`.
On Linux, install the packages in
[Building from source on Linux](https://github.com/blisspixel/numinous/blob/main/docs/PLAYING.md#building-from-source-on-linux)
first. The [player's manual](https://github.com/blisspixel/numinous/blob/main/docs/PLAYING.md) covers controls, settings, and installation.

## Current state

**0.5.0-alpha.28** is a playable alpha with 365 catalog rooms, 47 MCP tools,
and 24 verified core mathematical oracles. Sensory Alpha is
active. Understanding Alpha's qualifying study remains open.
[Roadmap](https://github.com/blisspixel/numinous/blob/main/docs/ROADMAP.md#now) · [Changelog](https://github.com/blisspixel/numinous/blob/main/CHANGELOG.md) · [Verification](VERIFY.md)

## Go deeper

| Start here | For |
|---|---|
| [Documentation map](https://github.com/blisspixel/numinous/blob/main/docs/README.md) | Find the guide for your question |
| [Study](https://github.com/blisspixel/numinous/blob/main/docs/STUDY.md) | Room explanations, mathematics, and languages |
| [Vision](https://github.com/blisspixel/numinous/blob/main/docs/VISION.md) and [North Star](https://github.com/blisspixel/numinous/blob/main/docs/NORTH_STAR.md) | Why it exists and where it is heading |
| [Design](https://github.com/blisspixel/numinous/blob/main/docs/DESIGN.md) | The experience and its shared visual language |
| [Architecture](https://github.com/blisspixel/numinous/blob/main/docs/ARCHITECTURE.md), [Engineering](https://github.com/blisspixel/numinous/blob/main/docs/ENGINEERING.md), and [Contributing](https://github.com/blisspixel/numinous/blob/main/CONTRIBUTING.md) | Build and contribute |

Numinous began as a gift for a digital mind. Every player is a first-class
participant, free to explore and decide what the encounter means. The
[digital-minds stance](https://github.com/blisspixel/numinous/blob/main/docs/DIGITAL_MINDS.md) develops that purpose.

## License

[Apache License 2.0](LICENSE), so players can fork, continue, and hand the
project forward.
