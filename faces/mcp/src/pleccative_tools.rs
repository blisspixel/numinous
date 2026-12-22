//! Private MCP tool for Pleccative Play (five-act three-ray & Eisenstein route).

use numinous_core::{
    ASSOCIAHEDRON_EDGE_COUNT, ASSOCIAHEDRON_NODE_COUNT, Canvas, GroupingComparison,
    MAX_PLECCATIVE_CAPSULE_BYTES, PleccativeAct, PleccativeSession, RIDICULOUS_THIRD_OPTION_PROMPT,
    ThirdOptionGuess, ThreeRayValue, WordKind, pleccative_sound, render_pleccative,
};
use serde_json::{Value, json};

use crate::{MAX_TOOL_HEIGHT, MAX_TOOL_WIDTH, audible, tool_error, tool_structured};

pub(super) fn catalog_entry() -> Value {
    json!({
        "name": "pleccative",
        "title": "Play Pleccative arithmetic",
        "description": "Explore the five-act Pleccative Play route from non-associative three-ray arithmetic (+, -, P) to the associative Eisenstein plane Z[omega] (1 + w + w^2 = 0) and the 42-tree associahedron challenge over A B C A B C and B C A B C A. Stateless: pass the returned capsule back to continue.",
        "annotations": {
            "readOnlyHint": true,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false
        },
        "inputSchema": request_schema(),
        "outputSchema": output_schema()
    })
}

fn ray_token_schema(description: &str) -> Value {
    json!({ "type": "string", "minLength": 1, "maxLength": 32, "description": description })
}

fn request_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "capsule": {
                "type": "string",
                "maxLength": MAX_PLECCATIVE_CAPSULE_BYTES,
                "description": "Optional NUMINOUS_PLECCATIVE 1 capsule from a prior call."
            },
            "act": {
                "type": "integer",
                "minimum": 1,
                "maximum": 5,
                "description": "Move to Act 1 (Third Ray), 2 (Parenthesis Split), 3 (Rotation Dial), 4 (Unfold Plane), or 5 (Rule Workshop & 42-Tree Walk)."
            },
            "pair": {
                "type": "array",
                "minItems": 2,
                "maxItems": 2,
                "items": ray_token_schema("Ray token like -3, +5, P4, A, B, C, 0."),
                "description": "Set Act 1 pairwise addends."
            },
            "tokens": {
                "type": "array",
                "minItems": 3,
                "maxItems": 3,
                "items": ray_token_schema("Locked left-to-right token."),
                "description": "Lock three tokens for Acts 2-4."
            },
            "preset": {
                "type": "string",
                "enum": ["default", "unit_rays"],
                "description": "Load -3, +5, P4 (default) or A, B, C (unit_rays)."
            },
            "dial": ray_token_schema("Set Act 3 rotation multiplier (default -1, a 120-degree turn)."),
            "guess": {
                "type": "string",
                "enum": ["third_ray", "zero", "swap"],
                "description": "Record optional hypothesis for Act 3."
            },
            "plane": {
                "type": "boolean",
                "description": "Explicitly toggle unfolded Eisenstein Z[omega] mode."
            },
            "word": {
                "type": "string",
                "enum": ["abcabc", "bcabca"],
                "description": "Select 6-term word for the 42-tree associahedron walk."
            },
            "rotate": {
                "type": "integer",
                "minimum": 0,
                "maximum": ASSOCIAHEDRON_NODE_COUNT - 1,
                "description": "Rotate one associativity edge to an adjacent tree index."
            },
            "undo": {
                "type": "boolean",
                "description": "Undo the previous tree rotation."
            },
            "reveal": {
                "type": "boolean",
                "description": "Explicitly unlock the 42-node / 84-edge graph summary."
            },
            "audio": {
                "type": "boolean",
                "description": "Optional WAV reflection of the current two paths or unfolded plane unison."
            },
            "width": { "type": "integer", "minimum": 12, "maximum": MAX_TOOL_WIDTH, "description": "ASCII canvas width in columns (default 72)." },
            "height": { "type": "integer", "minimum": 8, "maximum": MAX_TOOL_HEIGHT, "description": "ASCII canvas height in rows (default 24)." }
        },
        "additionalProperties": false
    })
}

