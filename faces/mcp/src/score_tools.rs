//! Bounded read-only MCP projection for deterministic 5-second gesture scores (`#552`).

use numinous_core::{GestureScore, RoomInput, ScoreEvent};
use serde_json::{Value, json};

use super::{tool_error, tool_structured};

pub(super) fn catalog_entry() -> Value {
    json!({
        "name": "gesture_score",
        "title": "Gesture-Score Performance Capsule",
        "description": "Replay or fork a deterministic five-second (up to 300 frames at 60 FPS) clock-locked gesture performance capsule across any catalog room without disk I/O during rendering.",
        "annotations": {
            "readOnlyHint": true,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false
        },
        "inputSchema": {
            "type": "object",
            "properties": {
                "room": {
                    "type": "string",
                    "maxLength": super::MAX_TOOL_ID_CHARS,
                    "description": "Target room id, for example times-tables, lorenz, or littlewood-ultraflat."
                },
                "variation": { "type": "integer", "minimum": 0, "default": 0, "description": "Deterministic per-visit room variation seed." },
                "total_frames": { "type": "integer", "minimum": 1, "maximum": numinous_core::MAX_SCORE_FRAMES, "default": 120, "description": "Capsule length in frames at 60 FPS (1..=300)." },
                "frame": { "type": "integer", "minimum": 0, "maximum": numinous_core::MAX_SCORE_FRAMES - 1, "default": 0, "description": "Zero-based frame index to render." },
                "split_frame": { "type": "integer", "minimum": 0, "maximum": numinous_core::MAX_SCORE_FRAMES - 1, "description": "Optional frame index to fork/remix with additional events after split_frame." },
                "events": {
                    "type": "array",
                    "description": "Timed pointer or key input events along the 60 FPS score timeline.",
                    "maxItems": numinous_core::MAX_SCORE_EVENTS,
                    "items": {
                        "type": "object",
                        "properties": {
                            "frame": { "type": "integer", "minimum": 0, "maximum": numinous_core::MAX_SCORE_FRAMES - 1 },
                            "kind": { "type": "string", "enum": ["down", "move", "up", "cancel", "key"] },
                            "x": { "type": "number", "minimum": 0, "maximum": 1 },
                            "y": { "type": "number", "minimum": 0, "maximum": 1 },
                            "t": { "type": "number", "minimum": 0, "maximum": 1 },
                            "ch": { "type": "string", "minLength": 1, "maxLength": 1 }
                        },
                        "required": ["frame", "kind"],
                        "additionalProperties": false
                    }
                },
                "title": { "type": "string", "maxLength": numinous_core::MAX_SCORE_META_CHARS, "description": "Optional bounded human title for the gesture score." },
                "author": { "type": "string", "maxLength": numinous_core::MAX_SCORE_META_CHARS, "description": "Optional bounded author label recorded in the score." },
                "parent_digest": { "type": "string", "minLength": 64, "maxLength": 64, "description": "Optional 64-hex SHA-256 parent score digest for forked scores." },
                "width": { "type": "integer", "minimum": 8, "maximum": 256, "default": 64, "description": "Rendered ASCII frame width in columns." },
                "height": { "type": "integer", "minimum": 6, "maximum": 128, "default": 24, "description": "Rendered ASCII frame height in rows." }
            },
            "required": ["room"],
            "additionalProperties": false
        },
        "outputSchema": {
            "type": "object",
            "properties": {
                "schema": { "type": "string" },
                "schemaVersion": { "type": "integer" },
                "room": { "type": "string" },
                "totalFrames": { "type": "integer" },
                "frame": { "type": "integer" },
                "phase": { "type": "number" },
                "digest": { "type": "string" },
                "frameDigest": { "type": "string" },
                "noteCount": { "type": "integer" },
                "render": { "type": "string" },
                "next": {
                    "type": "object",
                    "properties": {
                        "tool": { "type": "string", "enum": ["gesture_score"] },
                        "arguments": { "type": "object" }
                    },
                    "required": ["tool", "arguments"]
                }
            },
            "required": ["schema", "schemaVersion", "room", "totalFrames", "frame", "phase", "digest", "frameDigest", "noteCount", "render", "next"]
        }
    })
}

