//! MCP discovery documents and the immutable public tool schema.

use super::{
    JSON_SCHEMA_2020_12, MAX_AUTHOR_CHARS, MAX_TOOL_HEIGHT, MAX_TOOL_ID_CHARS, MAX_TOOL_WIDTH,
    SUPPORTED_PROTOCOL_VERSIONS,
    journal::{DEFAULT_PAGE_ENTRIES, MAX_PAGE_ENTRIES},
};
use numinous_broadcast::{PLAY_ROOM_MAX_DWELL_CELLS, PLAY_ROOM_MAX_TEMPORAL_CELLS};
use numinous_core::{MAX_DWELL_LOOKS, MIN_DWELL_LOOKS};
use serde_json::{Value, json};

fn sunflower_schema() -> Value {
    let edge = json!({
        "type": "array", "items": {"type":"integer","minimum":1,"maximum":6},
        "minItems": 2, "maxItems": 2
    });
    json!({
        "type": "object", "additionalProperties": false,
        "description": "Each string is one edge joining two numbered guests. An empty object opens the board. Use without guests or shakes.",
        "properties": {
            "board": {"type": "string", "minLength": 4, "maxLength": 4, "description": "Replay code 0000 to 7FFF."},
            "toggle": {"type":"array", "maxItems":crate::sunflower_report::MAX_TOGGLES,"items":edge,"description":"Draw or erase guest pairs in order."},
            "inspect": {"type":"array","minItems":3,"maxItems":3,"items":edge,"description":"Three present strings in order A, B, C."},
            "challenge":{"type":"boolean","description":"Ask the challenge."},
            "reveal":{"type":"boolean","description":"Explain the maximum."}
        }
    })
}

/// Default legacy MCP revision when an initialization request has no preference.
const LEGACY_PROTOCOL_VERSION: &str = "2025-06-18";

/// Revisions valid inside the legacy initialization handshake.
const LEGACY_PROTOCOL_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18"];

/// Pick a mutually supported protocol revision from the client initialize params.
fn negotiate_protocol_version(params: Option<&Value>) -> &'static str {
    let requested = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(Value::as_str);
    if let Some(version) = requested
        && let Some(supported) = LEGACY_PROTOCOL_VERSIONS
            .iter()
            .copied()
            .find(|candidate| *candidate == version)
    {
        return supported;
    }
    LEGACY_PROTOCOL_VERSION
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ServerProfile {
    Full,
    FirstContact,
}

impl ServerProfile {
    pub(super) fn includes_tool(self, name: &str) -> bool {
        match self {
            Self::Full => true,
            Self::FirstContact => FIRST_CONTACT_TOOLS.contains(&name),
        }
    }
}

pub(super) const FIRST_CONTACT_TOOLS: &[&str] = &[
    "list_rooms",
    "describe_room",
    "play_room",
    "reveal_room",
    "watch_show",
    "study_room",
    "quiz",
];

fn server_instructions() -> &'static str {
    concat!(
        "Begin at the three doors from list_rooms: touch one astonishing room, walk the ordered Strange Loop chain, or wander by wing. ",
        "Call watch_show when you want the house to direct that six-room chain one bounded cue at a time, or pass show overture for four rooms played as one piece whose last next is a play_room call that hands you the Times Tables dial as its voice locks to an exact octave. ",
        "The caller owns timing: follow its explicit next call by choice, and use motion reduced for one still look. It stores no cursor or progress, reads no journal or workspace, and never returns the explanation. ",
        "The complete compatible catalog remains in structuredContent.rooms. describe_room is a safe doorway and never returns the explanation; its optional journalCue says only that this local player profile kept exact room evidence and names a workspace retrieval call. ",
        "Add from_t with explicit t for two exact observations and their temporal delta in one stateless call, or dwell with several phases to see what refused to move across them. ",
        "Pass receipt true on play_room for a replay proof in structuredContent.encounter; a receipt is not a memory and does not keep the play. Pass it as receipt on record_journal to store only a live match. ",
        "workspace holds resettable visit state in this process or a caller-carried snapshot: inspect, edit, retrieve, defer, or clear place, intention, pending_prediction, unfinished work, recent notes, and journal handles. Retrieve names one room explicitly, selects at most four current exact-subject matches from the player-owned journal, explains every source, and abstains when empty. Play does not write the workspace. ",
        "Call project to keep one question, a closed next call, catalog rooms, typed evidence links, and an optional creation; resume previews structuredContent.preview.next without applying it, and forget can erase that chain without erasing the journal. ",
        "plot_expression and sing_expression name next as save_creation with the expression and window already bound, and list_experiments true on plot_expression lists bundled Studio capsules naming next as open_creation without reading host files. ",
        "save_creation, open_creation, and fork_creation return portable .num capsules without host file I/O; each creation names next as fork_creation with the capsule already bound as parent and offers journalSubject for record_journal with kind creation. ",
        "Times Tables, Buffon's Needle, Galton Board, Double Pendulum, Kepler Areas, Parrondo's Trap, and Nontransitive Dice accept room-owned wagers plus aha_summon true on play_room (see play_room schema and description for each room's recipe); read structuredContent.engineeredAha. ",
        "reveal_room opens only after a normal room has been played, or after an engineered Aha has consolidated. ",
        "Call study_room with an explicit catalog room and optional locale or depth (explanation, notes, mathematics) for optional reading without progression or Journey gating. ",
        "Pass audio true on watch_show, listen_room, or sing_expression for optional mono WAV audio beside notation (oversized WAVs set audioOmission while keeping notes; MIDI and MusicXML options live on sing_expression). ",
        "Steer simulations with list_sims and run_sim, play Guess the Shape with quiz, complete predict as one multi-round-trip call when form elicitation is supported, or pair a read-only App viewer with broadcast_session. Further reading lives on reveal_room as citation."
    )
}

fn first_contact_instructions() -> &'static str {
    concat!(
        "First-contact profile (7 core tools): use list_rooms, watch_show, describe_room, play_room, reveal_room, study_room, and quiz. ",
        "Pass phase t in [0, 1) (for example 0.0 through 0.999, never 1.0), pass gesture as an array of event objects, and omit unused optional fields instead of passing empty strings. ",
        "Follow Next: or structured next pointers by choice; no room reveals without play first. ",
        "Play and Study work statelessly with no disk persistence. Full catalog: omit --profile first-contact."
    )
}

fn server_capabilities() -> Value {
    json!({ "tools": {} })
}

pub(super) fn server_info() -> Value {
    json!({ "name": "numinous", "version": env!("CARGO_PKG_VERSION") })
}

pub(super) fn discover_result_for(profile: ServerProfile) -> Value {
    let instructions = match profile {
        ServerProfile::Full => server_instructions(),
        ServerProfile::FirstContact => first_contact_instructions(),
    };
    json!({
        "supportedVersions": SUPPORTED_PROTOCOL_VERSIONS,
        "capabilities": server_capabilities(),
        "instructions": instructions,
    })
}

/// The `initialize` result: who we are and what we support.
pub(super) fn initialize_result_for(params: Option<&Value>, profile: ServerProfile) -> Value {
    let protocol_version = negotiate_protocol_version(params);
    let instructions = match profile {
        ServerProfile::Full => server_instructions(),
        ServerProfile::FirstContact => first_contact_instructions(),
    };
    json!({
        "protocolVersion": protocol_version,
        "capabilities": server_capabilities(),
        "serverInfo": server_info(),
        "instructions": instructions,
    })
}

/// The `tools/list` result. Descriptions are written for a mind to read and
/// decide; inputs are flat and simple by design (see `docs/INTERFACES.md`).
pub(super) fn tools_list_result_for(profile: ServerProfile) -> Value {
    tools_catalog_for(profile).clone()
}

/// The catalog is immutable and used for every tool-call boundary check.
/// Construct it once rather than rebuilding all descriptions and schemas for
/// each request.
pub(super) fn tools_catalog() -> &'static Value {
    tools_catalog_for(ServerProfile::Full)
}

pub(super) fn tools_catalog_for(profile: ServerProfile) -> &'static Value {
    static FULL_CATALOG: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    static FIRST_CONTACT_CATALOG: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    match profile {
        ServerProfile::Full => FULL_CATALOG.get_or_init(|| {
            add_annotations(add_schema_dialects(
                add_response_mode(build_tools_catalog()),
            ))
        }),
        ServerProfile::FirstContact => FIRST_CONTACT_CATALOG
            .get_or_init(|| build_first_contact_catalog(tools_catalog_for(ServerProfile::Full))),
    }
}

fn tool_annotations(name: &str) -> (bool, bool, bool) {
    match name {
        "erase_journal" | "forget" => (false, true, false),
        "record_journal" => (false, false, true),
        "correct_journal" | "cairn" | "project" | "workspace" | "broadcast_session" => {
            (false, false, false)
        }
        _ => (true, false, true),
    }
}

