//! Bounded read-only MCP projection for the Conjecture & Counterexample workbench (`#550`).

use numinous_core::{evaluate_littlewood, evaluate_lonely_runner};
use serde_json::{Value, json};

use super::{tool_error, tool_structured};

pub(super) fn catalog_entry() -> Value {
    json!({
        "name": "conjecture",
        "title": "Conjecture and Counterexample Workbench",
        "description": "Deterministically evaluate bounded candidate configurations against lonely-runner or littlewood-ultraflat conjectures, returning exact margin metrics, ASCII plots, and SHA-256 verification receipts while failing closed on oversized bounds and keeping finite checks distinct from universal proof.",
        "annotations": {
            "readOnlyHint": true,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false
        },
        "inputSchema": {
            "type": "object",
            "properties": {
                "family": {
                    "type": "string",
                    "enum": ["lonely-runner", "littlewood"],
                    "description": "Conjecture family: lonely-runner (speeds) or littlewood (binary +-1 coeffs)."
                },
                "speeds": {
                    "type": "array",
                    "minItems": numinous_core::MIN_LONELY_RUNNERS,
                    "maxItems": numinous_core::MAX_LONELY_RUNNERS,
                    "items": { "type": "integer", "minimum": 1, "maximum": numinous_core::MAX_LONELY_SPEED },
                    "description": "Distinct positive integer speeds for lonely-runner."
                },
                "coeffs": {
                    "type": "array",
                    "minItems": numinous_core::MIN_LITTLEWOOD_LEN,
                    "maxItems": numinous_core::MAX_LITTLEWOOD_LEN,
                    "items": { "type": "integer", "enum": [-1, 1] },
                    "description": "Binary +-1 polynomial coefficients for littlewood."
                }
            },
            "required": ["family"],
            "additionalProperties": false
        },
        "outputSchema": {
            "type": "object",
            "properties": {
                "schema": { "type": "string" },
                "schemaVersion": { "type": "integer" },
                "family": { "type": "string" },
                "epistemicScope": { "type": "string" },
                "digest": { "type": "string" },
                "render": { "type": "string" },
                "next": {
                    "type": "object",
                    "properties": {
                        "tool": { "type": "string", "enum": ["conjecture"] },
                        "arguments": { "type": "object" }
                    },
                    "required": ["tool", "arguments"]
                }
            },
            "required": ["schema", "schemaVersion", "family", "epistemicScope", "digest", "render", "next"]
        }
    })
}

pub(super) fn tool(args: &Value) -> Value {
    let Some(family) = args.get("family").and_then(Value::as_str) else {
        return tool_error("Missing required string argument 'family'.");
    };
    match family {
        "lonely-runner" => {
            let Some(raw) = args.get("speeds").and_then(Value::as_array) else {
                return tool_error("lonely-runner requires integer array 'speeds'.");
            };
            if raw.len() > numinous_core::MAX_LONELY_RUNNERS {
                return tool_error(&format!(
                    "lonely-runner accepts at most {} speeds.",
                    numinous_core::MAX_LONELY_RUNNERS
                ));
            }
            let mut speeds = Vec::with_capacity(raw.len());
            for v in raw {
                let Some(s) = v.as_u64() else {
                    return tool_error("lonely-runner speeds must be positive integers.");
                };
                speeds.push(s);
            }
            let eval = match evaluate_lonely_runner(&speeds) {
                Ok(eval) => eval,
                Err(err) => return tool_error(&err),
            };
            let mut alt_speeds = eval.speeds.clone();
            if let Some(last_pos) = alt_speeds.len().checked_sub(1) {
                let cur = alt_speeds[last_pos];
                let replacement = ((cur + 1)..=numinous_core::MAX_LONELY_SPEED)
                    .chain((1..cur).rev())
                    .find(|candidate| !alt_speeds[..last_pos].contains(candidate));
                if let Some(next_last) = replacement {
                    alt_speeds[last_pos] = next_last;
                }
            }
            let text = format!(
                "Lonely Runner ({} runners) | min_sep={:.6} vs 1/{}={:.6} | holds={} | scope={} | digest={}\n\n{}",
                eval.total_runners,
                eval.min_separation,
                eval.total_runners,
                eval.threshold,
                eval.holds,
                eval.epistemic_scope,
                &eval.digest[..12],
                eval.ascii_render,
            );
            tool_structured(
                &text,
                json!({
                    "schema": eval.schema,
                    "schemaVersion": eval.schema_version,
                    "family": "lonely-runner",
                    "epistemicScope": eval.epistemic_scope,
                    "speeds": eval.speeds,
                    "totalRunners": eval.total_runners,
                    "threshold": eval.threshold,
                    "witnessT": eval.witness_t,
                    "minSeparation": eval.min_separation,
                    "margin": eval.margin,
                    "holds": eval.holds,
                    "digest": eval.digest,
                    "render": eval.ascii_render,
                    "next": {
                        "tool": "conjecture",
                        "arguments": {
                            "family": "lonely-runner",
                            "speeds": alt_speeds,
                        }
                    }
                }),
            )
        }
        "littlewood" => {
            let Some(raw) = args.get("coeffs").and_then(Value::as_array) else {
                return tool_error("littlewood requires integer array 'coeffs' of -1 or 1.");
            };
            if raw.len() > numinous_core::MAX_LITTLEWOOD_LEN {
                return tool_error(&format!(
                    "littlewood accepts at most {} coefficients.",
                    numinous_core::MAX_LITTLEWOOD_LEN
                ));
            }
            let mut coeffs = Vec::with_capacity(raw.len());
            for v in raw {
                let Some(n) = v.as_i64() else {
                    return tool_error("littlewood coeffs must be -1 or 1.");
                };
                if n != -1 && n != 1 {
                    return tool_error("littlewood coeffs must be -1 or 1.");
                }
                coeffs.push(n as i8);
            }
            let eval = match evaluate_littlewood(&coeffs) {
                Ok(eval) => eval,
                Err(err) => return tool_error(&err),
            };
            let mut flipped = eval.coeffs.clone();
            if let Some(last) = flipped.last_mut() {
                *last = -*last;
            }
            let text = format!(
                "Littlewood (N={}) | crest={:.4} | merit={:.4} | max_sidelobe={} | scope={} | digest={}\n\n{}",
                eval.length,
                eval.crest_factor,
                eval.merit_factor,
                eval.max_sidelobe,
                eval.epistemic_scope,
                &eval.digest[..12],
                eval.ascii_render,
            );
            tool_structured(
                &text,
                json!({
                    "schema": eval.schema,
                    "schemaVersion": eval.schema_version,
                    "family": "littlewood",
                    "epistemicScope": eval.epistemic_scope,
                    "coeffs": eval.coeffs,
                    "length": eval.length,
                    "parsevalEnergy": eval.parseval_energy,
                    "maxModulus": eval.max_modulus,
                    "minModulus": eval.min_modulus,
                    "crestFactor": eval.crest_factor,
                    "rudinShapiroRatio": eval.rudin_shapiro_ratio,
                    "meritFactor": eval.merit_factor,
                    "maxSidelobe": eval.max_sidelobe,
                    "digest": eval.digest,
                    "render": eval.ascii_render,
                    "next": {
                        "tool": "conjecture",
                        "arguments": {
                            "family": "littlewood",
                            "coeffs": flipped,
                        }
                    }
                }),
            )
        }
        other => tool_error(&format!("Unknown conjecture family '{other}'.")),
    }
}
