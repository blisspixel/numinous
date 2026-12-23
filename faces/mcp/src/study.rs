//! Read-only MCP access to shared room study, without Journey admission.

use numinous_core::{
    room_by_id,
    study::{
        MAX_STUDY_BLOCK_ID_BYTES, MAX_STUDY_LOCALE_BYTES, StudyDepth, StudyFallback, StudyRequest,
        StudyTranslationStatus,
    },
};
use serde_json::{Value, json};

use super::{study_json, tool_error, tool_structured};

pub(super) fn catalog_entry() -> Value {
    json!({
        "name": "study_room",
        "title": "Study a room",
        "description": "Read optional room study directly. No visit, level, wager, consolidation, or reading progress is required or awarded. Choose explanation (default), notes, or mathematics, or open one returned stable block id. Explanation and notes exist for every room. An authored mathematics treatment is written for only a few rooms so far, so structuredContent.authoredDepthRooms names them on every response and a refusal names them too; do not probe the catalog room by room. Unavailable depths and blocks return an error; notes never substitute for mathematics. Studying Lissajous also names structuredContent.construction as Returning home, with next already bound as a plot_expression list of the bundled capsules; other rooms omit it. A room that is still over the photosensitivity budget names that limit in the text and in structuredContent.flashLimit, and other rooms omit the field. Text and structured content preserve scientific notation and references. Language and translation availability are explicit for the document and each block; Japanese is a reviewed draft for the Lissajous pilot, with English fallback elsewhere.",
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
                    "type": "string", "minLength": 1,
                    "maxLength": super::MAX_TOOL_ID_CHARS,
                    "description": "Explicit catalog room id, for example lissajous."
                },
                "locale": {
                    "type": "string", "minLength": 1,
                    "maxLength": MAX_STUDY_LOCALE_BYTES,
                    "default": "en",
                    "description": "Explicit study-language request, for example en or ja-JP. Core validates its bounded language-tag grammar. Each block reports the actual text language and any fallback."
                },
                "depth": {
                    "type": "string",
                    "enum": StudyDepth::ALL.into_iter().map(study_json::depth_name).collect::<Vec<_>>(),
                    "description": "Explanation is the default when neither depth nor block is supplied. Cannot be combined with block. Missing mathematics is an error."
                },
                "block": {
                    "type": "string", "minLength": 1, "maxLength": MAX_STUDY_BLOCK_ID_BYTES,
                    "description": "One exact stable room-qualified id from availableBlocks, for example lissajous.recurrence. No earlier reading is required. Cannot be combined with depth."
                }
            },
            "required": ["room"],
            "not": { "required": ["depth", "block"] },
            "additionalProperties": false
        },
        "outputSchema": output_schema()
    })
}

fn locale_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "requested": { "type": "string" },
            "resolved": { "type": "string" },
            "fallback": { "oneOf": [
                { "type": "null" },
                { "type": "string", "enum": [
                    study_json::fallback_name(StudyFallback::ParentLanguage),
                    study_json::fallback_name(StudyFallback::TranslationUnavailable)
                ] }
            ] }
        },
        "required": ["requested", "resolved", "fallback"],
        "additionalProperties": false
    })
}

fn depth_schema() -> Value {
    json!({
        "type": "string",
        "enum": StudyDepth::ALL.into_iter().map(study_json::depth_name).collect::<Vec<_>>()
    })
}

fn part_schema() -> Value {
    json!({
        "oneOf": [
            {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["paragraph"] },
                    "runs": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "kind": { "type": "string", "enum": ["text", "math"] },
                                "text": { "type": "string" }
                            },
                            "required": ["kind", "text"], "additionalProperties": false
                        }
                    }
                },
                "required": ["kind", "runs"], "additionalProperties": false
            },
            {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["equation"] },
                    "notation": { "type": "string" }
                },
                "required": ["kind", "notation"], "additionalProperties": false
            },
            {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["reference"] },
                    "description": { "type": "string" },
                    "source": {
                        "type": "object",
                        "properties": {
                            "id": { "type": "string" },
                            "title": { "type": "string" },
                            "url": { "type": "string" }
                        },
                        "required": ["id", "title", "url"], "additionalProperties": false
                    }
                },
                "required": ["kind", "description", "source"], "additionalProperties": false
            }
        ]
    })
}

fn block_schema(include_parts: bool) -> Value {
    let mut schema = json!({
        "type": "object",
        "properties": {
            "id": { "type": "string" },
            "title": { "type": "string" },
            "depth": depth_schema(),
            "locale": locale_schema(),
            "translation": { "type": "string", "enum": [
                study_json::translation_name(StudyTranslationStatus::Original),
                study_json::translation_name(StudyTranslationStatus::ReviewedDraft)
            ] }
        },
        "required": ["id", "title", "depth", "locale", "translation"],
        "additionalProperties": false
    });
    if include_parts {
        schema["properties"]["parts"] = json!({ "type": "array", "items": part_schema() });
        schema["required"]
            .as_array_mut()
            .expect("fixed schema required array")
            .push(json!("parts"));
    }
    schema
}