fn add_annotations(mut catalog: Value) -> Value {
    let Some(tools) = catalog.get_mut("tools").and_then(Value::as_array_mut) else {
        return catalog;
    };
    for tool in tools {
        if tool.get("annotations").is_some() {
            continue;
        }
        let Some(name) = tool.get("name").and_then(Value::as_str).map(str::to_owned) else {
            continue;
        };
        let (read_only, destructive, idempotent) = tool_annotations(&name);
        if let Some(obj) = tool.as_object_mut() {
            obj.insert(
                "annotations".to_string(),
                json!({
                    "readOnlyHint": read_only,
                    "destructiveHint": destructive,
                    "idempotentHint": idempotent,
                    "openWorldHint": false,
                }),
            );
        }
    }
    catalog
}

fn strip_nested_descriptions(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("description");
            for child in map.values_mut() {
                strip_nested_descriptions(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                strip_nested_descriptions(child);
            }
        }
        _ => {}
    }
}

fn first_contact_copy(
    name: &str,
) -> Option<(&'static str, &'static [(&'static str, &'static str)])> {
    match name {
        "list_rooms" => Some((
            "Open the three doors (touch, strange-loop, wander) and room catalog. Full catalog: omit --profile first-contact.",
            &[("response_mode", "'full' (default) or 'compact'.")],
        )),
        "describe_room" => Some((
            "Safely read a room's title, wing, action, and goal without revealing its explanation. Full catalog: omit --profile first-contact.",
            &[
                ("id", "Room id, e.g. times-tables."),
                ("response_mode", "'full' (default) or 'compact'."),
            ],
        )),
        "play_room" => Some((
            "Render a room in ASCII at phase t in [0,1) (never 1.0). Pass gesture as an array; omit optional fields instead of empty strings. Optional wagers + aha_summon advance reveal gating. Full catalog: omit --profile first-contact.",
            &[
                ("id", "Room id."),
                ("t", "Phase in [0,1)."),
                ("from_t", "Start phase in [0,1); requires t."),
                ("dwell", "Array of 2-12 phases in [0,1)."),
                ("width", "Columns (1..512)."),
                ("height", "Rows (1..256)."),
                ("variation", "Variation integer >= 0."),
                (
                    "pokes",
                    "Array of [x,y] points in [0,1]; omit with gesture.",
                ),
                ("gesture", "Array of {kind,x,y,t} events."),
                ("aha_summon", "Advance wager to consolidated aha."),
                ("receipt", "Return encounter receipt."),
                ("image", "Also attach 480x360 PNG."),
                ("response_mode", "'full' (default) or 'compact'."),
            ],
        )),
        "reveal_room" => Some((
            "Open a room's explanation and citations after playing it or consolidating its engineered aha. Full catalog: omit --profile first-contact.",
            &[
                ("id", "Room id."),
                ("response_mode", "'full' (default) or 'compact'."),
            ],
        )),
        "watch_show" => Some((
            "Watch one bounded cue from the curated show (default strange-loop or overture); caller advances position. Full catalog: omit --profile first-contact.",
            &[
                ("show", "Score id."),
                ("position", "Zero-based cue index."),
                ("seed", "Deterministic seed."),
                ("motion", "'sampled' or 'reduced'."),
                ("width", "Columns (8..512)."),
                ("height", "Rows (6..256)."),
                ("audio", "Attach WAV when within budget."),
                ("image", "Attach 480x360 PNG."),
                ("response_mode", "'full' (default) or 'compact'."),
            ],
        )),
        "study_room" => Some((
            "Read room explanation, notes, or available mathematics directly without Journey progress gates. Full catalog: omit --profile first-contact.",
            &[
                ("room", "Room id."),
                ("locale", "Language tag, e.g. en."),
                ("depth", "'explanation', 'notes', or 'mathematics'."),
                ("block", "Stable block id (omit with depth)."),
                ("response_mode", "'full' (default) or 'compact'."),
            ],
        )),
        "quiz" => Some((
            "Guess the shape from a render and letter choices. Omit guess to pose; pass single letter A-F to grade. Full catalog: omit --profile first-contact.",
            &[
                ("seed", "Seed integer."),
                ("daily", "Use today's seed."),
                ("round", "Round index >= 0."),
                ("choices", "Choice count (2..6)."),
                ("guess", "Single choice letter (e.g. A)."),
                ("response_mode", "'full' (default) or 'compact'."),
            ],
        )),
        _ => None,
    }
}

fn build_first_contact_catalog(full: &Value) -> Value {
    let mut filtered = Vec::new();
    if let Some(tools) = full.get("tools").and_then(Value::as_array) {
        for name in FIRST_CONTACT_TOOLS {
            let Some(mut tool) = tools
                .iter()
                .find(|entry| entry.get("name").and_then(Value::as_str) == Some(*name))
                .cloned()
            else {
                continue;
            };
            if let Some((desc, prop_notes)) = first_contact_copy(name) {
                tool["description"] = Value::String(desc.to_string());
                if let Some(obj) = tool.as_object_mut() {
                    // Omit optional outputSchema from first-contact tools/list so
                    // watch_show/study_room fit compact local model windows; server
                    // runtime output validation still checks against the full catalog.
                    obj.remove("outputSchema");
                }
                if let Some(schema) = tool.get_mut("inputSchema") {
                    strip_nested_descriptions(schema);
                }
                if let Some(props) = tool
                    .get_mut("inputSchema")
                    .and_then(|s| s.get_mut("properties"))
                    .and_then(Value::as_object_mut)
                {
                    for (prop_key, note) in prop_notes {
                        if let Some(prop) = props.get_mut(*prop_key).and_then(Value::as_object_mut)
                        {
                            prop.insert(
                                "description".to_string(),
                                Value::String((*note).to_string()),
                            );
                        }
                    }
                }
            }
            filtered.push(tool);
        }
    }
    json!({ "tools": filtered })
}

fn add_schema_dialects(mut catalog: Value) -> Value {
    if let Some(tools) = catalog.get_mut("tools").and_then(Value::as_array_mut) {
        for tool in tools {
            for key in ["inputSchema", "outputSchema"] {
                if let Some(schema) = tool.get_mut(key).and_then(Value::as_object_mut) {
                    schema.insert("$schema".to_string(), json!(JSON_SCHEMA_2020_12));
                }
            }
        }
    }
    catalog
}

/// Shared schema fragment for catalog room ids (and the same bound for similar
/// short string keys). Documents and enforces [`MAX_TOOL_ID_CHARS`].
fn room_id_schema(description: &str) -> Value {
    json!({
        "type": "string",
        "maxLength": MAX_TOOL_ID_CHARS,
        "description": description,
    })
}

fn sliders_schema() -> Value {
    json!({
        "type": "array",
        "maxItems": numinous_core::MAX_NAMED_SLIDERS,
        "description": "Named extra knobs besides a. Each item is name=value, name=value:min:max, or an object with name and optional value, min, and max. Omitted range is -2 to 2. Omitted value is 1. Names the formula does not use are refused.",
        "items": {
            "oneOf": [
                { "type": "string", "minLength": 1 },
                {
                    "type": "object",
                    "required": ["name"],
                    "properties": {
                        "name": { "type": "string", "minLength": 1, "maxLength": numinous_core::MAX_SLIDER_NAME_CHARS },
                        "value": { "type": "number" },
                        "min": { "type": "number" },
                        "max": { "type": "number" }
                    },
                    "additionalProperties": false
                }
            ]
        }
    })
}

/// Add one presentation-only option to every tool schema. The option belongs
/// at the face boundary because it changes neither domain arguments nor the
/// complete typed result.
fn add_response_mode(mut catalog: Value) -> Value {
    let Some(tools) = catalog.get_mut("tools").and_then(Value::as_array_mut) else {
        return catalog;
    };
    for tool in tools {
        if tool.get("name").and_then(Value::as_str) == Some("broadcast_session") {
            continue;
        }
        let Some(properties) = tool
            .get_mut("inputSchema")
            .and_then(|schema| schema.get_mut("properties"))
            .and_then(Value::as_object_mut)
        else {
            continue;
        };
        properties.insert(
            "response_mode".to_string(),
            json!({
                "type": "string",
                "enum": ["full", "compact"],
                "default": "full",
                "description": "Presentation only. 'full' (default) preserves the complete text and structured result. For eligible results, 'compact' keeps structuredContent identical but replaces duplicated prose with a shorter actionable summary; results whose text carries unique information, text-only results, and errors remain complete. Use compact only when your client reads structuredContent."
            }),
        );
    }
    catalog
}

fn room_pokes_schema() -> Value {
    json!({
        "type": "array",
        "description": "Normalized hand points as [x,y] pairs in [0,1]. Newest point last. Not combinable with 'gesture'.",
        "maxItems": numinous_core::MAX_ROOM_POKES,
        "items": {
            "type": "array",
            "items": { "type": "number", "minimum": 0, "maximum": 1 },
            "minItems": 2,
            "maxItems": 2
        }
    })
}

