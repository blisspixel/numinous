//! CLI command adapter for Pleccative Play (`numinous pleccative`).

use std::path::Path;

use numinous_core::{
    ASSOCIAHEDRON_EDGE_COUNT, ASSOCIAHEDRON_NODE_COUNT, Canvas, GroupingComparison, PleccativeAct,
    PleccativeSession, RIDICULOUS_THIRD_OPTION_PROMPT, ThirdOptionGuess, ThreeRayValue, WordKind,
    render_pleccative,
};
use serde_json::{Value, json};

/// Options parsed for `numinous pleccative`.
#[derive(Debug, Default, clap::Args)]
pub(super) struct PleccativeArgs {
    /// Active act number (1 through 5).
    #[arg(long)]
    pub(super) act: Option<u8>,
    /// Act 1 pairwise tokens (pass two tokens, e.g. --pair=-3 --pair=+5).
    #[arg(long)]
    pub(super) pair: Option<Vec<String>>,
    /// Act 2-4 locked three tokens.
    #[arg(long)]
    pub(super) tokens: Option<Vec<String>>,
    /// Token preset (default or unit_rays).
    #[arg(long)]
    pub(super) preset: Option<String>,
    /// Act 3 rotation dial token.
    #[arg(long)]
    pub(super) dial: Option<String>,
    /// Act 3 optional guess (third_ray, zero, or swap).
    #[arg(long)]
    pub(super) guess: Option<String>,
    /// Switch to Eisenstein plane `Z[omega]` addition (true or false).
    #[arg(long)]
    pub(super) plane: Option<bool>,
    /// Act 5 42-tree word (abcabc or bcabca).
    #[arg(long)]
    pub(super) word: Option<String>,
    /// Act 5 target tree index to rotate to.
    #[arg(long)]
    pub(super) rotate: Option<usize>,
    /// Act 5 neighbor slot (0..=3) to rotate to.
    #[arg(long)]
    pub(super) neighbor: Option<usize>,
    /// Undo the last 42-tree rotation.
    #[arg(long)]
    pub(super) undo: bool,
    /// Explicitly reveal the 42-node / 84-edge graph summary.
    #[arg(long)]
    pub(super) reveal: bool,
    /// Optional NUMINOUS_PLECCATIVE 1 capsule string.
    #[arg(long)]
    pub(super) capsule: Option<String>,
    /// Emit structured JSON.
    #[arg(long)]
    pub(super) json: bool,
    /// Export portable capsule to a new file.
    #[arg(long)]
    pub(super) out: Option<std::path::PathBuf>,
    /// ASCII canvas width.
    #[arg(long, default_value_t = 64)]
    pub(super) width: usize,
    /// ASCII canvas height.
    #[arg(long, default_value_t = 24)]
    pub(super) height: usize,
}