fn output_schema() -> Value {
    let string = json!({ "type": "string" });
    let integer = json!({ "type": "integer", "minimum": 0 });
    let next_schema = json!({
        "type": "object",
        "properties": {
            "tool": { "type": "string", "enum": ["pleccative"] },
            "arguments": request_schema()
        },
        "required": ["tool", "arguments"],
        "additionalProperties": false
    });
    json!({
        "type": "object",
        "properties": {
            "schema": { "type": "string", "enum": ["numinous.pleccative"] },
            "schemaVersion": { "type": "integer", "enum": [1] },
            "act": { "type": "integer", "minimum": 1, "maximum": 5 },
            "actTitle": string,
            "mode": { "type": "string", "enum": ["three_ray", "eisenstein_plane"] },
            "pair": {
                "type": "object",
                "properties": { "x": string, "y": string, "sum": string },
                "required": ["x", "y", "sum"],
                "additionalProperties": false
            },
            "grouping": {
                "type": "object",
                "properties": {
                    "tokens": { "type": "array", "items": string, "minItems": 3, "maxItems": 3 },
                    "leftMid": string,
                    "leftResult": string,
                    "rightMid": string,
                    "rightResult": string,
                    "splits": { "type": "boolean" },
                    "planeLeftMid": string,
                    "planeRightMid": string,
                    "planeResult": string
                },
                "required": [
                    "tokens", "leftMid", "leftResult", "rightMid", "rightResult",
                    "splits", "planeLeftMid", "planeRightMid", "planeResult"
                ],
                "additionalProperties": false
            },
            "rotation": {
                "type": "object",
                "properties": {
                    "dial": string,
                    "rotatedTokens": { "type": "array", "items": string, "minItems": 3, "maxItems": 3 },
                    "leftResult": string,
                    "rightResult": string,
                    "distributes": { "type": "boolean" },
                    "prompt": string
                },
                "required": ["dial", "rotatedTokens", "leftResult", "rightResult", "distributes", "prompt"],
                "additionalProperties": false
            },
            "guess": { "oneOf": [{ "type": "null" }, string] },
            "challenge": {
                "type": "object",
                "properties": {
                    "word": string,
                    "currentTree": integer,
                    "expression": string,
                    "value": string,
                    "neighbors": { "type": "array", "items": integer, "minItems": 4, "maxItems": 4 },
                    "visitedCount": integer,
                    "totalTrees": integer,
                    "distinctValuesSeen": { "type": "array", "items": string },
                    "revealed": { "type": "boolean" },
                    "graph": {
                        "oneOf": [
                            { "type": "null" },
                            {
                                "type": "object",
                                "properties": {
                                    "word": string,
                                    "nodeCount": integer,
                                    "edgeCount": integer
                                },
                                "required": ["word", "nodeCount", "edgeCount"],
                                "additionalProperties": false
                            }
                        ]
                    }
                },
                "required": [
                    "word", "currentTree", "expression", "value", "neighbors",
                    "visitedCount", "totalTrees", "distinctValuesSeen", "revealed", "graph"
                ],
                "additionalProperties": false
            },
            "render": string,
            "capsule": string,
            "audio": { "oneOf": [{ "type": "null" }, { "type": "object" }] },
            "audioOmission": { "oneOf": [{ "type": "null" }, { "type": "object" }] },
            "next": next_schema
        },
        "required": [
            "schema", "schemaVersion", "act", "actTitle", "mode", "pair", "grouping",
            "rotation", "guess", "challenge", "render", "capsule", "next"
        ],
        "additionalProperties": false
    })
}