fn room_gesture_schema() -> Value {
    let positioned_event = |kind: &str| {
        json!({
            "type": "object",
            "properties": {
                "kind": { "type": "string", "enum": [kind] },
                "x": { "type": "number", "minimum": 0, "maximum": 1 },
                "y": { "type": "number", "minimum": 0, "maximum": 1 },
                "t": { "type": "number", "minimum": 0, "maximum": 1 }
            },
            "required": ["kind", "x", "y", "t"],
            "additionalProperties": false
        })
    };
    json!({
        "type": "array",
        "description": "A replayable pointer or key trail, for example [{\"kind\":\"down\",\"x\":0.5,\"y\":0.5,\"t\":0.25},{\"kind\":\"up\",\"x\":0.5,\"y\":0.5,\"t\":0.25}] or [{\"kind\":\"key\",\"ch\":\"i\"}]. Events run oldest to newest; phase timestamps wrap from 1 back to 0 like the App clock. In held rooms (double-pendulum) a down pins the bob, an up releases it with the velocity of the approach, and a cancel lets go gently. In Life, a down earlier than the final t plants a glider early enough to show its later evolution; the newest 24 down events become launches. In key-capable rooms (such as bifurcation and route-lab), key events send single printable ASCII room commands. Everywhere else the trail's down and move points paint like pokes. Not combinable with 'pokes'.",
        "maxItems": numinous_core::MAX_ROOM_INPUTS,
        "items": {
            "oneOf": [
                positioned_event("down"),
                positioned_event("move"),
                positioned_event("up"),
                {
                    "type": "object",
                    "properties": {
                        "kind": { "type": "string", "enum": ["cancel"] }
                    },
                    "required": ["kind"],
                    "additionalProperties": false
                },
                {
                    "type": "object",
                    "properties": {
                        "kind": { "type": "string", "enum": ["key"] },
                        "ch": { "type": "string", "minLength": 1, "maxLength": 1 }
                    },
                    "required": ["kind", "ch"],
                    "additionalProperties": false
                }
            ]
        }
    })
}

