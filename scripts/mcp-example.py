#!/usr/bin/env python3
"""Generate or verify the deterministic public MCP play example page.

Drives the compiled `numinous-mcp` binary over stdio with fixed inputs in a
disposable profile, then formats the exchange as `docs/MCP_EXAMPLE.md`.
No network calls, no API keys, no model names, no scores, and no persisted
transcript of any real session.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any, Final

ROOT: Final[Path] = Path(__file__).resolve().parent.parent
OUTPUT_PATH: Final[Path] = ROOT / "docs" / "MCP_EXAMPLE.md"
PROTOCOL_VERSION: Final[str] = "2026-07-28"
TIMEOUT_SECONDS: Final[float] = 30.0


def mcp_binary_path() -> Path:
    """Resolve the built `numinous-mcp` binary via cargo metadata."""
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    metadata: dict[str, Any] = json.loads(proc.stdout)
    target_dir = Path(str(metadata["target_directory"]))
    name = "numinous-mcp.exe" if os.name == "nt" else "numinous-mcp"
    binary = target_dir / "debug" / name
    if not binary.is_file():
        subprocess.run(
            ["cargo", "build", "--locked", "--bin", "numinous-mcp"],
            cwd=ROOT,
            check=True,
        )
    if not binary.is_file():
        raise RuntimeError(f"built binary not found at {binary}")
    return binary


def run_mcp_session(
    binary: Path, calls: list[tuple[str, dict[str, Any]]]
) -> list[dict[str, Any]]:
    """Run one deterministic stdio JSON-RPC session in an isolated profile."""
    with tempfile.TemporaryDirectory(prefix="numinous-mcp-example-") as tmp:
        profile = Path(tmp)
        env = dict(os.environ)
        env["NUMINOUS_JOURNEY"] = str(profile / "journey.txt")
        env["NUMINOUS_SCORES"] = str(profile / "scores.txt")
        env["NUMINOUS_CAIRN"] = str(profile / "cairn.txt")
        env["NUMINOUS_JOURNAL"] = str(profile / "journal.txt")
        env["NUMINOUS_PROJECT"] = str(profile / "project.txt")
        env["NUMINOUS_PREFERENCES"] = str(profile / "preferences.txt")
        env["NO_COLOR"] = "1"

        messages: list[dict[str, Any]] = [
            {
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": {},
                    "clientInfo": {"name": "numinous-example", "version": "1.0"},
                },
            },
            {"jsonrpc": "2.0", "method": "notifications/initialized"},
        ]
        for index, (tool, arguments) in enumerate(calls, start=2):
            messages.append(
                {
                    "jsonrpc": "2.0",
                    "id": index,
                    "method": "tools/call",
                    "params": {"name": tool, "arguments": arguments},
                }
            )
        stdin_payload = "\n".join(
            json.dumps(message, sort_keys=True, separators=(",", ":"))
            for message in messages
        ) + "\n"

        proc = subprocess.run(
            [str(binary)],
            cwd=ROOT,
            input=stdin_payload,
            capture_output=True,
            text=True,
            encoding="utf-8",
            env=env,
            timeout=TIMEOUT_SECONDS,
            check=True,
        )
        responses: list[dict[str, Any]] = []
        for line in proc.stdout.splitlines():
            stripped = line.strip()
            if not stripped:
                continue
            payload: dict[str, Any] = json.loads(stripped)
            if payload.get("id", 0) >= 2:
                responses.append(payload)
        if len(responses) != len(calls):
            raise RuntimeError(
                f"expected {len(calls)} tool responses, received {len(responses)}"
            )
        return responses


def extract_text(response: dict[str, Any]) -> str:
    """Return the visible text content from a JSON-RPC tools/call response."""
    result = response.get("result")
    if not isinstance(result, dict):
        raise RuntimeError(f"missing result in MCP response: {response}")
    if result.get("isError"):
        raise RuntimeError(f"tool call returned an error: {result}")
    content = result.get("content")
    if not isinstance(content, list) or not content:
        raise RuntimeError(f"missing content blocks in MCP response: {result}")
    first = content[0]
    if not isinstance(first, dict) or not isinstance(first.get("text"), str):
        raise RuntimeError(f"first content block is not text: {first}")
    return str(first["text"]).replace("\r\n", "\n").rstrip("\n")


def extract_structured(response: dict[str, Any]) -> dict[str, Any]:
    """Return the structuredContent object from a JSON-RPC tools/call response."""
    result = response.get("result")
    if not isinstance(result, dict):
        raise RuntimeError(f"missing result in MCP response: {response}")
    structured = result.get("structuredContent")
    if not isinstance(structured, dict):
        raise RuntimeError(f"missing structuredContent in MCP response: {result}")
    return structured


def format_json_block(data: Any) -> str:
    """Render deterministic, compact multi-line JSON."""
    return json.dumps(data, indent=2, sort_keys=True, ensure_ascii=True)


def summarize_structured(step: str, structured: dict[str, Any]) -> dict[str, Any]:
    """Keep the key structured fields readable without repeating full ASCII art."""
    if step == "overture":
        segment = structured.get("segment")
        room_id = segment.get("room") if isinstance(segment, dict) else None
        return {
            "show": structured["show"],
            "position": structured["position"],
            "cueCount": structured["cueCount"],
            "room": room_id,
            "motion": structured["motion"],
            "next": structured["next"],
        }
    if step == "list_rooms":
        return {
            "count": structured["count"],
            "threshold": structured["threshold"],
        }
    summary: dict[str, Any] = {
        "room": structured["room"],
        "title": structured["title"],
        "t": structured["t"],
        "status": structured["status"],
        "action": structured["action"],
    }
    if structured.get("delta") is not None:
        summary["delta"] = structured["delta"]
    return summary


def generate_markdown(binary: Path) -> str:
    """Run the fixed five-call exchange and render docs/MCP_EXAMPLE.md."""
    calls: list[tuple[str, str, str, str, dict[str, Any]]] = [
        (
            "overture",
            "1. Open The Overture (`watch_show`)",
            "Start with the same opening score the native App plays, in reduced motion so each call returns one exact still and a followable `next` cue.",
            "watch_show",
            {"show": "overture", "motion": "reduced"},
        ),
        (
            "list_rooms",
            "2. See the front doors (`list_rooms`)",
            "Ask for the compact room list to inspect the three starting doors and wing counts without loading the full catalog.",
            "list_rooms",
            {"response_mode": "compact"},
        ),
        (
            "play_open",
            "3. Enter Times Tables (`play_room`, phase 0.0)",
            "Open `times-tables` at phase `0.0` to observe the initial chord circle, its status readout, and its deterministic receipt digest.",
            "play_room",
            {"id": "times-tables", "t": 0.0, "width": 56, "height": 22},
        ),
        (
            "play_turn",
            "4. Turn the dial (`play_room`, phase 0.25)",
            "Advance phase `t` to `0.25` to watch the cardioid envelope transform as the multiplier climbs.",
            "play_room",
            {"id": "times-tables", "t": 0.25, "width": 56, "height": 22},
        ),
        (
            "play_touch",
            "5. Touch the room (`play_room` with `pokes`)",
            "Place a poke on the frame at the same phase and inspect the exact `delta` comparing the touched frame against the untouched one.",
            "play_room",
            {
                "id": "times-tables",
                "t": 0.25,
                "pokes": [[0.65, 0.5]],
                "width": 56,
                "height": 22,
            },
        ),
    ]
    raw_calls = [(tool, args) for _, _, _, tool, args in calls]
    responses = run_mcp_session(binary, raw_calls)

    lines: list[str] = [
        "# What play over MCP looks like",
        "",
        "This page shows one short, deterministic exchange with `numinous-mcp` over",
        "stdio. It is generated from fixed inputs by `scripts/mcp-example.py` and",
        "checked byte-for-byte in CI. It is not a persisted transcript of a live",
        "session, not a benchmark, and carries no scores or model names.",
        "",
        "Every call below is stateless and reproducible: run the same arguments against",
        "the same build and you receive the same ASCII frame, status line, followable",
        "`next` pointer, and measurable touch `delta`.",
        "",
        "To regenerate locally:",
        "",
        "```text",
        "python3 scripts/mcp-example.py --write",
        "```",
        "",
    ]

    for (key, heading, intro, tool, arguments), response in zip(
        calls, responses, strict=True
    ):
        text = extract_text(response)
        structured = summarize_structured(key, extract_structured(response))
        lines.extend(
            [
                f"## {heading}",
                "",
                intro,
                "",
                "Request:",
                "",
                "```json",
                format_json_block({"tool": tool, "arguments": arguments}),
                "```",
                "",
                "Visible text reply:",
                "",
                "```text",
                text,
                "```",
                "",
                "Selected `structuredContent` fields:",
                "",
                "```json",
                format_json_block(structured),
                "```",
                "",
            ]
        )

    return "\n".join(lines).rstrip("\n") + "\n"


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Generate or verify the deterministic public MCP play example."
    )
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--check",
        action="store_true",
        help="verify docs/MCP_EXAMPLE.md matches the generated output byte for byte (default)",
    )
    mode.add_argument(
        "--write",
        action="store_true",
        help="regenerate docs/MCP_EXAMPLE.md in place",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    binary = mcp_binary_path()
    rendered = generate_markdown(binary)
    if args.write:
        OUTPUT_PATH.write_text(rendered, encoding="utf-8", newline="\n")
        print(f"wrote {OUTPUT_PATH.relative_to(ROOT).as_posix()} ({len(rendered)} bytes)")
        return 0
    if not OUTPUT_PATH.is_file():
        print(
            f"error: {OUTPUT_PATH.relative_to(ROOT).as_posix()} is missing; "
            "run python3 scripts/mcp-example.py --write",
            file=sys.stderr,
        )
        return 1
    existing = OUTPUT_PATH.read_bytes().decode("utf-8")
    if existing != rendered:
        print(
            f"error: {OUTPUT_PATH.relative_to(ROOT).as_posix()} is out of date; "
            "run python3 scripts/mcp-example.py --write",
            file=sys.stderr,
        )
        return 1
    print(f"PASS  {OUTPUT_PATH.relative_to(ROOT).as_posix()} matches generated MCP output")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