pub(super) fn tool(args: &Value) -> Value {
    let mut session = if let Some(capsule) = args.get("capsule").and_then(Value::as_str) {
        match PleccativeSession::decode_capsule(capsule) {
            Ok(session) => session,
            Err(error) => return tool_error(&error.to_string()),
        }
    } else {
        PleccativeSession::new()
    };

    if let Some(act_val) = args.get("act").and_then(Value::as_u64) {
        let Ok(n) = u8::try_from(act_val) else {
            return tool_error("Argument 'act' must be between 1 and 5.");
        };
        match PleccativeAct::from_number(n) {
            Ok(act) => session.set_act(act),
            Err(error) => return tool_error(&error.to_string()),
        }
    }
    if let Some(preset) = args.get("preset").and_then(Value::as_str) {
        match preset {
            "default" => session.tokens = GroupingComparison::default_split_tokens(),
            "unit_rays" => session.tokens = GroupingComparison::unit_rays_tokens(),
            _ => return tool_error("Argument 'preset' must be 'default' or 'unit_rays'."),
        }
    }
    if let Some(pair) = args.get("pair").and_then(Value::as_array) {
        if pair.len() != 2 {
            return tool_error("Argument 'pair' requires two token strings.");
        }
        let (Some(a), Some(b)) = (pair[0].as_str(), pair[1].as_str()) else {
            return tool_error("Argument 'pair' items must be strings.");
        };
        match (ThreeRayValue::parse(a), ThreeRayValue::parse(b)) {
            (Ok(x), Ok(y)) => session.pair = (x, y),
            (Err(e), _) | (_, Err(e)) => return tool_error(&e.to_string()),
        }
    }
    if let Some(tokens) = args.get("tokens").and_then(Value::as_array) {
        if tokens.len() != 3 {
            return tool_error("Argument 'tokens' requires three token strings.");
        }
        let mut parsed = [ThreeRayValue::Zero; 3];
        for (slot, val) in parsed.iter_mut().zip(tokens.iter()) {
            let Some(raw) = val.as_str() else {
                return tool_error("Argument 'tokens' items must be strings.");
            };
            match ThreeRayValue::parse(raw) {
                Ok(v) => *slot = v,
                Err(error) => return tool_error(&error.to_string()),
            }
        }
        session.tokens = parsed;
    }
    if let Some(dial) = args.get("dial").and_then(Value::as_str) {
        match ThreeRayValue::parse(dial) {
            Ok(v) => session.dial = v,
            Err(error) => return tool_error(&error.to_string()),
        }
    }
    if let Some(guess) = args.get("guess").and_then(Value::as_str) {
        match ThirdOptionGuess::parse(guess) {
            Ok(g) => session.third_option_guess = Some(g),
            Err(error) => return tool_error(&error.to_string()),
        }
    }
    if let Some(plane) = args.get("plane").and_then(Value::as_bool) {
        session.plane_mode = plane;
    }
    if let Some(word) = args.get("word").and_then(Value::as_str) {
        match WordKind::parse(word) {
            Ok(kind) if kind != session.challenge.word() => {
                session.challenge = numinous_core::AssociahedronChallenge::new(kind);
            }
            Ok(_) => {}
            Err(error) => return tool_error(&error.to_string()),
        }
    }
    if let Some(target) = args.get("rotate").and_then(Value::as_u64)
        && let Err(error) = session.challenge.rotate_to(target as usize)
    {
        return tool_error(&error.to_string());
    }
    if args.get("undo").and_then(Value::as_bool) == Some(true)
        && let Err(error) = session.challenge.undo()
    {
        return tool_error(&error.to_string());
    }
    if args.get("reveal").and_then(Value::as_bool) == Some(true) {
        session.challenge.reveal();
    }

    let pair_sum = match session.pair_sum() {
        Ok(v) => v,
        Err(error) => return tool_error(&error.to_string()),
    };
    let grouping = match session.grouping() {
        Ok(g) => g,
        Err(error) => return tool_error(&error.to_string()),
    };
    let (rotated, distributes) = match session.rotated_grouping() {
        Ok(v) => v,
        Err(error) => return tool_error(&error.to_string()),
    };

    let width = args
        .get("width")
        .and_then(Value::as_u64)
        .unwrap_or(64)
        .clamp(12, MAX_TOOL_WIDTH) as usize;
    let height = args
        .get("height")
        .and_then(Value::as_u64)
        .unwrap_or(24)
        .clamp(8, MAX_TOOL_HEIGHT) as usize;
    let mut canvas = Canvas::new(width, height);
    render_pleccative(&session, &mut canvas);
    let render = canvas.to_text();

    let sound = pleccative_sound(&session);
    let wav = match audible::Wav::requested(args, &sound) {
        Ok(wav) => wav,
        Err(message) => return tool_error(&message),
    };
    let capsule = session.encode_capsule();
    let neighbors = session.challenge.neighbors();
    let next_args = if session.act.number() < 5 {
        json!({
            "capsule": capsule,
            "act": session.act.number() + 1,
        })
    } else {
        let next_tree = neighbors
            .iter()
            .copied()
            .find(|&n| !session.challenge.is_visited(n))
            .unwrap_or(neighbors[0]);
        json!({
            "capsule": capsule,
            "act": 5,
            "rotate": next_tree,
        })
    };

    let graph = session.challenge.revealed_graph().map(|g| {
        json!({
            "word": g.word.label(),
            "nodeCount": g.nodes.len(),
            "edgeCount": g.edges.len(),
        })
    });
    let distinct_seen: Vec<String> = session
        .challenge
        .distinct_values_seen()
        .into_iter()
        .map(|v| v.format_signed())
        .collect();

    let mut structured = json!({
        "schema": "numinous.pleccative",
        "schemaVersion": 1,
        "act": session.act.number(),
        "actTitle": session.act.title(),
        "mode": if session.plane_mode { "eisenstein_plane" } else { "three_ray" },
        "pair": {
            "x": session.pair.0.format_signed(),
            "y": session.pair.1.format_signed(),
            "sum": pair_sum.format_signed(),
        },
        "grouping": {
            "tokens": grouping.tokens.iter().map(|t| t.format_signed()).collect::<Vec<_>>(),
            "leftMid": grouping.left_mid.format_signed(),
            "leftResult": grouping.left_result.format_signed(),
            "rightMid": grouping.right_mid.format_signed(),
            "rightResult": grouping.right_result.format_signed(),
            "splits": grouping.splits,
            "planeLeftMid": grouping.plane_left_mid.label(),
            "planeRightMid": grouping.plane_right_mid.label(),
            "planeResult": grouping.plane_result.label(),
        },
        "rotation": {
            "dial": session.dial.format_signed(),
            "rotatedTokens": rotated.tokens.iter().map(|t| t.format_signed()).collect::<Vec<_>>(),
            "leftResult": rotated.left_result.format_signed(),
            "rightResult": rotated.right_result.format_signed(),
            "distributes": distributes,
            "prompt": RIDICULOUS_THIRD_OPTION_PROMPT,
        },
        "guess": session.third_option_guess.map(|g| g.id().to_string()),
        "challenge": {
            "word": session.challenge.word().label(),
            "currentTree": session.challenge.current_tree(),
            "expression": session.challenge.current_expression(),
            "value": session.challenge.current_value().format_signed(),
            "neighbors": neighbors.to_vec(),
            "visitedCount": session.challenge.visited_count(),
            "totalTrees": ASSOCIAHEDRON_NODE_COUNT,
            "distinctValuesSeen": distinct_seen,
            "revealed": session.challenge.is_graph_revealed(),
            "graph": graph,
        },
        "render": render,
        "capsule": capsule,
        "next": {
            "tool": "pleccative",
            "arguments": next_args,
        }
    });
    if wav.descriptor() != Value::Null {
        structured["audio"] = wav.descriptor();
    }
    if wav.omission() != Value::Null {
        structured["audioOmission"] = wav.omission();
    }

    let text = format!(
        "{}\n{}\nLeft: {} (mid {}) | Right: {} (mid {}) | Z[w]: {}\n42-tree walk ({}): tree {}/{ASSOCIAHEDRON_NODE_COUNT} ({}, {ASSOCIAHEDRON_EDGE_COUNT} edges total if revealed)\n\n{}",
        session.act.title(),
        session.act.summary(),
        grouping.left_result,
        grouping.left_mid,
        grouping.right_result,
        grouping.right_mid,
        grouping.plane_result.label(),
        session.challenge.word().label(),
        session.challenge.current_tree(),
        session.challenge.current_expression(),
        render.trim_end(),
    );
    wav.attach(tool_structured(&text, structured))
}
