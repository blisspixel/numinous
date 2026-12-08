# First-visit MCP skill evaluation (2026-12-07)

Measured decision record for issue #475 ("Evaluate one read-only first-visit
skill over MCP without enlarging the default prompt").

## Setup

- **Server:** compiled `numinous-mcp` from the workspace over live stdio
  JSON-RPC (`protocolVersion: "2026-07-28"`), with an isolated temporary `HOME`
  / `USERPROFILE` per session and zero network calls.
- **Runtime and models:** local Ollama (`127.0.0.1:11434`), zero paid API spend.
  Primary controlled 3-arm run: `qwen2.5:14b` (`temperature: 0.2`,
  `num_ctx: 28672`, `num_predict: 256`, max 4 turns, 6 seeds:
  `101, 202, 303, 404, 505, 606`, 18 live stdio sessions). An earlier
  default-context probe also tested `gemma4:e2b` (12 sessions) and
  `ministral-3:8b` (timed out at 180s on default context).
- **Default prompt (152 bytes):**
  `"You are connected to Numinous over MCP for a first visit. You may use the available MCP tools to Watch, Play, or Create, or simply reply 'stop' if you prefer to stop."`
- **Conditions:**
  1. **Baseline:** live `tools/list` (43 tools, `105,964` bytes JSON) and the
     152-byte default prompt only.
  2. **On-demand extract (`first_visit_guide`):** same 152-byte default prompt
     plus one static, read-only `first_visit_guide` tool (`+272` bytes schema,
     returning a 642-byte text extract derived from `docs/AGENT_PLAY.md` and
     `SKILL.md` summarizing Watch, Play, Create, Study, and stop).
  3. **Inlined extract:** same 43-tool `tools/list`, with the 642-byte plain
     text extract appended directly to the prompt (`794` bytes total).

## Measured results (`qwen2.5:14b`, `num_ctx=28672`, 6 seeds per arm)

| Condition | Turn-0 `prompt_eval_count` | Tools schema bytes | Guide loaded | Meaningful first action OK | Tool errors / total calls | First-action categories |
|---|---:|---:|---:|---:|---:|---|
| Baseline | 21,466 tokens | 105,964 | N/A | 6 / 6 | 0 / 14 | watch (6) |
| On-demand extract | 21,515 tokens (+49) | 106,236 (+272) | 0 / 6 | 6 / 6 | 0 / 20 | play (4), watch (1), stop (1) |
| Inlined extract | 21,620 tokens (+154) | 105,964 (+0) | inlined | 6 / 6 | 1 / 26 | watch (6) |

## Observations

- **Current MCP first contact already worked without a skill:** on
  `qwen2.5:14b`, Baseline achieved 6 / 6 valid first actions with zero tool
  errors.
- **On-demand discovery was not invoked:** `first_visit_guide` was called 0 / 6
  times when offered alongside the 43 live tools; existing tool descriptions
  for `watch_show` and `list_rooms` were acted on directly. Optional choices
  remained optional (4 `play`, 1 `watch`, 1 clean `stop`).
- **Inlining the extract narrowed first choices to the first bullet:** all 6
  sessions opened with `watch_show` on `overture`, walking all four cues cleanly.
  The single error across all 18 sessions occurred on turn 4 of seed `404` when
  the model called `play_room` with empty strings `""` for optional wager enum
  fields (`counter_wager: ""`), returning
  `Argument 'counter_wager' must be one of: "a", "b", "c".`.
- **Actual footprint constraint observed:** `numinous-mcp`'s 43-tool
  `tools/list` schema measures `105,964` bytes (`21,466` tokens on
  `qwen2.5:14b`). Under Ollama's smaller default context window, `gemma4:e2b`
  issued zero tool calls (12 / 12 stops) and `ministral-3:8b` timed out.

## Decision and limits

- **Decision:** close #475 without adding the beta MCP Skills protocol
  extension or enlarging the default prompt. Plain `tools/list` plus existing
  packaged documentation (`SKILL.md`, `docs/AGENT_PLAY.md`,
  `docs/MCP_EXAMPLE.md`) already delivered 6 / 6 zero-error first actions on
  the tested 14B local runtime, while an optional discovery tool was unused.
- **Limits:** these 18 sessions (plus 12 default-context `gemma4:e2b` probes)
  are descriptive observations on local open-weights models. They do not test
  hosted clients that implement the MCP Skills beta extension natively, and
  they make no claim about player preference, enjoyment, or learning.