fn parse_events(raw: Option<&Value>) -> Result<Vec<ScoreEvent>, String> {
    let Some(items) = raw.and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    if items.len() > numinous_core::MAX_SCORE_EVENTS {
        return Err(format!(
            "gesture score accepts at most {} events",
            numinous_core::MAX_SCORE_EVENTS
        ));
    }
    let mut events = Vec::with_capacity(items.len());
    for item in items {
        let Some(obj) = item.as_object() else {
            return Err("score event must be an object".to_string());
        };
        let frame = obj
            .get("frame")
            .and_then(Value::as_u64)
            .and_then(|v| u16::try_from(v).ok())
            .ok_or_else(|| "event frame must be valid integer".to_string())?;
        let kind = obj
            .get("kind")
            .and_then(Value::as_str)
            .ok_or_else(|| "event missing kind".to_string())?;
        let input = match kind {
            "down" | "move" | "up" => {
                let x = obj
                    .get("x")
                    .and_then(Value::as_f64)
                    .ok_or("event missing x")?;
                let y = obj
                    .get("y")
                    .and_then(Value::as_f64)
                    .ok_or("event missing y")?;
                let t = obj
                    .get("t")
                    .and_then(Value::as_f64)
                    .ok_or("event missing t")?;
                match kind {
                    "down" => RoomInput::PointerDown { x, y, t },
                    "move" => RoomInput::PointerMove { x, y, t },
                    _ => RoomInput::PointerUp { x, y, t },
                }
            }
            "cancel" => RoomInput::PointerCancel,
            "key" => {
                let raw_ch = obj
                    .get("ch")
                    .and_then(Value::as_str)
                    .ok_or("key event missing ch")?;
                let mut chars = raw_ch.chars();
                let ch = match (chars.next(), chars.next()) {
                    (Some(c), None) => c,
                    _ => return Err("key event ch must be a single character".to_string()),
                };
                RoomInput::Key { ch }
            }
            other => return Err(format!("unknown event kind '{other}'")),
        };
        events.push(ScoreEvent { frame, input });
    }
    Ok(events)
}

fn parse_opt_u16(args: &Value, field: &str, default: Option<u16>) -> Result<Option<u16>, String> {
    match args.get(field) {
        None => Ok(default),
        Some(v) => v
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| format!("'{field}' must be an unsigned 16-bit integer")),
    }
}

fn parse_opt_usize(args: &Value, field: &str, default: usize) -> Result<usize, String> {
    match args.get(field) {
        None => Ok(default),
        Some(v) => v
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| format!("'{field}' must be an unsigned integer")),
    }
}

pub(super) fn tool(args: &Value) -> Value {
    let Some(room) = args.get("room").and_then(Value::as_str) else {
        return tool_error("Missing required string argument 'room'.");
    };
    let variation = match args.get("variation") {
        None => 0,
        Some(v) => match v.as_u64() {
            Some(n) => n,
            None => return tool_error("'variation' must be an unsigned integer."),
        },
    };
    let total_frames = match parse_opt_u16(args, "total_frames", Some(120)) {
        Ok(Some(n)) => n,
        Ok(None) => 120,
        Err(err) => return tool_error(&err),
    };
    let frame = match parse_opt_u16(args, "frame", Some(0)) {
        Ok(Some(n)) => n,
        Ok(None) => 0,
        Err(err) => return tool_error(&err),
    };
    let split_frame = match parse_opt_u16(args, "split_frame", None) {
        Ok(s) => s,
        Err(err) => return tool_error(&err),
    };
    let events = match parse_events(args.get("events")) {
        Ok(ev) => ev,
        Err(err) => return tool_error(&err),
    };
    let title = args
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_string);
    let author = args
        .get("author")
        .and_then(Value::as_str)
        .map(str::to_string);
    let parent_digest = args
        .get("parent_digest")
        .and_then(Value::as_str)
        .map(str::to_string);

    let score = if let Some(split) = split_frame {
        let base_events: Vec<ScoreEvent> = events
            .iter()
            .filter(|e| e.frame <= split)
            .cloned()
            .collect();
        let remix_events: Vec<ScoreEvent> =
            events.into_iter().filter(|e| e.frame > split).collect();
        let base =
            match GestureScore::new(room, variation, total_frames, base_events, None, None, None) {
                Ok(s) => s,
                Err(err) => return tool_error(&err),
            };
        match base.fork_from_frame(split, remix_events, title, author) {
            Ok(s) => s,
            Err(err) => return tool_error(&err),
        }
    } else {
        match GestureScore::new(
            room,
            variation,
            total_frames,
            events,
            title,
            author,
            parent_digest,
        ) {
            Ok(s) => s,
            Err(err) => return tool_error(&err),
        }
    };

    let width = match parse_opt_usize(args, "width", 64) {
        Ok(w) => w,
        Err(err) => return tool_error(&err),
    };
    let height = match parse_opt_usize(args, "height", 24) {
        Ok(h) => h,
        Err(err) => return tool_error(&err),
    };
    let rendered = match score.render_frame(frame, width, height) {
        Ok(r) => r,
        Err(err) => return tool_error(&err),
    };
    let next_frame = if frame + 1 < total_frames {
        frame + 1
    } else {
        0
    };
    let text = format!(
        "GestureScore {} | frame {}/{} (t={:.3}) | digest={} | frameDigest={}\n\n{}",
        score.room_id,
        frame,
        total_frames,
        rendered.phase,
        &score.digest[..12],
        &rendered.frame_digest[..12],
        rendered.ascii,
    );
    tool_structured(
        &text,
        json!({
            "schema": score.schema,
            "schemaVersion": score.schema_version,
            "room": score.room_id,
            "variation": score.variation,
            "totalFrames": score.total_frames,
            "frame": rendered.frame,
            "phase": rendered.phase,
            "digest": score.digest,
            "parentDigest": score.parent_digest,
            "frameDigest": rendered.frame_digest,
            "status": rendered.status,
            "noteCount": rendered.note_count,
            "render": rendered.ascii,
            "next": {
                "tool": "gesture_score",
                "arguments": {
                    "room": score.room_id,
                    "total_frames": score.total_frames,
                    "frame": next_frame,
                }
            }
        }),
    )
}