fn output_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "schema": { "type": "string", "enum": [study_json::STUDY_SCHEMA] },
            "schemaVersion": { "type": "integer", "enum": [study_json::STUDY_SCHEMA_VERSION] },
            "room": { "type": "string" },
            "selection": { "oneOf": [
                {
                    "type": "object",
                    "properties": {
                        "kind": { "type": "string", "enum": ["depth"] },
                        "depth": depth_schema()
                    },
                    "required": ["kind", "depth"], "additionalProperties": false
                },
                {
                    "type": "object",
                    "properties": {
                        "kind": { "type": "string", "enum": ["block"] },
                        "block": { "type": "string" }
                    },
                    "required": ["kind", "block"], "additionalProperties": false
                }
            ] },
            "locale": {
                "description": "Preferred document language; each block reports its actual text language separately.",
                "type": "object",
                "properties": locale_schema()["properties"].clone(),
                "required": ["requested", "resolved", "fallback"],
                "additionalProperties": false
            },
            "contentLocales": { "type": "array", "items": { "type": "string" } },
            "availableDepths": { "type": "array", "items": depth_schema() },
            "availableBlocks": { "type": "array", "items": block_schema(false) },
            "authoredDepthRooms": authored_depth_rooms_schema(),
            "blocks": { "type": "array", "minItems": 1, "items": block_schema(true) },
            "flashLimit": {
                "description": "Present only while this room remains on the photosensitivity list. Names the speed that goes over the WCAG budget and the certified speed the App will not pass.",
                "type": "string"
            },
            "construction": {
                "description": "Present only for Lissajous: the optional Returning home Studio door, with next already bound as a followable plot_expression list of the bundled capsules. Other rooms omit the field.",
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "title": { "type": "string" },
                    "invitation": { "type": "string" },
                    "next": {
                        "type": "object",
                        "properties": {
                            "tool": { "type": "string" },
                            "arguments": { "type": "object" }
                        },
                        "required": ["tool", "arguments"],
                        "additionalProperties": false
                    }
                },
                "required": ["id", "title", "invitation", "next"],
                "additionalProperties": false
            }
        },
        "required": ["schema", "schemaVersion", "room", "selection", "locale", "contentLocales", "availableDepths", "availableBlocks", "authoredDepthRooms", "blocks"],
        "additionalProperties": false
    })
}

/// Catalog-wide coverage for the depths whose coverage is a real subset.
///
/// Keyed by the same canonical depth names the rest of the protocol uses, so a
/// new depth cannot appear here under a name nothing else knows. Each key is
/// optional because a depth every room has is deliberately not listed, and
/// naming those rooms would restate the catalog.
fn authored_depth_rooms_schema() -> Value {
    let properties = StudyDepth::ALL
        .into_iter()
        .map(|depth| {
            (
                study_json::depth_name(depth).to_string(),
                json!({ "type": "array", "minItems": 1, "items": { "type": "string" } }),
            )
        })
        .collect::<serde_json::Map<String, Value>>();
    json!({
        "description": "Rooms with an authored treatment at each listed depth, so a caller never probes room by room. Coverage, not permission: study has no visit, level, or progress requirement.",
        "type": "object",
        "properties": properties,
        "additionalProperties": false
    })
}

fn optional_string<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, String> {
    args.get(key)
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| format!("Argument '{key}' must be a string."))
        })
        .transpose()
}

fn response_for_profile(args: &Value, allow_construction: bool) -> Result<(String, Value), String> {
    let room_id = args
        .get("room")
        .and_then(Value::as_str)
        .ok_or_else(|| "Missing required string argument 'room'.".to_string())?;
    let request = StudyRequest::parse(
        optional_string(args, "locale")?,
        optional_string(args, "depth")?,
        optional_string(args, "block")?,
    )
    .map_err(|error| error.to_string())?;
    let room = room_by_id(room_id).ok_or_else(|| super::unknown_room(room_id))?;
    let selected = request
        .read(room.as_ref())
        .map_err(|error| error.to_string())?;
    let mut text = selected.plain_text();
    let mut structured = study_json::response_json(&selected)?;
    if !allow_construction && let Some(obj) = structured.as_object_mut() {
        obj.remove("construction");
    }
    if let Some(line) = numinous_core::flash_limit_line(room.meta().id) {
        text.push_str(&format!("{line}\n"));
        structured["flashLimit"] = serde_json::Value::String(line);
    }
    Ok((text, structured))
}

pub(super) fn tool_for_profile(args: &Value, allow_construction: bool) -> Value {
    match response_for_profile(args, allow_construction) {
        Ok((text, structured)) => tool_structured(&text, structured),
        Err(message) => tool_error(&message),
    }
}