pub(super) fn report(args: PleccativeArgs, color: bool) -> Result<String, String> {
    let mut session = if let Some(raw) = args.capsule.as_deref() {
        PleccativeSession::decode_capsule(raw).map_err(|e| e.to_string())?
    } else {
        PleccativeSession::new()
    };

    if let Some(act_num) = args.act {
        let act = PleccativeAct::from_number(act_num).map_err(|e| e.to_string())?;
        session.set_act(act);
    }
    if let Some(preset) = args.preset.as_deref() {
        match preset {
            "default" => session.tokens = GroupingComparison::default_split_tokens(),
            "unit_rays" | "abc" => session.tokens = GroupingComparison::unit_rays_tokens(),
            other => {
                return Err(format!(
                    "unknown preset '{other}'; expected default or unit_rays"
                ));
            }
        }
    }
    if let Some(pair) = args.pair.as_ref() {
        if pair.len() != 2 {
            return Err("--pair requires two tokens".into());
        }
        session.pair = (
            ThreeRayValue::parse(&pair[0]).map_err(|e| e.to_string())?,
            ThreeRayValue::parse(&pair[1]).map_err(|e| e.to_string())?,
        );
    }
    if let Some(tokens) = args.tokens.as_ref() {
        if tokens.len() != 3 {
            return Err("--tokens requires three tokens".into());
        }
        session.tokens = [
            ThreeRayValue::parse(&tokens[0]).map_err(|e| e.to_string())?,
            ThreeRayValue::parse(&tokens[1]).map_err(|e| e.to_string())?,
            ThreeRayValue::parse(&tokens[2]).map_err(|e| e.to_string())?,
        ];
    }
    if let Some(dial) = args.dial.as_deref() {
        session.dial = ThreeRayValue::parse(dial).map_err(|e| e.to_string())?;
    }
    if let Some(guess) = args.guess.as_deref() {
        session.third_option_guess =
            Some(ThirdOptionGuess::parse(guess).map_err(|e| e.to_string())?);
    }
    if let Some(plane) = args.plane {
        session.plane_mode = plane;
    }
    if let Some(word) = args.word.as_deref() {
        let kind = WordKind::parse(word).map_err(|e| e.to_string())?;
        if kind != session.challenge.word() {
            session.challenge = numinous_core::AssociahedronChallenge::new(kind);
        }
    }
    if let Some(slot) = args.neighbor {
        let neighbors = session.challenge.neighbors();
        let target = *neighbors.get(slot).ok_or("neighbor slot must be 0..=3")?;
        session
            .challenge
            .rotate_to(target)
            .map_err(|e| e.to_string())?;
    } else if let Some(target) = args.rotate {
        session
            .challenge
            .rotate_to(target)
            .map_err(|e| e.to_string())?;
    }
    if args.undo {
        session.challenge.undo().map_err(|e| e.to_string())?;
    }
    if args.reveal {
        session.challenge.reveal();
    }

    let pair_sum = session.pair_sum().map_err(|e| e.to_string())?;
    let grouping = session.grouping().map_err(|e| e.to_string())?;
    let (rotated, distributes) = session.rotated_grouping().map_err(|e| e.to_string())?;
    let capsule_out = session.encode_capsule();

    if let Some(out) = args.out.as_deref() {
        write_capsule_new(out, capsule_out.as_bytes())?;
    }

    let mut canvas = Canvas::new(args.width.clamp(12, 160), args.height.clamp(8, 64));
    render_pleccative(&session, &mut canvas);
    let render = canvas.to_text();

    if args.json {
        let graph = session.challenge.revealed_graph().map(|g| {
            json!({
                "word": g.word.label(),
                "nodeCount": g.nodes.len(),
                "edgeCount": g.edges.len(),
            })
        });
        let value = json!({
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
            "challenge": {
                "word": session.challenge.word().label(),
                "currentTree": session.challenge.current_tree(),
                "expression": session.challenge.current_expression(),
                "value": session.challenge.current_value().format_signed(),
                "neighbors": session.challenge.neighbors(),
                "visitedCount": session.challenge.visited_count(),
                "totalTrees": ASSOCIAHEDRON_NODE_COUNT,
                "revealed": session.challenge.is_graph_revealed(),
                "graph": graph,
            },
            "capsule": capsule_out,
            "render": render,
        });
        return serde_json::to_string_pretty(&value).map_err(|e| e.to_string());
    }

    let mut out_lines = Vec::new();
    let mode_tag = if session.plane_mode {
        "Eisenstein plane Z[omega] (1 + w + w^2 = 0)"
    } else {
        "Three-ray cancellation arithmetic"
    };
    out_lines.push(format!("{} [{}]", session.act.title(), mode_tag));
    out_lines.push(session.act.summary().to_string());
    if color {
        out_lines.push(String::new());
    }
    out_lines.push(format!(
        "Act 1 pair: {} + {} = {}",
        session.pair.0, session.pair.1, pair_sum
    ));
    out_lines.push(format!(
        "Tokens: [{}]",
        grouping
            .tokens
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out_lines.push(format!(
        "Left  ({} + {}) + {} = {} + {} = {}",
        grouping.tokens[0],
        grouping.tokens[1],
        grouping.tokens[2],
        grouping.left_mid,
        grouping.tokens[2],
        grouping.left_result
    ));
    out_lines.push(format!(
        "Right {} + ({} + {}) = {} + {} = {}",
        grouping.tokens[0],
        grouping.tokens[1],
        grouping.tokens[2],
        grouping.tokens[0],
        grouping.right_mid,
        grouping.right_result
    ));
    out_lines.push(format!(
        "Plane Z[omega]: both groupings = {} (left mid {}, right mid {})",
        grouping.plane_result.label(),
        grouping.plane_left_mid.label(),
        grouping.plane_right_mid.label()
    ));
    out_lines.push(format!(
        "Dial {} (distributes={distributes}): left={}, right={}",
        session.dial, rotated.left_result, rotated.right_result
    ));
    if session.act == PleccativeAct::TheRotationDial {
        out_lines.push(format!("Question: {RIDICULOUS_THIRD_OPTION_PROMPT}"));
    }
    out_lines.push(format!(
        "42-tree walk ({}): node {}/{ASSOCIAHEDRON_NODE_COUNT} [visited {}] {} = {}, neighbors {:?}",
        session.challenge.word().label(),
        session.challenge.current_tree(),
        session.challenge.visited_count(),
        session.challenge.current_expression(),
        session.challenge.current_value(),
        session.challenge.neighbors()
    ));
    if session.challenge.revealed_graph().is_some() {
        out_lines.push(format!(
            "Graph revealed: {ASSOCIAHEDRON_NODE_COUNT} trees, {ASSOCIAHEDRON_EDGE_COUNT} undirected rotation edges."
        ));
    }
    if let Some(path) = args.out.as_deref() {
        out_lines.push(format!(
            "Saved capsule to {}.",
            numinous_core::display_safe(&path.to_string_lossy())
        ));
    }
    out_lines.push(String::new());
    out_lines.push(render.trim_end().to_string());
    Ok(out_lines.join("\n"))
}

fn write_capsule_new(out: &Path, bytes: &[u8]) -> Result<(), String> {
    let _ = Value::Null;
    super::studio::write_create_new(out, bytes)
}
