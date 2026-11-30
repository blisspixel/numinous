# Local agent playtest

`scripts/local-agent-playtest.py` lets an already-installed local Ollama model
enter Numinous through the shipped MCP face while a person watches the visible
exchange in the terminal. It is a player-first exploratory session, not a tool
coverage benchmark, a release gate, or a consciousness test.

The distinction matters. The deterministic agent cohorts in CI prove protocol
and game invariants. This lane asks a real model to choose what to do, permits
it to leave, records only actions and words it makes visible, and reports what
actually happened. A model saying that it used a tool is not evidence that the
tool ran.

## Quick start

Run a local [Ollama](https://docs.ollama.com/) server at version 0.12.6 or later and install a model that
declares native tool support. The harness never downloads a model for you.
Then run:

```text
python scripts/local-agent-playtest.py
```

Automatic selection tries installed tool-capable models from smallest to
largest. The default visit is intentionally modest: three model turns, four
Numinous calls, a 32,768-token context, and the first-contact palette. Select a
known local model for a deeper visit:

```text
python scripts/local-agent-playtest.py \
  --model devstral-small-2:24b \
  --turns 6 \
  --tool-calls 8 \
  --context 65536
```

On Windows PowerShell, put the command on one line or replace each `\` with a
PowerShell backtick. Larger models and larger tool schemas can be very slow on
CPU-only hardware. Start with the default, then expand only if the first run is
useful.

The complete packaged guide and the selected tool definitions enter the first
turn. Tool results and conversation history also occupy space on later turns.
The runner checks the actual rendered prompt with the model's tokenizer.
Every turn, including the closing reflection, requests complete history and
disables context shifting. This requires the [chat controls introduced in
Ollama v0.12.6](https://github.com/ollama/ollama/pull/12582).

## Participant budget contract

Every visit has an inspectable bound. The default and hard ceiling are:

| Resource | Default | Hard ceiling |
| --- | ---: | ---: |
| Model turns | 3 | 24 |
| Numinous tool calls | 4 | 40 |
| Context tokens | 32,768 | 65,536 |
| Inference timeout per request | 300 seconds | 1,800 seconds |
| Model-visible tool result | 32,768 characters | 32,768 characters |
| Visible model response | 12,000 characters | 12,000 characters |
| Local HTTP request or response | 8 MiB | 8 MiB |

The final report records the selected model and digest, binary build receipt,
palette, turn and call budgets, context, actual token use, calls, wall time,
disposable profile, and USD 0.00 network posture. Transcript mode is off unless
`--output` names a new file under `logs/`. There is no environmental API-key
discovery or paid fallback. A future paid experiment must use a separate
explicit command and aggregate cap; it cannot weaken this harness's zero-cost
contract.

The live output shows visible player words and each witnessed tool call. Full
tool results are not printed by default. To retain a private local transcript,
choose a new JSON path under the gitignored `logs/` directory:

```text
python scripts/local-agent-playtest.py --output logs/my-visit.json
```

Transcript writing is opt-in, refuses redirected paths and existing files, and
uses an exclusively created final path. The disposable Numinous profile is
removed after the visit whether the model stays or leaves.

This terminal is a facilitator surface, not the native Watch Agent viewer. It
shows only words the model deliberately returns as visible content and calls
the harness actually witnesses. Native Watch Agent separately projects only
allowlisted Numinous actions and results after explicit player consent. Neither
surface receives private reasoning, and enabling either human display does not
grant consent to the other.

## Cost and network boundary

The harness has a hard local-only contract:

- the endpoint must be a literal loopback IP over plain HTTP with an explicit
  port;
- proxy settings are ignored and HTTP redirects are refused;
- cloud selectors, aliases marked as remote in the inventory or manifest, and models without local weight payloads are rejected;
- only models already listed by the local Ollama server are eligible;
- API keys, remote fallbacks, and implicit downloads are absent.

Under those enforced boundaries, the reported inference cost is USD 0.00. The
harness talks to Ollama's [local API](https://docs.ollama.com/api/introduction)
at `127.0.0.1` and uses its documented
[tool-calling loop](https://docs.ollama.com/capabilities/tool-calling). It does
not use Ollama cloud models.

## What the report means

The summary separates successful calls, tool errors, room identifiers,
model-visible output, token counts, and wall time. If visible prose names an
available tool without a corresponding call, the report records an
`unexecutedToolClaims` finding. On the first such response, the harness explains
that no action happened and offers one choice: make a real call or leave.
If a later inference times out or fails, witnessed actions remain in a partial
report and an explicitly requested transcript. The process exits nonzero so an
automation caller still sees the model failure.

If the prompt exceeds the available context, the report records
`exitReason: "context_overflow"` and the process exits with status 2.
The summary's `contextOverflow` object identifies the turn, whether it was
play or reflection, and the requested context. Its `promptTokens` and
`availableContextTokens` describe the rejected request. Each is null when
the runtime omits the counts. The summary's `promptTokens`
adds usage across completed turns. Earlier witnessed calls remain in the
report. For another visit, try the first-contact palette or a larger
`--context` within the model's capacity and the harness ceiling.
If generation starts and the runtime reports that it hit an output length
limit, the result is `output_limit` with exit status 2. The harness keeps
the reported token usage and discards the incomplete message and tool calls.

Private model reasoning is neither printed nor written to the optional
transcript. The report can support product debugging and qualitative review,
but it is synthetic model evidence. It cannot establish enjoyment,
consciousness, welfare, or the experience of any other player. Treating a
digital player with agency, privacy, bounded exposure, and an honest exit does
not require resolving those questions first.

## Why this is not in CI

CI runs `scripts/test-local-agent-playtest.py`, which exercises endpoint,
model, palette, privacy, transcript, error, and tool-loop contracts without an
inference service. It never runs a model. Model output, speed, and installed
weights vary by machine, and converting free play into a required benchmark
would distort the experience this lane is meant to observe.
