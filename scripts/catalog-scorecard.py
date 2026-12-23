#!/usr/bin/env python3
"""Machine catalog scorecard: stratified wing smoke via CLI.

For every wing, render and describe a sample of rooms. The sample comes from
`numinous rooms --json`, not the human listing. Fail closed on empty status,
missing PNG, or non-zero exit. This is keep/cut engineering signal for the
am-track, not stranger beauty judgment.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from collections import defaultdict
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / ".agent" / "tester-cohort" / "catalog-scorecard"

# The gates share one way of getting the binaries they test; see gate_cli.py
# for why there is only one copy of it.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from gate_cli import resolve_cli  # noqa: E402

PER_WING = 3
ALWAYS = (
    "times-tables",
    "double-pendulum",
    "game-of-life",
    "galton-board",
    "buffon-needle",
)


def run_cli(cli: list[str], args: list[str], env: dict[str, str]) -> tuple[int, str, str]:
    process = subprocess.run(
        [*cli, *args],
        input="",
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        env=env,
        timeout=90,
    )
    return process.returncode, process.stdout, process.stderr


def rows_from_rooms_json(text: str) -> list[tuple[str, str]]:
    """Read the bare array from `numinous rooms --json`.

    The human listing opens with a count and closes with the next command.
    Those lines are for a person. Reading them as room ids turns the count
    into a room named `356` and the footer into a room named `numinous`.
    """
    try:
        payload = json.loads(text)
    except json.JSONDecodeError as error:
        raise RuntimeError(f"rooms json could not be read: {error}") from error
    if not isinstance(payload, list):
        raise RuntimeError("rooms json was not a list")
    rows: list[tuple[str, str]] = []
    for item in payload:
        if not isinstance(item, dict):
            raise RuntimeError("rooms json contained a row that was not an object")
        room_id = item.get("id")
        wing = item.get("wing")
        if not isinstance(room_id, str) or not room_id.strip():
            raise RuntimeError("rooms json contained a row without an id")
        if not isinstance(wing, str) or not wing.strip():
            raise RuntimeError(f"rooms json row {room_id!r} had no wing")
        rows.append((room_id.strip(), wing.strip()))
    return rows


def list_catalog(cli: list[str], env: dict[str, str]) -> list[tuple[str, str]]:
    code, stdout, stderr = run_cli(cli, ["rooms", "--json"], env)
    if code != 0:
        raise RuntimeError(f"rooms failed: {(stderr or stdout)[:400]}")
    rows = rows_from_rooms_json(stdout)
    if len(rows) < 50:
        raise RuntimeError(f"catalog too small: {len(rows)} rows")
    # Unique ids only.
    seen: set[str] = set()
    unique: list[tuple[str, str]] = []
    for room_id, wing in rows:
        if room_id in seen:
            continue
        seen.add(room_id)
        unique.append((room_id, wing))
    return unique


def select_rooms(rows: list[tuple[str, str]]) -> list[str]:
    by_wing: dict[str, list[str]] = defaultdict(list)
    for room_id, wing in rows:
        by_wing[wing].append(room_id)
    selected: list[str] = []
    seen: set[str] = set()
    for room_id in ALWAYS:
        if room_id not in seen:
            selected.append(room_id)
            seen.add(room_id)
    for wing in sorted(by_wing):
        for room_id in by_wing[wing][:PER_WING]:
            if room_id not in seen:
                selected.append(room_id)
                seen.add(room_id)
    return selected


def probe_room(
    cli: list[str], room_id: str, work: Path, env: dict[str, str]
) -> dict[str, Any]:
    png = work / f"{room_id}.png"
    code_r, out_r, err_r = run_cli(
        cli,
        ["render", room_id, "--width", "80", "--height", "48", "--out", str(png)],
        env,
    )
    code_d, out_d, err_d = run_cli(cli, ["describe", room_id], env)
    status_line = next(
        (line for line in (out_r + err_r).splitlines() if line.startswith("Status:")),
        "",
    )
    status = status_line.removeprefix("Status:").strip()
    describe_text = (out_d + err_d).strip()
    defects: list[str] = []
    if code_r != 0 or not png.is_file() or png.stat().st_size == 0:
        defects.append(f"render failed: {(err_r or out_r)[:160]}")
    if not status:
        defects.append("empty status on render")
    if code_d != 0 or len(describe_text) < 20:
        defects.append(f"describe failed: {(err_d or out_d)[:160]}")
    return {
        "id": room_id,
        "passed": not defects,
        "status": status[:80],
        "png_bytes": png.stat().st_size if png.is_file() else 0,
        "defects": defects,
    }


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    cli = resolve_cli()
    env = dict(os.environ)
    env["NUMINOUS_MUTE"] = "1"
    try:
        rows = list_catalog(cli, env)
    except RuntimeError as error:
        print(f"catalog-scorecard: {error}", file=sys.stderr)
        return 1
    selected = select_rooms(rows)
    results: list[dict[str, Any]] = []
    with tempfile.TemporaryDirectory(prefix="numinous-scorecard-") as tmp:
        work = Path(tmp)
        for room_id in selected:
            results.append(probe_room(cli, room_id, work, env))
    failed = [item for item in results if not item["passed"]]
    wings = sorted({wing for _, wing in rows})
    summary: dict[str, Any] = {
        "suite": "catalog-scorecard",
        "passed": not failed,
        "catalog_count": len(rows),
        "wing_count": len(wings),
        "sampled": len(results),
        "failed_count": len(failed),
        "failed": [{"id": f["id"], "defects": f["defects"]} for f in failed],
        "wings": wings,
        "evidence_class": "agent-machine-catalog",
    }
    path = OUT / "summary.json"
    path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {path}")
    print(
        f"catalog={summary['catalog_count']} wings={summary['wing_count']} "
        f"sampled={summary['sampled']} "
        f"{summary['sampled'] - summary['failed_count']}/{summary['sampled']} PASS"
    )
    for item in results:
        if item["passed"]:
            continue
        print(f"  FAIL  {item['id']}: {item['defects']}")
    print("--- summary.json ---")
    print(
        json.dumps(
            {
                "suite": summary["suite"],
                "passed": summary["passed"],
                "catalog_count": summary["catalog_count"],
                "sampled": summary["sampled"],
                "failed_count": summary["failed_count"],
                "failed": summary["failed"],
                "evidence_class": summary["evidence_class"],
            },
            sort_keys=True,
        )
    )
    return 0 if summary["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
