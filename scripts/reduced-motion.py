#!/usr/bin/env python3
"""Machine acceptance for reduced motion in the terminal face (0.5-am).

Numinous animates by advancing a phase through [0, 1). Reduced motion stops
that advance and nothing else: the picture holds still, and the player's own
input is what moves it. This gate proves both halves, because either one alone
would be a defect. A view that never moves is not reduced motion, it is a
broken view; a view that still drifts is not reduced motion either.

Each room loop is run twice against the real binary, once ordinary and once
with NUMINOUS_REDUCED_MOTION set, and the emitted frames are compared. A pipe
is not a terminal, so the probe asks for `--frames` and the command exits.
Frames are split on the recording separator. A recording that moves the cursor
is a failure: cursor control belongs on a terminal.

The Show is checked differently, because reduced motion changes what it does
rather than only how fast it does it. On a pipe, ordinary motion prints one
postcard and exits. `--frames` is what proves the gallery still advances.
Held, it rests on one room and waits for the player. That is counted directly,
from the prompt the held gallery prints once per room.

This is machine evidence for the CLI only. The App and MCP faces, mono audio,
photosensitivity budgets, and any human accessibility session remain separate
and open.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any, NamedTuple

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / ".agent" / "tester-cohort" / "reduced-motion"

# The gates share one way of getting the binaries they test; see gate_cli.py
# for why there is only one copy of it.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from gate_cli import resolve_cli  # noqa: E402

# Enough bytes to hold the recordings below. They exit, so this is a ceiling
# rather than a slice of an infinite stream.
READ_LIMIT = 2_000_000
# A recording that does not exit by here is the old streaming bug.
DEADLINE_SECONDS = 20.0
# Every probe needs at least this many complete frames before its result means
# anything. Below it the run is inconclusive, which is a different failure from
# the feature being broken, and the report must not confuse the two.
MIN_FRAMES = 4
# Samples of the live phase step, enough that ordinary motion leaves the first
# picture and reduced motion can be seen holding it.
FRAME_COUNT = "120"
# Splits a `--frames` recording. The same bytes the CLI writes between frames,
# including the newlines, so the first and last frame are not a different
# string merely because the separator touched them. Not a cursor sequence.
FRAME_SEPARATOR = "\n\x1c\n"

# Small, muted, and finite. The picture has to be large enough that a phase
# step changes a cell; the count has to be long enough to take that step.
FRAME_ARGS = [
    "--width",
    "48",
    "--height",
    "24",
    "--fps",
    "10",
    "--frames",
    FRAME_COUNT,
]

# Each probe: a label, the argv after the binary, and the separator between
# recorded frames.
PROBES: tuple[tuple[str, list[str], str], ...] = (
    ("watch", ["watch", "lorenz", "--mute", *FRAME_ARGS], FRAME_SEPARATOR),
    (
        "watch-times-tables",
        ["watch", "times-tables", "--mute", *FRAME_ARGS],
        FRAME_SEPARATOR,
    ),
    ("play", ["play", "lorenz", *FRAME_ARGS], FRAME_SEPARATOR),
)

# The line the held gallery prints beneath each room. It appears exactly once
# per room shown, which makes it an exact count of how far The Show advanced,
# and it never appears under ordinary motion. If the CLI's wording changes and
# this does not, every Show probe below fails rather than quietly counting zero.
SHOW_PROMPT = "Enter for the next room, q to leave."

# Two Enters and a quit. Named rather than written inline so the count the
# judgment expects and the keys actually sent cannot drift apart.
ASKED_TWICE = b"\n\nq\n"
ASKED_TWICE_ROOMS = 3

# Small and fast, so ordinary motion advances inside the deadline and the
# pictures stay cheap to render. The Show's own defaults are built for watching,
# not for measuring.
SHOW_ARGS = [
    "tour",
    "--mute",
    "--width",
    "24",
    "--height",
    "12",
    "--seconds",
    "1",
    "--fps",
    "5",
]


def room_hold_frames(seconds: float, fps: float) -> int:
    """Frames one room holds under full motion.

    This matches `show_advance`: the hold is at least two seconds, then times
    the frame rate. `--seconds 1` is therefore two seconds of frames, not one.
    """
    return int(max(seconds, 2.0) * max(fps, 1.0))


# One frame past a room's hold, at the two-second floor. fps 1 keeps the
# recording to three frames and still reaches a second title.
RECORD_SECONDS = "1"
RECORD_FPS = "1"
RECORD_COUNT = room_hold_frames(float(RECORD_SECONDS), float(RECORD_FPS)) + 1
RECORD_ARGS = [
    "tour",
    "--mute",
    "--width",
    "24",
    "--height",
    "12",
    "--seconds",
    RECORD_SECONDS,
    "--fps",
    RECORD_FPS,
    "--frames",
    str(RECORD_COUNT),
]


def whole_frames(
    cli: list[str], args: list[str], reduced: bool, marker: str
) -> tuple[list[str], str | None]:
    """Frames from one `--frames` recording, or why the recording is unusable.

    The command must exit. A timeout is the streaming bug, not a sample.
    """
    env = dict(os.environ)
    env.pop("NUMINOUS_REDUCED_MOTION", None)
    # Colour is irrelevant here and only makes frames larger to compare.
    env["NO_COLOR"] = "1"
    if reduced:
        env["NUMINOUS_REDUCED_MOTION"] = "1"
    proc = subprocess.Popen(
        cli + args,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        env=env,
    )
    try:
        data, _ = proc.communicate(timeout=DEADLINE_SECONDS)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.communicate()
        return [], "the recording did not exit"
    text = data[:READ_LIMIT].decode("utf-8", "replace")
    if "\x1b" in text:
        return [], "the recording moved the cursor"
    if proc.returncode not in (0, None):
        return [], f"the recording exited {proc.returncode}"
    return [frame for frame in text.split(marker) if frame.strip()], None


def check(cli: list[str], label: str, args: list[str], marker: str) -> dict[str, Any]:
    moving, moving_error = whole_frames(cli, args, reduced=False, marker=marker)
    held, held_error = whole_frames(cli, args, reduced=True, marker=marker)
    moving_distinct = len({frame.strip("\n") for frame in moving})
    held_distinct = len({frame.strip("\n") for frame in held})

    # Capture failures and behaviour failures are different problems, and a
    # report that blurs them sends the reader to the wrong place. Only judge
    # behaviour once there is enough evidence to judge it on.
    reasons = []
    captured = True
    if moving_error:
        reasons.append(f"ordinary: {moving_error}")
        captured = False
    elif len(moving) < MIN_FRAMES:
        reasons.append(
            f"captured only {len(moving)} ordinary frames, need {MIN_FRAMES}; "
            "the run is inconclusive rather than failing"
        )
        captured = False
    if held_error:
        reasons.append(f"reduced: {held_error}")
        captured = False
    elif len(held) < MIN_FRAMES:
        reasons.append(
            f"captured only {len(held)} reduced frames, need {MIN_FRAMES}; "
            "the run is inconclusive rather than failing"
        )
        captured = False
    if captured:
        if moving_distinct < 2:
            reasons.append("ordinary motion did not animate, so the comparison proves nothing")
        if held_distinct != 1:
            reasons.append(f"reduced motion still changed: {held_distinct} distinct frames")
        if not visible(held[0]).strip():
            reasons.append("reduced motion held a blank frame rather than the picture")

    return {
        "name": label,
        "args": args,
        "passed": not reasons,
        "ordinary_frames": len(moving),
        "ordinary_distinct": moving_distinct,
        "reduced_frames": len(held),
        "reduced_distinct": held_distinct,
        "measured": (
            f"ordinary {moving_distinct} distinct of {len(moving)} frames, "
            f"reduced {held_distinct} distinct of {len(held)} frames"
        ),
        "detail": "; ".join(reasons) if reasons else "ordinary animates, reduced holds still",
    }


def rooms_said(count: int) -> str:
    """`count` rooms, in English, because these strings are read on a failure."""
    return f"{count} room" if count == 1 else f"{count} rooms"


def visible(text: str) -> str:
    """`text` with terminal escapes removed, so what is left is what was drawn.

    A bare `strip()` is not enough to tell a picture from an empty screen. Both
    the escapes that position the cursor and the prompt beneath each room are
    non-whitespace, so output consisting only of those would look like a drawing
    to anything that just asked whether the string was blank.
    """
    return re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", text).replace(SHOW_PROMPT, "")


class ShowRun(NamedTuple):
    """One run of The Show: whether it ended by itself, and what it drew."""

    ended: bool
    rooms: int
    output: str


def judge_show(ordinary: ShowRun, eof: ShowRun, asked: ShowRun) -> list[str]:
    """Every way these three runs can fail, as reasons, or nothing if they pass.

    Separated from running the binary so the judgment itself can be tested,
    the same way `creator-parity.py` splits what counts as agreement from the
    machinery that produces it. A gate whose judgment is never exercised can
    be wrong in exactly the direction that makes it pass.

    Ordinary motion on a pipe exits. A pipe that stays open is the streaming
    bug. The gallery itself is proved by `judge_recording`, not by asking the
    pipe to run forever.
    """
    reasons = []
    if not ordinary.ended:
        reasons.append("a pipe did not exit; tour would stream forever")
    if ordinary.rooms:
        reasons.append(f"ordinary motion asked the player to advance {ordinary.rooms} times")
    if ordinary.ended and not visible(ordinary.output).strip():
        reasons.append("ordinary motion drew nothing")
    if "\x1b" in ordinary.output:
        reasons.append("ordinary motion moved the cursor")
    if not eof.ended:
        reasons.append("held, a closed stdin did not end The Show; it would redraw forever")
    if eof.rooms != 1:
        reasons.append(
            f"held with no input, {rooms_said(eof.rooms)} shown rather than 1 room"
        )
    if not asked.ended:
        reasons.append("held, q did not leave The Show")
    if asked.rooms != ASKED_TWICE_ROOMS:
        reasons.append(
            f"held, two Enters and a q showed {rooms_said(asked.rooms)} "
            f"rather than {ASKED_TWICE_ROOMS}"
        )
    if not visible(eof.output).strip():
        reasons.append("held, The Show drew nothing but its own prompt and cursor moves")
    return reasons


def run_show(cli: list[str], reduced: bool, keys: bytes) -> ShowRun:
    """Run The Show with `keys` on its stdin.

    Returns whether it ended on its own and what it wrote. Ending on its own
    matters as much as the output: held, The Show blocks on the player, so a
    closed stdin that did not end it would mean a gallery redrawing forever
    against a pipe nobody is holding.
    """
    env = dict(os.environ)
    env.pop("NUMINOUS_REDUCED_MOTION", None)
    env["NO_COLOR"] = "1"
    if reduced:
        env["NUMINOUS_REDUCED_MOTION"] = "1"
    proc = subprocess.Popen(
        cli + SHOW_ARGS,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        env=env,
    )
    finished = True
    try:
        data, _ = proc.communicate(input=keys, timeout=DEADLINE_SECONDS)
    except subprocess.TimeoutExpired:
        finished = False
        proc.kill()
        data, _ = proc.communicate()
    output = data[:READ_LIMIT].decode("utf-8", "replace")
    return ShowRun(ended=finished, rooms=output.count(SHOW_PROMPT), output=output)


class Recording(NamedTuple):
    """One `--frames` run of The Show: whether it ended, and the frames it wrote."""

    ended: bool
    code: int
    frames: list[str]
    output: str


def judge_recording(run: Recording, expected: int) -> list[str]:
    """Why a finite gallery recording failed, or nothing if it shows a second room.

    The last nonempty line of a recorded frame is the room title. Two distinct
    titles means the gallery moved. Cursor bytes and the held prompt do not
    belong in a recording.
    """
    reasons = []
    if not run.ended:
        reasons.append("the recording did not exit")
        return reasons
    if run.code != 0:
        reasons.append(f"the recording exited {run.code}")
    if "\x1b" in run.output:
        reasons.append("the recording moved the cursor")
    if SHOW_PROMPT in run.output:
        reasons.append("the recording waited for the player")
    nonempty = [frame for frame in run.frames if frame.strip()]
    if len(nonempty) != expected:
        reasons.append(f"captured {len(nonempty)} frames, need {expected}")
    titles = []
    for frame in nonempty:
        lines = [line.strip() for line in frame.splitlines() if line.strip()]
        if lines:
            titles.append(lines[-1])
    if len(set(titles)) < 2:
        reasons.append("the gallery did not reach a second room")
    return reasons


def run_recording(cli: list[str]) -> Recording:
    """Record The Show for `RECORD_COUNT` frames and return what it wrote."""
    env = dict(os.environ)
    env.pop("NUMINOUS_REDUCED_MOTION", None)
    env["NO_COLOR"] = "1"
    proc = subprocess.Popen(
        cli + RECORD_ARGS,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        env=env,
    )
    ended = True
    try:
        data, _ = proc.communicate(timeout=DEADLINE_SECONDS)
    except subprocess.TimeoutExpired:
        ended = False
        proc.kill()
        data, _ = proc.communicate()
    output = data[:READ_LIMIT].decode("utf-8", "replace")
    frames = output.split(FRAME_SEPARATOR)
    return Recording(ended=ended, code=proc.returncode or 0, frames=frames, output=output)


def check_show(cli: list[str]) -> dict[str, Any]:
    """A pipe exits with one postcard. Held, The Show moves only when asked.

    Both halves are required. A pipe that streams is the bug this gate now
    names, and a held gallery that advances on a closed stdin has ignored the
    player.
    """
    # Ordinary: one postcard, no prompt, a clean exit. Held with nobody there,
    # one room and a clean stop. Held with a player, exactly as many rooms as
    # were asked for.
    ordinary = run_show(cli, reduced=False, keys=b"")
    eof = run_show(cli, reduced=True, keys=b"")
    asked = run_show(cli, reduced=True, keys=ASKED_TWICE)
    reasons = judge_show(ordinary, eof, asked)

    return {
        "name": "tour",
        "args": SHOW_ARGS,
        "passed": not reasons,
        # This probe counts rooms, not frames, so it reports rooms. Reusing the
        # frame fields would put numbers under headings that do not describe
        # them, which is how a report starts lying to whoever reads it.
        "ordinary_prompts": ordinary.rooms,
        "ordinary_ended": ordinary.ended,
        "rooms_on_closed_stdin": eof.rooms,
        "rooms_when_asked_twice": asked.rooms,
        "measured": (
            f"ordinary exited={ordinary.ended} with {ordinary.rooms} prompts, "
            f"held showed {rooms_said(eof.rooms)} on a closed stdin "
            f"and {rooms_said(asked.rooms)} when asked twice"
        ),
        "detail": (
            "; ".join(reasons)
            if reasons
            else "a pipe exits with one postcard, held advances only when asked"
        ),
    }


def check_recording(cli: list[str]) -> dict[str, Any]:
    """`--frames` crosses into a second room and does not touch the cursor."""
    recorded = run_recording(cli)
    reasons = judge_recording(recorded, RECORD_COUNT)
    titles = []
    for frame in recorded.frames:
        lines = [line.strip() for line in frame.splitlines() if line.strip()]
        if lines:
            titles.append(lines[-1])
    return {
        "name": "tour-frames",
        "args": RECORD_ARGS,
        "passed": not reasons,
        "frames": len([frame for frame in recorded.frames if frame.strip()]),
        "distinct_titles": len(set(titles)),
        "measured": (
            f"{len(set(titles))} titles across "
            f"{len([frame for frame in recorded.frames if frame.strip()])} frames"
        ),
        "detail": "; ".join(reasons) if reasons else "the gallery reached a second room",
    }


def main() -> int:
    cli = resolve_cli()
    OUT.mkdir(parents=True, exist_ok=True)
    results = [check(cli, label, args, marker) for label, args, marker in PROBES]
    results.append(check_show(cli))
    results.append(check_recording(cli))
    failed = [item for item in results if not item["passed"]]
    summary: dict[str, Any] = {
        "suite": "reduced-motion",
        "passed": not failed,
        "check_count": len(results),
        "failed_count": len(failed),
        "results": results,
        "evidence_class": "agent-machine",
    }
    path = OUT / "summary.json"
    path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {path}")
    print(f"{summary['check_count'] - summary['failed_count']}/{summary['check_count']} PASS")
    for item in results:
        mark = "PASS" if item["passed"] else "FAIL"
        print(f"  {mark}  {item['name']}: {item['measured']}. {item['detail']}")
    print("--- summary.json ---")
    print(
        json.dumps(
            {
                "suite": summary["suite"],
                "passed": summary["passed"],
                "check_count": summary["check_count"],
                "failed_count": summary["failed_count"],
                "evidence_class": summary["evidence_class"],
            },
            sort_keys=True,
        )
    )
    return 0 if summary["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