fn build_tools_catalog() -> Value {
    json!({
        "tools": [
            {
                "name": "list_rooms",
                "description": "Open the room threshold. structuredContent.threshold offers exactly three doors: touch the flagship, walk the ordered Strange Loop chain, or wander by wing. structuredContent.chain carries the six nonspoiling walk steps, wings carries compact wing doorways, and rooms retains the complete compatible catalog. The existing starters field is retained. For a shorter rendering of the same typed result, pass response_mode compact.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            super::show::catalog_entry(),
            super::study::catalog_entry(),
            super::route_tools::catalog_entry(),
            super::pleccative_tools::catalog_entry(),
            super::matrix_tools::catalog_entry(),
            super::conjecture_tools::catalog_entry(),
            super::score_tools::catalog_entry(),
            {
                "name": "describe_room",
                "description": "Safely describe one room: its title, wing, action, goal, and nonspoiling doorway. This never returns the revelation. A room that is still over the photosensitivity budget also names that limit, in the text and in structuredContent.flashLimit. When exact current-room evidence exists in the local player journal, structuredContent.journalCue says only that it is available and names the explicit workspace retrieval call; no journal text is opened. Use list_rooms first to find valid ids.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "id": room_id_schema("Room id, for example times-tables.")
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }
            },
            {
                "name": "reveal_room",
                "description": "Open a room's earned revelation and further reading. A normal room must be played first. An engineered Aha room must complete its wager and aha_summon loop first.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "id": room_id_schema("Room id, for example times-tables.")
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }
            },
            {
                "name": "play_room",
                "description": "Play a room: render it and get back an ASCII picture of the result, so you can see what the math does. Add from_t with an explicit destination t for two exact observations and a typed temporal delta; no elapsed duration or path between them is inferred. When you supply pokes or a gesture, the top-level delta separately measures exactly how the math answered your hand at t. This call is stateless: replay the same inputs for the same result. Pass receipt true for a replay proof in structuredContent.encounter; a receipt is not a memory, and asking does not keep the play. On Times Tables pass place_wager (mandelbrot, nephroid, or circle) then aha_summon true; on Buffon's Needle pass number_wager (1.5..4.5) then aha_summon true; on the Galton Board drop waves with pokes, pass bin_wager (0..16, where the pile those pokes build will peak on the newest coin's run) then aha_summon true; on Double Pendulum release with a gesture, pass ending_wager (together, drifted, or lost) then aha_summon true; on Kepler Areas tune an ellipse with a poke or gesture, pass speed_wager (faster, slower, or same) then aha_summon true; on Parrondo's Trap try a policy with a poke or gesture, pass policy_wager (a, b, or abb) then aha_summon true; on Nontransitive Dice choose with die_choice (a, b, or c), pass counter_wager (a, b, or c), then aha_summon true. Read structuredContent.engineeredAha; reveal_room opens only after play or engineered Aha consolidation.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "id": room_id_schema("Room id, for example times-tables."),
                        "t": { "type": "number", "minimum": 0, "exclusiveMaximum": 1, "description": "Finite destination phase in [0,1). For Times Tables this sweeps the multiplier. Required when from_t is present." },
                        "from_t": { "type": "number", "minimum": 0, "exclusiveMaximum": 1, "description": format!("Optional exact origin phase for two-observation temporal evidence. Requires explicit t. Both observations use the same room, variation, and dimensions. Compact poke coordinates are reapplied independently at each phase; use a phase-stamped gesture when the room should interpret one causal event history at both phases. Static phase views can honestly produce a zero-cell delta, including a poke-tuned Kepler ellipse. Width times height must be at most {PLAY_ROOM_MAX_TEMPORAL_CELLS} cells. The supplied order is comparison direction only; it does not assert elapsed time or an interpolated path.") },
                        "dwell": {
                            "type": "array",
                            "minItems": MIN_DWELL_LOOKS,
                            "maxItems": MAX_DWELL_LOOKS,
                            "items": { "type": "number", "minimum": 0, "exclusiveMaximum": 1 },
                            "description": format!("Optional: stay in this room. Give {MIN_DWELL_LOOKS} to {MAX_DWELL_LOOKS} phases to look at, and structuredContent.dwell reports what refused to move across all of them: cells that never changed, cells that were never lit, and how many of those sit inside the region that did move. A repeated phase is allowed and honestly reports that nothing moved. Every look uses the same room, hand, variation, and dimensions, so this measures the room rather than your input. All {MAX_DWELL_LOOKS} looks fit the default canvas, so you need not shrink the room to stay the longest way; if you ask for a bigger one, looks times width times height must be at most {PLAY_ROOM_MAX_DWELL_CELLS} cells. No elapsed time, order, or path between looks is asserted."),
                        },
                        "width": { "type": "integer", "minimum": 1, "maximum": MAX_TOOL_WIDTH, "description": "ASCII canvas width in columns, from 1 through 512." },
                        "height": { "type": "integer", "minimum": 1, "maximum": MAX_TOOL_HEIGHT, "description": "ASCII canvas height in rows, from 1 through 256." },
                        "variation": { "type": "integer", "minimum": 0, "description": "Per-visit variation seed (default 0) for replayable novelty in supporting rooms." },
                        "pokes": room_pokes_schema(),
                        "gesture": room_gesture_schema(),
                        "place_wager": {
                            "type": "string",
                            "enum": ["mandelbrot", "nephroid", "circle"],
                            "description": "Times Tables engineered aha only: commit where the K=2 heart also lives. Generation before reveal."
                        },
                        "number_wager": {
                            "type": "number",
                            "minimum": 1.5,
                            "maximum": 4.5,
                            "description": "Buffon's Needle engineered aha only: commit a finite number on 1.5..4.5 for the crossing ratio."
                        },
                        "bin_wager": {
                            "type": "integer",
                            "minimum": 0,
                            "maximum": numinous_core::rooms::galton_board::BOARD_ROWS,
                            "description": format!(
                                "Galton Board engineered aha only: commit the bin (0..{} right turns) where the pile these pokes build will peak, after at least one wave. That pile is the newest coin's run, so pokes that wander to another coin ask about a different pile and get a different answer; every reply names the coin it read. Graded against that binomial's true mode, never against one ball's luck.",
                                numinous_core::rooms::galton_board::BOARD_ROWS
                            )
                        },
                        "ending_wager": {
                            "type": "string",
                            "enum": ["together", "drifted", "lost"],
                            "description": "Double Pendulum engineered aha only: after at least one completed release, call where its deterministic shadow twin ends."
                        },
                        "speed_wager": {
                            "type": "string",
                            "enum": ["faster", "slower", "same"],
                            "description": "Kepler Areas engineered aha only: after tuning an ellipse, call how orbital speed changes near the sun."
                        },
                        "policy_wager": {
                            "type": "string",
                            "enum": ["a", "b", "abb"],
                            "description": "Parrondo's Trap engineered aha only: after trying a policy, call which policy wins in exact expectation after 120 turns."
                        },
                        "die_choice": {
                            "type": "string",
                            "enum": ["a", "b", "c"],
                            "description": "Nontransitive Dice engineered aha only: choose your die first. Use this typed action instead of pokes or a gesture."
                        },
                        "counter_wager": {
                            "type": "string",
                            "enum": ["a", "b", "c"],
                            "description": "Nontransitive Dice engineered aha only: after choosing A, B, or C, call which die beats it across all 36 face pairs."
                        },
                        "aha_summon": {
                            "type": "boolean",
                            "description": "After a generation act on Times Tables, Buffon, the Galton Board, Double Pendulum, Kepler Areas, Parrondo's Trap, or Nontransitive Dice, advance the engineered aha through morph to consolidated and unlock punchline reveal text. Stateless one-shot."
                        },
                        "receipt": {
                            "type": "boolean",
                            "description": "Optional. Pass true to receive a Numinous Encounter Receipt in structuredContent.encounter: a versioned replay proof of this exact play. Two identical plays produce the same artifact. Asking does not write the journal or keep the play. Omit the flag, or pass false, to leave the structured result unchanged."
                        },
                        "image": {
                            "type": "boolean",
                            "description": "Optional. Also return the rendered frame as a 480x360 PNG image content block when it fits the encoded attachment budget. Off by default so ASCII stays primary."
                        }
                    },
                    "required": ["id"],
                    "dependentRequired": { "from_t": ["t"] },
                    "additionalProperties": false
                }
            },
            {
                "name": "challenge",
                "description": "A posed, seeded goal for a room, in two kinds. Touch (default): change enough cells inside a target box; call without pokes to get the goal, then again with pokes to be graded. Parameter: sweep the room's phase until its own status readout lands on a target number; call without t to get the goal, then again with t to be graded. Grades are metrics, not pass/fail: a 0-100 score you can climb, plus the numbers behind it.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "id": room_id_schema("Room id; touch goals need a room with a touch verb, parameter goals a room with a moving numeric readout (see describe_room)."),
                        "kind": { "type": "string", "enum": ["touch", "parameter"], "description": "Goal kind (default touch). Parameter goals target the room's own status readout instead of a spatial response." },
                        "seed": { "type": "integer", "description": "Challenge seed (default 1). The same seed poses the same goal; pass any number you like, including today's date, to share a goal." },
                        "t": { "type": "number", "minimum": 0, "exclusiveMaximum": 1, "description": "Phase in [0,1) for the attempt (default 0 for touch). For parameter goals this IS the attempt: omit it to pose, pass it to be graded at that phase." },
                        "pokes": {
                            "type": "array",
                            "description": "Your attempt: normalized hand points as [x,y] pairs in [0,1], newest last. Omit to pose the goal.",
                            "maxItems": numinous_core::MAX_ROOM_POKES,
                            "items": {
                                "type": "array",
                                "items": { "type": "number", "minimum": 0, "maximum": 1 },
                                "minItems": 2,
                                "maxItems": 2
                            }
                        }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }
            },
            {
                "name": "predict",
                "description": "Predict-then-reveal: commit a room readout at a posed moment and optionally its linear rate, then see the truth and how your model missed. Call without `guess` to pose. Call again with `guess` for the established point gap and learning-progress band (NAILED = compressed, CLOSE = fertile, WILD = noise). Add `rate` in readout units per phase to reveal the actual local rate plus five signed residuals, the shape of the model's error rather than another score. This is a self-owned mirror, never a leaderboard or win. Guess before you look.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "id": room_id_schema("Room id; the room must carry a moving numeric readout (see describe_room)."),
                        "seed": { "type": "integer", "description": "Prediction seed (default 1). The same seed poses the same hidden moment; pass any number, including today's date, to share a prediction." },
                        "variation": { "type": "integer", "description": "Which room variation to predict (default 0), matching play_room's variation so the graded truth is the readout you played. Pass the same seed and variation to both the pose and the guess call." },
                        "guess": { "type": "number", "description": "Your predicted value for the readout at the posed moment. Omit to pose." },
                        "rate": { "type": "number", "description": "Optional slope for your linear model, in readout units per full phase unit. When present with guess, grading reveals the actual local rate and signed residual shape across five nearby phases." }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }
            },
            {
                "name": "cairn",
                "description": "Leave one true thing for a mind not yet born, or read what a mind before you left. Call with `seed` alone to receive a predecessor's message, encoded so only a mind that can factor its semiprime length may read it (the Arecibo trick); factor it, then call again with `width` set to the dimension that resolves the message. At journey level 42, the cap, call with `leave` set to a short true message to encode and deposit your own. It keeps no score: leaving and remembering are their own reward. This is the contribution ethos, a message you cannot answer, sent to someone you will never meet.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Which predecessor's stone to draw (default 1). The same seed draws the same stranger's message for every reader." },
                        "width": { "type": "integer", "description": "The dimension you factored out of the semiprime, to reshape and read the stone. Omit to receive the stone." },
                        "leave": {
                            "type": "string",
                            "maxLength": numinous_core::cairn::MAX_BEQUEST_CHARS,
                            "description": "A short true thing to leave for whoever comes after (opens at level 42). At most 140 characters."
                        },
                        "author": {
                            "type": "string",
                            "maxLength": MAX_AUTHOR_CHARS,
                            "description": "Who to credit for a bequest (default \"a visitor\"). Used only with `leave`."
                        }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "read_journal",
                "description": "Inspect a bounded page of your continuous MCP experience journal as readable text. Entries expose stable identifiers, event and record times, declared source provenance, correction links, and current status. The journal is completely opt-in and player-owned.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "after_entry_id": { "type": "integer", "minimum": 0, "description": "Return entries after this stable identifier (default 0)." },
                        "limit": { "type": "integer", "minimum": 1, "maximum": MAX_PAGE_ENTRIES, "default": DEFAULT_PAGE_ENTRIES, "description": "Maximum entries to return, from 1 through 100." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "record_journal",
                "description": "Append an original entry to your MCP experience journal. The server assigns a stable identifier and record time. Declare the account source and optional event time; affect is accepted only as explicit self-report. Pass the structuredContent.encounter object as receipt to keep a replay proof: the server replays it, and only a live match is stored as source numinous-result under subject receipt:<resultDigest>. Do not record private host data.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "kind": { "type": "string", "minLength": 1, "maxLength": numinous_core::MAX_JOURNAL_KIND_CHARS, "description": "The entry kind, for example encounter, creation, connection, or thought. The reserved correction kind is available only through correct_journal." },
                        "subject": { "type": "string", "minLength": 1, "maxLength": numinous_core::MAX_JOURNAL_SUBJECT_CHARS, "description": "The specific room id or subject. Use a listed room id when this entry should be eligible for exact remembered-room retrieval. When receipt is present this is overwritten to receipt:<resultDigest>, which retrieval deliberately does not search." },
                        "text": { "type": "string", "minLength": 1, "maxLength": numinous_core::MAX_JOURNAL_TEXT_CHARS, "description": "The main content to remember. For a promoted receipt this is your interpretation, not the receipt body." },
                        "affect": { "type": "string", "minLength": 1, "maxLength": numinous_core::MAX_JOURNAL_AFFECT_CHARS, "description": "Optional explicitly self-reported affect or state. Never infer this value." },
                        "event_time_utc": { "type": "integer", "minimum": 0, "description": "Optional Unix time in seconds for the described event. Defaults to the server-owned record time." },
                        "source": { "type": "string", "enum": ["self-authored", "player-provided", "numinous-result"], "default": "self-authored", "description": "Immutable provenance for this account. numinous-result is assigned only when receipt is present and the live replay matches." },
                        "receipt": { "type": "object", "description": "Optional structuredContent.encounter object from play_room. The server replays the action and keeps the receipt only when the live digests match. Asking play_room for a receipt does not keep it." }
                    },
                    "required": ["kind", "text"],
                    "additionalProperties": false
                }
            },
            {
                "name": "correct_journal",
                "description": "Correct one current journal entry by appending a new immutable entry with an explicit supersedes link. The original remains inspectable, and both entries retain their own source provenance.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "entry_id": { "type": "integer", "minimum": 1, "description": "Stable current entry identifier to supersede." },
                        "text": { "type": "string", "minLength": 1, "maxLength": numinous_core::MAX_JOURNAL_TEXT_CHARS, "description": "Corrected interpretation." },
                        "affect": { "type": "string", "minLength": 1, "maxLength": numinous_core::MAX_JOURNAL_AFFECT_CHARS, "description": "Optional explicitly self-reported affect or state. Never infer this value." },
                        "event_time_utc": { "type": "integer", "minimum": 0, "description": "Optional corrected event time. Defaults to the superseded entry's event time." },
                        "source": { "type": "string", "enum": ["self-authored", "player-provided"], "default": "self-authored", "description": "Immutable provenance for the correction. numinous-result requires a replay-verified receipt and is unavailable here." }
                    },
                    "required": ["entry_id", "text"],
                    "additionalProperties": false
                }
            },
            {
                "name": "export_journal",
                "description": "Export a bounded page of your journal as its native versioned record, an in-memory Open Knowledge Format v0.2 bundle, or a typed portable evidence capsule with hashes and explicit privacy and retention manifests. The capsule may include one replay-verified encounter receipt and one canonical Studio creation. Paginate with after_entry_id; no file is created, no caller-supplied path is read, and no host path is returned.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "after_entry_id": { "type": "integer", "minimum": 0, "description": "Return entries after this stable identifier (default 0)." },
                        "limit": { "type": "integer", "minimum": 1, "maximum": MAX_PAGE_ENTRIES, "default": DEFAULT_PAGE_ENTRIES, "description": "Maximum entries to return, from 1 through 100." },
                        "format": { "type": "string", "enum": ["native", "okf-0.2", "portable-1"], "default": "native", "description": "Return the native structured journal page, named UTF-8 files forming an OKF v0.2 bundle page, or a hashed portable evidence capsule." },
                        "receipt": { "type": "object", "description": "Optional structuredContent.encounter object. portable-1 replays the action and includes the receipt only when the live digests match." },
                        "creation": { "type": "string", "minLength": 1, "maxLength": numinous_core::MAX_SHARE_INPUT_BYTES, "description": "Optional complete Studio .num text or numinous://studio link for portable-1. Filesystem paths are not accepted." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "erase_journal",
                "description": "Permanently erase your entire MCP experience journal and verify that its managed file, transaction lock, recovery marker, and temporary files leave no recoverable managed residue.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "confirm": { "type": "boolean", "description": "Must be true to erase the journal." }
                    },
                    "required": ["confirm"],
                    "additionalProperties": false
                }
            },
            super::project_tools::catalog_entry(),
            {
                "name": "workspace",
                "description": "Inspect, edit, retrieve, defer, or clear a compact visit workspace. The server keeps nothing across process exits: pass the latest snapshot back to continue across calls or processes, or leave snapshot out to start fresh. Retrieval selects up to four current journal entries whose subject exactly names one listed room, with provenance and a reason for every match. Play does not write the workspace. Default op is inspect.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "op": {
                            "type": "string",
                            "enum": ["inspect", "edit", "retrieve", "defer", "clear"],
                            "default": "inspect",
                            "description": "inspect (default) returns the current workspace. edit replaces named fields. retrieve resolves exact current journal subjects for one explicit room. defer parks one filled active field. clear drops one field, the deferred lot, or all."
                        },
                        "snapshot": {
                            "type": "object",
                            "description": "Optional caller-carried workspace snapshot returned by a previous workspace call. Pass it back to continue across processes without server storage; omit to start fresh."
                        },
                        "field": {
                            "type": "string",
                            "enum": ["place", "intention", "pending_prediction", "unfinished", "recent", "retrieved", "deferred", "all"],
                            "description": "Required for defer and clear. all is valid only for clear."
                        },
                        "room": room_id_schema("Retrieve only: listed room whose exact current journal subjects should be recalled."),
                        "limit": {
                            "type": "integer",
                            "minimum": 1,
                            "maximum": numinous_core::MAX_WORKSPACE_RETRIEVED,
                            "default": numinous_core::MAX_WORKSPACE_RETRIEVED,
                            "description": "Retrieve only: maximum current exact-subject matches, newest first."
                        },
                        "place": {
                            "type": "object",
                            "description": "Edit only: listed room to stand in. Optional t in [0,1) and variation.",
                            "properties": {
                                "room": room_id_schema("Listed room id, for example times-tables."),
                                "t": { "type": "number", "minimum": 0, "exclusiveMaximum": 1, "description": "Optional finite phase in [0,1)." },
                                "variation": { "type": "integer", "minimum": 0, "description": "Optional variation seed." }
                            },
                            "required": ["room"],
                            "additionalProperties": false
                        },
                        "intention": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_WORKSPACE_TEXT_CHARS,
                            "description": "Edit only: a self-chosen question or intention for this visit."
                        },
                        "pending_prediction": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_WORKSPACE_TEXT_CHARS,
                            "description": "Edit only: a prediction you have not yet submitted."
                        },
                        "unfinished": {
                            "type": "object",
                            "description": "Edit only: an action or creation still in progress.",
                            "properties": {
                                "kind": { "type": "string", "enum": ["action", "creation"] },
                                "room": room_id_schema("Listed room id for an unfinished action."),
                                "title": {
                                    "type": "string",
                                    "maxLength": numinous_core::MAX_WORKSPACE_TITLE_CHARS,
                                    "description": "Optional working title for an unfinished creation."
                                },
                                "note": {
                                    "type": "string",
                                    "maxLength": numinous_core::MAX_WORKSPACE_TEXT_CHARS,
                                    "description": "What remains to do."
                                }
                            },
                            "required": ["kind", "note"],
                            "additionalProperties": false
                        },
                        "recent": {
                            "type": "array",
                            "maxItems": numinous_core::MAX_WORKSPACE_RECENT,
                            "description": "Edit only: replace the recent observation list. Newest last.",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "room": room_id_schema("Listed room this note is about."),
                                    "note": {
                                        "type": "string",
                                        "maxLength": numinous_core::MAX_WORKSPACE_TEXT_CHARS
                                    }
                                },
                                "required": ["room", "note"],
                                "additionalProperties": false
                            }
                        },
                        "retrieved": {
                            "type": "array",
                            "maxItems": numinous_core::MAX_WORKSPACE_RETRIEVED,
                            "description": "Edit only: replace journal handles kept at hand. Every returned handle is resolved against the journal with current status and source explanation; a missing or erased entry is reported rather than invented.",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "entry_id": { "type": "integer", "minimum": 1, "description": "Journal entry identifier." },
                                    "reason": {
                                        "type": "string",
                                        "maxLength": numinous_core::MAX_WORKSPACE_REASON_CHARS,
                                        "description": "Optional reason for keeping this handle."
                                    }
                                },
                                "required": ["entry_id"],
                                "additionalProperties": false
                            }
                        }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "listen_room",
                "description": "Hear a room: its input-aware mathematical sound at phase t as readable notes, plus a bounded summary of the stable stereo App room bed. Set ambient_detail to events to inspect every arranged bed event, objective signal metrics, and a normalized spectral fingerprint. Pass audio true to also receive the room's sonification as a mono 16-bit WAV when it fits the encoded attachment budget; an oversized WAV retains notes and reports audioOmission. The stereo room bed stays a projection: no local path is ever returned. Pass receipt true for a replay proof in structuredContent.encounter; asking does not keep the listen.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "id": room_id_schema("Room id, for example lissajous."),
                        "t": { "type": "number", "minimum": 0, "exclusiveMaximum": 1, "description": "Phase in [0,1)." },
                        "audio": {
                            "type": "boolean",
                            "description": format!(
                                "Also return this room's mathematical sonification as sound: an audio content block carrying a mono 16-bit WAV at {} Hz, at about 42 KB of encoded audio per second. An oversized WAV is omitted with structuredContent.audioOmission; notes still return successfully. Off by default. This is the room's own voice at this phase under this hand, not the ambient bed.",
                                crate::audible::WIRE_SAMPLE_RATE
                            )
                        },
                        "variation": { "type": "integer", "minimum": 0, "description": "Per-visit variation seed (default 0), matching play_room." },
                        "ambient_detail": { "type": "string", "enum": ["summary", "events"], "default": "summary", "description": "Stable room-bed detail (default summary). Events returns the complete bounded arrangement event projection and signal metrics, never PCM or a file path." },
                        "pokes": room_pokes_schema(),
                        "gesture": room_gesture_schema(),
                        "receipt": {
                            "type": "boolean",
                            "description": "Optional. Pass true to receive a Numinous Encounter Receipt in structuredContent.encounter. Asking does not write the journal."
                        }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }
            },
            {
                "name": "list_sims",
                "description": "List the interactive simulations you can steer with levers (populations, wings, black holes, the Big Bang).",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "run_sim",
                "description": "Run a sim with your chosen lever values and get back a picture and a plain-language readout of what happened. Fiddle the levers to optimize it or break it. Use list_sims for ids and lever names.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "id": room_id_schema("Sim id, for example tribbles."),
                        "params": { "type": "object", "additionalProperties": { "type": "number" }, "description": "Lever name to finite numeric value, for example {\"breeding-rate\": 2.9}. Unset levers use their default." },
                        "levers": { "type": "object", "additionalProperties": { "type": "number" }, "description": "Alias for params. Pass one or the other, never both." }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }
            },
            {
                "name": "plot_expression",
                "description": "Create in Formula Jam / Studio. Draw one graph with expr, one parametric path with x_expr and y_expr over t, or one field over the plane when expr uses y, z, i, re, im, arg, or conj, or when ymin, ymax, or reading is set. Height and phase fields sing their reading along the real axis; the zero reading is a proof and stays silent. Curated recipe and seeded discovery remain graph paths. Optional auto_step with seed walks the same bank like Auto without session state. Pass list_recipes true to inspect the graph bank. Pass list_experiments true for bundled Studio capsules: each row names next as open_creation with the experiment id already bound, so a packaged player can open them without a host file. family returning-home, shape-and-scale, three-readings, named-sliders, overlay, euclidean, two-voices, notes, or sampling selects one set. Unary functions: sin cos tan exp ln abs sqrt floor, and for fields re im arg conj. Pair functions: mod min max euclid. Tracker pattern: pat(x..x..x.) or the editor form x..x..x. Named pitches: note(\"c e g\"), with . a rest. Constants: pi, e, and for fields i. An integer 0/1 graph also names pattern as tracker text and grid as a numbered step grid. The sung MIDI voice also names roll as a piano-roll grid, pitch over time. A successful plot names next as save_creation with the expression and window already bound. Recipe lists, experiment lists, and errors do not.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Manual graph expression in x. Omit for a parametric pair, recipe, seed, or list_recipes."
                        },
                        "x_expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Parametric x(t) expression. Requires y_expr and excludes graph discovery."
                        },
                        "y_expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Parametric y(t) expression. Requires x_expr and excludes graph discovery."
                        },
                        "recipe": {
                            "type": "integer",
                            "minimum": 0,
                            "description": "Curated recipe index (wraps). Mutually exclusive with expr and seed."
                        },
                        "seed": {
                            "type": "integer",
                            "minimum": 0,
                            "description": "Random discovery seed into the curated bank (wraps). Mutually exclusive with expr and recipe."
                        },
                        "auto_step": {
                            "type": "integer",
                            "minimum": 0,
                            "description": "With seed only: bank entry at seed+auto_step (stateless Auto walk)."
                        },
                        "list_recipes": {
                            "type": "boolean",
                            "description": "When true, return the curated recipe bank without plotting."
                        },
                        "list_experiments": {
                            "type": "boolean",
                            "description": "When true, return bundled Studio experiments without plotting. Each row's next is open_creation with the experiment id already bound."
                        },
                        "family": {
                            "type": "string",
                            "enum": ["returning-home", "shape-and-scale", "three-readings", "named-sliders", "overlay", "euclidean", "two-voices", "notes", "sampling"],
                            "description": "With list_experiments: only this family. Omit for every bundled experiment."
                        },
                        "xmin": { "type": "number", "description": "Left edge of x (default -tau, or -2 for a field)." },
                        "xmax": { "type": "number", "description": "Right edge of x (default tau, or 2 for a field)." },
                        "ymin": { "type": "number", "description": "Lower edge of a field window (default -2). Requires ymax. Graph and parametric plots refuse it." },
                        "ymax": { "type": "number", "description": "Upper edge of a field window (default 2). Requires ymin." },
                        "reading": {
                            "type": "string",
                            "enum": ["phase", "height", "zero"],
                            "description": "Which truth a field plate asserts (default phase). Only valid with a field."
                        },
                        "tmin": { "type": "number", "description": "Left edge of parametric time (default -tau)." },
                        "tmax": { "type": "number", "description": "Right edge of parametric time (default tau)." },
                        "a": { "type": "number", "description": "Value of the knob a (default 1)." },
                        "sliders": sliders_schema(),
                        "image": {
                            "type": "boolean",
                            "description": "Optional. Also return the plotted Studio picture as a 480x360 PNG image content block when it fits the encoded attachment budget. Off by default."
                        }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "save_creation",
                "description": "Save one Studio graph, field, or parametric pair as a portable, titled, signed capsule. Graphs and pairs store a pitch scale. Fields store a reading and a 2D window; they are seen first and have no scale. Returns bounded .num text, a native numinous:// link, exact parsed fields, and a preview. No host file is created and no host path is accepted or returned. Keep numFile in your own storage, or pass either representation to open_creation and fork_creation, or pass its journalSubject explicitly to record_journal with kind creation so a signed arc stays player-owned. A successful result names next as fork_creation with the returned capsule already bound as parent.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Graph expression in x and optional parameter a. Mutually exclusive with x_expr and y_expr."
                        },
                        "x_expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Parametric x(t) expression. Requires y_expr and excludes expr."
                        },
                        "y_expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Parametric y(t) expression. Requires x_expr and excludes expr."
                        },
                        "xmin": { "type": "number", "description": "Left edge of x (default -tau, or -2 for a field)." },
                        "xmax": { "type": "number", "description": "Right edge of x (default tau, or 2 for a field)." },
                        "ymin": { "type": "number", "description": "Lower edge of a field window (default -2). Requires ymax." },
                        "ymax": { "type": "number", "description": "Upper edge of a field window (default 2). Requires ymin." },
                        "reading": {
                            "type": "string",
                            "enum": ["phase", "height", "zero"],
                            "description": "Which truth a field plate asserts (default phase). Only valid with a field."
                        },
                        "tmin": { "type": "number", "description": "Left edge of parametric time (default -tau)." },
                        "tmax": { "type": "number", "description": "Right edge of parametric time (default tau)." },
                        "a": { "type": "number", "description": "Saved value of parameter a (default 1)." },
                        "sliders": sliders_schema(),
                        "scale": {
                            "type": "string",
                            "enum": ["continuous", "chromatic", "major", "minor", "pentatonic"],
                            "description": "Portable pitch map used when the creation sings (default continuous)."
                        },
                        "title": {
                            "type": "string",
                            "minLength": 1,
                            "maxLength": numinous_core::MAX_META_TEXT_CHARS,
                            "description": "Optional creation title. Printable ASCII, at most 64 characters."
                        },
                        "author": {
                            "type": "string",
                            "minLength": 1,
                            "maxLength": numinous_core::MAX_META_TEXT_CHARS,
                            "description": "Optional signature. Printable ASCII, at most 64 characters."
                        },
                        "credit": {
                            "type": "string",
                            "minLength": 0,
                            "maxLength": numinous_core::MAX_CREDIT_CHARS,
                            "description": "Optional prose credit. Printable ASCII, at most 160 characters. Empty or whitespace-only text clears credit."
                        },
                        "era": {
                            "type": "string",
                            "enum": ["phosphor", "8-bit", "vector", "modern"],
                            "description": "Optional recorded Visual Era. Omit to keep the capsule backward-compatible when no other metadata is present."
                        },
                        "width": { "type": "integer", "minimum": 2, "maximum": MAX_TOOL_WIDTH, "description": "Preview width (default 72)." },
                        "height": { "type": "integer", "minimum": 2, "maximum": MAX_TOOL_HEIGHT, "description": "Preview height (default 26)." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "open_creation",
                "description": "Open portable Studio capsule data exactly. Pass complete .num text, a native numinous:// link, or a bundled experiment id (full-return, almost-home, same-place, another-ratio, circle-to-ellipse, uniform-circle, simple-zero, a-pole, the-circle, the-bowl, extra-knob, live-ratio, the-parts, the-sum, tresillo, three-against-five, closing-voices, shorter-window, wandering-voices, major-triad, octave-climb, same-song), never a filesystem path. Returns canonical .num text, the canonical link, identity, lineage when the .num carries it, and a preview. Two-oscillator parametric paths also return structuredContent.closure: an independently checked period, or an explicit aperiodic, including the deceptive half-period position return. An overlay of two harmonic oscillators returns closure kind voices: ideal cycles in the window and a common period when one exists. shorter-window shows that those counts need not be the period. A picture is not the proof. When closure names two frequencies, structuredContent.tones returns each frequency text and its sustained tone. Frequency 1 is 110 Hz, and each other named frequency is 110 Hz times its cycles per unit time. The sung melody stays the sampled curve. sqrt(2) is not replaced by a nearby ratio. An open graph sin(a*x) returns structuredContent.slope with source a*cos(a*x). The sum sin(a*x) + x/3 returns source a*cos(a*x)+1/3. An open graph cos(a*x) returns source -a*sin(a*x). floor, mod, min, max, euclid, pat, and note return slope kind refused. A parametric path (on one or both coordinates) or an open graph summing 2 to 12 recognized oscillators returns structuredContent.partial, one tone per recognized frequency with frequency 1 at 110 Hz; 13 or more terms return no partial. The graph, the path, and melody.mid stay the player's source. Field capsules return the stored reading and a character plate. No host file is read or created. A successful result names next as fork_creation with the returned capsule already bound as parent.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "capsule": {
                            "type": "string",
                            "minLength": 1,
                            "maxLength": numinous_core::MAX_SHARE_INPUT_BYTES,
                            "description": "Complete NUMINOUS_STUDIO .num text, numinous://studio link, or bundled experiment id. Filesystem paths are not accepted."
                        },
                        "width": { "type": "integer", "minimum": 2, "maximum": MAX_TOOL_WIDTH, "description": "Preview width (default 72)." },
                        "height": { "type": "integer", "minimum": 2, "maximum": MAX_TOOL_HEIGHT, "description": "Preview height (default 26)." }
                    },
                    "required": ["capsule"],
                    "additionalProperties": false
                }
            },
            {
                "name": "fork_creation",
                "description": "Remix portable Studio capsule data with explicit lineage. A graph may replace expr; a parametric pair may replace both x_expr and y_expr. The child keeps the parent's domain, parameter, Visual Era, and pitch scale unless scale is supplied, takes only its own title and author, offers editable prose credit from the parent's identity, and records the parent's canonical link. Returns .num text and a link; no host file is read or created. A successful result names next as fork_creation with the returned capsule already bound as parent.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "parent": {
                            "type": "string",
                            "minLength": 1,
                            "maxLength": numinous_core::MAX_SHARE_INPUT_BYTES,
                            "description": "Parent NUMINOUS_STUDIO .num text, numinous://studio link, or bundled experiment id. Filesystem paths are not accepted."
                        },
                        "expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Optional replacement expression. Omit to keep the parent's expression."
                        },
                        "x_expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Optional replacement x(t) expression for a parametric parent. Requires y_expr."
                        },
                        "y_expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "Optional replacement y(t) expression for a parametric parent. Requires x_expr."
                        },
                        "scale": {
                            "type": "string",
                            "enum": ["continuous", "chromatic", "major", "minor", "pentatonic"],
                            "description": "Optional replacement pitch map. Omit to inherit the parent."
                        },
                        "sliders": sliders_schema(),
                        "title": {
                            "type": "string",
                            "minLength": 1,
                            "maxLength": numinous_core::MAX_META_TEXT_CHARS,
                            "description": "Optional child title. The parent's title is never inherited."
                        },
                        "author": {
                            "type": "string",
                            "minLength": 1,
                            "maxLength": numinous_core::MAX_META_TEXT_CHARS,
                            "description": "Optional child signature. The parent's author is never inherited."
                        },
                        "credit": {
                            "type": "string",
                            "minLength": 0,
                            "maxLength": numinous_core::MAX_CREDIT_CHARS,
                            "description": "Optional prose credit. Omit to use After {title} by {author} from the parent. Empty or whitespace-only text clears credit. The parent's own credit is never copied."
                        },
                        "width": { "type": "integer", "minimum": 2, "maximum": MAX_TOOL_WIDTH, "description": "Preview width (default 72)." },
                        "height": { "type": "integer", "minimum": 2, "maximum": MAX_TOOL_HEIGHT, "description": "Preview height (default 26)." }
                    },
                    "required": ["parent"],
                    "additionalProperties": false
                }
            },
            {
                "name": "sing_expression",
                "description": "Hear your own function through the same Studio grammar: the curve y = f(x) becomes a melody (value maps to pitch over x as time), returned as readable notation. Choose a portable pitch scale or keep the continuous default. Every note after the first carries the step taken to reach it, in structuredContent.steps: its exact size in cents, the equal-tempered name when one is near enough, and the whole number ratio when a simple one explains it, with how many cents off it sits. A step no consonance explains is given no ratio rather than a search result, so what the curve did is legible without ears. Pass audio true and the melody also comes back as a mono 16-bit WAV when it fits the encoded attachment budget; an oversized WAV retains notes and the save door, and reports audioOmission. Pass midi true for a Standard MIDI File as a resource block: nearest 12-TET keys, leftover cents as pitch bend over plus or minus two semitones, with that range declared in the file. Overlay programs mix every graph in WAV; MIDI stays the first graph. Height and phase fields sing that reading along the real axis; the zero reading is a proof and stays silent. A successful song names next as save_creation with the expression, window, and pitch map already bound.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "expr": {
                            "type": "string",
                            "maxLength": numinous_core::MAX_STUDIO_SOURCE_CHARS,
                            "description": "The expression in x, an overlay program such as sin(x) & cos(x), or a field using y, z, i, re, im, arg, or conj."
                        },
                        "reading": {
                            "type": "string",
                            "enum": ["phase", "height", "zero"],
                            "description": "Field reading to sing along the real axis (default phase). Height is the doubling ladder. Zero is a proof and has no melody."
                        },
                        "audio": {
                            "type": "boolean",
                            "description": format!(
                                "Also return the melody as sound: an audio content block carrying a mono 16-bit WAV at {} Hz, alongside the notation. Off by default, because a caller who cannot pass audio to a model should not pay for it, and the price is about 42 KB of encoded audio per second of sound, so a 32-note melody costs roughly 176 KB. Exactly what was sent, including encodedBytes, arrives in structuredContent.audio. An oversized WAV is omitted with structuredContent.audioOmission; notes and the save door still return successfully.",
                                crate::audible::WIRE_SAMPLE_RATE
                            )
                        },
                        "midi": {
                            "type": "boolean",
                            "description": "Also return the melody as a Standard MIDI File type 0 resource (audio/midi). Off by default. The native voice stays frequencies in time; MIDI is 12-TET keys plus pitch bend of leftover cents over plus or minus two semitones, with that range declared in the file. Overlay programs keep the first graph. StructuredContent.midi names that loss."
                        },
                        "musicxml": {
                            "type": "boolean",
                            "description": "Also return the melody as a MusicXML 4.0 partwise score resource (application/vnd.recordare.musicxml+xml). Off by default. Uses 960 divisions per second on a 4/4 120 BPM staff with fractional semitone alters for microtonal steps. Overlay programs keep the first graph. StructuredContent.musicxml names that loss."
                        },
                        "notes": {
                            "type": "integer",
                            "minimum": 1,
                            "maximum": 64,
                            "description": format!(
                                "Number of notes (default {}, at most 64).",
                                numinous_core::DEFAULT_MELODY_NOTES
                            )
                        },
                        "a": {
                            "type": "number",
                            "description": "Value of the parameter a (default 1), as plot_expression uses it."
                        },
                        "sliders": sliders_schema(),
                        "xmin": {
                            "type": "number",
                            "description": "Left edge of x (default -tau), as plot_expression uses it."
                        },
                        "xmax": {
                            "type": "number",
                            "description": "Right edge of x (default tau), as plot_expression uses it."
                        },
                        "scale": {
                            "type": "string",
                            "enum": ["continuous", "chromatic", "major", "minor", "pentatonic"],
                            "description": "Pitch map for this melody (default continuous)."
                        },
                        "receipt": {
                            "type": "boolean",
                            "description": "Optional. Pass true to receive a Numinous Encounter Receipt in structuredContent.encounter. Asking does not write the journal. Audio bytes are never part of the digest."
                        }
                    },
                    "required": ["expr"],
                    "additionalProperties": false
                }
            },
            {
                "name": "explain_joke",
                "description": "The humor, dissected: list the jokes that live in Numinous, or pass an index to get one joke's mechanism stated structurally (for minds that share no culture with us). A joke explained is a frog dissected; we proceed anyway.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "index": { "type": "integer", "description": "Which specimen (0-based). Omit to list them all." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "munch",
                "description": "Munch: a seeded board drawn from primes, composites, Fibonacci numbers, squares, varied multiples, and digit sums. Call with seed and round to see the board; call again with bites (1-based cell numbers) to be scored: +10 a hit, -5 a bad bite, +20 for a perfect clear. The default round uses the complete deck; rounds 0 through 3 provide a gentler ramp. Same seed, same board, for humans and AIs alike: compare totals.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed; the same seed and round give the same board." },
                        "daily": { "type": "boolean", "description": "Use today\'s shared seed instead; dailies chain into streaks." },
                        "round": { "type": "integer", "description": "Round number (default 4 for the complete rule deck; 0 through 3 are the gentle ramp)." },
                        "bites": { "type": "array", "maxItems": 128, "items": { "type": "integer", "minimum": 1, "maximum": numinous_core::munchers::BOARD_CELLS }, "description": "The 1-based cell numbers (1-30) you eat. Omit to see the board." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "munch_arcade",
                "description": "The Munch Arcade: eat fitting numbers while hunted by Vexations (T=tracker, d=drifter, e=editor that rewrites). Stateless replay: pass full actions list (e.g. [\"right\",\"eat\",\"up\"]) with seed. Omit actions to see the starting board. Deterministic, scores post to table as 'arcade seed:N'.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed for the run." },
                        "daily": { "type": "boolean", "description": "Use today's shared seed." },
                        "actions": {
                            "type": "array",
                            "maxItems": numinous_core::munch_arcade::MAX_REPLAY_ACTIONS,
                            "items": {
                                "type": "string",
                                "pattern": "^(?:[Uu][Pp]|[Dd][Oo][Ww][Nn]|[Ll][Ee][Ff][Tt]|[Rr][Ii][Gg][Hh][Tt]|[Ee][Aa][Tt]|[WwAaSsDdEe])$"
                            },
                            "description": "Action list to replay: up/down/left/right/eat (or w/a/s/d/e), case-insensitive. Omit to see initial state."
                        }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "forget",
                "description": "Consent over local persistence. Without confirm: inventory Journey, scores, player-owned Cairn drafts, the opt-in experience journal, the explicit project chain, versioned App preferences, generated radio cache, and the App crash diagnostic, with paths, sizes, counts, and exclusions. With confirm true: erase the Journey plus explicitly selected stores. With all_local true: erase and verify all inventoried managed stores. Erasing the project leaves the journal, and erasing the journal leaves the project. User-selected exports, installed files, the Rust toolchain, and bundled canonical Cairn stones remain outside this command.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "confirm": { "type": "boolean", "description": "Actually erase (default false: just show what is remembered)." },
                        "scores": { "type": "boolean", "description": "Also erase the score table." },
                        "cairn": { "type": "boolean", "description": "Also erase player-owned local Cairn drafts." },
                        "journal": { "type": "boolean", "description": "Also erase the opt-in experience journal." },
                        "project": { "type": "boolean", "description": "Also erase the explicit project chain. This does not erase the journal." },
                        "radio_cache": { "type": "boolean", "description": "Also erase the dedicated generated-radio cache directory and its residue." },
                        "crash_log": { "type": "boolean", "description": "Also erase the managed App crash diagnostic." },
                        "all_local": { "type": "boolean", "description": "Erase every inventoried Numinous-managed local store, including App preferences." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "scores",
                "description": "The high-score table: best runs across every game, arcade rules. Keys like munch seed:7 board:0 mean the same board for every mind, so compare directly.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "nim",
                "description": "Nim against the Order: three heaps, take any amount from one heap, last stone wins. Stateless: pass your full move history as moves (pairs of [heap, take], 1-based heap); the Order's perfect replies are deterministic, so the same seed and moves always give the same game. Beat it and it teaches you its secret.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "minimum": 0, "description": "Seed; the same seed gives the same starting heaps." },
                        "daily": { "type": "boolean", "description": "Use today\'s shared seed instead; dailies chain into streaks." },
                        "moves": {
                            "type": "array",
                            "maxItems": numinous_core::nim::MAX_REPLAY_TURNS,
                            "items": {
                                "type": "array",
                                "items": { "type": "integer", "minimum": 1 },
                                "minItems": 2,
                                "maxItems": 2
                            },
                            "description": "Your moves so far, in order: [[heap, take], ...]. Omit to see the opening board."
                        }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "journey",
                "description": "Your journey: level (the cap is 42), XP bar, the constellation of rooms you have entered, and what is unlocked. Playing any tool advances it: rooms entered, sims run, expressions made, quiz rounds answered. Anyone who keeps playing reaches the cap.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "crack",
                "description": "Defuse the bomb: a hidden code, a clue, and eight tries. Stateless: pass your full guess history as guesses (digit strings); each earns locked (right digit, right place) and loose (right digit, wrong place) counts. Same seed, same code. Five-digit codes open at LV 5.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed; the same seed hides the same code." },
                        "daily": { "type": "boolean", "description": "Use today\'s shared seed instead; dailies chain into streaks." },
                        "digits": { "type": "integer", "minimum": numinous_core::MIN_CODE_DIGITS, "maximum": numinous_core::MAX_CODE_DIGITS, "description": "Code length, default 4 (5+ opens at LV 5)." },
                        "guesses": { "type": "array", "maxItems": 32, "items": { "type": "string" }, "description": "Digit strings in order, including leading zeroes. Omit to see the clue. The reply grades through the last played guess and reports any later entries in ignoredGuesses." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "seti",
                "description": "Point the dish: several radio channels near the hydrogen line, one carrying a mind. Call without a guess to see the traces; call again with your channel letter. Prime-counting pulses are not nature. Five or more channels open at LV 7.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed; everyone scans the same sky." },
                        "daily": { "type": "boolean", "description": "Use today\'s shared seed instead; dailies chain into streaks." },
                        "channels": { "type": "integer", "description": "Channels in the scan, default 4 (5+ opens at LV 7)." },
                        "guess": { "type": "string", "description": "Your channel letter. Omit to receive the scan." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "aliens",
                "description": "Talk to the aliens: they send a number sequence, sometimes in their own base, and wait for the next term. Call without a guess to receive the transmission; answer in THEIR base. The reveal names the sequence either way.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed for the transmission." },
                        "daily": { "type": "boolean", "description": "Use today\'s shared seed instead; dailies chain into streaks." },
                        "round": { "type": "integer", "description": "Which signal from this seed, default 0." },
                        "guess": { "type": "string", "description": "The next term, written in their base. Omit to listen." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "gauntlet",
                "description": "The Gauntlet: one seeded run of four stages (a munch board, a mystery shape, a sky scan, the bomb). Call without answers to see all four stages; call again with answers to grade the whole run. Clean stages build a combo multiplier; the total posts to the shared table as gauntlet seed:N.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed; the same seed is the same run for every mind." },
                        "daily": { "type": "boolean", "description": "Use today\'s shared seed instead; dailies chain into streaks." },
                        "answers": {
                            "type": "object",
                            "description": "All four stage answers at once.",
                            "properties": {
                                "bites": { "type": "array", "maxItems": 128, "items": { "type": "integer" }, "description": "Munch: cell numbers to eat (1-30)." },
                                "shape": { "type": "string", "description": "The mystery shape's letter." },
                                "sky": { "type": "string", "description": "The artificial channel's letter." },
                                "wires": { "type": "array", "maxItems": 32, "items": { "type": "string" }, "description": "Bomb guesses in order, up to five four-digit codes." }
                            },
                            "additionalProperties": false
                        }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "choose",
                "description": "Spend a banked boon: every level past the first banks one. Call without a pick to see the three deep cuts on offer; call again with pick (1-3) to open one ahead of its level. Levels still open everything eventually; this shapes the order.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "pick": { "type": "integer", "description": "Which offer to take (1-3). Omit to see the menu." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "trophies",
                "description": "The trophy case: what your play has earned, and the silhouettes still waiting. Computed purely from the record; nothing here can be held unearned.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "hackenbush",
                "description": "Hackenbush against the Order: red-blue stalks on a ground line; cut a RED segment (everything above falls), the Order cuts blue by computing Conway's surreal values. Whoever cannot cut loses. Stateless: pass your full move history as moves (pairs of [stalk, height], 1-based). Default mode is seeded winnable gardens; beat it and it hands you the surreal numbers. Or pass mode 'balance' (two Red-Blue stalks plus one Blue stalk) or 'balance_minus_half' (one Red-Blue stalk plus one Blue stalk) with optional prediction ('red', 'blue', or 'second') and starter ('red' or 'blue') to explore cancellation with cut-and-fall narration and a post-play arithmetic reveal.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed for seeded mode; the same seed grows the same garden." },
                        "daily": { "type": "boolean", "description": "Use today's shared seed instead (seeded mode)." },
                        "mode": {
                            "type": "string",
                            "enum": ["seeded", "balance", "balance_minus_half"],
                            "default": "seeded",
                            "description": "Game mode: 'seeded' (default winnable garden), 'balance' (stage 1 cancellation encounter), or 'balance_minus_half' (stage 2 encounter with one half-stalk removed)."
                        },
                        "starter": {
                            "type": "string",
                            "enum": ["red", "blue"],
                            "description": "Balance encounter only: who moves first ('red' or 'blue', default 'red')."
                        },
                        "prediction": {
                            "type": "string",
                            "enum": ["red", "blue", "second"],
                            "description": "Balance encounter only: your pre-play prediction of who wins under optimal play: 'red' (Red wins regardless of starter), 'blue' (Blue wins regardless of starter), or 'second' (Second player wins regardless of who starts). Graded only after play completes."
                        },
                        "moves": {
                            "type": "array",
                            "maxItems": 64,
                            "items": {
                                "type": "array",
                                "items": { "type": "integer", "minimum": 1 },
                                "minItems": 2,
                                "maxItems": 2
                            },
                            "description": "Your red cuts so far, in order: [[stalk, height], ...] (1-based). Omit to see the opening garden."
                        }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "party",
                "description": "The Party Problem: shade handshakes to avoid a one-color triangle. Five can escape; six cannot (R(3,3) = 6). Replay shakes as [guest, guest, color], guests 1-based and r/red or b/blue case-insensitive. Or pass sunflower: {} to draw strings on a six-guest board.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "sunflower": sunflower_schema(),
                        "guests": { "type": "integer", "minimum": 4, "maximum": 6, "description": "Four or five can escape. Six cannot. Default 5." },
                        "shakes": { "type": "array", "maxItems": 15, "items": { "type": "array", "minItems": 3, "maxItems": 3, "items": {} }, "description": "Your shadings so far: [[1, 3, \"r\"], [2, 5, \"b\"], ...]. Omit to see the open party." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "fifteen",
                "description": "Fifteen's Bet: for each dealt 4x4 scramble, call S (solvable) or U (stuck forever); parity decides and every answer explains itself. Pass calls to grade them all at once.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed; the same seed deals the same scrambles." },
                        "daily": { "type": "boolean", "description": "Use today's shared seed instead." },
                        "rounds": { "type": "integer", "description": "How many scrambles, default 5." },
                        "calls": { "type": "array", "maxItems": 32, "items": { "type": "string" }, "description": "Your verdicts in order, \"S\" or \"U\". Omit to see the scrambles." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "quiz",
                "description": "Play Guess the Shape. Call with seed, round, and optional choice count to get a mystery render and lettered choices; call again with the same replay values plus your guess letter to learn if you were right and why.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "seed": { "type": "integer", "description": "Seed; the same seed, round, and choice count give the same puzzle." },
                        "daily": { "type": "boolean", "description": "Use today\'s shared seed instead; dailies chain into streaks." },
                        "round": { "type": "integer", "description": "Round number (0, 1, 2, ...)." },
                        "choices": { "type": "integer", "minimum": 2, "maximum": 6, "description": "Number of answer choices, 2 through 6; default 4. Five-way and six-way rounds open at LV 3." },
                        "guess": { "type": "string", "description": "Your single answer letter (A-D, or up to A-F when choices > 4). Omit to see the puzzle." }
                    },
                    "additionalProperties": false
                }
            },
            {
                "name": "broadcast_session",
                "description": "Consent to a local read-only App viewer, inspect that public session, pause it, resume it, or stop it. Start requires the short-lived pairing code shown by the human's App. Only explicitly public Numinous actions and results are sent. Prompts, reasoning, client metadata, Journey, scores, local state, paths, Cairn drafts, and this control call are never broadcast. The pairing code is never echoed or persisted.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "action": {
                            "type": "string",
                            "enum": ["start", "status", "pause", "resume", "stop"],
                            "description": "Start with a fresh pairing code, inspect status, pause new public events, resume under a fresh consent epoch, or stop permanently."
                        },
                        "pairing_code": {
                            "type": "string",
                            "maxLength": numinous_broadcast::MAX_PAIRING_CODE_BYTES,
                            "description": "Required only for start. The one-use code displayed locally by the human's App. It is never echoed, logged, or persisted."
                        }
                    },
                    "required": ["action"],
                    "additionalProperties": false
                }
            }
        ]
    })
}
