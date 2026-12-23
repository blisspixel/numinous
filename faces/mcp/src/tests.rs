//! Request dispatcher and cross-boundary regression tests.

use super::{
    DEFAULT_HEIGHT, DEFAULT_WIDTH, handle_request, handle_request_with, render_delta_json,
};
use numinous_broadcast::PublicTool;
use numinous_core::MAX_DWELL_LOOKS;
use serde_json::{Value, json};

fn call(name: &str, arguments: Value) -> Value {
    handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 999,
        "method": "tools/call",
        "params": {"name": name, "arguments": arguments}
    }))
    .expect("tools/call must respond")
}

fn with_response_mode(mut arguments: Value, mode: &str) -> Value {
    arguments
        .as_object_mut()
        .expect("tool arguments are an object")
        .insert("response_mode".to_string(), json!(mode));
    arguments
}

fn tool_error_text(response: &Value) -> &str {
    assert_eq!(response["result"]["isError"], true, "{response}");
    response["result"]["content"][0]["text"]
        .as_str()
        .expect("tool error text")
}

#[test]
fn fifteen_grades_only_the_calls_actually_made() {
    // Three correct calls out of three sent is not "3 of 5 called", and
    // a partial run must not wear a complete run's numbers.
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":60,"method":"tools/call",
        "params":{"name":"fifteen","arguments":{"seed":7,"rounds":5,"calls":["S","S","S"]}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("of 3 called"), "got: {text}");
    assert!(!text.contains("of 5 called"), "got: {text}");
    assert_eq!(resp["result"]["structuredContent"]["rounds"], 3);
}

#[test]
fn viewers_see_a_gated_success_as_the_play_that_happened() {
    // The projection replays at the lowest level the arguments require:
    // a successful gated call already proves at least that much, so
    // nothing new leaks, and a watcher no longer sees a level-lock
    // refusal as the public result of a call that succeeded.
    let crack_args = json!({"seed": 3, "digits": 5, "guesses": ["12345"]});
    let projected = super::viewer_result(super::PublicTool::Crack, &crack_args, &json!({}));
    assert_ne!(
        projected["isError"], true,
        "a gated crack success must not project as a refusal: {projected}"
    );
    let seti_args = json!({"seed": 3, "channels": 6});
    let projected = super::viewer_result(super::PublicTool::Seti, &seti_args, &json!({}));
    assert_ne!(projected["isError"], true, "{projected}");
    let quiz_args = json!({"seed": 3, "choices": 6});
    let projected = super::viewer_result(super::PublicTool::Quiz, &quiz_args, &json!({}));
    assert_ne!(projected["isError"], true, "{projected}");
    // An ungated call still replays at level zero, leaking nothing.
    assert_eq!(
        super::level_the_arguments_require(super::PublicTool::Crack, &json!({"seed": 3})),
        0
    );
}

#[test]
fn a_lost_write_reaches_the_response_not_only_stderr() {
    // The playing mind never sees the server's stderr, so a failed save
    // must ride the response text of the request that lost it.
    let blocked =
        std::env::temp_dir().join(format!("numinous-mcp-save-trouble-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&blocked);
    let _ = std::fs::remove_file(&blocked);
    std::fs::write(&blocked, "a file where a folder must go").expect("blocker");

    assert!(
        !super::post_score(&blocked.join("nested"), "munch seed:1", 5),
        "the blocked path must actually fail"
    );
    let noted = super::note_save_trouble(super::tool_text("WIN."));
    let text = noted["content"][0]["text"].as_str().expect("text");
    assert!(
        text.contains("NOTE: a local save failed"),
        "the note rides the response: {text}"
    );

    // Drained: the next response stays clean, so the note names exactly
    // the request that lost something.
    let clean = super::note_save_trouble(super::tool_text("WIN."));
    assert_eq!(clean["content"][0]["text"], "WIN.");
    let _ = std::fs::remove_file(&blocked);
}

#[test]
fn test_persistence_paths_never_resolve_to_the_player_profile() {
    assert!(super::journey_path().starts_with(std::env::temp_dir()));
    assert!(super::scores_path().starts_with(std::env::temp_dir()));
    assert!(super::cairn_path().starts_with(std::env::temp_dir()));
    assert!(super::journal_path().starts_with(std::env::temp_dir()));
}

#[test]
fn test_persistence_paths_are_stable_per_test_and_isolated_between_threads() {
    let journey = super::journey_path();
    assert_eq!(journey, super::journey_path());
    assert_ne!(journey, super::scores_path());
    assert_ne!(journey, super::cairn_path());
    assert_ne!(journey, super::journal_path());

    let other = std::thread::spawn(|| {
        let path = super::journey_path();
        std::fs::write(&path, b"other test").expect("test state should be writable");
        path
    })
    .join()
    .expect("path worker should finish");
    assert_ne!(journey, other);
    assert!(!other.exists());
    assert!(
        !other
            .parent()
            .expect("state path should have a parent")
            .exists()
    );
}

#[test]
fn test_state_root_clears_stale_data_rejects_files_and_cleans_on_drop() {
    let parent = super::journey_path()
        .parent()
        .expect("state path should have a parent")
        .to_path_buf();
    let stale_root = parent.join("stale-root");
    std::fs::create_dir_all(&stale_root).expect("stale root should be creatable");
    std::fs::write(stale_root.join("old.txt"), b"stale").expect("stale state should be writable");

    let root = super::TestStateRoot::at(stale_root.clone());
    assert!(stale_root.exists());
    assert!(!stale_root.join("old.txt").exists());
    drop(root);
    assert!(!stale_root.exists());

    let file_collision = parent.join("file-collision");
    std::fs::write(&file_collision, b"not a directory").expect("collision file should be writable");
    let rejected = std::panic::catch_unwind(|| super::TestStateRoot::at(file_collision.clone()));
    assert!(rejected.is_err());
    std::fs::remove_file(file_collision).expect("collision file should be removable");
}

#[test]
fn initialize_returns_server_info() {
    let resp = handle_request(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}))
        .expect("initialize is a request and must respond");
    assert_eq!(resp["result"]["serverInfo"]["name"], "numinous");
    assert_eq!(resp["result"]["protocolVersion"], "2025-06-18");
    let instructions = resp["result"]["instructions"]
        .as_str()
        .expect("initialize ships agent instructions");
    assert!(
        instructions.chars().count() <= 4096,
        "instructions must fit the 4096-character host cut, got {}",
        instructions.chars().count()
    );
    assert!(
        instructions.contains("aha_summon") && instructions.contains("engineeredAha"),
        "instructions point to engineered aha mechanics: {instructions}"
    );
    let list_tools = super::tools_catalog()["tools"]
        .as_array()
        .expect("tools array");
    let play_room_desc = list_tools
        .iter()
        .find(|tool| tool["name"] == "play_room")
        .and_then(|tool| tool["description"].as_str())
        .expect("play_room description");
    assert!(
        play_room_desc.contains("place_wager")
            && play_room_desc.contains("number_wager")
            && play_room_desc.contains("bin_wager")
            && play_room_desc.contains("ending_wager")
            && play_room_desc.contains("speed_wager")
            && play_room_desc.contains("policy_wager")
            && play_room_desc.contains("die_choice")
            && play_room_desc.contains("counter_wager"),
        "play_room teaches flagship aha recipes moved from instructions: {play_room_desc}"
    );
    assert!(
        instructions.contains("describe_room is a safe doorway")
            && instructions.contains("reveal_room opens only after"),
        "instructions state the discovery and reveal gates: {instructions}"
    );
    assert!(
        instructions.contains("receipt true")
            && instructions.contains("does not keep the play")
            && instructions.contains("record_journal"),
        "instructions say a receipt is a replay proof, not a memory: {instructions}"
    );
    assert!(
        instructions.contains("plot_expression")
            && instructions.contains("sing_expression")
            && instructions.contains("next as save_creation")
            && instructions.contains("expression and window already bound")
            && instructions.contains("list_experiments"),
        "instructions say a plotted or sung experiment is a door into keeping: {instructions}"
    );
    assert!(
        instructions.contains("save_creation")
            && instructions.contains("names next as fork_creation")
            && instructions.contains("already bound as parent"),
        "instructions say a kept creation is a door: {instructions}"
    );
    let preferred = handle_request(&json!({
        "jsonrpc":"2.0","id":2,"method":"initialize",
        "params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"1"}}
    }))
    .expect("preferred version");
    assert_eq!(preferred["result"]["protocolVersion"], "2025-11-25");
    let unsupported_future = handle_request(&json!({
        "jsonrpc":"2.0","id":3,"method":"initialize",
        "params":{"protocolVersion":"2026-07-28","capabilities":{},"clientInfo":{"name":"t","version":"1"}}
    }))
    .expect("unsupported version receives the compatibility default");
    assert_eq!(
        unsupported_future["result"]["protocolVersion"],
        "2025-06-18"
    );
}

#[test]
fn packaged_player_docs_name_creation_next() {
    // Alpha 24 built the door on the wire. A packaged playtester found it in
    // live MCP and not in PLAY.md or the skill, the two files a downloaded
    // player can actually open. docs/PLAYING.md does not ship in a release
    // archive, so a sentence there does not count.
    const PLAY: &str = include_str!("../../../PLAY.md");
    const SKILL: &str = include_str!("../../../plugins/numinous/skills/play-numinous/SKILL.md");
    for (name, body) in [("PLAY.md", PLAY), ("play-numinous skill", SKILL)] {
        let flattened = body.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            flattened.contains("structuredContent.next")
                && flattened.contains("fork_creation")
                && flattened.contains("already bound as"),
            "{name} must name the creation next pointer a packaged player can follow"
        );
        assert!(
            flattened.contains("save_creation")
                && flattened.contains("expression and window already bound"),
            "{name} must name the plot and song door into keeping"
        );
        assert!(
            flattened.contains("list_experiments")
                && flattened.contains("full-return")
                && flattened.contains("another-ratio")
                && flattened.contains("circle-to-ellipse")
                && flattened.contains("three-readings")
                && flattened.contains("the-circle")
                && flattened.contains("named-sliders")
                && flattened.contains("extra-knob")
                && flattened.contains("live-ratio")
                && flattened.contains("overlay")
                && flattened.contains("the-parts")
                && flattened.contains("the-sum")
                && flattened.contains("euclidean")
                && flattened.contains("tresillo")
                && flattened.contains("three-against-five")
                && flattened.contains("two-voices")
                && flattened.contains("closing-voices")
                && flattened.contains("shorter-window")
                && flattened.contains("wandering-voices")
                && flattened.contains("notes")
                && flattened.contains("major-triad")
                && flattened.contains("octave-climb")
                && flattened.contains("sampling")
                && flattened.contains("same-song")
                && flattened.contains("note(")
                && flattened.contains("pattern")
                && flattened.contains("grid")
                && flattened.contains("x..x..x.")
                && flattened.contains("pat(")
                && flattened.contains("12345678")
                && flattened.contains("roll"),
            "{name} must name the bundled Studio experiments a packaged player can open"
        );
        assert!(
            flattened.contains("Studying Lissajous") && flattened.contains("construction"),
            "{name} must name the Lissajous study construction door a packaged player can follow"
        );
        assert!(
            flattened.contains("closure") && flattened.contains("half-period"),
            "{name} must name the Returning home closure trial a packaged player can read"
        );
        assert!(
            flattened.contains("sustained tones")
                && flattened.contains("110 Hz")
                && flattened.contains("sampled curve")
                && flattened.contains("nearby ratio"),
            "{name} must name the oscillator tones a packaged player can hear"
        );
        assert!(
            flattened.contains("a*cos(a*x)")
                && flattened.contains("same vertical axis")
                && flattened.contains("no slope reading"),
            "{name} must name the slope of sin(a*x) a packaged player can read"
        );
        assert!(
            flattened.contains("first term")
                && flattened.contains("same frame")
                && flattened.contains("one tone per")
                && flattened.contains("no partial reading"),
            "{name} must name the two-term partial a packaged player can read"
        );
        assert!(
            flattened.contains("every graph sings in WAV")
                && flattened.contains("MIDI stays the first curve"),
            "{name} must name overlay WAV mix and MIDI lead a packaged player can hear"
        );
        for id in numinous_core::AUTHORED_MATHEMATICS_ROOMS {
            assert!(
                flattened.contains(id),
                "{name} must name authored study room {id} so a packaged player can call it"
            );
        }
    }
}

fn modern_meta(capabilities: Value) -> Value {
    json!({
        super::PROTOCOL_VERSION_META_KEY: super::MODERN_PROTOCOL_VERSION,
        super::CLIENT_INFO_META_KEY: {
            "name": "numinous-test",
            "version": "1"
        },
        super::CLIENT_CAPABILITIES_META_KEY: capabilities
    })
}

#[test]
fn modern_discovery_advertises_dual_era_support_and_cacheability() {
    let response = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": "discover",
        "method": "server/discover",
        "params": { "_meta": modern_meta(json!({})) }
    }))
    .expect("discovery is a request");
    let result = &response["result"];
    assert_eq!(result["resultType"], "complete");
    assert_eq!(
        result["supportedVersions"],
        json!(["2026-07-28", "2025-11-25", "2025-06-18"])
    );
    assert!(result["capabilities"]["tools"].is_object());
    assert_eq!(result["ttlMs"], super::DISCOVERY_CACHE_TTL_MS);
    assert_eq!(result["cacheScope"], "public");
    assert_eq!(
        result["_meta"][super::SERVER_INFO_META_KEY]["name"],
        "numinous"
    );
    assert!(
        result["instructions"]
            .as_str()
            .is_some_and(|instructions| instructions.contains("multi-round-trip"))
    );
}

#[test]
fn modern_requests_require_protocol_metadata_and_accept_optional_client_info() {
    let missing = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "server/discover",
        "params": {}
    }))
    .expect("malformed discovery receives an error");
    assert_eq!(missing["error"]["code"], -32602);

    let unsupported = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list",
        "params": {
            "_meta": {
                super::PROTOCOL_VERSION_META_KEY: "1900-01-01",
                super::CLIENT_CAPABILITIES_META_KEY: {}
            }
        }
    }))
    .expect("unsupported version receives an error");
    assert_eq!(unsupported["error"]["code"], -32022);
    assert_eq!(unsupported["error"]["data"]["requested"], "1900-01-01");
    assert_eq!(
        unsupported["error"]["data"]["supported"],
        json!(["2026-07-28", "2025-11-25", "2025-06-18"])
    );

    let missing_capabilities = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/list",
        "params": {
            "_meta": {
                super::PROTOCOL_VERSION_META_KEY: "2026-07-28"
            }
        }
    }))
    .expect("missing capabilities receives an error");
    assert_eq!(missing_capabilities["error"]["code"], -32602);

    let missing_identity = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/list",
        "params": {
            "_meta": {
                super::PROTOCOL_VERSION_META_KEY: "2026-07-28",
                super::CLIENT_CAPABILITIES_META_KEY: {}
            }
        }
    }))
    .expect("client identity is optional");
    assert_eq!(missing_identity["result"]["resultType"], "complete");

    let malformed_identity = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 5,
        "method": "tools/list",
        "params": {
            "_meta": {
                super::PROTOCOL_VERSION_META_KEY: "2026-07-28",
                super::CLIENT_CAPABILITIES_META_KEY: {},
                super::CLIENT_INFO_META_KEY: {"name": "missing-version"}
            }
        }
    }))
    .expect("malformed optional client identity receives an error");
    assert_eq!(malformed_identity["error"]["code"], -32602);
}

#[test]
fn jsonrpc_envelope_rejects_invalid_versions_ids_params_and_batches() {
    for request in [
        json!({"jsonrpc":"1.0","id":1,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":null,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":true,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":1.5,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":[]}),
        json!([]),
    ] {
        let response = handle_request(&request).expect("invalid request receives an error");
        assert_eq!(response["error"]["code"], -32600, "request: {request}");
        assert!(response["id"].is_null() || response["id"] == 1);
    }
}

#[test]
fn modern_tool_catalog_is_cacheable_deterministic_and_explicitly_2020_12() {
    let request = json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/list",
        "params": { "_meta": modern_meta(json!({})) }
    });
    let first = handle_request(&request).expect("tools/list response");
    let second = handle_request(&request).expect("repeat tools/list response");
    assert_eq!(first, second);
    let result = &first["result"];
    assert_eq!(result["resultType"], "complete");
    assert_eq!(result["ttlMs"], super::TOOLS_CACHE_TTL_MS);
    assert_eq!(result["cacheScope"], "public");
    let tools = result["tools"].as_array().expect("tool array");
    assert_eq!(tools.len(), 47);
    assert!(
        tools
            .iter()
            .all(|tool| { tool["inputSchema"]["$schema"] == super::JSON_SCHEMA_2020_12 })
    );
    let show = tools
        .iter()
        .find(|tool| tool["name"] == "watch_show")
        .expect("show tool");
    assert_eq!(show["outputSchema"]["$schema"], super::JSON_SCHEMA_2020_12);

    let invalid_cursor = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 5,
        "method": "tools/list",
        "params": {
            "_meta": modern_meta(json!({})),
            "cursor": "not-issued-by-numinous"
        }
    }))
    .expect("invalid cursor receives an error");
    assert_eq!(invalid_cursor["error"]["code"], -32602);
}

#[test]
fn modern_tool_results_carry_result_type_and_server_identity() {
    let response = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 6,
        "method": "tools/call",
        "params": {
            "_meta": modern_meta(json!({})),
            "name": "list_rooms",
            "arguments": { "response_mode": "compact" }
        }
    }))
    .expect("modern tool call response");
    assert_eq!(response["result"]["resultType"], "complete");
    assert_eq!(
        response["result"]["_meta"][super::SERVER_INFO_META_KEY]["name"],
        "numinous"
    );
    assert_eq!(
        response["result"]["structuredContent"]["count"],
        numinous_core::ROOM_CATALOG.len()
    );

    let retired_ping = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "ping",
        "params": { "_meta": modern_meta(json!({})) }
    }))
    .expect("modern ping receives an error");
    assert_eq!(retired_ping["error"]["code"], -32601);
}

#[test]
fn modern_predict_uses_form_elicitation_and_grades_the_retry() {
    let first = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 8,
        "method": "tools/call",
        "params": {
            "_meta": modern_meta(json!({ "elicitation": {} })),
            "name": "predict",
            "arguments": { "id": "slope-rider", "seed": 4 }
        }
    }))
    .expect("prediction pose response");
    assert_eq!(first["result"]["resultType"], "input_required");
    let elicitation = &first["result"]["inputRequests"]["prediction"];
    assert_eq!(elicitation["method"], "elicitation/create");
    assert_eq!(elicitation["params"]["mode"], "form");
    assert_eq!(
        elicitation["params"]["requestedSchema"]["required"],
        json!(["guess"])
    );
    assert!(first["result"].get("ttlMs").is_none());

    let graded = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 9,
        "method": "tools/call",
        "params": {
            "_meta": modern_meta(json!({ "elicitation": { "form": {} } })),
            "name": "predict",
            "arguments": { "id": "slope-rider", "seed": 4 },
            "inputResponses": {
                "prediction": {
                    "action": "accept",
                    "content": { "guess": 0.0, "rate": 0.25 }
                }
            }
        }
    }))
    .expect("prediction grade response");
    assert_eq!(graded["result"]["resultType"], "complete");
    assert_eq!(graded["result"]["structuredContent"]["game"], "predict");
    assert_eq!(graded["result"]["structuredContent"]["guess"], 0.0);
    assert_eq!(graded["result"]["structuredContent"]["rate_guess"], 0.25);

    let fallback = handle_request(&json!({
        "jsonrpc": "2.0",
        "id": 10,
        "method": "tools/call",
        "params": {
            "_meta": modern_meta(json!({})),
            "name": "predict",
            "arguments": { "id": "slope-rider", "seed": 4 }
        }
    }))
    .expect("prediction fallback response");
    assert_eq!(fallback["result"]["resultType"], "complete");
    assert_eq!(fallback["result"]["structuredContent"]["game"], "predict");
    assert!(fallback["result"].get("inputRequests").is_none());
}

#[test]
fn declined_prediction_with_direct_arguments_never_records_progress() {
    let journey = super::test_state_path("declined-direct-prediction");
    let response = handle_request_with(
        &json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": {
                "_meta": modern_meta(json!({ "elicitation": {} })),
                "name": "predict",
                "arguments": { "id": "slope-rider", "seed": 4, "guess": 0.5 },
                "inputResponses": {
                    "prediction": { "action": "decline" }
                }
            }
        }),
        &journey,
    )
    .expect("decline response");
    assert_eq!(response["result"]["isError"], false);
    assert!(
        response["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|text| text.contains("Nothing was graded or recorded"))
    );
    assert!(!journey.exists());
}

#[test]
fn an_invalid_seed_earns_a_guiding_error_not_a_silent_default() {
    // A negative (or fractional) seed used to silently collide with seed 1;
    // now every tool guides on it, centrally.
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":9,"method":"tools/call",
        "params":{"name":"crack","arguments":{"seed":-5}}
    }))
    .expect("must respond");
    assert_eq!(resp["result"]["isError"], true);
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("seed"),
        "the error names the offending argument: {text}"
    );
}

#[test]
fn a_daily_request_pins_one_day_for_the_whole_request() {
    // The daily day is frozen once at the request boundary, so the reply
    // grading and the progress recording read the same value and cannot
    // straddle a midnight tick.
    let req = json!({
        "jsonrpc":"2.0","id":1,"method":"tools/call",
        "params":{"name":"munch","arguments":{"daily":true}}
    });
    let frozen = super::freeze_daily_day(&req);
    let args = &frozen["params"]["arguments"];
    let day = args[super::DAILY_DAY_KEY]
        .as_u64()
        .expect("the day is pinned into the request");
    assert_eq!(
        super::effective_seed(args),
        day,
        "seed reads the frozen day"
    );
    // A non-daily request passes through untouched.
    let plain = json!({
        "jsonrpc":"2.0","id":1,"method":"tools/call",
        "params":{"name":"munch","arguments":{"seed":5}}
    });
    assert!(
        super::freeze_daily_day(&plain)["params"]["arguments"]
            .get(super::DAILY_DAY_KEY)
            .is_none()
    );
}

#[test]
fn run_sim_rejects_both_params_and_levers() {
    // The two are the same slot; passing both must guide, not silently drop
    // half the lever settings.
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":9,"method":"tools/call",
        "params":{"name":"run_sim","arguments":{"id":"tribbles","params":{"breeding-rate":2.0},"levers":{"breeding-rate":1.0}}}
    }))
    .expect("must respond");
    assert_eq!(resp["result"]["isError"], true);
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("not both"), "guides on the conflict: {text}");
}

#[test]
fn run_sim_rejects_unknown_wrong_type_and_out_of_range_levers() {
    for (arguments, expected) in [
        (
            json!({"id":"tribbles","params":{"bogus":1.0}}),
            "Unknown lever 'bogus'",
        ),
        (
            json!({"id":"tribbles","params":{"breeding-rate":"fast"}}),
            "must be a number",
        ),
        (
            json!({"id":"tribbles","params":{"breeding-rate":100.0}}),
            "between 0.1 and 3",
        ),
    ] {
        let resp = call("run_sim", arguments);
        let text = tool_error_text(&resp);
        assert!(
            text.contains(expected),
            "expected {expected:?}, got {text:?}"
        );
    }
}

#[test]
fn the_quiz_and_munch_poses_carry_the_puzzle_in_structured_content() {
    // A structured-content-only client must see the puzzle itself, not just
    // read that a game exists: the pose branches carry it, like their graded
    // branches and the other games already do.
    for tool in ["quiz", "munch"] {
        let resp = handle_request(&json!({
            "jsonrpc":"2.0","id":9,"method":"tools/call",
            "params":{"name":tool,"arguments":{"seed":3}}
        }))
        .expect("must respond");
        let sc = &resp["result"]["structuredContent"];
        assert!(sc.is_object(), "{tool} pose must carry structuredContent");
        assert!(
            sc.get("art").is_some() || sc.get("board").is_some(),
            "{tool} pose structuredContent must carry the puzzle itself"
        );
    }
}

/// Every byte an MCP peer can be handed, for one tool call.
///
/// Walks the whole JSON rather than reading one text field: a colour code
/// hidden in a nested value would be just as unreadable to a peer that
/// cannot see colour, and checking only `content[0].text` would miss it.
fn every_string_in(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::String(text) => into.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| every_string_in(item, into)),
        Value::Object(fields) => {
            fields
                .values()
                .for_each(|field| every_string_in(field, into));
        }
        _ => {}
    }
}

#[test]
fn no_mcp_response_ever_carries_a_color_a_peer_might_not_see() {
    // The terminal face has NO_COLOR and the App has been swept for colour
    // blindness. This face has neither, because it has never emitted colour
    // at all: it renders through `Canvas`, which is characters. That is a
    // property worth holding rather than a coincidence worth assuming, and
    // an MCP peer is exactly the reader most likely to have no colour.
    //
    // Every tool is called, with the list read from the binary rather than
    // written here, so a new tool cannot ship unchecked. Empty arguments
    // make most of them answer with an error, which is the point: an error
    // is a response a peer reads too, and it must be plain as well.
    let listed = handle_request(&json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}))
        .expect("tools/list must respond");
    let names: Vec<String> = listed["result"]["tools"]
        .as_array()
        .expect("tools is an array")
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(str::to_string))
        .collect();
    assert!(
        names.len() >= 30,
        "only {} tools listed, so this sweep is broken rather than the face being small",
        names.len()
    );

    let mut responses = vec![listed.clone()];
    for name in &names {
        responses.push(call(name, json!({})));
    }
    // Real calls too, so the sweep covers actual pictures rather than only
    // the refusals that empty arguments produce. Each is checked for having
    // succeeded: a typo in a tool name would turn these into two more
    // refusals and quietly leave the render path unswept.
    for (name, arguments) in [
        (
            "play_room",
            json!({"id": "times-tables", "width": 40, "height": 20}),
        ),
        ("describe_room", json!({"id": "cult-of-pi"})),
        ("list_rooms", json!({})),
    ] {
        let response = call(name, arguments);
        assert_ne!(
            response["result"]["isError"],
            json!(true),
            "{name} refused, so this sweep never reached a real answer: {response}"
        );
        responses.push(response);
    }

    for response in &responses {
        let mut strings = Vec::new();
        every_string_in(response, &mut strings);
        assert!(
            !strings.is_empty(),
            "a response carried no text at all, so this checks nothing"
        );
        for text in strings {
            assert!(
                !text.contains('\u{1b}'),
                "an MCP response carries an escape sequence, so a peer that cannot \
                 see colour would read control bytes as content: {text:?}"
            );
        }
    }
}

#[test]
fn tools_list_has_the_expected_tools() {
    let resp = handle_request(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
        .expect("tools/list must respond");
    let tools = resp["result"]["tools"]
        .as_array()
        .expect("tools is an array");
    assert_eq!(tools.len(), 47);
    assert!(
        tools
            .iter()
            .filter_map(|t| t["name"].as_str())
            .any(|name| name == "challenge")
    );
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    assert!(names.contains(&"watch_show"));
    assert!(names.contains(&"predict"));
    assert!(names.contains(&"cairn"));
    assert!(names.contains(&"reveal_room"));
    assert!(names.contains(&"study_room"));
    assert!(names.contains(&"run_sim"));
    assert!(names.contains(&"quiz"));
    assert!(names.contains(&"listen_room"));
    assert!(names.contains(&"plot_expression"));
    assert!(names.contains(&"save_creation"));
    assert!(names.contains(&"open_creation"));
    assert!(names.contains(&"fork_creation"));
    assert!(names.contains(&"sing_expression"));
    assert!(names.contains(&"explain_joke"));
    assert!(names.contains(&"journey"));
    assert!(names.contains(&"munch"));
    assert!(names.contains(&"munch_arcade"));
    assert!(names.contains(&"scores"));
    assert!(names.contains(&"forget"));
    assert!(names.contains(&"nim"));
    assert!(names.contains(&"broadcast_session"));
    assert!(names.contains(&"read_journal"));
    assert!(names.contains(&"record_journal"));
    assert!(names.contains(&"correct_journal"));
    assert!(names.contains(&"export_journal"));
    assert!(names.contains(&"erase_journal"));
    assert!(names.contains(&"project"));
    assert!(names.contains(&"workspace"));
    assert!(names.contains(&"matrix_lab"));
    assert!(names.contains(&"conjecture"));
    assert!(names.contains(&"gesture_score"));
    let save_creation = tools
        .iter()
        .find(|tool| tool["name"] == "save_creation")
        .expect("save_creation tool");
    assert_eq!(
        save_creation["inputSchema"]["properties"]["expr"]["maxLength"],
        numinous_core::MAX_STUDIO_SOURCE_CHARS
    );
    assert_eq!(
        save_creation["inputSchema"]["properties"]["author"]["maxLength"],
        numinous_core::MAX_META_TEXT_CHARS
    );
    assert_eq!(
        save_creation["inputSchema"]["properties"]["credit"]["maxLength"],
        numinous_core::MAX_CREDIT_CHARS
    );
    let open_creation = tools
        .iter()
        .find(|tool| tool["name"] == "open_creation")
        .expect("open_creation tool");
    assert_eq!(
        open_creation["inputSchema"]["properties"]["capsule"]["maxLength"],
        numinous_core::MAX_SHARE_INPUT_BYTES
    );
    let fork_creation = tools
        .iter()
        .find(|tool| tool["name"] == "fork_creation")
        .expect("fork_creation tool");
    assert_eq!(
        fork_creation["inputSchema"]["properties"]["parent"]["maxLength"],
        numinous_core::MAX_SHARE_INPUT_BYTES
    );
    for tool in [save_creation, open_creation, fork_creation] {
        let description = tool["description"].as_str().expect("tool description");
        assert!(
            description.contains("names next as fork_creation")
                && description.contains("already bound as parent"),
            "{} must name the followable next pointer: {description}",
            tool["name"]
        );
    }
    let plot_expression = tools
        .iter()
        .find(|tool| tool["name"] == "plot_expression")
        .expect("plot_expression tool");
    let plot_description = plot_expression["description"]
        .as_str()
        .expect("plot description");
    assert!(
        plot_description.contains("names next as save_creation")
            && plot_description.contains("expression and window already bound"),
        "plot_expression must name the keep door: {plot_description}"
    );
    let sing_expression = tools
        .iter()
        .find(|tool| tool["name"] == "sing_expression")
        .expect("sing_expression tool");
    let sing_description = sing_expression["description"]
        .as_str()
        .expect("sing description");
    assert!(
        sing_description.contains("names next as save_creation")
            && sing_description.contains("already bound"),
        "sing_expression must name the keep door: {sing_description}"
    );
    assert!(
        sing_description.contains("mix every graph in WAV")
            && sing_description.contains("MIDI stays the first graph"),
        "sing_expression must name overlay WAV mix and MIDI lead: {sing_description}"
    );
    assert!(
        sing_description.contains("real axis")
            && sing_description.contains("zero reading is a proof"),
        "sing_expression must name field melody and the silent proof: {sing_description}"
    );
    for tool in [save_creation, fork_creation] {
        assert_eq!(
            tool["inputSchema"]["properties"]["credit"]["type"],
            "string"
        );
        assert_eq!(tool["inputSchema"]["properties"]["credit"]["minLength"], 0);
    }
    let workspace = tools
        .iter()
        .find(|tool| tool["name"] == "workspace")
        .expect("workspace tool");
    let workspace_properties = &workspace["inputSchema"]["properties"];
    assert_eq!(
        workspace_properties["op"]["enum"],
        json!(["inspect", "edit", "retrieve", "defer", "clear"])
    );
    assert_eq!(
        workspace_properties["room"]["maxLength"],
        super::MAX_TOOL_ID_CHARS
    );
    assert_eq!(
        workspace_properties["limit"]["maximum"],
        numinous_core::MAX_WORKSPACE_RETRIEVED
    );
    let correct_journal = tools
        .iter()
        .find(|tool| tool["name"] == "correct_journal")
        .expect("correct_journal tool");
    assert_eq!(
        correct_journal["inputSchema"]["properties"]["source"]["enum"],
        json!(["self-authored", "player-provided"])
    );
    let forget = tools
        .iter()
        .find(|tool| tool["name"] == "forget")
        .expect("forget tool");
    assert_eq!(
        forget["inputSchema"]["properties"]["journal"]["type"],
        "boolean"
    );
    let crack = tools
        .iter()
        .find(|tool| tool["name"] == "crack")
        .expect("crack tool");
    let crack_digits = &crack["inputSchema"]["properties"]["digits"];
    assert_eq!(crack_digits["minimum"], numinous_core::MIN_CODE_DIGITS);
    assert_eq!(crack_digits["maximum"], numinous_core::MAX_CODE_DIGITS);
    let play_room = tools
        .iter()
        .find(|tool| tool["name"] == "play_room")
        .expect("play_room tool");
    assert_eq!(
        play_room["inputSchema"]["properties"]["id"]["maxLength"],
        super::MAX_TOOL_ID_CHARS
    );
    let poke_schema = &play_room["inputSchema"]["properties"]["pokes"];
    assert_eq!(poke_schema["maxItems"], numinous_core::MAX_ROOM_POKES);
    assert_eq!(poke_schema["items"]["items"]["minimum"], 0);
    assert_eq!(poke_schema["items"]["items"]["maximum"], 1);
    let play_properties = &play_room["inputSchema"]["properties"];
    assert_eq!(play_properties["t"]["minimum"], 0);
    assert_eq!(play_properties["t"]["exclusiveMaximum"], 1);
    assert_eq!(play_properties["from_t"]["minimum"], 0);
    assert_eq!(play_properties["from_t"]["exclusiveMaximum"], 1);
    assert_eq!(
        play_room["inputSchema"]["dependentRequired"]["from_t"],
        json!(["t"])
    );
    assert_eq!(play_properties["receipt"]["type"], "boolean");
    let record_journal = tools
        .iter()
        .find(|tool| tool["name"] == "record_journal")
        .expect("record_journal tool");
    assert_eq!(
        record_journal["inputSchema"]["properties"]["receipt"]["type"],
        "object"
    );
    assert_eq!(
        record_journal["inputSchema"]["required"],
        json!(["kind", "text"])
    );
    let export_journal = tools
        .iter()
        .find(|tool| tool["name"] == "export_journal")
        .expect("export_journal tool");
    let export_properties = &export_journal["inputSchema"]["properties"];
    assert_eq!(
        export_properties["format"]["enum"],
        json!(["native", "okf-0.2", "portable-1"])
    );
    assert_eq!(export_properties["receipt"]["type"], "object");
    assert_eq!(
        export_properties["creation"]["maxLength"],
        numinous_core::MAX_SHARE_INPUT_BYTES
    );
    assert_eq!(play_properties["width"]["minimum"], 1);
    assert_eq!(play_properties["width"]["maximum"], super::MAX_TOOL_WIDTH);
    assert_eq!(play_properties["height"]["minimum"], 1);
    assert_eq!(play_properties["height"]["maximum"], super::MAX_TOOL_HEIGHT);
    assert_eq!(
        play_properties["policy_wager"]["enum"],
        json!(["a", "b", "abb"])
    );
    assert_eq!(
        play_properties["die_choice"]["enum"],
        json!(["a", "b", "c"])
    );
    assert_eq!(
        play_properties["counter_wager"]["enum"],
        json!(["a", "b", "c"])
    );
    let listen = tools
        .iter()
        .find(|tool| tool["name"] == "listen_room")
        .expect("listen_room tool");
    let listen_properties = &listen["inputSchema"]["properties"];
    let listen_phase = &listen_properties["t"];
    assert_eq!(listen_phase["minimum"], 0);
    assert_eq!(listen_phase["exclusiveMaximum"], 1);
    assert_eq!(listen_properties["pokes"], play_properties["pokes"]);
    assert_eq!(listen_properties["gesture"], play_properties["gesture"]);
    assert_eq!(listen_properties["variation"]["minimum"], 0);
    assert_eq!(
        listen_properties["ambient_detail"]["enum"],
        json!(["summary", "events"])
    );
    assert_eq!(listen_properties["ambient_detail"]["default"], "summary");
    assert_eq!(listen_properties["receipt"]["type"], "boolean");
    let sing = tools
        .iter()
        .find(|tool| tool["name"] == "sing_expression")
        .expect("sing_expression tool");
    assert_eq!(
        sing["inputSchema"]["properties"]["receipt"]["type"],
        "boolean"
    );
    assert_eq!(sing["inputSchema"]["properties"]["midi"]["type"], "boolean");
    let gesture_variants = play_properties["gesture"]["items"]["oneOf"]
        .as_array()
        .expect("gesture event variants");
    assert_eq!(gesture_variants.len(), 5);
    assert_eq!(
        gesture_variants[0]["required"],
        json!(["kind", "x", "y", "t"])
    );
    assert_eq!(gesture_variants[3]["required"], json!(["kind"]));
    assert!(gesture_variants[3]["properties"].get("x").is_none());
    assert_eq!(gesture_variants[4]["required"], json!(["kind", "ch"]));
    let challenge = tools
        .iter()
        .find(|tool| tool["name"] == "challenge")
        .expect("challenge tool");
    let challenge_phase = &challenge["inputSchema"]["properties"]["t"];
    assert_eq!(challenge_phase["minimum"], 0);
    assert_eq!(challenge_phase["exclusiveMaximum"], 1);
    let munch = tools
        .iter()
        .find(|tool| tool["name"] == "munch")
        .expect("munch tool");
    assert_eq!(
        munch["inputSchema"]["properties"]["bites"]["items"]["minimum"],
        1
    );
    let arcade = tools
        .iter()
        .find(|tool| tool["name"] == "munch_arcade")
        .expect("munch_arcade tool");
    assert_eq!(
        arcade["inputSchema"]["properties"]["actions"]["items"]["pattern"],
        "^(?:[Uu][Pp]|[Dd][Oo][Ww][Nn]|[Ll][Ee][Ff][Tt]|[Rr][Ii][Gg][Hh][Tt]|[Ee][Aa][Tt]|[WwAaSsDdEe])$"
    );
    assert_eq!(
        arcade["inputSchema"]["properties"]["actions"]["maxItems"],
        numinous_core::munch_arcade::MAX_REPLAY_ACTIONS
    );
    let nim = tools
        .iter()
        .find(|tool| tool["name"] == "nim")
        .expect("nim tool");
    assert_eq!(nim["inputSchema"]["properties"]["seed"]["minimum"], 0);
    assert_eq!(
        nim["inputSchema"]["properties"]["moves"]["maxItems"],
        numinous_core::nim::MAX_REPLAY_TURNS
    );
    for tool_name in ["nim", "hackenbush"] {
        let game = tools
            .iter()
            .find(|tool| tool["name"] == tool_name)
            .expect("tuple-move game");
        let tuple = &game["inputSchema"]["properties"]["moves"]["items"];
        assert_eq!(tuple["minItems"], 2, "{tool_name}");
        assert_eq!(tuple["maxItems"], 2, "{tool_name}");
        assert_eq!(tuple["items"]["minimum"], 1, "{tool_name}");
    }
    let run_sim = tools
        .iter()
        .find(|tool| tool["name"] == "run_sim")
        .expect("run_sim tool");
    assert_eq!(
        run_sim["inputSchema"]["properties"]["params"]["additionalProperties"]["type"],
        "number"
    );
    for tool in [
        "crack",
        "seti",
        "aliens",
        "gauntlet",
        "choose",
        "trophies",
        "hackenbush",
        "party",
        "fifteen",
    ] {
        assert!(names.contains(&tool), "{tool} is a tool");
    }
    for tool in tools
        .iter()
        .filter(|tool| tool["name"] != "broadcast_session")
    {
        let response_mode = &tool["inputSchema"]["properties"]["response_mode"];
        assert_eq!(response_mode["type"], "string", "{}", tool["name"]);
        assert_eq!(response_mode["enum"], json!(["full", "compact"]));
        assert_eq!(response_mode["default"], "full");
    }
    let broadcast = tools
        .iter()
        .find(|tool| tool["name"] == "broadcast_session")
        .expect("broadcast control");
    assert!(
        broadcast["inputSchema"]["properties"]
            .get("response_mode")
            .is_none()
    );
    assert_eq!(
        broadcast["inputSchema"]["properties"]["pairing_code"]["maxLength"],
        numinous_broadcast::MAX_PAIRING_CODE_BYTES
    );
}

#[test]
fn every_declared_tool_has_one_exhaustive_viewer_policy() {
    let tools = super::tools_catalog()["tools"]
        .as_array()
        .expect("tools array");
    let mut public = 0;
    let mut private = 0;
    let mut control = 0;
    for tool in tools {
        let name = tool["name"].as_str().expect("tool name");
        match super::viewer_policy(name).unwrap_or_else(|| panic!("missing policy for {name}")) {
            super::ViewerPolicy::Public(public_tool) => {
                assert_eq!(public_tool.name(), name);
                public += 1;
            }
            super::ViewerPolicy::Private => private += 1,
            super::ViewerPolicy::Control => control += 1,
        }
    }
    assert_eq!(public, numinous_broadcast::ALL_PUBLIC_TOOLS.len());
    assert_eq!(private, 22);
    assert_eq!(
        super::viewer_policy("study_room"),
        Some(super::ViewerPolicy::Private)
    );
    assert_eq!(control, 1);
    assert_eq!(
        super::viewer_policy("pleccative"),
        Some(super::ViewerPolicy::Private)
    );
    assert_eq!(
        super::viewer_policy("route_lab"),
        Some(super::ViewerPolicy::Private)
    );
    let packaged = include_str!("../../../VERIFY.md");
    assert!(packaged.contains(&numinous_core::counted(tools.len(), "MCP tool")));
    assert!(packaged.contains(&numinous_core::counted(public, "public play tool")));
    assert!(packaged.contains(&numinous_core::counted(private, "private tool")));
    let interfaces = include_str!("../../../docs/INTERFACES.md");
    assert!(interfaces.contains(&format!(
        "The {} include",
        numinous_core::counted(tools.len(), "tool")
    )));
    let roadmap = include_str!("../../../docs/ROADMAP.md");
    assert!(roadmap.contains(&numinous_core::counted(tools.len(), "MCP tool")));
    assert!(roadmap.contains(&numinous_core::counted(private, "private tool")));
    // The locks above pass while the right count is somewhere. These fail on
    // a wrong one anywhere in current prose: the roadmap said "41 tools" for
    // a month after the inventory reached 43.
    let documents = super::prose_census::current_documents(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
    );
    for (pattern, live) in [
        ("# MCP tool", tools.len()),
        ("The # tools include", tools.len()),
        ("# public play tool", public),
        ("# private tool", private),
    ] {
        let (wrong, matched) = super::prose_census::misstated(&documents, pattern, live);
        assert!(matched > 0, "no current document states `{pattern}`");
        assert!(
            wrong.is_empty(),
            "stale counts for `{pattern}`:\n{}",
            wrong.join("\n")
        );
    }
    assert_eq!(public + private + control, tools.len());
    assert!(super::viewer_policy("future_unreviewed_tool").is_none());
}

#[test]
fn route_workbench_next_improves_then_opens_and_steps_a_real_trace() {
    let first = call("route_lab", json!({}));
    let first = &first["result"]["structuredContent"];
    assert_eq!(first["comparison"]["current"]["cost"], 9);
    assert_eq!(first["comparison"]["exact"]["tour"]["cost"], 8);
    assert_eq!(first["snapshot"]["current"]["order"], json!([0, 1, 2, 3]));
    assert_eq!(first["next"]["arguments"]["action"]["type"], "improve");
    let improve = call(
        first["next"]["tool"].as_str().unwrap(),
        first["next"]["arguments"].clone(),
    );
    let improve = &improve["result"]["structuredContent"];
    assert_eq!(improve["comparison"]["current"]["cost"], 8);
    assert_eq!(improve["snapshot"]["undo"].as_array().unwrap().len(), 1);
    assert_eq!(improve["next"]["arguments"]["action"]["type"], "trace");
    let trace = call(
        improve["next"]["tool"].as_str().unwrap(),
        improve["next"]["arguments"].clone(),
    );
    let mut trace = trace["result"]["structuredContent"].clone();
    assert_eq!(trace["trace"]["cursor"], 0);
    assert_eq!(trace["trace"]["events"], json!([]));
    assert!(trace["trace"]["result"].is_null());
    assert_eq!(
        trace["snapshot"]["trace"]["townIdentity"]
            .as_array()
            .unwrap()
            .len(),
        32
    );
    let count = trace["trace"]["eventCount"].as_u64().unwrap();
    for cursor in 1..=count {
        let followed = call(
            trace["next"]["tool"].as_str().unwrap(),
            trace["next"]["arguments"].clone(),
        );
        assert_ne!(followed["result"]["isError"], true, "{followed}");
        trace = followed["result"]["structuredContent"].clone();
        assert_eq!(trace["trace"]["cursor"], cursor);
        assert_eq!(
            trace["trace"]["events"].as_array().unwrap().len() as u64,
            cursor
        );
        assert_eq!(trace["trace"]["result"].is_null(), cursor < count);
    }
    assert_eq!(trace["trace"]["result"]["status"], "reachable");
    assert_eq!(trace["trace"]["result"]["junctions"], json!([0, 1]));
    assert_eq!(trace["trace"]["result"]["cost"], 1);
    let undone = call(
        "route_lab",
        json!({"snapshot":improve["snapshot"],"action":{"type":"undo"}}),
    );
    assert_eq!(
        undone["result"]["structuredContent"]["comparison"]["current"]["cost"],
        9
    );
}

#[test]
fn route_workbench_retains_disconnection_and_refuses_stale_trace_claims() {
    let first = call("route_lab", json!({}));
    let mut snapshot = first["result"]["structuredContent"]["snapshot"].clone();
    for destination in [1, 2] {
        let closed = call(
            "route_lab",
            json!({"snapshot":snapshot,"action":{"type":"road_open","from":0,"to":destination,"open":false}}),
        );
        assert_ne!(closed["result"]["isError"], true, "{closed}");
        snapshot = closed["result"]["structuredContent"]["snapshot"].clone();
    }
    let disconnected = call("route_lab", json!({"snapshot":snapshot}));
    let content = &disconnected["result"]["structuredContent"];
    assert_eq!(content["comparison"]["status"], "infeasible");
    assert_eq!(
        content["comparison"]["diagnostic"],
        json!({"code":"unreachable","from":0,"to":1})
    );
    assert_eq!(content["snapshot"]["current"]["roads"][0]["cost"], 1);
    let traced = call(
        "route_lab",
        json!({"snapshot":snapshot,"action":{"type":"trace","from":0,"to":1}}),
    );
    let content = &traced["result"]["structuredContent"];
    let mut trace_snapshot = content["snapshot"].clone();
    let count = content["trace"]["eventCount"].clone();
    let completed = call(
        "route_lab",
        json!({"snapshot":trace_snapshot,"action":{"type":"step","cursor":count}}),
    );
    assert_eq!(
        completed["result"]["structuredContent"]["trace"]["result"]["diagnostic"],
        json!({"code":"unreachable","from":0,"to":1})
    );
    trace_snapshot["current"]["roads"][0]["cost"] = json!(7);
    let stale = call(
        "route_lab",
        json!({"snapshot":trace_snapshot,"action":{"type":"step"}}),
    );
    assert_eq!(stale["result"]["isError"], true);
    assert!(tool_error_text(&stale).contains("different street network"));
    let too_few = call("route_lab", json!({"action":{"type":"stops","stops":[0]}}));
    assert_eq!(
        too_few["result"]["structuredContent"]["comparison"]["diagnostic"],
        json!({"code":"size"})
    );
    for arguments in [
        json!({"action":{"type":"depot","depot":31}}),
        json!({"action":{"type":"road_cost","from":0,"to":1,"cost":true}}),
        json!({"action":{"type":"step","steps":1,"cursor":0}}),
        json!({"action":{"type":"order","order":[0,1,1,3]}}),
    ] {
        let rejected = call("route_lab", arguments);
        assert_eq!(rejected["result"]["isError"], true, "{rejected}");
    }
}

#[test]
fn workspace_is_process_local_and_play_does_not_write_it() {
    let journey = super::test_state_path("workspace-visit");
    let broadcast = super::ConnectionBroadcast::new();
    let workspace = super::ProcessWorkspace::new();
    let call = |id: u64, name: &str, arguments: Value| {
        super::handle_request_with_visit(
            &json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": {"name": name, "arguments": arguments}
            }),
            &journey,
            &broadcast,
            &workspace,
        )
        .expect("tools/call must respond")
    };

    let empty = call(1, "workspace", json!({}));
    assert_eq!(empty["result"]["isError"], false);
    assert_eq!(empty["result"]["structuredContent"]["empty"], true);
    assert_eq!(
        empty["result"]["structuredContent"]["schema"],
        "numinous.session-workspace"
    );
    assert_eq!(empty["result"]["structuredContent"]["scope"], "process");

    let edited = call(
        2,
        "workspace",
        json!({
            "op": "edit",
            "place": {"room": "times-tables", "t": 0.25},
            "intention": "why four lobes"
        }),
    );
    assert_eq!(edited["result"]["isError"], false);
    assert_eq!(
        edited["result"]["structuredContent"]["place"]["room"],
        "times-tables"
    );
    assert_eq!(
        edited["result"]["structuredContent"]["intention"],
        "why four lobes"
    );

    let _ = call(
        3,
        "play_room",
        json!({"id": "lorenz", "t": 0.4, "width": 40, "height": 20}),
    );
    let after_play = call(4, "workspace", json!({"op": "inspect"}));
    assert_eq!(
        after_play["result"]["structuredContent"]["place"]["room"],
        "times-tables"
    );
    assert!(after_play["result"]["structuredContent"]["place"]["room"] != "lorenz");

    let deferred = call(5, "workspace", json!({"op": "defer", "field": "intention"}));
    assert!(deferred["result"]["structuredContent"]["intention"].is_null());
    assert_eq!(
        deferred["result"]["structuredContent"]["deferred"]["intention"],
        "why four lobes"
    );

    let cleared = call(6, "workspace", json!({"op": "clear", "field": "all"}));
    assert_eq!(cleared["result"]["structuredContent"]["empty"], true);

    let other = super::handle_request_with(
        &json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {"name": "workspace", "arguments": {}}
        }),
        &journey,
    )
    .expect("fresh process inspects empty");
    assert_eq!(other["result"]["structuredContent"]["empty"], true);
}

#[test]
fn viewer_results_do_not_reveal_journey_levels_or_private_boon_choices() {
    let describe_args = json!({"id": "cult-of-pi"});
    let mut baseline_journey = numinous_core::Journey::default();
    baseline_journey.visit("cult-of-pi");
    let mut boon_journey = baseline_journey.clone();
    boon_journey.chosen.insert("cut:cult-of-pi:0".to_string());
    let baseline_description =
        super::describe_room_tool_for_journey(&describe_args, &baseline_journey);
    let boon_description = super::describe_room_tool_for_journey(&describe_args, &boon_journey);
    assert_eq!(
        baseline_description, boon_description,
        "safe descriptions never expose private progression"
    );
    let mut private_description = baseline_description.clone();
    private_description["structuredContent"]["journalCue"] = json!({
        "schema": "numinous.remembered-room-cue",
        "schemaVersion": 1,
        "status": "remembered",
        "contentsReturned": false,
    });
    private_description["content"][0]["text"] =
        json!("private local journal cue should not reach the viewer");
    let public_description = super::viewer_result(
        PublicTool::DescribeRoom,
        &describe_args,
        &private_description,
    );
    assert_eq!(public_description, baseline_description);
    assert!(
        public_description["structuredContent"]
            .get("journalCue")
            .is_none()
    );

    let crack_args = json!({"seed": 11, "digits": 5});
    let seti_args = json!({"seed": 12, "channels": 5});
    let quiz_args = json!({"seed": 13, "round": 0, "choices": 5});
    let reveal_args = json!({"id": "cult-of-pi"});
    let baseline_reveal = super::reveal_room_tool_for_journey(&reveal_args, &baseline_journey);
    let boon_reveal = super::reveal_room_tool_for_journey(&reveal_args, &boon_journey);
    let cases = [
        (
            PublicTool::RevealRoom,
            reveal_args,
            baseline_reveal,
            boon_reveal,
        ),
        (
            PublicTool::Crack,
            crack_args.clone(),
            super::crack_tool_at_level(&crack_args, 0),
            super::crack_tool_at_level(&crack_args, 5),
        ),
        (
            PublicTool::Seti,
            seti_args.clone(),
            super::seti_tool_at_level(&seti_args, 0),
            super::seti_tool_at_level(&seti_args, 7),
        ),
        (
            PublicTool::Quiz,
            quiz_args.clone(),
            super::quiz_tool_at_level(&quiz_args, 0),
            super::quiz_tool_at_level(&quiz_args, 3),
        ),
    ];
    for (tool, arguments, private_low, private_high) in cases {
        assert_ne!(
            private_low,
            private_high,
            "{} is state-sensitive",
            tool.name()
        );
        assert_eq!(
            super::viewer_result(tool, &arguments, &private_low),
            super::viewer_result(tool, &arguments, &private_high),
            "{} projection must be state-independent",
            tool.name()
        );
    }
}

#[test]
fn crack_rejects_code_lengths_outside_the_shared_contract() {
    for digits in [
        (numinous_core::MIN_CODE_DIGITS - 1) as u64,
        (numinous_core::MAX_CODE_DIGITS + 1) as u64,
        u64::MAX,
    ] {
        let result = super::crack_tool_at_level(&json!({"digits": digits}), 5);
        assert_eq!(result["isError"], true, "accepted {digits} digits");
    }
    for digits in [json!(-1), json!(4.0), json!("4"), Value::Null] {
        let result = super::crack_tool_at_level(&json!({"digits": digits}), 5);
        assert_eq!(result["isError"], true, "accepted {digits} digits");
    }
}

#[test]
fn broadcast_control_is_redacted_and_never_touches_progress() {
    let session = super::ConnectionBroadcast::new();
    let journey = super::test_state_path("broadcast-control-journey");
    let response = super::handle_request_with_session(
        &json!({
            "jsonrpc": "2.0",
            "id": 701,
            "method": "tools/call",
            "params": {"name": "broadcast_session", "arguments": {"action": "status"}}
        }),
        &journey,
        &session,
    )
    .expect("status response");
    assert_eq!(response["result"]["structuredContent"]["state"], "disabled");
    assert_eq!(
        response["result"]["structuredContent"]["privateActivityVisible"],
        false
    );
    assert!(!journey.exists());

    let secret = "numinous1.7.private-capability";
    let rejected = super::handle_request_with_session(
        &json!({
            "jsonrpc": "2.0",
            "id": 702,
            "method": "tools/call",
            "params": {"name": "broadcast_session", "arguments": {"action": "start", "pairing_code": secret}}
        }),
        &journey,
        &session,
    )
    .expect("rejected response");
    let encoded = rejected.to_string();
    assert!(!encoded.contains(secret));
    assert!(!journey.exists());
    // Reported from packaged play: a rejected start said only that pairing
    // failed, so the one recovery left was guessing another code. Name the
    // human invitation instead, without echoing what was tried.
    let guidance = rejected["result"]["content"][0]["text"]
        .as_str()
        .expect("rejection text");
    assert!(
        guidance.contains("Shared Play"),
        "a rejected start must name where a real code comes from: {guidance}"
    );
    assert!(
        !guidance.contains(secret),
        "guidance must not echo the attempted code: {guidance}"
    );

    // Every other failure is inspectable state, so it stays terse.
    let no_session = super::handle_request_with_session(
        &json!({
            "jsonrpc": "2.0",
            "id": 703,
            "method": "tools/call",
            "params": {"name": "broadcast_session", "arguments": {"action": "pause"}}
        }),
        &journey,
        &session,
    )
    .expect("pause response");
    assert!(
        !no_session["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Shared Play")
    );
}

#[test]
fn public_replays_normalize_daily_flags_and_effective_seeds() {
    let daily = super::replay_arguments(json!({
        "daily": true,
        "dailyDay": 20_260_718_u64,
        "response_mode": "compact"
    }));
    assert_eq!(daily, json!({"seed": 20_260_718_u64}));
    assert_eq!(
        super::replay_arguments(json!({"daily": false, "seed": 23})),
        json!({"seed": 23})
    );
    assert_eq!(
        super::replay_arguments(json!({"daily": false, "seed": -1})),
        json!({})
    );
}

#[test]
fn consented_handler_emits_public_play_and_keeps_control_and_progress_private() {
    use numinous_broadcast::{
        ConsentMachine, HandshakeResponse, PairingOffer, PairingVerdict, PublicTool,
        PublicToolEvent, WireMessage, configure_handshake_stream, configure_public_stream,
        numinous_compatibility, read_handshake_request, read_public_message, write_handshake_proof,
        write_handshake_response,
    };
    use std::io::BufReader;
    use std::net::{Ipv4Addr, TcpListener};
    use std::num::NonZeroU16;
    use std::sync::mpsc;
    use std::time::SystemTime;

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("listener");
    let port = NonZeroU16::new(listener.local_addr().expect("address").port()).expect("port");
    let offer = PairingOffer::generate(port, SystemTime::now()).expect("offer");
    let code = offer.display_code();
    let compatibility = numinous_compatibility().expect("compatibility");
    let mut gate = offer.into_gate(compatibility.clone());
    let (event_tx, event_rx) = mpsc::channel();
    let host = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        configure_handshake_stream(&stream).expect("handshake bounds");
        let hello = numinous_broadcast::read_handshake_hello_stream(&stream).expect("hello");
        let proof = gate.host_proof(&hello).expect("host proof");
        write_handshake_proof(&mut stream, &proof).expect("host proof");
        let mut reader = BufReader::new(stream.try_clone().expect("clone"));
        let request = read_handshake_request(&mut reader).expect("request");
        let PairingVerdict::Accepted { session_id } = gate.verify(&request, SystemTime::now())
        else {
            panic!("pairing must succeed");
        };
        let machine = ConsentMachine::new(session_id, compatibility.clone());
        machine.begin_awaiting().expect("awaiting");
        let consent_epoch = machine.allow().expect("allow");
        write_handshake_response(
            &mut stream,
            &HandshakeResponse::Accepted {
                session_id,
                consent_epoch,
                compatibility,
            },
        )
        .expect("response");
        configure_public_stream(&stream).expect("public bounds");
        let mut reader = BufReader::new(stream);
        let message =
            read_public_message::<_, PublicToolEvent>(&mut reader).expect("public message");
        event_tx.send(message).expect("send");
    });

    let session = super::ConnectionBroadcast::new();
    let journey = super::test_state_path("broadcast-integration-journey");
    let start = super::handle_request_with_session(
        &json!({
            "jsonrpc": "2.0",
            "id": 710,
            "method": "tools/call",
            "params": {
                "_meta": modern_meta(json!({})),
                "name": "broadcast_session",
                "arguments": {"action": "start", "pairing_code": code}
            }
        }),
        &journey,
        &session,
    )
    .expect("start response");
    assert_eq!(start["result"]["structuredContent"]["state"], "live");

    let mut intruder_meta = modern_meta(json!({}));
    intruder_meta[super::CLIENT_INFO_META_KEY]["name"] = json!("other-client");
    let same_connection_status = super::handle_request_with_session(
        &json!({
            "jsonrpc": "2.0",
            "id": 708,
            "method": "tools/call",
            "params": {
                "_meta": intruder_meta.clone(),
                "name": "broadcast_session",
                "arguments": {"action": "status"}
            }
        }),
        &journey,
        &session,
    )
    .expect("same-connection status response");
    assert_eq!(
        same_connection_status["result"]["structuredContent"]["state"],
        "live"
    );

    let forged_non_tool = super::handle_request_with_session(
        &json!({
            "jsonrpc": "2.0",
            "id": 709,
            "method": "ping",
            "params": {"name": "play_room", "arguments": {"id": "times-tables"}}
        }),
        &journey,
        &session,
    )
    .expect("ping response");
    assert_eq!(forged_non_tool["result"], json!({}));

    let private = super::handle_request_with_session(
        &json!({
            "jsonrpc": "2.0",
            "id": 711,
            "method": "tools/call",
            "params": {"name": "journey", "arguments": {}}
        }),
        &journey,
        &session,
    )
    .expect("private response");
    assert_eq!(private["result"]["isError"], false);

    let public = super::handle_request_with_session(
        &json!({
            "jsonrpc": "2.0",
            "id": 712,
            "method": "tools/call",
            "params": {
                "_meta": modern_meta(json!({})),
                "name": "play_room",
                "arguments": {"id": "times-tables", "width": 40, "height": 20, "t": 0.25}
            }
        }),
        &journey,
        &session,
    )
    .expect("public response");
    assert_eq!(public["result"]["isError"], false);

    let WireMessage::Event(event) = event_rx.recv().expect("event") else {
        panic!("first public message must be play");
    };
    assert_eq!(event.public_sequence, 0);
    assert_eq!(event.event.tool, PublicTool::PlayRoom);
    assert_eq!(event.event.arguments["id"], "times-tables");
    let mut expected_public_result = public["result"]
        .as_object()
        .expect("tool result object")
        .clone();
    expected_public_result.remove("_meta");
    expected_public_result.remove("resultType");
    assert_eq!(event.event.result, expected_public_result);
    host.join().expect("host");
}

#[test]
fn compact_response_mode_preserves_complete_structured_results() {
    let cases = [
        ("list_rooms", json!({})),
        ("describe_room", json!({"id":"times-tables"})),
        (
            "play_room",
            json!({"id":"times-tables","width":72,"height":32,"t":0.25}),
        ),
        (
            "listen_room",
            json!({"id":"times-tables","t":0.25,"pokes":[[0.375,0.5]]}),
        ),
        ("run_sim", json!({"id":"tribbles"})),
        ("quiz", json!({"seed":3})),
        ("quiz", json!({"seed":3,"guess":"A"})),
        ("gauntlet", json!({"seed":3})),
        (
            "gauntlet",
            json!({"seed":5,"answers":{
                "bites":[1,2],"shape":"A","sky":"B","wires":["9500"]
            }}),
        ),
        ("trophies", json!({})),
    ];

    for (tool, arguments) in cases {
        let default = call(tool, arguments.clone());
        let explicit_full = call(tool, with_response_mode(arguments.clone(), "full"));
        let compact = call(tool, with_response_mode(arguments, "compact"));

        assert_eq!(
            default, explicit_full,
            "{tool} full mode changed the default"
        );
        assert_eq!(
            default["result"]["structuredContent"], compact["result"]["structuredContent"],
            "{tool} compact mode changed the typed result"
        );
        assert_eq!(compact["result"]["isError"], false);
        let default_text = default["result"]["content"][0]["text"]
            .as_str()
            .expect("default text");
        let compact_text = compact["result"]["content"][0]["text"]
            .as_str()
            .expect("compact text");
        assert!(
            compact_text.len() * 4 <= default_text.len() * 3,
            "{tool} compact text should be smaller: {} versus {} bytes",
            compact_text.len(),
            default_text.len()
        );
        assert!(compact_text.contains("structuredContent"), "{tool}");
        if tool == "list_rooms" {
            for door in ["touch", "strange-loop", "wander"] {
                assert!(
                    compact_text.contains(door),
                    "compact discovery omitted {door}: {compact_text}"
                );
            }
        }
        if tool == "play_room" {
            for field in ["render", "pokes", "gesture", "status", "delta"] {
                assert!(
                    compact_text.contains(field),
                    "missing {field}: {compact_text}"
                );
            }
            assert!(
                !compact_text.contains("input"),
                "compact guidance must name only real fields: {compact_text}"
            );
        }
    }
}

#[test]
fn compact_response_mode_never_hides_errors_or_text_only_results() {
    let full_error = call("play_room", json!({"id":"no-such-room"}));
    let compact_error = call(
        "play_room",
        with_response_mode(json!({"id":"no-such-room"}), "compact"),
    );
    assert_eq!(compact_error, full_error);

    let full_text_only = call("list_sims", json!({}));
    let compact_text_only = call("list_sims", with_response_mode(json!({}), "compact"));
    assert_eq!(compact_text_only, full_text_only);

    for (tool, arguments) in [
        ("journey", json!({})),
        ("scores", json!({})),
        ("forget", json!({})),
    ] {
        let full = call(tool, arguments.clone());
        let compact = call(tool, with_response_mode(arguments, "compact"));
        assert_eq!(
            compact, full,
            "{tool} text carries information absent from structuredContent"
        );
    }
}

#[test]
fn response_mode_does_not_change_progress_or_invalid_call_side_effects() {
    let suffix = format!("{}-response-mode", std::process::id());
    let full_path = std::env::temp_dir().join(format!("numinous-{suffix}-full.txt"));
    let compact_path = std::env::temp_dir().join(format!("numinous-{suffix}-compact.txt"));
    let invalid_path = std::env::temp_dir().join(format!("numinous-{suffix}-invalid.txt"));
    let notification_path =
        std::env::temp_dir().join(format!("numinous-{suffix}-notification.txt"));
    for path in [&full_path, &compact_path, &invalid_path, &notification_path] {
        let _ = std::fs::remove_file(path);
    }

    let request = |mode: &str| {
        json!({
            "jsonrpc":"2.0","id":77,"method":"tools/call",
            "params":{"name":"play_room","arguments":{
                "id":"times-tables","t":0.25,"response_mode":mode
            }}
        })
    };
    let full = handle_request_with(&request("full"), &full_path).expect("full response");
    let compact =
        handle_request_with(&request("compact"), &compact_path).expect("compact response");
    assert_eq!(
        full["result"]["structuredContent"],
        compact["result"]["structuredContent"]
    );
    assert_eq!(
        numinous_core::load_journey_file(&full_path),
        numinous_core::load_journey_file(&compact_path)
    );

    for (invalid, expected) in [
        (json!("brief"), "must be one of"),
        (json!(3), "must be a string"),
        (Value::Null, "must be a string"),
        (json!([]), "must be a string"),
    ] {
        let response = handle_request_with(
            &json!({
                "jsonrpc":"2.0","id":78,"method":"tools/call",
                "params":{"name":"play_room","arguments":{
                    "id":"times-tables","response_mode":invalid
                }}
            }),
            &invalid_path,
        )
        .expect("invalid mode receives guidance");
        assert_eq!(response["result"]["isError"], true);
        assert!(
            response["result"]["content"][0]["text"]
                .as_str()
                .unwrap_or_default()
                .contains(expected)
        );
    }
    assert!(
        !invalid_path.exists(),
        "invalid presentation arguments must not record a visit"
    );

    let notification = json!({
        "jsonrpc":"2.0","method":"tools/call",
        "params":{"name":"play_room","arguments":{
            "id":"times-tables","t":0.25,"response_mode":"compact"
        }}
    });
    assert_eq!(
        handle_request_with(&notification, &notification_path),
        None,
        "notifications record progress but return no response"
    );
    assert_eq!(
        numinous_core::load_journey_file(&full_path),
        numinous_core::load_journey_file(&notification_path),
        "compact notifications record exactly the same visit"
    );

    for path in [full_path, compact_path, invalid_path, notification_path] {
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(format!("{}.lock", path.display()));
    }
}

#[test]
fn declared_tool_schemas_are_enforced_at_runtime() {
    let too_many_pokes: Vec<_> = (0..=numinous_core::MAX_ROOM_POKES)
        .map(|_| json!([0.5, 0.5]))
        .collect();
    let cases = vec![
        ("list_rooms", json!([]), "must be an object"),
        ("describe_room", json!({}), "required argument 'id'"),
        (
            "play_room",
            json!({"id":"lorenz","widht":7}),
            "Unexpected argument 'widht'",
        ),
        (
            "play_room",
            json!({"id":"lorenz","width":"7"}),
            "must be an integer",
        ),
        ("play_room", json!({"id":"lorenz","width":0}), "at least 1"),
        ("play_room", json!({"id":"lorenz","height":0}), "at least 1"),
        (
            "play_room",
            json!({"id":"lorenz","width":super::MAX_TOOL_WIDTH + 1}),
            "at most 512",
        ),
        (
            "play_room",
            json!({"id":"lorenz","height":super::MAX_TOOL_HEIGHT + 1}),
            "at most 256",
        ),
        ("play_room", json!({"id":"lorenz","t":-1.0}), "at least 0"),
        (
            "play_room",
            json!({"id":"lorenz","t":1.0}),
            "0.0 through 0.999",
        ),
        (
            "play_room",
            json!({"id":"x".repeat(super::MAX_TOOL_ID_CHARS + 1)}),
            "at most 64 characters",
        ),
        (
            "plot_expression",
            json!({"expr":"x".repeat(numinous_core::MAX_STUDIO_SOURCE_CHARS + 1)}),
            "at most 512 characters",
        ),
        (
            "save_creation",
            json!({"expr":"x".repeat(numinous_core::MAX_STUDIO_SOURCE_CHARS + 1)}),
            "at most 512 characters",
        ),
        (
            "save_creation",
            json!({"expr":"x","title":"x".repeat(numinous_core::MAX_META_TEXT_CHARS + 1)}),
            "at most 64 characters",
        ),
        (
            "save_creation",
            json!({"expr":"x","credit":"x".repeat(numinous_core::MAX_CREDIT_CHARS + 1)}),
            "at most 160 characters",
        ),
        (
            "save_creation",
            json!({"expr":"x","era":"future"}),
            "must be one of",
        ),
        (
            "open_creation",
            json!({"capsule":"x".repeat(numinous_core::MAX_SHARE_INPUT_BYTES + 1)}),
            "at most 8192 characters",
        ),
        (
            "fork_creation",
            json!({"parent":"x".repeat(numinous_core::MAX_SHARE_INPUT_BYTES + 1)}),
            "at most 8192 characters",
        ),
        (
            "cairn",
            json!({"leave":"x".repeat(numinous_core::cairn::MAX_BEQUEST_CHARS + 1)}),
            "at most 140 characters",
        ),
        (
            "sing_expression",
            json!({"expr":"sin(x)","notes":65}),
            "at most 64",
        ),
        (
            "play_room",
            json!({"id":"lorenz","pokes":[[0.5]]}),
            "at least 2 items",
        ),
        (
            "play_room",
            json!({"id":"lorenz","pokes":too_many_pokes}),
            "at most",
        ),
        (
            "play_room",
            json!({"id":"lorenz","gesture":[{"kind":"cancel","note":"hidden"}]}),
            "exactly one declared event shape",
        ),
        (
            "play_room",
            json!({"id":"lorenz","gesture":{"kind":"down","x":0.5,"y":0.5,"t":0.25}}),
            "for example [{\"kind\":\"down\"",
        ),
        (
            "play_room",
            json!({"id":"lorenz","gesture":[{"kind":"down"}]}),
            "exactly one declared event shape",
        ),
        (
            "play_room",
            json!({"id":"lorenz","gesture":[{"kind":"cancel","x":0.5}]}),
            "exactly one declared event shape",
        ),
        (
            "listen_room",
            json!({"id":"lorenz","variation":-1}),
            "at least 0",
        ),
        (
            "challenge",
            json!({"id":"lorenz","kind":"mystery"}),
            "must be one of",
        ),
        ("munch", json!({"bites":["first"]}), "bites[0]"),
        ("forget", json!({"confirm":"yes"}), "must be a boolean"),
        (
            "play_room",
            json!({"id":"lorenz","receipt":"yes"}),
            "must be a boolean",
        ),
        (
            "gauntlet",
            json!({"answers":{"surprise":42}}),
            "unexpected field 'surprise'",
        ),
        (
            "list_rooms",
            json!({"surprise":42}),
            "Unexpected argument 'surprise'",
        ),
        (
            "list_rooms",
            json!({"response_mode":"brief"}),
            "must be one of",
        ),
        ("quiz", json!({"seed":3,"choices":7}), "must be at most 6"),
    ];

    for (tool, arguments, expected) in cases {
        let response = call(tool, arguments);
        let text = tool_error_text(&response);
        assert!(
            text.contains(expected),
            "{tool} should guide with {expected:?}, got: {text}"
        );
    }
}

#[test]
fn list_rooms_signposts_survive_compact_and_full_projection() {
    for mode in ["compact", "full"] {
        let response = call("list_rooms", json!({"response_mode":mode}));
        let result = &response["result"];
        let rows = result["structuredContent"]["rooms"].as_array().unwrap();
        assert_eq!(rows.len(), numinous_core::ROOM_CATALOG.len());
        for (metadata, row) in numinous_core::ROOM_CATALOG.iter().zip(rows) {
            assert_eq!(row["id"], metadata.id);
            let signs = numinous_core::RoomSignposts::for_room(metadata.id);
            assert_eq!(
                row.get("frontHall").map(Value::as_bool),
                signs.front_hall.then_some(Some(true))
            );
            assert_eq!(
                row.get("authoredMathematics").map(Value::as_bool),
                signs.authored_mathematics.then_some(Some(true))
            );
        }
        let summary = result["content"][0]["text"].as_str().unwrap();
        assert!(summary.contains("frontHall") && summary.contains("authoredMathematics"));
    }
}

#[test]
fn representative_valid_arguments_cross_the_schema_boundary() {
    let calls = [
        ("list_rooms", json!({})),
        ("describe_room", json!({"id":"lorenz"})),
        (
            "play_room",
            json!({"id":"lorenz","t":0.5,"width":40,"height":20,"variation":0}),
        ),
        (
            "challenge",
            json!({"id":"times-tables","kind":"touch","seed":3}),
        ),
        ("predict", json!({"id":"slope-rider","seed":4})),
        (
            "run_sim",
            json!({"id":"tribbles","params":{"breeding-rate":2.0}}),
        ),
        ("munch", json!({"seed":1,"round":0,"bites":[1]})),
        ("party", json!({"guests":5,"shakes":[[1,2,"r"]]})),
        ("forget", json!({"confirm":false,"scores":false})),
    ];

    for (tool, arguments) in calls {
        let response = call(tool, arguments);
        assert_eq!(
            response["result"]["isError"], false,
            "valid {tool} call was rejected: {response}"
        );
    }

    let play = call("play_room", json!({"id":"lorenz","width":40,"height":20}));
    assert_eq!(play["result"]["structuredContent"]["width"], 40);
    assert_eq!(play["result"]["structuredContent"]["height"], 20);
    let quiz = call("quiz", json!({"seed":3,"choices":3}));
    assert_eq!(quiz["result"]["isError"], false, "{quiz}");
    assert_eq!(
        quiz["result"]["structuredContent"]["choices"]
            .as_array()
            .map(Vec::len),
        Some(3)
    );
}

#[test]
fn crack_presents_replays_and_defuses() {
    let clue = handle_request(&json!({
        "jsonrpc":"2.0","id":90,"method":"tools/call",
        "params":{"name":"crack","arguments":{"seed":5}}
    }))
    .expect("must respond");
    assert_eq!(clue["result"]["isError"], false);
    let text = clue["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Clue:"));
    // The known code for seed 5 with 4 digits (from the CLI e2e): 9500.
    let win = handle_request(&json!({
        "jsonrpc":"2.0","id":91,"method":"tools/call",
        "params":{"name":"crack","arguments":{"seed":5,"guesses":["1234","9500"]}}
    }))
    .expect("must respond");
    let text = win["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("DEFUSED"), "{text}");
    assert_eq!(win["result"]["structuredContent"]["defused"], true);
}

#[test]
fn crack_accounts_for_the_final_guess_and_the_unplayed_suffix() {
    let won = call("crack", json!({"seed":3,"guesses":["2720","1111"]}));
    let result = &won["result"];
    assert_eq!(
        result["content"][0]["text"],
        "2720: 4 locked, 0 loose\nDEFUSED on try 1 with 7 to spare. You cracked it.\nGuesses skipped after the game ended: 1."
    );
    let data = &result["structuredContent"];
    assert_eq!(data["ignoredGuesses"], 1);
    assert_eq!(data["attemptsToSpare"], 7);
    assert_eq!(
        data["feedback"],
        json!([{"guess":"2720","locked":4,"loose":0}])
    );

    let scores = call("scores", json!({}));
    assert_eq!(
        scores["result"]["structuredContent"]["top"][0]["score"],
        data["attemptsToSpare"]
    );

    let mut history = vec!["0111"; 8];
    history.extend(["2720", "3333"]);
    let lost = call("crack", json!({"seed":3,"guesses":history}));
    let data = &lost["result"]["structuredContent"];
    assert_eq!(data["defused"], false);
    assert_eq!(data["ignoredGuesses"], 2);
    assert_eq!(data["feedback"].as_array().unwrap().len(), 8);
    let text = lost["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("0111: "))
            .count(),
        8
    );
    assert!(text.ends_with("BOOM. It was 2720.\nGuesses skipped after the game ended: 2."));

    let open = call("crack", json!({"seed":3,"guesses":vec!["0000";7]}));
    assert_eq!(open["result"]["structuredContent"]["triesLeft"], 1);
    assert!(
        open["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("1 try left.")
    );
    let before = super::load_journey(&super::journey_path());
    let invalid = call("crack", json!({"seed":3,"guesses":["0000","abc2720"]}));
    assert_eq!(
        tool_error_text(&invalid),
        "Guess 2 must be exactly 4 digits (0-9)."
    );
    assert_eq!(super::load_journey(&super::journey_path()), before);
}

#[test]
fn wrong_room_field_names_the_supplied_and_required_arguments() {
    for (name, supplied, expected) in [
        ("play_room", "room", "id"),
        ("describe_room", "room", "id"),
        ("challenge", "room", "id"),
        ("study_room", "id", "room"),
    ] {
        let rejected = call(name, json!({(supplied): "julia"}));
        assert_eq!(
            tool_error_text(&rejected),
            format!("Unexpected argument '{supplied}'. Missing required argument '{expected}'.")
        );
    }
    let rejected = call(
        "run_sim",
        json!({"id":"tribbles","params":{"line\nbreak":"slow"}}),
    );
    assert_eq!(
        tool_error_text(&rejected),
        "Argument 'params.line\\nbreak' must be a number."
    );
}

#[test]
fn seti_and_aliens_present_then_grade() {
    let scan = handle_request(&json!({
        "jsonrpc":"2.0","id":92,"method":"tools/call",
        "params":{"name":"seti","arguments":{"seed":3}}
    }))
    .expect("must respond");
    assert!(
        scan["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("THE SKY")
    );
    let graded = handle_request(&json!({
        "jsonrpc":"2.0","id":93,"method":"tools/call",
        "params":{"name":"seti","arguments":{"seed":3,"guess":"A"}}
    }))
    .expect("must respond");
    assert!(
        graded["result"]["structuredContent"]["correct"].is_boolean(),
        "graded either way"
    );
    let signal = handle_request(&json!({
        "jsonrpc":"2.0","id":94,"method":"tools/call",
        "params":{"name":"aliens","arguments":{"seed":2}}
    }))
    .expect("must respond");
    let terms = signal["result"]["structuredContent"]["terms"]
        .as_array()
        .expect("terms shown");
    assert!(!terms.is_empty());
}

#[test]
fn the_gauntlet_presents_four_stages_and_grades_a_run() {
    let stages = handle_request(&json!({
        "jsonrpc":"2.0","id":95,"method":"tools/call",
        "params":{"name":"gauntlet","arguments":{"seed":5}}
    }))
    .expect("must respond");
    let text = stages["result"]["content"][0]["text"].as_str().unwrap();
    for stage in ["MUNCH", "THE SHAPE", "THE SKY", "THE BOMB"] {
        assert!(text.contains(stage), "{stage} in {text}");
    }
    let run = handle_request(&json!({
        "jsonrpc":"2.0","id":96,"method":"tools/call",
        "params":{"name":"gauntlet","arguments":{"seed":5,"answers":{
            "bites":[1,2],"shape":"A","sky":"B","wires":["9500"]
        }}}
    }))
    .expect("must respond");
    let sc = &run["result"]["structuredContent"];
    assert_eq!(sc["game"], "gauntlet");
    assert!(sc["total"].as_i64().is_some());
    assert!(sc["clean"].as_u64().is_some());
}

#[test]
fn malformed_gauntlet_wire_does_not_consume_an_attempt() {
    let puzzle = numinous_core::GauntletPuzzle::new(5);
    let code = puzzle.bomb_code_text();
    let run = handle_request(&json!({
        "jsonrpc":"2.0","id":97,"method":"tools/call",
        "params":{"name":"gauntlet","arguments":{"seed":5,"answers":{
            "bites":[],"shape":"","sky":"","wires":["not a wire", code]
        }}}
    }))
    .expect("must respond");
    let sc = &run["result"]["structuredContent"];
    assert_eq!(sc["stageScores"][3], 40);
    assert_eq!(sc["reveals"][3], "BOMB: DEFUSED. +40  CLEAN");
}

#[test]
fn sunflower_replays_erases_and_inspects_over_party() {
    let run = |options: Value| {
        let response = call("party", json!({"sunflower": options}));
        assert_eq!(response["result"]["isError"], false, "{response}");
        response["result"]["structuredContent"].clone()
    };
    let triple = json!([[1, 2], [3, 4], [5, 6]]);
    let drawn = run(json!({"toggle": triple, "inspect": triple, "challenge":true}));
    assert_eq!(drawn["inspection"]["core"], json!([]));
    assert_eq!(drawn["inspection"]["intersections"], json!([[], [], []]));
    assert_eq!(drawn["witness"], drawn["inspection"]);
    assert!(drawn.get("explanation").is_none());
    let replayed = run(json!({"board":drawn["board"],"inspect":triple,"challenge":true}));
    assert_eq!(replayed, drawn);
    let changed = run(json!({"board":drawn["board"],"toggle":[[4,3]],"reveal":true}));
    assert_eq!(changed["edges"], json!([[1, 2], [5, 6]]));
    assert!(changed["witness"].is_null());
    assert!(changed["explanation"].is_string());
    let empty = run(json!({}));
    assert_eq!(empty["board"], "0000");
    assert!(empty.get("challenge").is_none());

    for invalid in [
        json!({"sunflower":{},"shakes":[]}),
        json!({"sunflower":{},"guests":6}),
        json!({"sunflower":{"board":"FFFF"}}),
        json!({"sunflower":{"toggle":[[1,1]]}}),
        json!({"sunflower":{"toggle":[[1,7]]}}),
        json!({"sunflower":{"inspect":[[1,2]]}}),
        json!({"sunflower":{"inspect":triple}}),
        json!({"sunflower":{"challenge":"true"}}),
        json!({"sunflower":{"unexpected":true}}),
    ] {
        assert_eq!(call("party", invalid)["result"]["isError"], true);
    }
}

#[test]
fn party_shake_errors_identify_the_move_and_recover() {
    for (shakes, problem) in [
        (json!([[1, 2, "green"]]), "Choose r or b"),
        (json!([[1, 2, "reddish"]]), "Choose r or b"),
        (json!([[1, 2, ""]]), "Choose r or b"),
        (json!([[0, 0, "r"]]), "numbered 1 to 5"),
        (json!([[1, 6, "r"]]), "Guest 6 is outside"),
        (json!([[2, 2, "r"]]), "cannot shake their own hand"),
        (
            json!([[1, 2, "r"], [2, 1, "b"]]),
            "Shake 2. Handshake 2-1 is already shaded",
        ),
    ] {
        let response = call("party", json!({"shakes":shakes}));
        assert!(tool_error_text(&response).contains(problem), "{response}");
    }
    let out_of_range = call("party", json!({"guests": -1}));
    assert!(tool_error_text(&out_of_range).contains("at least 4"));
    let board = call(
        "party",
        json!({"shakes":[[1,2,"Blue"],[2,3,"B"],[1,3,"b"]]}),
    );
    assert_eq!(
        board["result"]["structuredContent"]["triangle"],
        json!([1, 2, 3])
    );
}

#[test]
fn the_new_games_present_grade_and_guide() {
    let garden = handle_request(&json!({
        "jsonrpc":"2.0","id":110,"method":"tools/call",
        "params":{"name":"hackenbush","arguments":{"seed":2}}
    }))
    .expect("must respond");
    assert!(
        garden["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("winnable")
    );
    let bad = handle_request(&json!({
        "jsonrpc":"2.0","id":111,"method":"tools/call",
        "params":{"name":"hackenbush","arguments":{"seed":2,"moves":[[99,1]]}}
    }))
    .expect("must respond");
    assert_eq!(bad["result"]["isError"], true, "illegal cuts guide");

    let escaped = handle_request(&json!({
        "jsonrpc":"2.0","id":112,"method":"tools/call",
        "params":{"name":"party","arguments":{"guests":5,"shakes":[
            [1,2,"r"],[2,3,"r"],[3,4,"r"],[4,5,"r"],[5,1,"r"],
            [1,3,"b"],[2,4,"b"],[3,5,"b"],[4,1,"b"],[5,2,"b"]
        ]}}
    }))
    .expect("must respond");
    assert_eq!(
        escaped["result"]["structuredContent"]["escaped"], true,
        "the pentagon's escape works over MCP"
    );

    let graded = handle_request(&json!({
        "jsonrpc":"2.0","id":113,"method":"tools/call",
        "params":{"name":"fifteen","arguments":{"seed":3,"rounds":3,"calls":["S","S","S"]}}
    }))
    .expect("must respond");
    assert!(
        graded["result"]["structuredContent"]["correct"]
            .as_u64()
            .is_some()
    );
}

#[test]
fn choose_and_trophies_read_the_record() {
    let file = std::env::temp_dir().join("numinous_mcp_choose_test.txt");
    let journey = numinous_core::Journey {
        plays: 3, // level 3: two boons banked
        ..Default::default()
    };
    let _ = std::fs::write(&file, journey.to_text());
    let menu = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":97,"method":"tools/call",
            "params":{"name":"choose","arguments":{}}
        }),
        &file,
    )
    .expect("must respond");
    let options = menu["result"]["structuredContent"]["options"]
        .as_array()
        .expect("a menu")
        .len();
    assert_eq!(options, 3);
    let spent = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":98,"method":"tools/call",
            "params":{"name":"choose","arguments":{"pick":2}}
        }),
        &file,
    )
    .expect("must respond");
    assert!(
        spent["result"]["structuredContent"]["chosen"]
            .as_str()
            .unwrap()
            .starts_with("cut:")
    );
    let case = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":99,"method":"tools/call",
            "params":{"name":"trophies","arguments":{}}
        }),
        &file,
    )
    .expect("must respond");
    assert!(
        case["result"]["structuredContent"]["total"]
            .as_u64()
            .unwrap()
            >= 18
    );
    let _ = std::fs::remove_file(&file);
}

#[test]
fn nim_replays_statelessly_and_teaches_on_victory() {
    let opening = handle_request(&json!({
        "jsonrpc":"2.0","id":80,"method":"tools/call",
        "params":{"name":"nim","arguments":{"seed":3}}
    }))
    .expect("must respond");
    let heaps = opening["result"]["structuredContent"]["heaps"]
        .as_array()
        .expect("heaps")
        .clone();
    assert_eq!(heaps.len(), 3);
    // Play the Order's own strategy against it: compute the zeroing move.
    let h: Vec<u32> = heaps.iter().map(|v| v.as_u64().unwrap() as u32).collect();
    let x = h.iter().fold(0u32, |a, &v| a ^ v);
    let (i, take) = h
        .iter()
        .enumerate()
        .find_map(|(i, &v)| ((v ^ x) < v).then(|| (i, v - (v ^ x))))
        .expect("a winning move exists: the openings are winnable");
    let reply = handle_request(&json!({
        "jsonrpc":"2.0","id":81,"method":"tools/call",
        "params":{"name":"nim","arguments":{"seed":3,"moves":[[i+1,take]]}}
    }))
    .expect("must respond");
    assert_eq!(reply["result"]["isError"], false);
    // Either the game continues deterministically or it is already won.
    let text = reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Order") || text.contains("secret"));

    let bad = handle_request(&json!({
        "jsonrpc":"2.0","id":82,"method":"tools/call",
        "params":{"name":"nim","arguments":{"seed":3,"moves":[[9,1]]}}
    }))
    .expect("must respond");
    assert_eq!(bad["result"]["isError"], true);
}

#[test]
fn scores_post_and_rank_across_minds() {
    let path = std::env::temp_dir().join("numinous_mcp_scores_test.txt");
    let _ = std::fs::remove_file(&path);
    let empty = super::scores_tool(&path);
    assert_eq!(empty["structuredContent"]["count"], 0);
    assert_eq!(empty["structuredContent"]["top"], json!([]));
    assert_eq!(empty["structuredContent"]["truncated"], false);
    assert!(super::post_score(&path, "munch seed:7 board:0", 40));
    assert!(!super::post_score(&path, "munch seed:7 board:0", 10));
    assert!(super::post_score(&path, "munch seed:7 board:0", 90));
    let resp = super::scores_tool(&path);
    let text = resp["content"][0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("HIGH SCORES"));
    assert!(text.contains("90"));
    assert_eq!(resp["structuredContent"]["count"], 1);
    assert_eq!(resp["structuredContent"]["truncated"], false);
    assert_eq!(resp["structuredContent"]["top"][0]["score"], 90);

    for index in 0..20 {
        assert!(super::post_score(
            &path,
            &format!("quiz seed:{index} round:0"),
            100 + index,
        ));
    }
    let bounded = super::scores_tool(&path);
    assert_eq!(bounded["structuredContent"]["count"], 21);
    assert_eq!(
        bounded["structuredContent"]["top"]
            .as_array()
            .expect("top array")
            .len(),
        15
    );
    assert_eq!(bounded["structuredContent"]["truncated"], true);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn game_results_carry_structured_content_for_leaderboards() {
    let all: Vec<u64> = (1..=30).collect();
    let munched = handle_request(&json!({
        "jsonrpc":"2.0","id":70,"method":"tools/call",
        "params":{"name":"munch","arguments":{"seed":7,"round":0,"bites":all}}
    }))
    .expect("tools/call must respond");
    let s = &munched["result"]["structuredContent"];
    assert_eq!(s["game"], "munch");
    assert!(s["score"].is_i64() || s["score"].is_u64());
    assert_eq!(s["leftBehind"], 0);

    let quizzed = handle_request(&json!({
        "jsonrpc":"2.0","id":71,"method":"tools/call",
        "params":{"name":"quiz","arguments":{"seed":7,"round":0,"guess":"A"}}
    }))
    .expect("tools/call must respond");
    let s = &quizzed["result"]["structuredContent"];
    assert!(s["correct"].is_boolean());
    assert!(s["answerTitle"].is_string());
}

#[test]
fn munch_presents_then_grades_the_same_board_for_everyone() {
    let shown = handle_request(&json!({
        "jsonrpc":"2.0","id":60,"method":"tools/call",
        "params":{"name":"munch","arguments":{"seed":7,"round":0}}
    }))
    .expect("tools/call must respond");
    let text = shown["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Eat the"), "got: {text}");
    assert!(text.contains("[ 1]"));

    // Eat everything: hits plus every possible bad bite, scored deterministically.
    let all: Vec<u64> = (1..=30).collect();
    let graded = handle_request(&json!({
        "jsonrpc":"2.0","id":61,"method":"tools/call",
        "params":{"name":"munch","arguments":{"seed":7,"round":0,"bites":all}}
    }))
    .expect("tools/call must respond");
    let text = graded["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Score:"), "got: {text}");
    assert!(text.contains("0 left behind"));
}

#[test]
fn munch_summary_uses_singular_for_one_bad_bite_and_plural_otherwise() {
    let one_bad = handle_request(&json!({
        "jsonrpc":"2.0","id":610,"method":"tools/call",
        "params":{"name":"munch","arguments":{"seed":2,"round":0,"bites":[7]}}
    }))
    .expect("tools/call must respond");
    let one_text = one_bad["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert_eq!(one_bad["result"]["structuredContent"]["badBites"], 1);
    assert!(one_text.contains("1 bad bite,"), "got: {one_text}");
    assert!(!one_text.contains("1 bad bites"), "got: {one_text}");

    let zero_bad = handle_request(&json!({
        "jsonrpc":"2.0","id":611,"method":"tools/call",
        "params":{"name":"munch","arguments":{"seed":2,"round":0,"bites":[]}}
    }))
    .expect("tools/call must respond");
    let zero_text = zero_bad["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert_eq!(zero_bad["result"]["structuredContent"]["badBites"], 0);
    assert!(zero_text.contains("0 bad bites,"), "got: {zero_text}");
}

#[test]
fn munch_defaults_to_the_shared_complete_deck_round() {
    let shown = handle_request(&json!({
        "jsonrpc":"2.0","id":62,"method":"tools/call",
        "params":{"name":"munch","arguments":{"seed":7}}
    }))
    .expect("tools/call must respond");
    assert_eq!(
        shown["result"]["structuredContent"]["round"],
        numinous_core::FULL_DECK_ROUND
    );
    let tools = handle_request(&json!({
        "jsonrpc":"2.0","id":63,"method":"tools/list"
    }))
    .expect("tools/list must respond");
    let munch = tools["result"]["tools"]
        .as_array()
        .and_then(|tools| tools.iter().find(|tool| tool["name"] == "munch"))
        .expect("munch descriptor");
    let description = munch["description"].as_str().unwrap_or_default();
    assert!(description.contains("Fibonacci"), "{description}");
    assert!(description.contains("digit sums"), "{description}");
}

#[test]
fn munch_rejects_off_board_bite_numbers_with_explicit_range_error() {
    for bites in [json!([999]), json!([3, 4, 31]), json!([0])] {
        let reply = handle_request(&json!({
            "jsonrpc":"2.0","id":612,"method":"tools/call",
            "params":{"name":"munch","arguments":{"seed":7,"bites":bites}}
        }))
        .expect("tools/call must respond");
        assert_eq!(reply["result"]["isError"], true, "bites={bites:?}");
        let msg = reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(
            msg.contains("30") || msg.contains("1"),
            "unexpected error for {bites:?}: {msg}"
        );
    }

    let tools = handle_request(&json!({"jsonrpc":"2.0","id":613,"method":"tools/list"}))
        .expect("tools/list must respond");
    let munch = tools["result"]["tools"]
        .as_array()
        .and_then(|tools| tools.iter().find(|tool| tool["name"] == "munch"))
        .expect("munch descriptor");
    assert_eq!(
        munch["inputSchema"]["properties"]["bites"]["items"]["maximum"],
        30
    );
}

#[test]
fn quiz_rejects_non_choice_guesses_without_revealing_the_answer() {
    let puzzle = handle_request(&json!({
        "jsonrpc":"2.0","id":614,"method":"tools/call",
        "params":{"name":"quiz","arguments":{"seed":7}}
    }))
    .expect("tools/call must respond");
    let expected = numinous_core::build_round_sized(7, 0, 54, 22, 4);
    assert_eq!(
        puzzle["result"]["structuredContent"]["choices"]
            .as_array()
            .map(Vec::len),
        Some(4)
    );

    for bad_guess in ["Z", "hello", "", "AB", "E", "1"] {
        let reply = handle_request(&json!({
            "jsonrpc":"2.0","id":615,"method":"tools/call",
            "params":{"name":"quiz","arguments":{"seed":7,"guess":bad_guess}}
        }))
        .expect("tools/call must respond");
        assert_eq!(reply["result"]["isError"], true, "guess={bad_guess}");
        assert!(reply["result"].get("structuredContent").is_none());
        let msg = reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(msg.contains("A, B, C, D"), "guess={bad_guess}: {msg}");
        assert!(
            !msg.contains(expected.answer_title),
            "answer leaked on invalid guess {bad_guess}: {msg}"
        );
    }
}

#[test]
fn an_agent_earns_xp_and_sees_its_level() {
    // Hermetic: an explicit temp journey file, no environment involved.
    let path = std::env::temp_dir().join("numinous_mcp_journey_test.txt");
    let _ = std::fs::remove_file(&path);

    super::record_progress(
        &json!({
            "jsonrpc":"2.0","id":50,"method":"tools/call",
            "params":{"name":"run_sim","arguments":{"id":"wing"}}
        }),
        &Value::Null,
        &path,
    );
    super::record_progress(
        &json!({
            "jsonrpc":"2.0","id":51,"method":"tools/call",
            "params":{"name":"play_room","arguments":{"id":"lorenz"}}
        }),
        &Value::Null,
        &path,
    );
    let resp = super::handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":52,"method":"tools/call",
            "params":{"name":"journey","arguments":{}}
        }),
        &path,
    )
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("LV"), "got: {text}");
    assert!(text.contains("2 XP"), "a play and a visit: {text}");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn varied_progress_records_only_listed_rooms_once() {
    let path = std::env::temp_dir().join("numinous_mcp_varied_progress_test.txt");
    let _ = std::fs::remove_file(&path);
    for (id, variation) in [
        ("times-tables", 42),
        ("times-tables", 42),
        ("tetractys", 42),
        ("missing", 42),
    ] {
        super::record_progress(
            &json!({
                "jsonrpc":"2.0","id":53,"method":"tools/call",
                "params":{"name":"play_room","arguments":{"id":id,"variation":variation}}
            }),
            &Value::Null,
            &path,
        );
    }
    super::record_progress(
        &json!({
            "jsonrpc":"2.0","id":54,"method":"tools/call",
            "params":{"name":"play_room","arguments":{
                "id":"kepler-areas","pokes":[[0.8,0.5]],
                "speed_wager":"faster","aha_summon":true
            }}
        }),
        &Value::Null,
        &path,
    );
    super::record_progress(
        &json!({
            "jsonrpc":"2.0","id":55,"method":"tools/call",
            "params":{"name":"play_room","arguments":{"id":"kepler-laws"}}
        }),
        &Value::Null,
        &path,
    );

    let journey = super::load_journey(&path);
    assert!(
        journey.wagers.is_empty(),
        "other rooms do not grade attention"
    );
    assert_eq!(journey.visited.len(), 2);
    assert!(journey.visited.contains("times-tables"));
    assert!(journey.visited.contains("kepler-laws"));
    assert!(!journey.visited.contains("kepler-areas"));
    assert!(journey.has_consolidated("kepler-laws"));
    assert!(!journey.visited.contains("tetractys"));
    assert!(!journey.visited.contains("missing"));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn play_room_records_an_attention_wager_and_listen_room_does_not() {
    let path = std::env::temp_dir().join("numinous_mcp_attention_wager.txt");
    let _ = std::fs::remove_file(&path);
    let y = (0.15 - 0.08) / (4.0 - 0.08);
    let x = (1.6 + 1.8) / 3.6 * 0.88;
    let decoy_y = (1.8 - 1.2) / 3.6;
    let pokes = [[0.95, y], [x, decoy_y], [0.75, 0.95]];
    super::record_progress(
        &json!({
            "jsonrpc":"2.0","id":70,"method":"tools/call",
            "params":{"name":"listen_room","arguments":{"id":"attention","t":0.2,"pokes":pokes}}
        }),
        &Value::Null,
        &path,
    );
    let listened = super::load_journey(&path);
    assert!(listened.visited.contains("attention"));
    assert!(listened.wagers.is_empty());
    super::record_progress(
        &json!({
            "jsonrpc":"2.0","id":71,"method":"tools/call",
            "params":{"name":"play_room","arguments":{"id":"attention","t":0.2,"pokes":pokes}}
        }),
        &Value::Null,
        &path,
    );
    let played = super::load_journey(&path);
    assert!(
        played.wagers.contains("attention:4:right"),
        "{:?}",
        played.wagers
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn an_agent_can_create_in_the_studio() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":40,"method":"tools/call",
        "params":{"name":"plot_expression","arguments":{"expr":"sin(3*x) + x/2"}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains('#'), "the curve has ink");
    assert_eq!(resp["result"]["isError"], false);
    assert_eq!(resp["result"]["structuredContent"]["discovery"], "manual");
    assert_eq!(resp["result"]["structuredContent"]["valid"], true);

    let expanded = handle_request(&json!({
        "jsonrpc":"2.0","id":42,"method":"tools/call",
        "params":{"name":"plot_expression","arguments":{
            "expr":"min(max(mod(floor(3*x), 5), 1), 3)"
        }}
    }))
    .expect("expanded Studio grammar must respond");
    assert_eq!(expanded["result"]["isError"], false);
    assert_eq!(expanded["result"]["structuredContent"]["valid"], true);
    assert!(
        expanded["result"]["structuredContent"]["plot"]
            .as_str()
            .is_some_and(|plot| plot.contains('#'))
    );

    let bad = handle_request(&json!({
        "jsonrpc":"2.0","id":41,"method":"tools/call",
        "params":{"name":"plot_expression","arguments":{"expr":"sin("}}
    }))
    .expect("tools/call must respond");
    assert_eq!(bad["result"]["isError"], true);
    assert_eq!(
        bad["result"]["content"][0]["text"],
        "expression ended at column 5; expected a number, variable, function, or '('",
    );

    // A crafted deeply nested expression must return an error, never
    // overflow the stack and abort the server (a Rust stack overflow is
    // uncatchable). Both studio-parsing tools share the guarded parser.
    let deep = format!("{}1{}", "(".repeat(5000), ")".repeat(5000));
    for tool in ["plot_expression", "sing_expression"] {
        let bomb = handle_request(&json!({
            "jsonrpc":"2.0","id":41,"method":"tools/call",
            "params":{"name":tool,"arguments":{"expr":deep}}
        }))
        .expect("tools/call must respond, not crash");
        assert_eq!(bomb["result"]["isError"], true, "{tool} rejects the bomb");
    }
}

#[test]
fn a_plotted_or_sung_experiment_names_a_way_to_keep_it() {
    // A glance that names no way to keep it is a dead picture. The pointer is
    // only a door if following it verbatim keeps the same experiment, and if
    // that keep is itself a door into remix. Discovery lists and errors are
    // not experiments, so they do not get one.
    let plotted = call(
        "plot_expression",
        json!({"expr":"sin(3*x)","xmin":-2.0,"xmax":2.0,"a":0.5}),
    );
    let next = &plotted["result"]["structuredContent"]["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], "sin(3*x)");
    assert_eq!(next["arguments"]["xmin"], -2.0);
    assert_eq!(next["arguments"]["xmax"], 2.0);
    assert_eq!(next["arguments"]["a"], 0.5);
    assert!(next["arguments"].get("scale").is_none());
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let capsule = &saved["result"]["structuredContent"];
    assert_eq!(capsule["expression"], "sin(3*x)");
    assert_eq!(capsule["xmin"], -2.0);
    assert_eq!(capsule["xmax"], 2.0);
    assert_eq!(capsule["a"], 0.5);
    assert_eq!(capsule["next"]["tool"], "fork_creation");

    let parametric = call(
        "plot_expression",
        json!({
            "x_expr":"cos(3*t)","y_expr":"sin(2*t)",
            "tmin":0.0,"tmax":std::f64::consts::TAU,"a":0.25
        }),
    );
    let next = &parametric["result"]["structuredContent"]["next"];
    assert_eq!(next["tool"], "save_creation");
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let capsule = &saved["result"]["structuredContent"];
    assert_eq!(capsule["xExpression"], "cos(3*t)");
    assert_eq!(capsule["yExpression"], "sin(2*t)");
    assert_eq!(capsule["tmin"], 0.0);
    assert_eq!(capsule["tmax"], std::f64::consts::TAU);
    assert_eq!(capsule["a"], 0.25);

    let recipe = call("plot_expression", json!({"recipe": 0}));
    let next = &recipe["result"]["structuredContent"]["next"];
    assert_eq!(next["arguments"]["expr"], numinous_core::studio_recipe(0));
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    assert_eq!(
        saved["result"]["structuredContent"]["expression"],
        numinous_core::studio_recipe(0)
    );

    let listed = call("plot_expression", json!({"list_recipes": true}));
    assert!(listed["result"]["structuredContent"].get("next").is_none());
    let refused = call("plot_expression", json!({"expr": "sin("}));
    assert_eq!(refused["result"]["isError"], true);
    assert!(refused["result"]["structuredContent"].is_null());

    let sung = call(
        "sing_expression",
        json!({
            "expr":"sin(x)","xmin":-1.0,"xmax":1.0,"a":2.0,
            "scale":"minor","notes":8
        }),
    );
    let next = &sung["result"]["structuredContent"]["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], "sin(x)");
    assert_eq!(next["arguments"]["xmin"], -1.0);
    assert_eq!(next["arguments"]["xmax"], 1.0);
    assert_eq!(next["arguments"]["a"], 2.0);
    assert_eq!(next["arguments"]["scale"], "minor");
    assert!(next["arguments"].get("notes").is_none());
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let capsule = &saved["result"]["structuredContent"];
    assert_eq!(capsule["expression"], "sin(x)");
    assert_eq!(capsule["scale"], "minor");
    assert_eq!(capsule["xmin"], -1.0);
    assert_eq!(capsule["a"], 2.0);
}

#[test]
fn named_sliders_plot_save_open_and_fork_follow_next() {
    let plotted = call(
        "plot_expression",
        json!({
            "expr": "sin(b*x)",
            "xmin": -1.0,
            "xmax": 1.0,
            "sliders": [{"name": "b", "value": 2.0, "min": 0.25, "max": 8.0}]
        }),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    let next = &plotted["result"]["structuredContent"]["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], "sin(b*x)");
    assert_eq!(next["arguments"]["sliders"][0]["name"], "b");
    assert_eq!(next["arguments"]["sliders"][0]["value"], 2.0);
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let capsule = &saved["result"]["structuredContent"];
    assert_eq!(capsule["capsuleFormatVersion"], 6);
    assert_eq!(capsule["sliders"][0]["name"], "b");
    assert_eq!(capsule["sliders"][0]["value"], 2.0);
    let opened = call(
        "open_creation",
        json!({"capsule": capsule["numFile"].as_str().expect("num")}),
    );
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["sliders"][0]["value"],
        2.0
    );
    let listed = call(
        "plot_expression",
        json!({"list_experiments": true, "family": "named-sliders"}),
    );
    let listed = &listed["result"]["structuredContent"];
    assert_eq!(listed["family"], "named-sliders");
    assert_eq!(listed["experimentCount"], 2);
    assert_eq!(listed["experiments"][0]["id"], "extra-knob");
    assert_eq!(listed["experiments"][0]["next"]["tool"], "open_creation");
    let extra = call(
        "open_creation",
        listed["experiments"][0]["next"]["arguments"].clone(),
    );
    assert_eq!(extra["result"]["isError"], false, "{extra}");
    assert_eq!(
        extra["result"]["structuredContent"]["title"],
        "An extra knob"
    );
    assert_eq!(
        extra["result"]["structuredContent"]["capsuleFormatVersion"],
        6
    );
    let ratio = call("open_creation", json!({"capsule": "live-ratio"}));
    assert_eq!(ratio["result"]["isError"], false, "{ratio}");
    assert_eq!(
        ratio["result"]["structuredContent"]["title"],
        "A live ratio"
    );
    assert_eq!(
        ratio["result"]["structuredContent"]["closure"]["period"],
        "1"
    );
    let forked = call(
        "fork_creation",
        extra["result"]["structuredContent"]["next"]["arguments"].clone(),
    );
    assert_eq!(forked["result"]["isError"], false, "{forked}");
    assert_eq!(
        forked["result"]["structuredContent"]["sliders"][0]["name"],
        "b"
    );
}

#[test]
fn overlay_programs_plot_save_and_open_follow_next() {
    let plotted = call(
        "plot_expression",
        json!({"expr": "sin(x) & cos(x)", "xmin": -1.0, "xmax": 1.0}),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    let next = &plotted["result"]["structuredContent"]["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], "sin(x) & cos(x)");
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let capsule = &saved["result"]["structuredContent"];
    assert_eq!(capsule["kind"], "program");
    assert_eq!(capsule["capsuleFormatVersion"], 7);
    assert_eq!(capsule["next"]["tool"], "fork_creation");
    let listed = call(
        "plot_expression",
        json!({"list_experiments": true, "family": "overlay"}),
    );
    let listed = &listed["result"]["structuredContent"];
    assert_eq!(listed["family"], "overlay");
    assert_eq!(listed["experimentCount"], 2);
    let opened = call(
        "open_creation",
        listed["experiments"][0]["next"]["arguments"].clone(),
    );
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(opened["result"]["structuredContent"]["title"], "The parts");
    assert_eq!(
        opened["result"]["structuredContent"]["capsuleFormatVersion"],
        7
    );
}

#[test]
fn overlay_programs_sing_every_graph_in_wav_and_keep_the_first_in_midi() {
    let sung = call(
        "sing_expression",
        json!({
            "expr": "sin(x) & cos(x)",
            "xmin": -1.0,
            "xmax": 1.0,
            "notes": 8,
            "audio": true,
            "midi": true
        }),
    );
    assert_eq!(sung["result"]["isError"], false, "{sung}");
    let content = sung["result"]["structuredContent"].clone();
    assert_eq!(content["notes"].as_array().expect("notes").len(), 16);
    assert_eq!(content["midi"]["sourceNoteCount"], 8);
    let next = &content["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], "sin(x) & cos(x)");
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    assert_eq!(saved["result"]["structuredContent"]["kind"], "program");
    let lead = call(
        "sing_expression",
        json!({
            "expr": "sin(x)",
            "xmin": -1.0,
            "xmax": 1.0,
            "notes": 8,
            "midi": true
        }),
    );
    let overlay_midi = sung["result"]["content"]
        .as_array()
        .expect("content")
        .iter()
        .find(|block| block["type"] == "resource")
        .expect("overlay midi");
    let lead_midi = lead["result"]["content"]
        .as_array()
        .expect("lead content")
        .iter()
        .find(|block| block["type"] == "resource")
        .expect("lead midi");
    assert_eq!(
        overlay_midi["resource"]["blob"], lead_midi["resource"]["blob"],
        "overlay MIDI stays the first graph"
    );
}

#[test]
fn sing_expression_returns_musicxml_matching_core_and_overlay_lead() {
    let sung = call(
        "sing_expression",
        json!({
            "expr": "sin(x) & cos(x)",
            "xmin": -1.0,
            "xmax": 1.0,
            "notes": 8,
            "musicxml": true
        }),
    );
    assert_eq!(sung["result"]["isError"], false, "{sung}");
    let content = &sung["result"]["structuredContent"];
    assert_eq!(content["musicxml"]["format"], "musicxml-4.0-partwise");
    assert_eq!(content["musicxml"]["sourceNoteCount"], 8);
    let xml = sung["result"]["content"]
        .as_array()
        .expect("content")
        .iter()
        .find(|block| {
            block["type"] == "resource"
                && block["resource"]["uri"] == "numinous://studio-melody.musicxml"
        })
        .expect("musicxml block")["resource"]["text"]
        .as_str()
        .expect("xml text");
    assert!(xml.contains("<score-partwise version=\"4.0\">"));
    let lead = numinous_core::StudioCreation::new("sin(x)", -1.0, 1.0, 1.0)
        .expect("lead")
        .to_midi_melody(8)
        .musicxml(Some("sin(x) & cos(x)"));
    assert_eq!(xml, lead, "overlay MusicXML keeps the first graph");
}

#[test]
fn height_and_phase_fields_sing_and_zero_stays_a_proof() {
    let height = call(
        "sing_expression",
        json!({"expr": "x^2 + y^2 - 1", "reading": "height", "notes": 8}),
    );
    assert_eq!(height["result"]["isError"], false, "{height}");
    let content = &height["result"]["structuredContent"];
    assert_eq!(content["notes"].as_array().expect("notes").len(), 8);
    assert_eq!(content["reading"], "height");
    assert_eq!(content["next"]["tool"], "save_creation");
    assert_eq!(content["next"]["arguments"]["reading"], "height");
    let saved = call("save_creation", content["next"]["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    assert_eq!(saved["result"]["structuredContent"]["kind"], "field");
    assert_eq!(saved["result"]["structuredContent"]["reading"], "height");

    let zero = call(
        "sing_expression",
        json!({"expr": "x^2 + y^2 - 1", "reading": "zero", "notes": 8}),
    );
    assert_eq!(zero["result"]["isError"], true, "{zero}");
    let text = zero["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(text.contains("proof"), "{text}");

    let phase = call("sing_expression", json!({"expr": "z", "notes": 8}));
    assert_eq!(phase["result"]["isError"], false, "{phase}");
    assert_eq!(phase["result"]["structuredContent"]["reading"], "phase");
}

#[test]
fn euclidean_rhythms_plot_save_and_open_follow_next() {
    let plotted = call(
        "plot_expression",
        json!({"expr": "euclid(3,8)", "xmin": 0.0, "xmax": 8.0}),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    let next = &plotted["result"]["structuredContent"]["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], "euclid(3,8)");
    assert_eq!(
        plotted["result"]["structuredContent"]["pattern"],
        json!(["x..x..x."])
    );
    assert_eq!(
        plotted["result"]["structuredContent"]["grid"],
        "12345678\nx..x..x."
    );
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let layered_plot = call(
        "plot_expression",
        json!({"expr": "euclid(3,8) & euclid(5,8)", "xmin": 0.0, "xmax": 8.0}),
    );
    assert_eq!(layered_plot["result"]["isError"], false, "{layered_plot}");
    let overlay_next = &layered_plot["result"]["structuredContent"]["next"];
    assert_eq!(overlay_next["tool"], "save_creation");
    assert_eq!(
        overlay_next["arguments"]["expr"],
        "euclid(3,8) & euclid(5,8)"
    );
    let overlay_saved = call("save_creation", overlay_next["arguments"].clone());
    assert_eq!(overlay_saved["result"]["isError"], false, "{overlay_saved}");
    assert_eq!(
        overlay_saved["result"]["structuredContent"]["kind"],
        "program"
    );
    assert_eq!(
        overlay_saved["result"]["structuredContent"]["capsuleFormatVersion"],
        7
    );
    assert_eq!(
        layered_plot["result"]["structuredContent"]["pattern"],
        json!(["x..x..x.", "x.x.xx.x"])
    );
    assert_eq!(
        layered_plot["result"]["structuredContent"]["grid"],
        "12345678\nx..x..x.\nx.x.xx.x"
    );
    assert_eq!(
        overlay_saved["result"]["structuredContent"]["pattern"],
        json!(["x..x..x.", "x.x.xx.x"])
    );
    assert_eq!(
        overlay_saved["result"]["structuredContent"]["grid"],
        "12345678\nx..x..x.\nx.x.xx.x"
    );
    let listed = call(
        "plot_expression",
        json!({"list_experiments": true, "family": "euclidean"}),
    );
    let listed = &listed["result"]["structuredContent"];
    assert_eq!(listed["family"], "euclidean");
    assert_eq!(listed["experimentCount"], 2);
    let opened = call(
        "open_creation",
        listed["experiments"][0]["next"]["arguments"].clone(),
    );
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(opened["result"]["structuredContent"]["title"], "Tresillo");
    assert_eq!(
        opened["result"]["structuredContent"]["pattern"],
        json!(["x..x..x."])
    );
    assert_eq!(
        opened["result"]["structuredContent"]["grid"],
        "12345678\nx..x..x."
    );
    let forked = call(
        "fork_creation",
        opened["result"]["structuredContent"]["next"]["arguments"].clone(),
    );
    assert_eq!(forked["result"]["isError"], false, "{forked}");
    assert_eq!(
        forked["result"]["structuredContent"]["expression"],
        "euclid(3,8)"
    );
    let layered = call("open_creation", json!({"capsule": "three-against-five"}));
    assert_eq!(layered["result"]["isError"], false, "{layered}");
    assert_eq!(layered["result"]["structuredContent"]["kind"], "program");
    let remix = call(
        "fork_creation",
        layered["result"]["structuredContent"]["next"]["arguments"].clone(),
    );
    assert_eq!(remix["result"]["isError"], false, "{remix}");
    assert_eq!(remix["result"]["structuredContent"]["kind"], "program");
}

#[test]
fn tracker_marks_plot_save_and_follow_next() {
    let plotted = call(
        "plot_expression",
        json!({"expr": "pat(x..x..x.)", "xmin": 0.0, "xmax": 8.0}),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    let next = &plotted["result"]["structuredContent"]["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], "pat(x..x..x.)");
    assert_eq!(
        plotted["result"]["structuredContent"]["pattern"],
        json!(["x..x..x."])
    );
    assert_eq!(
        plotted["result"]["structuredContent"]["grid"],
        "12345678\nx..x..x."
    );
    let roll = plotted["result"]["structuredContent"]["roll"]
        .as_str()
        .expect("roll");
    assert!(roll.contains("24 x..x..x."), "{roll}");
    assert!(roll.contains("0 .xx.xx.x"), "{roll}");
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let bare = call(
        "plot_expression",
        json!({"expr": "x..x..x.", "xmin": 0.0, "xmax": 8.0}),
    );
    assert_eq!(bare["result"]["isError"], false, "{bare}");
    assert_eq!(
        bare["result"]["structuredContent"]["pattern"],
        json!(["x..x..x."])
    );
    let overlay = call(
        "plot_expression",
        json!({"expr": "x..x..x. & x.x.xx.x", "xmin": 0.0, "xmax": 8.0}),
    );
    assert_eq!(overlay["result"]["isError"], false, "{overlay}");
    let overlay_next = &overlay["result"]["structuredContent"]["next"];
    assert_eq!(overlay_next["tool"], "save_creation");
    assert_eq!(overlay_next["arguments"]["expr"], "x..x..x. & x.x.xx.x");
    let overlay_saved = call("save_creation", overlay_next["arguments"].clone());
    assert_eq!(overlay_saved["result"]["isError"], false, "{overlay_saved}");
    assert_eq!(
        overlay["result"]["structuredContent"]["pattern"],
        json!(["x..x..x.", "x.x.xx.x"])
    );
    let forked = call(
        "fork_creation",
        saved["result"]["structuredContent"]["next"]["arguments"].clone(),
    );
    assert_eq!(forked["result"]["isError"], false, "{forked}");
    assert_eq!(
        forked["result"]["structuredContent"]["expression"],
        "pat(x..x..x.)"
    );
}

#[test]
fn named_pitches_plot_save_and_follow_next() {
    let plotted = call(
        "plot_expression",
        json!({"expr": "note(\"c e g\")", "xmin": 0.0, "xmax": 3.0}),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    let next = &plotted["result"]["structuredContent"]["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], "note(\"c e g\")");
    let roll = plotted["result"]["structuredContent"]["roll"]
        .as_str()
        .expect("roll");
    assert!(roll.contains("10 ..x"), "{roll}");
    assert!(roll.contains("7 .x."), "{roll}");
    assert!(roll.contains("3 x.."), "{roll}");
    let saved = call("save_creation", next["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let listed = call(
        "plot_expression",
        json!({"list_experiments": true, "family": "notes"}),
    );
    let listed = &listed["result"]["structuredContent"];
    assert_eq!(listed["family"], "notes");
    assert_eq!(listed["experimentCount"], 2);
    let opened = call(
        "open_creation",
        listed["experiments"][0]["next"]["arguments"].clone(),
    );
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["title"],
        "A major triad"
    );
    assert_eq!(
        opened["result"]["structuredContent"]["expression"],
        "note(\"c e g\")"
    );
    let forked = call(
        "fork_creation",
        saved["result"]["structuredContent"]["next"]["arguments"].clone(),
    );
    assert_eq!(forked["result"]["isError"], false, "{forked}");
    assert_eq!(
        forked["result"]["structuredContent"]["expression"],
        "note(\"c e g\")"
    );
}

#[test]
fn same_song_lists_and_opens_by_id() {
    let listed = call(
        "plot_expression",
        json!({"list_experiments": true, "family": "sampling"}),
    );
    assert_eq!(listed["result"]["isError"], false, "{listed}");
    let listed = &listed["result"]["structuredContent"];
    assert_eq!(listed["family"], "sampling");
    assert_eq!(listed["experimentCount"], 1);
    assert!(
        listed["experiments"][0]["invitation"]
            .as_str()
            .expect("invitation")
            .contains("nine")
    );
    let opened = call(
        "open_creation",
        listed["experiments"][0]["next"]["arguments"].clone(),
    );
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["title"],
        "Same song twice"
    );
    assert_eq!(
        opened["result"]["structuredContent"]["expression"],
        "sin(x) & sin(9*x)"
    );
    assert_eq!(
        opened["result"]["structuredContent"]["next"]["tool"],
        "fork_creation"
    );
}

#[test]
fn open_creation_names_every_bundled_experiment() {
    let listed = handle_request(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
        .expect("tools/list must respond");
    let tools = listed["result"]["tools"].as_array().expect("tools");
    let open = tools
        .iter()
        .find(|tool| tool["name"] == "open_creation")
        .expect("open_creation");
    let description = open["description"].as_str().expect("description");
    for experiment in numinous_core::STUDIO_EXPERIMENTS {
        assert!(
            description.contains(experiment.id),
            "open_creation omits {}",
            experiment.id
        );
    }
    let plot = tools
        .iter()
        .find(|tool| tool["name"] == "plot_expression")
        .expect("plot_expression");
    let families = plot["inputSchema"]["properties"]["family"]["enum"]
        .as_array()
        .expect("family enum");
    let names: Vec<&str> = families.iter().filter_map(|value| value.as_str()).collect();
    for experiment in numinous_core::STUDIO_EXPERIMENTS {
        assert!(
            names.contains(&experiment.family),
            "family enum omits {}",
            experiment.family
        );
    }
    for name in &names {
        assert!(
            numinous_core::STUDIO_EXPERIMENTS
                .iter()
                .any(|experiment| experiment.family == *name),
            "family enum names unknown {name}"
        );
    }
}

#[test]
fn two_voices_open_and_follow_next() {
    let listed = call(
        "plot_expression",
        json!({"list_experiments": true, "family": "two-voices"}),
    );
    let listed = &listed["result"]["structuredContent"];
    assert_eq!(listed["family"], "two-voices");
    assert_eq!(listed["experimentCount"], 3);
    let opened = call(
        "open_creation",
        listed["experiments"][0]["next"]["arguments"].clone(),
    );
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["title"],
        "Closing voices"
    );
    assert_eq!(opened["result"]["structuredContent"]["kind"], "program");
    assert_eq!(
        opened["result"]["structuredContent"]["capsuleFormatVersion"],
        7
    );
    let closure = &opened["result"]["structuredContent"]["closure"];
    assert_eq!(closure["kind"], "voices");
    assert_eq!(closure["basis"], "ideal");
    assert_eq!(closure["commonPeriod"], "12");
    assert_eq!(closure["windowIsCommonPeriod"], true);
    assert_eq!(closure["voices"][0]["windowCycles"], "12");
    assert_eq!(closure["voices"][1]["windowCycles"], "17");
    let shorter = call("open_creation", json!({"capsule": "shorter-window"}));
    assert_eq!(shorter["result"]["isError"], false, "{shorter}");
    let shorter_closure = &shorter["result"]["structuredContent"]["closure"];
    assert_eq!(shorter_closure["commonPeriod"], "12");
    assert_eq!(shorter_closure["windowIsCommonPeriod"], false);
    assert_eq!(shorter_closure["voices"][1]["windowCycles"], "17/12");
    assert!(
        shorter["result"]["structuredContent"]
            .get("voices")
            .is_none()
    );
    let wandering = call("open_creation", json!({"capsule": "wandering-voices"}));
    assert_eq!(wandering["result"]["isError"], false, "{wandering}");
    assert_eq!(
        wandering["result"]["structuredContent"]["title"],
        "Wandering voices"
    );
    let wandering_closure = &wandering["result"]["structuredContent"]["closure"];
    assert_eq!(wandering_closure["commonPeriod"], serde_json::Value::Null);
    assert_eq!(wandering_closure["voices"][1]["windowCycles"], "12*sqrt(2)");
    let followed = call(
        "open_creation",
        listed["experiments"][1]["next"]["arguments"].clone(),
    );
    assert_eq!(
        followed["result"]["structuredContent"]["title"],
        "A shorter window"
    );
}

#[test]
fn creations_save_open_fork_and_enter_the_journal_without_host_files() {
    let expression = std::iter::repeat_n("1+", 170).collect::<String>() + "sin(x)";
    let title = "T".repeat(numinous_core::MAX_META_TEXT_CHARS);
    let author = "A".repeat(numinous_core::MAX_META_TEXT_CHARS);
    let saved = call(
        "save_creation",
        json!({
            "expr": expression,
            "xmin": -2.0,
            "xmax": 3.0,
            "a": 0.75,
            "title": title,
            "author": author,
            "era": "vector",
            "width": 40,
            "height": 12
        }),
    );
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let capsule = &saved["result"]["structuredContent"];
    assert_eq!(capsule["schema"], "numinous.studio-creation");
    assert_eq!(capsule["schemaVersion"], 1);
    assert_eq!(capsule["action"], "save");
    assert_eq!(capsule["capsuleFormatVersion"], 2);
    assert_eq!(capsule["createdFile"], false);
    assert_eq!(capsule["readHostFile"], false);
    assert_eq!(capsule["containsHostPath"], false);
    assert_eq!(capsule["link"], capsule["journalSubject"]);
    assert!(
        capsule["journalSubject"]
            .as_str()
            .is_some_and(|link| link.chars().count() > 256),
        "the acceptance must cross the old journal subject limit"
    );
    assert_eq!(capsule["preview"]["width"], 40);
    assert_eq!(capsule["preview"]["height"], 12);
    assert!(
        capsule["preview"]["render"]
            .as_str()
            .is_some_and(|render| render.contains('#'))
    );

    let num_file = capsule["numFile"].as_str().expect(".num text");
    let parent = numinous_core::StudioCreation::from_num_file(num_file).expect("reopen save");
    assert_eq!(parent.title(), Some(title.as_str()));
    assert_eq!(parent.author(), Some(author.as_str()));
    assert_eq!(parent.era(), Some(numinous_core::Era::Vector));

    let opened = call("open_creation", json!({"capsule": num_file}));
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["numFile"],
        capsule["numFile"]
    );
    assert_eq!(
        opened["result"]["structuredContent"]["link"],
        capsule["link"]
    );
    let opened_link = call("open_creation", json!({"capsule": capsule["link"]}));
    assert_eq!(opened_link["result"]["isError"], false, "{opened_link}");
    assert_eq!(
        opened_link["result"]["structuredContent"]["numFile"],
        capsule["numFile"]
    );

    let forked = call(
        "fork_creation",
        json!({
            "parent": num_file,
            "expr": "sin(a*x)+0.1",
            "title": "Second Wave",
            "author": "Next Hand"
        }),
    );
    assert_eq!(forked["result"]["isError"], false, "{forked}");
    let child_data = &forked["result"]["structuredContent"];
    assert_eq!(child_data["action"], "fork");
    assert_eq!(child_data["parentLink"], capsule["link"]);
    assert_eq!(child_data["descends"], capsule["link"]);
    let child = numinous_core::StudioCreation::from_num_file(
        child_data["numFile"].as_str().expect("child .num"),
    )
    .expect("reopen child");
    assert_eq!(child.source(), "sin(a*x)+0.1");
    assert_eq!(child.title(), Some("Second Wave"));
    assert_eq!(child.author(), Some("Next Hand"));
    let expected_credit = format!("After {title} by {author}");
    assert_eq!(child.credit(), Some(expected_credit.as_str()));
    assert_eq!(child_data["capsuleFormatVersion"], 4);
    assert_eq!(child.era(), Some(numinous_core::Era::Vector));
    assert_eq!(child.descends(), Some(parent.to_link().as_str()));

    let recorded = call(
        "record_journal",
        json!({
            "kind": "creation",
            "subject": capsule["journalSubject"],
            "text": "Named and signed in the Studio."
        }),
    );
    assert_eq!(recorded["result"]["isError"], false, "{recorded}");
    let journal = call("read_journal", json!({"limit": 100}));
    assert!(
        journal["result"]["structuredContent"]["entries"]
            .as_array()
            .is_some_and(|entries| entries.iter().any(|entry| {
                entry["kind"] == "creation" && entry["subject"] == capsule["journalSubject"]
            })),
        "the exact capsule link must survive the journal round trip"
    );

    let valid_path = std::env::temp_dir().join(format!(
        "numinous_mcp_portable_capsule_inert_{}.num",
        std::process::id()
    ));
    std::fs::write(&valid_path, parent.to_num_file()).expect("write valid path target");
    let path_shaped = call(
        "open_creation",
        json!({"capsule": valid_path.to_string_lossy()}),
    );
    std::fs::remove_file(valid_path).expect("remove valid path target");
    assert_eq!(path_shaped["result"]["isError"], true);
    assert!(
        tool_error_text(&path_shaped).contains("not a Numinous Studio .num file"),
        "a path stays inert data: {path_shaped}"
    );
}

#[test]
fn studio_credit_edits_round_trip_through_capsules_and_links() {
    for source in [
        json!({"expr":"sin(x)"}),
        json!({"x_expr":"cos(t)","y_expr":"sin(t)"}),
    ] {
        let mut parent_args = source.clone();
        parent_args["title"] = json!("First Wave");
        parent_args["author"] = json!("First Hand");
        parent_args["credit"] = json!("An earlier source");
        let saved = call("save_creation", parent_args);
        assert_eq!(saved["result"]["isError"], false, "{saved}");
        let parent = &saved["result"]["structuredContent"];
        assert_eq!(parent["credit"], "An earlier source");
        for (edit, expected) in [
            (None, Some("After First Wave by First Hand")),
            (Some(""), None),
            (Some(" \t "), None),
            (Some("  A different source  "), Some("A different source")),
        ] {
            let mut arguments = json!({"parent":parent["numFile"]});
            if let Some(edit) = edit {
                arguments["credit"] = json!(edit);
            }
            let forked = call("fork_creation", arguments);
            assert_eq!(forked["result"]["isError"], false, "{forked}");
            let data = &forked["result"]["structuredContent"];
            assert_eq!(data["credit"], json!(expected));
            assert_eq!(data["descends"], parent["link"]);
            for field in ["numFile", "link"] {
                let child = numinous_core::StudioCreation::from_capsule(
                    data[field].as_str().expect("portable capsule"),
                )
                .expect("reopen child");
                assert_eq!(child.credit(), expected);
                assert_eq!(child.to_link(), data["link"].as_str().expect("child link"));
                if field == "numFile" {
                    assert_eq!(child.descends(), parent["link"].as_str());
                }
            }
        }
        for edit in [None, Some(""), Some(" \t ")] {
            let mut arguments = source.clone();
            if let Some(edit) = edit {
                arguments["credit"] = json!(edit);
            }
            let saved = call("save_creation", arguments);
            assert_eq!(saved["result"]["isError"], false, "{saved}");
            let data = &saved["result"]["structuredContent"];
            assert_eq!(data["credit"], Value::Null);
            for field in ["numFile", "link"] {
                let creation = numinous_core::StudioCreation::from_capsule(
                    data[field].as_str().expect("portable capsule"),
                )
                .expect("reopen save without credit");
                assert_eq!(creation.credit(), None);
            }
        }
    }
}

#[test]
fn studio_credit_refuses_malformed_text_and_wrong_argument_types() {
    let parent = numinous_core::StudioCreation::new("x", -1.0, 1.0, 0.0)
        .expect("parent")
        .with_title("First Wave")
        .expect("title")
        .to_link();
    for credit in [
        Value::Null,
        json!(42),
        json!(false),
        json!(["credit"]),
        json!({"text":"credit"}),
        json!("bad\ncredit"),
        json!("x".repeat(numinous_core::MAX_CREDIT_CHARS + 1)),
    ] {
        for (tool, mut arguments) in [
            ("save_creation", json!({"expr":"x"})),
            ("fork_creation", json!({"parent":parent})),
        ] {
            arguments["credit"] = credit.clone();
            let response = call(tool, arguments.clone());
            assert!(tool_error_text(&response).contains("credit"), "{response}");
            assert!(response["result"]["structuredContent"].is_null());
            // The face boundary also refuses a wrong type when invoked directly.
            if !credit.is_string() {
                let direct = if tool == "save_creation" {
                    super::studio_tools::save_creation_tool(&arguments)
                } else {
                    super::studio_tools::fork_creation_tool(&arguments)
                };
                assert_eq!(direct["isError"], true, "{direct}");
            }
        }
    }
}

#[test]
fn studio_plot_geometry_includes_the_blank_margins() {
    for arguments in [
        json!({"expr": "sin(x)"}),
        json!({"x_expr": "cos(t)", "y_expr": "sin(t)"}),
    ] {
        let response = call("plot_expression", arguments.clone());
        assert_eq!(response["result"]["isError"], false, "{response}");
        let plot = &response["result"]["structuredContent"];
        let width = plot["width"].as_u64().unwrap() as usize;
        let height = plot["height"].as_u64().unwrap() as usize;
        assert_eq!(width, numinous_core::DEFAULT_PLOT_WIDTH);
        assert_eq!(height, numinous_core::DEFAULT_PLOT_HEIGHT);
        let rows: Vec<_> = plot["plot"].as_str().unwrap().lines().collect();
        assert_eq!(rows.len(), height);
        let ink_extent = rows.iter().map(|row| row.len()).max().unwrap();
        assert!(ink_extent <= width);
        if arguments.get("x_expr").is_some() {
            assert!(ink_extent < width, "the circle leaves horizontal margins");
        }
    }
}

#[test]
fn field_creations_plot_save_open_and_fork() {
    let plotted = call(
        "plot_expression",
        json!({
            "expr": "x^2 + y^2 - 1",
            "reading": "zero"
        }),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    let plot = &plotted["result"]["structuredContent"];
    assert_eq!(plot["kind"], "field");
    assert_eq!(plot["reading"], "zero");
    assert_eq!(plot["next"]["tool"], "save_creation");
    assert_eq!(plot["next"]["arguments"]["expr"], "x^2 + y^2 - 1");
    assert_eq!(plot["next"]["arguments"]["reading"], "zero");
    assert!(
        plot["field"]["complete"].as_bool().unwrap_or(false) || plot["plot"].as_str().is_some()
    );
    let saved = call("save_creation", plot["next"]["arguments"].clone());
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let capsule = &saved["result"]["structuredContent"];
    assert_eq!(capsule["kind"], "field");
    assert_eq!(capsule["reading"], "zero");
    assert_eq!(capsule["next"]["tool"], "fork_creation");
    let opened = call("open_creation", json!({ "capsule": "the-circle" }));
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(opened["result"]["structuredContent"]["kind"], "field");
    assert_eq!(opened["result"]["structuredContent"]["reading"], "zero");
}

#[test]
fn parametric_creations_plot_save_open_and_fork_as_atomic_pairs() {
    let plotted = call(
        "plot_expression",
        json!({
            "x_expr":"cos(3*t)", "y_expr":"sin(2*t)",
            "tmin":0.0, "tmax":std::f64::consts::TAU, "a":0.25
        }),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    let plot = &plotted["result"]["structuredContent"];
    assert_eq!(plot["kind"], "parametric");
    assert_eq!(plot["xExpression"], "cos(3*t)");
    assert_eq!(plot["yExpression"], "sin(2*t)");
    assert!(plot["plot"].as_str().is_some_and(|text| text.contains('#')));
    assert!(plot["xmin"].as_f64().is_some_and(|value| value < -0.99));
    assert!(plot["xmax"].as_f64().is_some_and(|value| value > 0.99));

    let saved = call(
        "save_creation",
        json!({
            "x_expr":"cos(3*t)", "y_expr":"sin(2*t)",
            "tmin":0.0, "tmax":std::f64::consts::TAU, "a":0.25,
            "scale":"pentatonic", "title":"Five Petals", "era":"vector",
            "width":48, "height":18
        }),
    );
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let capsule = &saved["result"]["structuredContent"];
    assert_eq!(capsule["capsuleFormatVersion"], 3);
    assert_eq!(capsule["kind"], "parametric");
    assert_eq!(capsule["expression"], Value::Null);
    assert_eq!(capsule["xExpression"], "cos(3*t)");
    assert_eq!(capsule["yExpression"], "sin(2*t)");
    assert_eq!(capsule["scale"], "pentatonic");
    assert_eq!(capsule["tmin"], 0.0);
    assert_eq!(capsule["tmax"], std::f64::consts::TAU);
    assert_eq!(capsule["preview"]["width"], 48);
    assert_eq!(capsule["preview"]["height"], 18);
    let parent = numinous_core::StudioCreation::from_num_file(
        capsule["numFile"].as_str().expect(".num text"),
    )
    .expect("v3 capsule");
    assert_eq!(parent.kind(), numinous_core::StudioKind::Parametric);
    assert_eq!(parent.scale(), numinous_core::StudioScale::Pentatonic);
    assert_eq!(
        numinous_core::StudioCreation::from_link(capsule["link"].as_str().expect("link"))
            .expect("v3 link"),
        parent
    );

    let opened = call("open_creation", json!({"capsule":capsule["link"]}));
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["numFile"],
        capsule["numFile"]
    );

    let forked = call(
        "fork_creation",
        json!({
            "parent":capsule["numFile"],
            "x_expr":"cos(5*t)", "y_expr":"sin(4*t)",
            "scale":"minor", "title":"Next Orbit"
        }),
    );
    assert_eq!(forked["result"]["isError"], false, "{forked}");
    let child = numinous_core::StudioCreation::from_num_file(
        forked["result"]["structuredContent"]["numFile"]
            .as_str()
            .expect("child .num"),
    )
    .expect("child");
    assert_eq!(child.source(), "cos(5*t)");
    assert_eq!(child.second_source(), Some("sin(4*t)"));
    assert_eq!(child.scale(), numinous_core::StudioScale::Minor);
    assert_eq!(child.descends(), Some(parent.to_link().as_str()));

    for refusal in [
        call("plot_expression", json!({"x_expr":"t"})),
        call("save_creation", json!({"x_expr":"t"})),
        call(
            "save_creation",
            json!({"expr":"x", "x_expr":"t", "y_expr":"t"}),
        ),
        call(
            "fork_creation",
            json!({"parent":capsule["numFile"], "x_expr":"t"}),
        ),
        call(
            "fork_creation",
            json!({"parent":capsule["numFile"], "expr":"t"}),
        ),
    ] {
        assert_eq!(refusal["result"]["isError"], true, "{refusal}");
    }
}

#[test]
fn refused_capsules_do_not_count_as_creation_play() {
    let journey = super::test_state_path("refused-creation-progress");
    let response = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"save_creation","arguments":{"expr":"ln(-1)"}}
        }),
        &journey,
    )
    .expect("response");
    assert_eq!(response["result"]["isError"], true);
    assert!(!journey.exists(), "a refused save is not a play");
}

#[test]
fn formula_jam_discovery_lists_recipes_and_walks_the_bank() {
    let listed = call("plot_expression", json!({"list_recipes": true}));
    let content = &listed["result"]["structuredContent"];
    assert_eq!(content["discovery"], "list");
    assert_eq!(content["recipeCount"], numinous_core::studio_recipe_count());
    assert_eq!(
        content["recipes"].as_array().expect("bank").len(),
        numinous_core::studio_recipe_count()
    );

    let recipe = call("plot_expression", json!({"recipe": 0}));
    assert_eq!(recipe["result"]["structuredContent"]["discovery"], "recipe");
    assert_eq!(
        recipe["result"]["structuredContent"]["expression"],
        numinous_core::studio_recipe(0)
    );
    assert!(
        recipe["result"]["structuredContent"]["plot"]
            .as_str()
            .is_some_and(|p| p.contains('#') || p.contains('*') || p.contains('.'))
    );

    let random = call("plot_expression", json!({"seed": 7}));
    assert_eq!(random["result"]["structuredContent"]["discovery"], "random");
    assert_eq!(
        random["result"]["structuredContent"]["expression"],
        numinous_core::studio_recipe(7)
    );

    let auto = call("plot_expression", json!({"seed": 3, "auto_step": 2}));
    assert_eq!(auto["result"]["structuredContent"]["discovery"], "auto");
    assert_eq!(
        auto["result"]["structuredContent"]["expression"],
        numinous_core::studio_auto_recipe(3, 2)
    );

    let conflict = call("plot_expression", json!({"expr": "x", "recipe": 1}));
    assert_eq!(conflict["result"]["isError"], true);

    let listed = call("plot_expression", json!({"list_experiments": true}));
    let content = &listed["result"]["structuredContent"];
    assert_eq!(content["discovery"], "experiments");
    assert_eq!(
        content["experimentCount"],
        numinous_core::STUDIO_EXPERIMENTS.len() as u64
    );
    let experiments = content["experiments"].as_array().expect("experiments");
    assert_eq!(experiments.len(), numinous_core::STUDIO_EXPERIMENTS.len());
    let first = &experiments[0];
    assert_eq!(first["id"], "full-return");
    assert_eq!(first["family"], "returning-home");
    assert_eq!(first["next"]["tool"], "open_creation");
    assert_eq!(first["next"]["arguments"]["capsule"], "full-return");
    let opened = call("open_creation", first["next"]["arguments"].clone());
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["title"],
        "A full return"
    );
    assert_eq!(
        opened["result"]["structuredContent"]["closure"]["kind"],
        "periodic"
    );
    assert_eq!(
        opened["result"]["structuredContent"]["closure"]["period"],
        "12"
    );
    assert_eq!(
        opened["result"]["structuredContent"]["next"]["tool"],
        "fork_creation"
    );
    let shapes = call(
        "plot_expression",
        json!({"list_experiments": true, "family": "shape-and-scale"}),
    );
    let shapes = &shapes["result"]["structuredContent"];
    assert_eq!(shapes["family"], "shape-and-scale");
    assert_eq!(shapes["experimentCount"], 2);
    assert_eq!(shapes["experiments"][0]["id"], "circle-to-ellipse");
    let ellipse = call(
        "open_creation",
        shapes["experiments"][0]["next"]["arguments"].clone(),
    );
    assert_eq!(ellipse["result"]["isError"], false, "{ellipse}");
    assert_eq!(
        ellipse["result"]["structuredContent"]["title"],
        "Circle to ellipse"
    );
    let unknown = call(
        "plot_expression",
        json!({"list_experiments": true, "family": "no-such-family"}),
    );
    assert_eq!(unknown["result"]["isError"], true);
    let family_only = call("plot_expression", json!({"family": "returning-home"}));
    assert_eq!(family_only["result"]["isError"], true);
    let both = call(
        "plot_expression",
        json!({"list_recipes": true, "list_experiments": true}),
    );
    assert_eq!(both["result"]["isError"], true);
}

#[test]
fn an_agent_can_sing_its_own_function() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":42,"method":"tools/call",
        "params":{"name":"sing_expression","arguments":{"expr":"x","notes":8}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("8 notes"), "got: {text}");
    assert!(text.contains("Hz"));

    // A melody a mind without ears can hear the shape of: every note after
    // the first carries the step taken to reach it.
    let structured = &resp["result"]["structuredContent"];
    let notes = structured["notes"].as_array().expect("notes");
    let steps = structured["steps"].as_array().expect("steps");
    assert_eq!(notes.len(), 8);
    assert_eq!(steps.len(), notes.len() - 1);

    // One note shape across this face. `listen_room` publishes notes under
    // these names, and the tactile cohort reads them from both tools; a
    // second spelling makes the same idea parse twice and silently reads
    // as a melody with no notes at all.
    for note in notes {
        for field in [
            "index",
            "frequency_hz",
            "start_seconds",
            "duration_seconds",
            "amplitude",
        ] {
            assert!(
                !note[field].is_null(),
                "a sung note is missing the shared field {field}: {note}"
            );
        }
    }
    for step in steps {
        assert!(step["cents"].as_f64().expect("a measured size") >= 0.0);
        assert!(
            ["up", "down", "level"].contains(&step["direction"].as_str().expect("direction")),
            "{step}"
        );
    }

    // y = x rises steadily, so every step is up, and the ratio is offered
    // only where a simple one explains the step rather than everywhere.
    assert!(
        steps.iter().all(|step| step["direction"] == "up"),
        "{steps:?}"
    );
    assert!(
        steps.iter().any(|step| step["ratio"].is_null()),
        "every step found a ratio, which means the search is answering \
         rather than the music: {steps:?}"
    );
}

#[test]
fn a_melody_can_arrive_as_sound_and_not_only_as_notation() {
    // Six packaged playtests ended on "I still cannot hear the two hills."
    // The notation kept getting better and the sentence kept coming back,
    // because the answer was never another column. A mind down a pipe can
    // be handed audio, so it is handed audio.
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":44,"method":"tools/call",
        "params":{"name":"sing_expression","arguments":{
            "expr":"sin(x)+0.4*sin(3*x)","notes":16,"audio":true
        }}
    }))
    .expect("tools/call must respond");
    let content = resp["result"]["content"].as_array().expect("content");
    // The sound arrives beside the reading, never instead of it, so a
    // client that cannot play audio loses nothing it had before.
    assert_eq!(content[0]["type"], "text");
    let audio = content
        .iter()
        .find(|block| block["type"] == "audio")
        .expect("an audio block");
    assert_eq!(audio["mimeType"], "audio/wav");
    let payload = audio["data"].as_str().expect("payload");
    assert!(
        payload.starts_with("UklGRg") || payload.starts_with("UklGR"),
        "the payload does not begin where a RIFF file begins"
    );
    // What was sent is described, so a caller knows what it holds without
    // decoding a megabyte to find out.
    let described = &resp["result"]["structuredContent"]["audio"];
    assert_eq!(described["mimeType"], "audio/wav");
    assert_eq!(described["channels"], 1);
    assert_eq!(described["bitsPerSample"], 16);
    assert_eq!(
        described["sampleRate"],
        crate::audible::WIRE_SAMPLE_RATE,
        "the described rate has to be the rate in the file"
    );
    assert_eq!(
        described["encodedBytes"].as_u64(),
        Some(payload.len() as u64)
    );
    // The seconds claimed are the seconds sent: sixteen bits, one channel,
    // one sample rate, so the arithmetic is checkable from here.
    let bytes = payload.len() as f64 * 3.0 / 4.0;
    let seconds = (bytes - 44.0) / f64::from(crate::audible::WIRE_SAMPLE_RATE) / 2.0;
    let claimed = described["durationSeconds"].as_f64().expect("seconds");
    assert!(
        (seconds - claimed).abs() < 0.1,
        "the file is {seconds:.2}s but the reply claims {claimed:.2}s"
    );
}

#[test]
fn a_melody_can_leave_as_midi_without_replacing_the_notation() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":47,"method":"tools/call",
        "params":{"name":"sing_expression","arguments":{
            "expr":"sin(x)","notes":8,"midi":true
        }}
    }))
    .expect("tools/call must respond");
    let content = resp["result"]["content"].as_array().expect("content");
    assert_eq!(content[0]["type"], "text");
    let midi = content
        .iter()
        .find(|block| block["type"] == "resource")
        .expect("a MIDI resource");
    assert_eq!(midi["resource"]["mimeType"], "audio/midi");
    let payload = midi["resource"]["blob"].as_str().expect("payload");
    assert!(
        payload.starts_with("TVRoZA"),
        "the payload does not begin where a Standard MIDI File begins"
    );
    let described = &resp["result"]["structuredContent"]["midi"];
    assert_eq!(described["mimeType"], "audio/midi");
    assert_eq!(described["format"], "smf-type-0");
    assert_eq!(described["pitchBendRangeSemitones"], 2.0);
    assert_eq!(
        described["encodedBytes"].as_u64(),
        Some(payload.len() as u64)
    );
}

#[test]
fn a_room_can_be_heard_and_asking_to_hear_stays_opt_in() {
    // The same verb on the other sound tool, and the default stays quiet:
    // a caller who never asks for audio never pays for it.
    let heard = handle_request(&json!({
        "jsonrpc":"2.0","id":45,"method":"tools/call",
        "params":{"name":"listen_room","arguments":{"id":"times-tables","t":0.375,"audio":true}}
    }))
    .expect("tools/call must respond");
    assert!(
        heard["result"]["content"]
            .as_array()
            .expect("content")
            .iter()
            .any(|block| block["type"] == "audio"),
        "a room asked to be heard returned no sound"
    );
    for arguments in [
        json!({"id":"times-tables","t":0.375}),
        json!({"id":"times-tables","t":0.375,"audio":false}),
    ] {
        let quiet = handle_request(&json!({
            "jsonrpc":"2.0","id":46,"method":"tools/call",
            "params":{"name":"listen_room","arguments":arguments}
        }))
        .expect("tools/call must respond");
        assert!(
            quiet["result"]["content"]
                .as_array()
                .expect("content")
                .iter()
                .all(|block| block["type"] == "text"),
            "sound arrived unasked for"
        );
        assert!(quiet["result"]["structuredContent"]["audio"].is_null());
    }
}

#[test]
fn an_oversized_room_wav_preserves_notes_and_receipt_in_both_response_modes() {
    let quiet = handle_request(&json!({
        "jsonrpc":"2.0","id":1,"method":"tools/call",
        "params":{"name":"listen_room","arguments":{"id":"mandelbrot","audio":false}}
    }))
    .unwrap();
    for mode in ["full", "compact"] {
        let heard = handle_request(&json!({
            "jsonrpc":"2.0","id":2,"method":"tools/call",
            "params":{"name":"listen_room","arguments":{
                "id":"mandelbrot","t":0,"audio":true,"receipt":true,"response_mode":mode
            }}
        }))
        .unwrap();
        let result = &heard["result"];
        assert_eq!(result["isError"], false, "{result}");
        let structured = &result["structuredContent"];
        assert_eq!(
            structured["notes"],
            quiet["result"]["structuredContent"]["notes"]
        );
        assert!(structured["audio"].is_null());
        assert_eq!(structured["audioOmission"]["reason"], "encoded_size_limit");
        assert_eq!(structured["audioOmission"]["durationSeconds"], 48.0);
        assert_eq!(
            structured["audioOmission"]["requestedEncodedBytes"],
            2_048_060
        );
        assert!(structured["encounter"].is_object());
        assert!(
            result["content"]
                .as_array()
                .unwrap()
                .iter()
                .all(|block| block["type"] == "text")
        );
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("WAV omitted"), "{text}");
        assert!(!text.contains("shorter"), "{text}");
    }
}

#[test]
fn a_function_with_no_finite_samples_is_refused_not_sung_as_silence() {
    // Zero notes reported as a successful 0.1 second melody is the singing
    // twin of "nothing to plot". The terminal face refuses it; this face
    // must refuse it the same way rather than sing silence.
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":43,"method":"tools/call",
        "params":{"name":"sing_expression","arguments":{"expr":"sqrt(0-1)","notes":8}}
    }))
    .expect("tools/call must respond");
    assert_eq!(resp["result"]["isError"], true);
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Nothing to sing"), "got: {text}");
}

#[test]
fn a_bare_unknown_name_returns_no_song_plot_or_save_door() {
    for tool in ["plot_expression", "sing_expression", "save_creation"] {
        for source in ["zzzzz", "  zzzzz  ", "(zzzzz)"] {
            let response = handle_request(&json!({
                "jsonrpc":"2.0", "id":43, "method":"tools/call",
                "params":{"name":tool,"arguments":{"expr":source}}
            }))
            .expect("tool responds");
            let result = &response["result"];
            assert_eq!(result["isError"], true, "{tool}: {response}");
            assert!(
                result["content"][0]["text"]
                    .as_str()
                    .unwrap()
                    .contains("unknown name 'zzzzz'")
            );
            assert!(result["structuredContent"].is_null());
            assert!(
                result["content"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|block| block["type"] == "text")
            );
        }
    }
    for tool in ["plot_expression", "sing_expression"] {
        let response = handle_request(&json!({
            "jsonrpc":"2.0", "id":43, "method":"tools/call",
            "params":{"name":tool,"arguments":{"expr":"sin(b*x)"}}
        }))
        .expect("tool responds");
        assert_ne!(response["result"]["isError"], true);
        assert_eq!(
            response["result"]["structuredContent"]["sliders"][0]["name"],
            "b"
        );
        assert_eq!(
            response["result"]["structuredContent"]["next"]["tool"],
            "save_creation"
        );
    }
}

#[test]
fn the_jokes_can_be_dissected() {
    let list = handle_request(&json!({
        "jsonrpc":"2.0","id":43,"method":"tools/call",
        "params":{"name":"explain_joke","arguments":{}}
    }))
    .expect("tools/call must respond");
    let text = list["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("frog"), "the warning is part of the joke");

    let one = handle_request(&json!({
        "jsonrpc":"2.0","id":44,"method":"tools/call",
        "params":{"name":"explain_joke","arguments":{"index":1}}
    }))
    .expect("tools/call must respond");
    let text = one["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Mechanism:"), "got: {text}");
}

#[test]
fn listen_room_returns_readable_notation() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":30,"method":"tools/call",
        "params":{"name":"listen_room","arguments":{"id":"times-tables","t":0.0}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Hz"), "got: {text}");
    assert!(
        text.contains("2 notes"),
        "the times-tables default voice has two notes"
    );
    assert!(text.contains("Ambient motif:"), "got: {text}");
    assert!(text.contains("Mathematical sonification:"), "got: {text}");
    assert!(
        text.contains("D minor pentatonic") && text.contains("D3 G3 A3 D4"),
        "interactive room motifs must surface readable notation: {text}"
    );
    assert_eq!(resp["result"]["isError"], false);

    let tuned = handle_request(&json!({
        "jsonrpc":"2.0","id":302,"method":"tools/call",
        "params":{"name":"listen_room","arguments":{"id":"lissajous","t":0.0}}
    }))
    .expect("tools/call must respond");
    let tuned_text = tuned["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        tuned_text.contains("G visible fifth") && tuned_text.contains("G3 D4 G4"),
        "room motifs must surface readable notation: {tuned_text}"
    );
    let sound = &tuned["result"]["structuredContent"];
    assert_eq!(sound["motif"]["key"], "G visible fifth");
    assert_eq!(sound["ambient_bed"]["schema"], "numinous.room-bed.events");
    assert_eq!(sound["ambient_bed"]["schema_version"], 1);
    assert_eq!(
        sound["ambient_bed"]["renderer"],
        "numinous.chiptune.stereo.v2"
    );
    assert_eq!(
        sound["ambient_bed"]["source_sample_rate_hz"],
        numinous_core::ROOM_BED_SOURCE_RATE
    );
    assert_eq!(sound["ambient_bed"]["channels"], 2);
    assert_eq!(sound["ambient_bed"]["events_included"], false);
    assert!(sound["ambient_bed"].get("events").is_none());
    assert!(sound["ambient_bed"].get("signal_metrics").is_none());
    let spectrum = &sound["ambient_bed"]["spectrum"];
    assert_eq!(spectrum["schema"], "numinous.spectrum.bands");
    assert_eq!(spectrum["band_count"], numinous_core::BAND_COUNT);
    assert_eq!(
        spectrum["levels"].as_array().map(|a| a.len()),
        Some(numinous_core::BAND_COUNT)
    );
    assert!(
        sound["notes"]
            .as_array()
            .is_some_and(|notes| !notes.is_empty()),
        "the specialized sonification is separately named"
    );
    assert_eq!(sound["sound_roles"]["ambient_motif"]["field"], "motif");
    assert_eq!(
        sound["sound_roles"]["ambient_arrangement"]["field"],
        "ambient_bed"
    );
    assert_eq!(
        sound["sound_roles"]["mathematical_sonification"]["field"],
        "notes"
    );

    let unvaried = handle_request(&json!({
        "jsonrpc":"2.0","id":300,"method":"tools/call",
        "params":{"name":"listen_room","arguments":{"id":"times-tables","t":0.5}}
    }))
    .expect("tools/call must respond");
    let unvaried_text = unvaried["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    let varied = handle_request(&json!({
        "jsonrpc":"2.0","id":301,"method":"tools/call",
        "params":{"name":"listen_room","arguments":{"id":"times-tables","t":0.5,"variation":42}}
    }))
    .expect("tools/call must respond");
    let varied_text = varied["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert_ne!(
        unvaried_text, varied_text,
        "listen_room must honor variation away from the shared opening"
    );
}

#[test]
fn listen_room_projects_every_bed_event_without_binary_transport() {
    fn assert_no_binary_transport_fields(value: &Value) {
        match value {
            Value::Object(object) => {
                for (key, child) in object {
                    assert!(
                        !matches!(
                            key.as_str(),
                            "base64" | "bytes" | "file" | "path" | "pcm" | "samples" | "url"
                        ),
                        "structured room-bed evidence must not transport binary data or local references: {key}"
                    );
                    assert_no_binary_transport_fields(child);
                }
            }
            Value::Array(items) => {
                for item in items {
                    assert_no_binary_transport_fields(item);
                }
            }
            _ => {}
        }
    }

    assert_eq!(
        super::listen_room_tool(&json!({"id":"times-tables","ambient_detail":"raw"}))["isError"],
        true,
        "the domain boundary rejects unknown detail even when called without schema dispatch"
    );
    for invalid in [
        json!({}),
        json!({"id":"times-tables","t":1.0}),
        json!({"id":"no-such-room"}),
    ] {
        assert_eq!(
            super::listen_room_tool(&invalid)["isError"],
            true,
            "the domain boundary remains total without schema dispatch"
        );
    }
    let direct_gesture = super::listen_room_tool(&json!({
        "id":"times-tables",
        "gesture":[
            {"kind":"down","x":0.375,"y":0.5,"t":0.1},
            {"kind":"up","x":0.375,"y":0.5,"t":0.2}
        ]
    }));
    assert_eq!(direct_gesture["isError"], false);
    assert!(direct_gesture["structuredContent"]["gesture"].is_array());

    for room in numinous_core::all_rooms() {
        let response = call(
            "listen_room",
            json!({"id":room.meta().id,"ambient_detail":"events"}),
        );
        assert_eq!(response["result"]["isError"], false, "{}", room.meta().id);
        let structured = &response["result"]["structuredContent"];
        let bed = &structured["ambient_bed"];
        let motif = room.motif().expect("catalog rooms have ambient motifs");
        let arrangement = motif.arrangement();
        let events = bed["events"].as_array().expect("complete bed events");

        assert_eq!(bed["events_included"], true, "{}", room.meta().id);
        assert_eq!(bed["steps"], arrangement.steps, "{}", room.meta().id);
        assert_eq!(
            bed["step_seconds"],
            arrangement.step_seconds,
            "{}",
            room.meta().id
        );
        assert_eq!(
            bed["duration_seconds"],
            arrangement.steps as f64 * f64::from(arrangement.step_seconds),
            "{}",
            room.meta().id
        );
        assert_eq!(
            bed["event_count"],
            arrangement.notes.len(),
            "{}",
            room.meta().id
        );
        assert_eq!(events.len(), arrangement.notes.len(), "{}", room.meta().id);
        assert!(
            events.len() <= numinous_core::MAX_ROOM_BED_EVENTS,
            "{}",
            room.meta().id
        );
        for (index, (event, note)) in events.iter().zip(&arrangement.notes).enumerate() {
            assert_eq!(event["index"], index + 1, "{}", room.meta().id);
            assert_eq!(event["frequency_hz"], note.frequency, "{}", room.meta().id);
            assert_eq!(event["start_step"], note.start_step, "{}", room.meta().id);
            assert_eq!(event["step_count"], note.step_count, "{}", room.meta().id);
            assert_eq!(
                event["start_seconds"],
                note.start_step as f64 * f64::from(arrangement.step_seconds),
                "{}",
                room.meta().id
            );
            assert_eq!(
                event["duration_seconds"],
                note.step_count as f64 * f64::from(arrangement.step_seconds),
                "{}",
                room.meta().id
            );
            assert_eq!(event["voice"], note.voice.id(), "{}", room.meta().id);
            assert_eq!(
                event["articulation"],
                note.articulation.id(),
                "{}",
                room.meta().id
            );
            assert_eq!(event["level"], note.level, "{}", room.meta().id);
            assert_eq!(event["pan"], note.pan, "{}", room.meta().id);
        }
        let expected_frames =
            (arrangement.seconds() * numinous_core::ROOM_BED_SOURCE_RATE as f32) as usize;
        assert_eq!(
            bed["signal_metrics"]["frame_count"],
            expected_frames,
            "{}",
            room.meta().id
        );
        assert_eq!(bed["signal_metrics"]["non_finite_samples"], 0);
        assert_eq!(bed["signal_metrics"]["clipped_samples"], 0);
        assert!(
            bed["signal_metrics"]["interpretation"]
                .as_str()
                .is_some_and(|text| text.contains("not a pleasantness score"))
        );
        let spectral = bed["signal_metrics"]["spectral_bands"]
            .as_array()
            .expect("whole-bed spectral fingerprint");
        assert_eq!(
            spectral.len(),
            numinous_core::BAND_COUNT,
            "{}",
            room.meta().id
        );
        assert!(
            spectral.iter().all(|band| {
                band.as_f64()
                    .is_some_and(|value| value.is_finite() && (0.0..=1.0).contains(&value))
            }),
            "{} fingerprint was not a normalized band vector: {spectral:?}",
            room.meta().id
        );
        assert_eq!(
            spectral.last().and_then(serde_json::Value::as_f64),
            Some(0.0),
            "{} air band is above the room-bed Nyquist frequency",
            room.meta().id
        );
        assert_no_binary_transport_fields(structured);
        assert!(
            serde_json::to_vec(structured)
                .expect("serialize structured room-bed evidence")
                .len()
                < 64 * 1024,
            "{} room-bed evidence exceeds the protocol budget",
            room.meta().id
        );
    }

    let full = call(
        "listen_room",
        json!({"id":"times-tables","ambient_detail":"events"}),
    );
    let compact = call(
        "listen_room",
        json!({"id":"times-tables","ambient_detail":"events","response_mode":"compact"}),
    );
    assert_eq!(
        full["result"]["structuredContent"], compact["result"]["structuredContent"],
        "compact presentation must preserve complete room-bed evidence"
    );

    let varied = call(
        "listen_room",
        json!({"id":"times-tables","variation":42,"ambient_detail":"events"}),
    );
    let varied_room = numinous_core::all_rooms_with(42)
        .into_iter()
        .find(|room| room.meta().id == "times-tables")
        .expect("varied Times Tables room");
    let varied_arrangement = varied_room
        .motif()
        .expect("varied room motif")
        .arrangement();
    let varied_bed = &varied["result"]["structuredContent"]["ambient_bed"];
    assert_eq!(varied["result"]["structuredContent"]["variation"], 42);
    assert_eq!(varied_bed["event_count"], varied_arrangement.notes.len());
    for (event, note) in varied_bed["events"]
        .as_array()
        .expect("varied bed events")
        .iter()
        .zip(&varied_arrangement.notes)
    {
        assert_eq!(event["frequency_hz"], note.frequency);
        assert_eq!(event["start_step"], note.start_step);
        assert_eq!(event["step_count"], note.step_count);
        assert_eq!(event["voice"], note.voice.id());
        assert_eq!(event["level"], note.level);
        assert_eq!(event["pan"], note.pan);
    }
}

#[test]
fn listen_room_uses_the_same_accepted_input_as_the_times_tables_dial() {
    let resting = call("listen_room", json!({"id":"times-tables","t":0.0}));
    let landed = call(
        "listen_room",
        json!({"id":"times-tables","t":0.0,"pokes":[[0.375,0.5]]}),
    );
    let resting_notes = resting["result"]["structuredContent"]["notes"]
        .as_array()
        .expect("resting notes");
    let landed_notes = landed["result"]["structuredContent"]["notes"]
        .as_array()
        .expect("landed notes");
    let ratio = |notes: &[Value]| {
        notes[1]["frequency_hz"].as_f64().expect("upper voice")
            / notes[0]["frequency_hz"].as_f64().expect("root voice")
    };

    assert!((ratio(resting_notes) - 2.0).abs() < 1e-6);
    assert!((ratio(landed_notes) - 1.25).abs() < 1e-6);
    assert_eq!(
        landed["result"]["structuredContent"]["pokes"],
        json!([[0.375, 0.5]])
    );
    assert!(landed["result"]["structuredContent"]["gesture"].is_null());
}

#[test]
fn listen_room_uses_the_same_selected_galton_probability_as_the_board() {
    let listen = |x| {
        call(
            "listen_room",
            json!({"id":"galton-board","t":0.4,"pokes":[[x,0.5]]}),
        )
    };
    let left = listen(0.1);
    let fair = listen(0.5);
    let right = listen(0.9);
    fn notes(response: &Value) -> &[Value] {
        response["result"]["structuredContent"]["notes"]
            .as_array()
            .expect("mathematical notes")
    }
    let ratio = |notes: &[Value]| {
        notes[1]["frequency_hz"].as_f64().expect("upper voice")
            / notes[0]["frequency_hz"].as_f64().expect("root voice")
    };
    let left_notes = notes(&left);
    let fair_notes = notes(&fair);
    let right_notes = notes(&right);

    assert!(left_notes[0]["frequency_hz"].as_f64() < fair_notes[0]["frequency_hz"].as_f64());
    assert!(fair_notes[0]["frequency_hz"].as_f64() < right_notes[0]["frequency_hz"].as_f64());
    assert!((ratio(left_notes) - 7.0 / 3.0).abs() < 1e-6);
    assert!((ratio(fair_notes) - 1.0).abs() < 1e-6);
    assert!((ratio(right_notes) - 7.0 / 3.0).abs() < 1e-6);
    assert_eq!(
        fair["result"]["structuredContent"]["pokes"],
        json!([[0.5, 0.5]])
    );
}

#[test]
fn listen_room_replays_the_pendulum_pin_and_fling() {
    let compact = call(
        "listen_room",
        json!({"id":"double-pendulum","t":0.4,"pokes":[[0.7,0.25]]}),
    );
    let held = call(
        "listen_room",
        json!({"id":"double-pendulum","t":0.4,"gesture":[
            {"kind":"down","x":0.7,"y":0.25,"t":0.4}
        ]}),
    );
    let flung = call(
        "listen_room",
        json!({"id":"double-pendulum","t":0.35,"gesture":[
            {"kind":"down","x":0.3,"y":0.5,"t":0.10},
            {"kind":"move","x":0.3,"y":0.5,"t":0.147},
            {"kind":"up","x":0.6,"y":0.5,"t":0.15}
        ]}),
    );
    let wrapped = call(
        "listen_room",
        json!({"id":"double-pendulum","t":0.05,"gesture":[
            {"kind":"move","x":0.3,"y":0.5,"t":0.99},
            {"kind":"up","x":0.6,"y":0.5,"t":0.01}
        ]}),
    );
    fn notes(response: &Value) -> &[Value] {
        response["result"]["structuredContent"]["notes"]
            .as_array()
            .expect("mathematical notes")
    }

    assert_eq!(notes(&compact), notes(&held));
    assert!(
        notes(&flung)[0]["amplitude"].as_f64().expect("fling gain")
            > notes(&held)[0]["amplitude"].as_f64().expect("held gain")
    );
    assert!(
        notes(&wrapped)[0]["amplitude"]
            .as_f64()
            .expect("phase-wrapped fling gain")
            > notes(&held)[0]["amplitude"].as_f64().expect("held gain")
    );
    assert_eq!(
        held["result"]["structuredContent"]["gesture"][0]["kind"],
        "down"
    );
}

#[test]
fn listen_room_rejects_unsafe_or_ambiguous_input() {
    for (arguments, expected) in [
        (
            json!({"id":"times-tables","pokes":[[1.2,0.5]]}),
            "at most 1",
        ),
        (
            json!({"id":"times-tables","pokes":[[0.5,0.5]],"gesture":[
                {"kind":"down","x":0.5,"y":0.5,"t":0.2}
            ]}),
            "either 'pokes'",
        ),
    ] {
        let response = call("listen_room", arguments);
        let text = tool_error_text(&response);
        assert!(
            text.contains(expected),
            "expected {expected:?}, got {text:?}"
        );
    }
}

#[test]
fn invalid_tools_do_not_record_progress() {
    let file = super::test_state_path("invalid-progress");
    let scores = super::scores_path();
    let _ = std::fs::remove_file(&file);
    let _ = std::fs::remove_file(&scores);
    for (id, name, arguments) in [
        (401, "run_sim", json!({"id": "no-such-sim"})),
        (402, "plot_expression", json!({"expr": "sin("})),
        (403, "sing_expression", json!({"expr": "sin("})),
        (
            404,
            "run_sim",
            json!({"id":"tribbles","params":{"breeding-rate":"fast"}}),
        ),
        (
            405,
            "run_sim",
            json!({"id":"tribbles","params":{"bogus":1.0}}),
        ),
        (
            406,
            "run_sim",
            json!({"id":"tribbles","params":{"breeding-rate":100.0}}),
        ),
        (407, "listen_room", json!({"id":"goldbach","t":9.0})),
        (408, "munch_arcade", json!({"actions":["not-an-action"]})),
        (409, "nim", json!({"moves":[[]]})),
        (410, "hackenbush", json!({"moves":[[]]})),
        (411, "munch", json!({"bites":[0]})),
        (412, "munch", json!({"bites":[-1]})),
        (
            413,
            "crack",
            json!({"digits": numinous_core::MAX_CODE_DIGITS + 1}),
        ),
    ] {
        let resp = handle_request_with(
            &json!({
                "jsonrpc":"2.0","id":id,"method":"tools/call",
                "params":{"name":name,"arguments":arguments}
            }),
            &file,
        )
        .expect("tools/call must respond");
        assert_eq!(resp["result"]["isError"], true);
    }
    let too_many_arcade_actions = vec!["e"; numinous_core::munch_arcade::MAX_REPLAY_ACTIONS + 1];
    let oversized_arcade = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":414,"method":"tools/call",
            "params":{
                "name":"munch_arcade",
                "arguments":{"actions":too_many_arcade_actions}
            }
        }),
        &file,
    )
    .expect("oversized arcade replay must respond");
    assert_eq!(oversized_arcade["result"]["isError"], true);
    assert!(
        tool_error_text(&oversized_arcade).contains("at most 4096 items"),
        "the rejection must name the replay budget"
    );
    let journey = std::fs::read_to_string(&file)
        .map(|text| numinous_core::Journey::from_text(&text))
        .unwrap_or_default();
    assert_eq!(journey.plays, 0);
    assert!(journey.visited.is_empty());
    assert!(!scores.exists(), "invalid actions must not post scores");
    let _ = std::fs::remove_file(&file);

    let control_file = super::test_state_path("valid-arcade-progress");
    let control = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":413,"method":"tools/call",
            "params":{"name":"munch_arcade","arguments":{"actions":["RiGhT","E"]}}
        }),
        &control_file,
    )
    .expect("valid mixed-case aliases must respond");
    assert_ne!(control["result"]["isError"], true);
    assert_eq!(
        std::fs::read_to_string(&control_file)
            .map(|text| numinous_core::Journey::from_text(&text).plays)
            .unwrap_or_default(),
        1
    );
    let _ = std::fs::remove_file(control_file);
    let _ = std::fs::remove_file(scores);
}

#[test]
fn munch_arcade_replay_posts_the_cli_score_key() {
    let path = std::env::temp_dir().join("numinous_mcp_arcade_scores_test.txt");
    let _ = std::fs::remove_file(&path);
    let posted = super::post_munch_arcade_score(
        &json!({"seed": 7, "actions": ["right", "eat", "down"]}),
        &path,
    )
    .expect("actions replay");
    assert_eq!(posted.0, 7);
    let table = super::scores_tool(&path);
    let text = table["content"][0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("arcade seed:7"), "got: {text}");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn munch_arcade_replay_reports_clear_events() {
    fn sweep_actions() -> Vec<&'static str> {
        let mut actions = vec!["eat"];
        for row in 0..numinous_core::munchers::ROWS {
            let across = numinous_core::munchers::COLS - 1;
            let step = if row % 2 == 0 { "right" } else { "left" };
            for _ in 0..across {
                actions.push(step);
                actions.push("eat");
            }
            if row + 1 < numinous_core::munchers::ROWS {
                actions.push("down");
                actions.push("eat");
            }
        }
        actions
    }

    let path = std::env::temp_dir().join("numinous_mcp_arcade_clear_test.txt");
    let _ = std::fs::remove_file(&path);
    let actions = sweep_actions();
    let mut cleared = false;
    for seed in 1..=200 {
        let Some((_, _, did_clear)) = super::post_munch_arcade_score(
            &json!({"seed": seed, "actions": actions.clone()}),
            &path,
        ) else {
            continue;
        };
        if did_clear {
            cleared = true;
            break;
        }
    }
    assert!(
        cleared,
        "at least one deterministic replay must clear a board"
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn note_names_are_correct() {
    assert_eq!(super::note_name(440.0), "A4");
    assert_eq!(super::note_name(880.0), "A5");
    assert_eq!(super::note_name(261.63), "C4");
    assert_eq!(super::note_name(0.0), "-");
    assert_eq!(super::note_name(f32::NAN), "-");
    assert_eq!(super::note_name(f32::INFINITY), "-");
    assert_eq!(super::note_name(f32::NEG_INFINITY), "-");
}

#[test]
fn the_veil_opens_the_same_rooms_on_this_face_as_on_the_terminal() {
    // The gate was shared; the door was not. A learner the terminal
    // admits to an unlisted room was told here that the room does not
    // exist, so one player with one standing got two answers depending
    // on which face they asked through.
    let mut journey = numinous_core::Journey::default();
    journey.visit("a");
    journey.wins = 7;
    assert!(numinous_core::behind_the_veil(&journey));

    let hidden = numinous_core::hidden_room_by_id("tetractys").expect("an unlisted room");
    let id = hidden.meta().id;

    let described = super::describe_room_tool_for_journey(&json!({ "id": id }), &journey);
    assert_eq!(described["isError"], false, "{described}");
    let played = super::play_room_tool_for_journey(
        &json!({ "id": id, "width": 24, "height": 12 }),
        &journey,
    );
    assert_eq!(played["isError"], false, "{played}");
    journey.visit(id);
    let revealed = super::reveal_room_tool_for_journey(&json!({ "id": id }), &journey);
    assert_eq!(revealed["isError"], false, "{revealed}");

    // Outside the veil the room stays unlisted on this face too: the
    // fix opens the same door, not a wider one.
    let outsider = numinous_core::Journey::default();
    assert!(!numinous_core::behind_the_veil(&outsider));
    let refused = super::play_room_tool_for_journey(
        &json!({ "id": id, "width": 24, "height": 12 }),
        &outsider,
    );
    assert_eq!(refused["isError"], true, "{refused}");
}

#[test]
fn a_learner_of_fifteen_sparks_is_inside_the_veil_on_this_face_too() {
    // The drift this retires: this face demanded 28 sparks for the deep
    // whispers while the terminal admitted at rank Mathematikos (10
    // sparks, the rule the sayings document), so a listener with 15
    // sparks heard the saying on one face and was refused on the other.
    // Both faces now call core's behind_the_veil.
    let mut journey = numinous_core::Journey::default();
    journey.visit("a");
    journey.wins = 7;
    assert_eq!(journey.sparks(), 15, "the fixture drifted");
    let reply = super::describe_room_tool_for_journey(&json!({ "id": "curtain" }), &journey);
    let text = reply["content"][0]["text"].as_str().unwrap_or_default();
    assert!(
        text.contains("veil"),
        "the deep whisper must answer a learner: {reply}"
    );
}

#[test]
fn hidden_names_whisper_over_mcp_too() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":31,"method":"tools/call",
        "params":{"name":"describe_room","arguments":{"id":"hippasus"}}
    }))
    .expect("tools/call must respond");
    assert_eq!(resp["result"]["isError"], false);
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("sea"), "got: {text}");
}

#[test]
fn list_sims_tool_lists_them() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":20,"method":"tools/call",
        "params":{"name":"list_sims"}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("tribbles"));
}

#[test]
fn run_sim_returns_a_picture_and_readout() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":21,"method":"tools/call",
        "params":{"name":"run_sim","arguments":{"id":"wing","params":{"angle-of-attack":20}}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("STALL"), "got: {text}");
    assert_eq!(resp["result"]["isError"], false);
}

#[test]
fn run_sim_unknown_is_a_guiding_error() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":22,"method":"tools/call",
        "params":{"name":"run_sim","arguments":{"id":"no-such-sim"}}
    }))
    .expect("tools/call must respond");
    assert_eq!(resp["result"]["isError"], true);
    assert!(
        resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Known sims")
    );
}

#[test]
fn quiz_tool_presents_then_grades() {
    let seed = 0;
    let round = 0;
    let choice_count = 3;
    let three = numinous_core::build_round_sized(seed, round, 54, 22, choice_count);
    let four = numinous_core::build_round_sized(seed, round, 54, 22, 4);
    // Choice count reshapes the dealt hand; letters alone can collide by chance.
    let three_titles: Vec<_> = three.choices.iter().map(|c| c.title).collect();
    let four_titles: Vec<_> = four.choices.iter().map(|c| c.title).collect();
    assert_ne!(
        three_titles, four_titles,
        "choice count is part of the replay identity"
    );
    let expected = three.answer;
    let puzzle = handle_request(&json!({
        "jsonrpc":"2.0","id":23,"method":"tools/call",
        "params":{"name":"quiz","arguments":{
            "seed":seed,"round":round,"choices":choice_count
        }}
    }))
    .expect("tools/call must respond");
    let puzzle_text = puzzle["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(puzzle_text.contains("Guess the shape"));
    assert!(puzzle_text.contains("choices 3, and your guess letter"));
    assert_eq!(
        puzzle["result"]["structuredContent"]["choiceCount"],
        choice_count
    );
    assert_eq!(
        puzzle["result"]["structuredContent"]["choices"]
            .as_array()
            .map(Vec::len),
        Some(choice_count)
    );

    let compact = call(
        "quiz",
        json!({
            "seed":seed,"round":round,"choices":choice_count,
            "response_mode":"compact"
        }),
    );
    assert!(
        compact["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("choices 3, and guess")
    );
    let graded = handle_request(&json!({
        "jsonrpc":"2.0","id":24,"method":"tools/call",
        "params":{"name":"quiz","arguments":{
            "seed":seed,"round":round,"choices":choice_count,
            "guess":expected.to_string()
        }}
    }))
    .expect("tools/call must respond");
    assert!(
        graded["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("The answer was")
    );
    assert_eq!(graded["result"]["structuredContent"]["correct"], true);
    assert_eq!(
        graded["result"]["structuredContent"]["choiceCount"],
        choice_count
    );
}

#[test]
fn reveal_room_returns_the_insight() {
    let mut journey = numinous_core::Journey::default();
    journey.visit("times-tables");
    journey.consolidate("times-tables");
    let result = super::reveal_room_tool_for_journey(&json!({"id":"times-tables"}), &journey);
    let text = result["content"][0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("Mandelbrot"));
    assert!(
        text.contains("THE CONCEPT:"),
        "flagship rooms carry an optional concept before the reveal"
    );
    assert!(
        result["structuredContent"]["concept"]
            .as_str()
            .unwrap_or_default()
            .starts_with("THE CONCEPT:"),
        "structured concept matches the text door"
    );
    // Fresh journey is below the first deep cut: no citation yet.
    assert!(!text.contains("See also:"));
    assert!(
        result["structuredContent"]["citation"].is_null()
            || result["structuredContent"].get("citation").is_none()
    );
}

#[test]
fn reveal_room_requires_play_and_engineered_consolidation() {
    let fresh = numinous_core::Journey::default();
    let ordinary = super::reveal_room_tool_for_journey(&json!({"id":"mandelbrot"}), &fresh);
    assert_eq!(ordinary["isError"], true);

    let mut played = fresh.clone();
    played.visit("mandelbrot");
    assert_eq!(
        super::reveal_room_tool_for_journey(&json!({"id":"mandelbrot"}), &played)["isError"],
        false
    );
    played.visit("times-tables");
    let held = super::reveal_room_tool_for_journey(&json!({"id":"times-tables"}), &played);
    assert_eq!(held["isError"], true);
    assert!(
        held["content"][0]["text"]
            .as_str()
            .is_some_and(|text| text.contains("aha_summon"))
    );
}

#[test]
fn reveal_room_unlocks_citation_with_the_first_deep_cut() {
    let journey = std::env::temp_dir().join(format!(
        "numinous-mcp-reveal-cite-{}.txt",
        std::process::id()
    ));
    let mut at_cut = numinous_core::Journey {
        plays: 20,
        ..Default::default()
    };
    at_cut.visit("mandelbrot");
    // Level 5 needs T(4)=10 sparks; twenty plays clears the first cut.
    assert!(at_cut.level() >= numinous_core::CUT_LEVELS[0]);
    std::fs::write(&journey, at_cut.to_text()).expect("journey");
    let resp = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":16,"method":"tools/call",
            "params":{"name":"reveal_room","arguments":{"id":"mandelbrot"}}
        }),
        &journey,
    )
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("See also:"), "citation in text: {text}");
    assert!(
        resp["result"]["structuredContent"]["citation"]
            .as_str()
            .unwrap_or_default()
            .contains("See also:"),
        "citation in structured content"
    );
    let _ = std::fs::remove_file(journey);
}

#[test]
fn play_room_returns_ascii_the_agent_can_see() {
    let expected_action =
        numinous_core::room_action(numinous_core::room_by_id("times-tables").unwrap().as_ref());
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":3,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"times-tables","width":40,"height":20}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .expect("text content");
    assert!(text.contains('*'), "the render should contain ink");
    assert!(text.contains(&format!("Action: {expected_action}")));
    assert_eq!(
        resp["result"]["structuredContent"]["action"],
        expected_action
    );
    // The picture must also ride in structuredContent, so a mind on a
    // client that surfaces only the JSON still sees the math, not just its
    // metadata. This is the playtest finding made a standing contract.
    let render = resp["result"]["structuredContent"]["render"]
        .as_str()
        .expect("structuredContent carries the render");
    assert!(render.contains('*'), "the structured render has ink too");
    assert_eq!(resp["result"]["isError"], false);
}

#[test]
fn route_lab_door_and_replayed_exchange_share_the_exact_street_result() {
    let described = call("describe_room", json!({"id": "route-lab"}));
    assert_eq!(described["result"]["isError"], false, "{described}");
    let door = &described["result"]["structuredContent"]["next"];
    let opened = call(
        door["tool"].as_str().expect("a followable room tool"),
        door["arguments"].clone(),
    );
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert!(
        opened["result"]["structuredContent"]["status"]
            .as_str()
            .expect("route status")
            .contains("ORDER=ABCD cost=9 opt=8 save=1 BD=3")
    );

    let play = |pokes: Value, expected: &str| {
        let arguments = json!({
            "id": "route-lab", "t": 0.25, "pokes": pokes,
            "width": 64, "height": 28, "receipt": true,
        });
        let result = call("play_room", arguments.clone());
        assert_eq!(result["result"]["isError"], false, "{result}");
        let structured = &result["result"]["structuredContent"];
        assert!(
            structured["status"]
                .as_str()
                .expect("route status")
                .contains(expected),
            "{structured}"
        );
        assert!(structured["encounter"].is_object(), "{structured}");
        let render = structured["render"].as_str().expect("route picture");
        assert!(render.contains('A') && render.contains('D'), "{render}");
        let replay = call("play_room", arguments);
        assert_eq!(
            replay["result"]["structuredContent"]["render"],
            structured["render"]
        );
        assert_eq!(
            replay["result"]["structuredContent"]["status"],
            structured["status"]
        );
        assert_eq!(
            replay["result"]["structuredContent"]["encounter"], structured["encounter"],
            "identical input must issue the identical encounter receipt"
        );
    };
    play(json!([[0.75, 0.92]]), "ORDER=ABDC cost=8 opt=8 save=0 BD=3");
    play(
        json!([[0.75, 0.92], [0.75, 0.92]]),
        "ORDER=ABDC cost=8 opt=8 save=0 BD=3",
    );
    play(
        json!([[0.75, 0.92], [0.25, 0.92]]),
        "ORDER=ABCD cost=9 opt=8 save=1 BD=3",
    );
    play(json!([[0.5, 0.78]]), "ORDER=ABCD cost=9 opt=9 save=0 BD=5");
}

#[test]
fn times_tables_open_keeps_dial_invite_without_hand() {
    // Ambient open phase is closed K=2. That must not auto-prime the place
    // wager and replace DRAG:DIAL with WHERE? before any hand arrives.
    let open = call(
        "play_room",
        json!({"id":"times-tables","t":0.0,"width":40,"height":20}),
    );
    let content = &open["result"]["structuredContent"];
    assert_eq!(content["engineeredAha"]["beat"], "explore");
    assert_eq!(
        content["status"],
        "DRAG:DIAL  K 2.00  CLOSED  1 LOBE  TARGET 4"
    );
    assert!(
        !content["status"]
            .as_str()
            .unwrap_or_default()
            .contains("WHERE?"),
        "aha prime chrome must not steal first contact: {}",
        content["status"]
    );
}

#[test]
fn times_tables_k5_goal_is_true_but_reveal_waits_for_summon() {
    let held = call(
        "play_room",
        json!({"id":"times-tables","t":0.375,"width":40,"height":20}),
    );
    let held_content = &held["result"]["structuredContent"];
    assert_eq!(held_content["goal"], "LAND ON EXACTLY 4 LOBES");
    assert_eq!(held_content["goalMet"], true);
    assert!(held_content["reveal"].is_null());
    assert!(
        !held["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Reveal:")
    );
    assert_eq!(held_content["engineeredAha"]["kind"], "place");
    assert_eq!(held_content["engineeredAha"]["beat"], "withheld");
    assert_eq!(held_content["engineeredAha"]["allowReveal"], false);
    assert!(held_content["engineeredAha"]["earn"].is_null());
    assert!(
        held_content["status"]
            .as_str()
            .unwrap_or_default()
            .contains("FOUND"),
        "goal and status must agree: {}",
        held_content["status"]
    );

    let earned_arguments = json!({
        "id":"times-tables",
        "t":0.81,
        "width":40,
        "height":20,
        "variation":42,
        "pokes":[[0.375,0.5]]
    });
    let earned = call("play_room", earned_arguments.clone());
    let earned_content = &earned["result"]["structuredContent"];
    assert_eq!(earned_content["variation"], 42);
    assert_eq!(earned_content["status"], "K 5.00  CLOSED  4 LOBES  FOUND");
    assert!(earned_content["engineeredAha"]["earn"].is_null());
    assert_eq!(earned_content["goalMet"], true);
    assert!(earned_content["reveal"].is_null());
    assert!(
        !earned["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Reveal:")
    );

    let mut consolidated_args = earned_arguments.clone();
    consolidated_args["aha_summon"] = json!(true);
    let consolidated = call(
        "play_room",
        with_response_mode(consolidated_args, "compact"),
    );
    let consolidated_content = &consolidated["result"]["structuredContent"];
    assert_eq!(
        consolidated_content["engineeredAha"]["beat"],
        "consolidated"
    );
    assert_eq!(consolidated_content["engineeredAha"]["earn"], "four-lobes");
    assert!(
        consolidated_content["reveal"]
            .as_str()
            .is_some_and(|reveal| reveal.contains("Mandelbrot"))
    );
    let compact = call("play_room", with_response_mode(earned_arguments, "compact"));
    assert_eq!(
        compact["result"]["structuredContent"],
        earned["result"]["structuredContent"]
    );
}

#[test]
fn a_place_wager_at_the_four_lobe_close_is_kept_and_graded() {
    // Reported from packaged play: landing four lobes and naming a place in
    // the same call showed the four-lobe close back and dropped the named
    // wager, so the caller could not tell whether its own call landed. The
    // named place is the hypothesis consolidation grades, so it owns the
    // visit; the other five staged rooms already worked this way.
    let arguments = json!({
        "id":"times-tables",
        "t":0.375,
        "place_wager":"mandelbrot",
        "width":40,
        "height":16
    });
    let held = call("play_room", arguments.clone());
    let held_aha = &held["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(held_aha["beat"], "withheld");
    assert_eq!(held_aha["wager"], "mandelbrot");
    assert_eq!(held["result"]["structuredContent"]["goalMet"], true);
    // Withholding is unchanged: the call is visible, the answer is not.
    for held_back in ["earn", "reveal", "truth", "punchline", "graded"] {
        assert!(
            held_aha[held_back].is_null(),
            "{held_back} leaked at withheld: {held_aha}"
        );
    }

    let mut summoned_arguments = arguments.clone();
    summoned_arguments["aha_summon"] = json!(true);
    let summoned = call("play_room", summoned_arguments);
    let summoned_aha = &summoned["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(summoned_aha["beat"], "consolidated");
    assert_eq!(summoned_aha["wager"], "mandelbrot");
    assert_eq!(summoned_aha["earn"], "wager:mandelbrot");
    assert!(
        summoned_aha["graded"]
            .as_str()
            .is_some_and(|graded| graded.contains("MANDELBROT")),
        "a kept call is graded at consolidation: {summoned_aha}"
    );

    // A wrong call is kept just as faithfully; grading is what makes the
    // commitment real, and the four-lobe close must not launder a miss.
    let mut missed_arguments = arguments;
    missed_arguments["place_wager"] = json!("nephroid");
    missed_arguments["aha_summon"] = json!(true);
    let missed = call("play_room", missed_arguments);
    let missed_aha = &missed["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(missed_aha["wager"], "nephroid");
    assert!(
        missed_aha["graded"]
            .as_str()
            .is_some_and(|graded| graded.contains("NEPHROID")),
        "a missed call is graded too: {missed_aha}"
    );
}

/// Each staged room, with the arguments that earn the withheld beat by
/// running its own experiment rather than by naming a call.
fn experiment_earn_calls() -> Vec<(&'static str, Value)> {
    let throws: Vec<_> = (0..8)
        .map(|i| json!([0.2 + 0.05 * f64::from(i), 0.5]))
        .collect();
    let releases: Vec<_> = (0..4)
        .flat_map(|i| {
            let t = 0.05 + f64::from(i) * 0.1;
            [
                json!({"kind":"down","x":0.6,"y":0.3,"t":t}),
                json!({"kind":"up","x":0.6,"y":0.3,"t":t + 0.02}),
            ]
        })
        .collect();
    let four_pokes = json!([[0.2, 0.5], [0.5, 0.5], [0.8, 0.5], [0.3, 0.5]]);
    vec![
        ("times-tables", json!({"id":"times-tables","t":0.375})),
        (
            "buffon-needle",
            json!({"id":"buffon-needle","pokes":throws}),
        ),
        (
            "galton-board",
            json!({"id":"galton-board","pokes":[[0.5,0.5],[0.5,0.5],[0.5,0.5],[0.5,0.5]]}),
        ),
        (
            "double-pendulum",
            json!({"id":"double-pendulum","gesture":releases}),
        ),
        (
            "kepler-laws",
            json!({"id":"kepler-laws","pokes":[[0.4,0.5],[0.5,0.5],[0.6,0.5],[0.7,0.5]]}),
        ),
        ("parrondo", json!({"id":"parrondo","pokes":four_pokes})),
        (
            "nontransitive",
            json!({"id":"nontransitive","pokes":four_pokes}),
        ),
    ]
}

#[test]
fn a_dwell_reports_what_refused_to_move() {
    // Staying is the verb a packaged playtest asked for: every look was a
    // new stateless call, so returning to one dark point bought nothing.
    // What staying earns is a measurement the player extracted, never a
    // paragraph the room volunteered.
    let stayed = call(
        "play_room",
        json!({
            "id":"lorenz","t":0.5,
            "dwell":[0.1,0.3,0.5,0.7],
            "width":40,"height":20
        }),
    );
    let structured = &stayed["result"]["structuredContent"];
    let dwell = &structured["dwell"];
    assert_eq!(dwell["schema"], "numinous.dwell-evidence");
    assert_eq!(dwell["schemaVersion"], 1);
    assert_eq!(dwell["looks"], 4);
    assert_eq!(dwell["phases"], json!([0.1, 0.3, 0.5, 0.7]));
    let held = &dwell["held"];
    assert_eq!(held["total_cells"], 800);
    // Staying must never become a second way to be told the answer.
    assert!(
        structured["reveal"].is_null(),
        "a dwell lectured: {structured}"
    );
    assert!(
        !stayed["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Reveal:")
    );
    // The counts partition the same cell map they measure.
    let total = held["total_cells"].as_u64().expect("total");
    for field in ["unchanged_cells", "never_ink", "always_ink"] {
        assert!(
            held[field].as_u64().expect(field) <= total,
            "{field} exceeds the cell map: {held}"
        );
    }
    assert!(
        held["never_ink"].as_u64().expect("never_ink")
            <= held["unchanged_cells"].as_u64().expect("unchanged"),
        "a cell blank in every look cannot have changed: {held}"
    );
    assert!(
        held["never_ink_enclosed"].as_u64().expect("enclosed")
            <= held["never_ink"].as_u64().expect("never_ink"),
        "an enclosed hole is a blank cell: {held}"
    );

    // Looking twice at one moment is honest about finding nothing.
    let still = call(
        "play_room",
        json!({"id":"lorenz","t":0.5,"dwell":[0.4,0.4,0.4],"width":40,"height":20}),
    );
    let held = &still["result"]["structuredContent"]["dwell"]["held"];
    assert_eq!(held["unchanged_cells"], held["total_cells"]);
    assert!(held["changed_region"].is_null(), "{held}");
    assert!(
        still["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("nothing moved at all")
    );

    // A dwell is deterministic, like every other observation here.
    let again = call(
        "play_room",
        json!({
            "id":"lorenz","t":0.5,
            "dwell":[0.1,0.3,0.5,0.7],
            "width":40,"height":20
        }),
    );
    assert_eq!(
        again["result"]["structuredContent"]["dwell"],
        stayed["result"]["structuredContent"]["dwell"]
    );
}

#[test]
fn the_longest_stay_works_at_the_size_the_room_drew_itself() {
    // Reported from packaged play: the first stay a player attempted was
    // the longest one the schema names, at the canvas the room had just
    // handed back, and it was refused. Nobody who has not asked for a size
    // knows what size they are being refused for.
    let stayed = call(
        "play_room",
        json!({
            "id":"unlit-room","t":0.5,
            "dwell":[0.05,0.2,0.35,0.5,0.65,0.8,0.9,0.95]
        }),
    );
    assert!(
        stayed["result"]["isError"].as_bool() != Some(true),
        "the longest stay at the default canvas was refused: {stayed}"
    );
    let dwell = &stayed["result"]["structuredContent"]["dwell"];
    assert_eq!(dwell["looks"], MAX_DWELL_LOOKS as u64);
    assert_eq!(
        dwell["held"]["total_cells"],
        DEFAULT_WIDTH * DEFAULT_HEIGHT,
        "the stay measured a canvas the player never asked for"
    );
}

#[test]
fn a_dwell_refuses_a_crowd_a_lone_look_and_an_unpayable_budget() {
    for (arguments, expected) in [
        (json!({"id":"lorenz","dwell":[0.5]}), "at least 2"),
        (
            json!({"id":"lorenz","dwell":[0.1,0.2],"width":200,"height":100}),
            "within 18432 cells",
        ),
        // A refusal that only quotes the cap leaves a caller who never
        // named a size unable to do the arithmetic it is being judged by.
        (
            json!({"id":"lorenz","dwell":[0.1,0.2],"width":200,"height":100}),
            "200 by 100",
        ),
        (json!({"id":"lorenz","dwell":[0.1,1.0]}), "less than 1"),
        (json!({"id":"lorenz","dwell":"soon"}), "must be an array"),
    ] {
        let refused = call("play_room", arguments.clone());
        assert_eq!(refused["result"]["isError"], true, "{arguments}");
        let text = refused["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(
            text.contains(expected),
            "refusal for {arguments} must guide, got: {text}"
        );
    }
}

#[test]
fn landing_a_goal_opens_the_explanation_without_speaking_it() {
    // Reported from packaged play: landing the Smith Chart bead on the r=1
    // ring returned the whole conformal-map lecture in the same reply, so
    // the reward for succeeding was losing the thing you succeeded at. The
    // door promises understanding later and only if you ask.
    let journey = super::test_state_path("goal-does-not-lecture");
    let _ = std::fs::remove_file(&journey);
    let landed = super::handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":900,"method":"tools/call",
            "params":{"name":"play_room","arguments":{
                "id":"smith-chart","t":0.25,"pokes":[[0.62,0.48]]
            }}
        }),
        &journey,
    )
    .expect("play response");
    let structured = &landed["result"]["structuredContent"];
    assert_eq!(
        structured["goalMet"], true,
        "the poke must still land the goal: {structured}"
    );
    assert!(
        structured["reveal"].is_null(),
        "a landed goal lectured: {}",
        structured["reveal"]
    );
    assert!(
        !landed["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Reveal:"),
        "the landed goal lectured in text: {}",
        landed["result"]["content"][0]["text"]
    );

    // Nothing is lost: having played, the player can now ask.
    let asked = super::handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":901,"method":"tools/call",
            "params":{"name":"reveal_room","arguments":{"id":"smith-chart"}}
        }),
        &journey,
    )
    .expect("reveal response");
    assert_eq!(
        asked["result"]["isError"], false,
        "playing must open the ask: {asked}"
    );
    assert!(
        asked["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Gamma"),
        "the explanation is still there for the asking: {asked}"
    );
    let _ = std::fs::remove_file(&journey);
}

#[test]
fn an_unearned_call_is_never_claimed_on_the_players_behalf() {
    // The staged rooms turn on one distinction: whether the player
    // committed. Three rooms used to format the experiment path through
    // their CALLED sentence, so a player who never named anything read
    // CALLED EXPERIMENT, or worse CALLED EXPERIMENT AGAINST B. Inventing a
    // commitment is the same betrayal as dropping a real one.
    for (room, mut arguments) in experiment_earn_calls() {
        arguments["width"] = json!(44);
        arguments["height"] = json!(20);
        let reply = call("play_room", arguments.clone());
        let aha = &reply["result"]["structuredContent"]["engineeredAha"];
        assert_eq!(aha["beat"], "withheld", "{room} did not earn: {aha}");
        assert!(
            aha["wager"].is_null(),
            "{room} invented a wager from the experiment path: {aha}"
        );
        let status = aha["status"].as_str().unwrap_or_default();
        assert!(
            !status.contains("CALLED"),
            "{room} claims a call the player never made: {status:?}"
        );
        assert!(
            !status.contains("EXPERIMENT"),
            "{room} leaks its internal earn vocabulary: {status:?}"
        );
    }
}

#[test]
fn a_named_call_still_owns_every_staged_room() {
    // The other half of the same rule: naming a call at the experiment
    // earn must supersede it in all seven rooms, not only the two that
    // were reported.
    let named: [(&str, &str, Value); 7] = [
        ("times-tables", "place_wager", json!("nephroid")),
        ("buffon-needle", "number_wager", json!(3.0)),
        ("galton-board", "bin_wager", json!(3)),
        ("double-pendulum", "ending_wager", json!("drifted")),
        ("kepler-laws", "speed_wager", json!("slower")),
        ("parrondo", "policy_wager", json!("a")),
        ("nontransitive", "counter_wager", json!("c")),
    ];
    let earns = experiment_earn_calls();
    for (room, field, value) in named {
        let mut arguments = earns
            .iter()
            .find(|(id, _)| *id == room)
            .map(|(_, args)| args.clone())
            .expect("every named room has an experiment earn");
        arguments["width"] = json!(44);
        arguments["height"] = json!(20);
        arguments[field] = value.clone();
        let held = call("play_room", arguments.clone());
        let held_aha = &held["result"]["structuredContent"]["engineeredAha"];
        assert_eq!(
            held_aha["wager"], value,
            "{room} dropped a call sent at its experiment earn: {held_aha}"
        );
        assert_eq!(held_aha["beat"], "withheld", "{room}: {held_aha}");
        for held_back in ["earn", "truth", "punchline", "graded"] {
            assert!(
                held_aha[held_back].is_null(),
                "{room} leaked {held_back} at withheld: {held_aha}"
            );
        }

        arguments["aha_summon"] = json!(true);
        let summoned = call("play_room", arguments);
        let summoned_aha = &summoned["result"]["structuredContent"]["engineeredAha"];
        assert_eq!(summoned_aha["beat"], "consolidated", "{room}");
        assert_eq!(
            summoned_aha["wager"], value,
            "{room} lost the call at consolidation: {summoned_aha}"
        );
        let earn = summoned_aha["earn"].as_str().unwrap_or_default();
        assert!(
            earn.starts_with("wager:") || earn.starts_with("call:"),
            "{room} graded the experiment instead of the call: {earn:?}"
        );
    }
}

#[test]
fn a_number_wager_after_enough_throws_is_kept() {
    // The same drop existed in Buffon's Needle, where enough thrown needles
    // earn the withheld beat on their own.
    let throws: Vec<_> = (0..numinous_core::rooms::buffon_aha::MIN_THROWS_TO_EARN)
        .map(|throw| json!([0.2 + 0.05 * throw as f64, 0.5]))
        .collect();
    let held = call(
        "play_room",
        json!({
            "id":"buffon-needle",
            "pokes":throws,
            "number_wager":3.0,
            "width":40,
            "height":20
        }),
    );
    let held_aha = &held["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(held_aha["beat"], "withheld");
    assert_eq!(held_aha["wager"], 3.0);
    for held_back in ["earn", "truth", "punchline", "graded"] {
        assert!(
            held_aha[held_back].is_null(),
            "{held_back} leaked at withheld: {held_aha}"
        );
    }
}

#[test]
fn no_keyboard_prompt_reaches_a_keyless_mind() {
    // The App's aha chrome invites E and digit keys; this face's verbs
    // are aha_summon and named wager fields, and the docs promise every prompt
    // names a verb the caller actually has. Whole-response sweep, so a
    // prompt cannot hide in text content or structuredContent.
    let calls = [
        json!({"id": "times-tables", "width": 40, "height": 20, "place_wager": "circle"}),
        json!({"id": "times-tables", "width": 40, "height": 20,
               "place_wager": "mandelbrot", "aha_summon": true}),
        // x=0.0 lands K=2 exactly: the primed heart whose chrome asks
        // WHERE? with digit keys on the App face.
        json!({"id": "times-tables", "width": 40, "height": 20, "pokes": [[0.0, 0.5]]}),
        json!({"id": "buffon-needle", "width": 40, "height": 20, "number_wager": 3.0}),
        json!({"id": "buffon-needle", "width": 40, "height": 20,
               "number_wager": 3.2, "aha_summon": true}),
        json!({"id": "galton-board", "width": 40, "height": 20,
               "pokes": [[0.5, 0.5]], "bin_wager": 8}),
        json!({"id": "galton-board", "width": 40, "height": 20,
               "pokes": [[0.5, 0.5]], "bin_wager": 8, "aha_summon": true}),
        json!({"id": "double-pendulum", "width": 40, "height": 20,
        "gesture": [
            {"kind": "down", "x": 0.6, "y": 0.3, "t": 0.1},
            {"kind": "up", "x": 0.6, "y": 0.3, "t": 0.2}
        ]}),
        json!({"id": "double-pendulum", "width": 40, "height": 20,
               "gesture": [
                   {"kind": "down", "x": 0.6, "y": 0.3, "t": 0.1},
                   {"kind": "up", "x": 0.6, "y": 0.3, "t": 0.2}
               ], "ending_wager": "together", "aha_summon": true}),
        json!({"id": "kepler-laws", "width": 40, "height": 20,
               "pokes": [[0.8, 0.5]]}),
        json!({"id": "kepler-laws", "width": 40, "height": 20,
               "pokes": [[0.8, 0.5]], "speed_wager": "faster", "aha_summon": true}),
        json!({"id": "parrondo", "width": 40, "height": 20,
               "pokes": [[0.8, 0.5]]}),
        json!({"id": "parrondo", "width": 40, "height": 20,
               "pokes": [[0.8, 0.5]], "policy_wager": "abb", "aha_summon": true}),
    ];
    for arguments in calls {
        let reply = call("play_room", arguments.clone());
        let text = reply.to_string();
        for prompt in [
            "PRESS E",
            "E:WHY",
            "1=M 2=N 3=C",
            "1=TOGETHER 2=DRIFTED 3=LOST",
            "1=FASTER 2=SLOWER 3=SAME",
            "1=A 2=B 3=ABB",
        ] {
            assert!(
                !text.contains(prompt),
                "keyboard prompt {prompt:?} escaped for {arguments}"
            );
        }
    }
}

#[test]
fn answer_fields_are_absent_until_each_engineered_aha_is_consolidated() {
    let cases = [
        (
            json!({"id": "times-tables", "place_wager": "circle"}),
            &["punchline", "truth", "graded"][..],
        ),
        (
            json!({"id": "buffon-needle", "number_wager": 3.0}),
            &["punchline", "band", "truth", "graded"][..],
        ),
        (
            json!({"id": "galton-board", "pokes": [[0.5, 0.5]], "bin_wager": 8}),
            &["punchline", "band", "truth", "graded"][..],
        ),
        (
            json!({
                "id": "double-pendulum",
                "gesture": [
                    {"kind": "down", "x": 0.6, "y": 0.3, "t": 0.1},
                    {"kind": "up", "x": 0.6, "y": 0.3, "t": 0.2}
                ],
                "ending_wager": "together"
            }),
            &["punchline", "truth", "gap", "right", "graded"][..],
        ),
        (
            json!({"id": "kepler-laws", "pokes": [[0.8, 0.5]], "speed_wager": "same"}),
            &["apsidalSpeedRatio", "punchline", "truth", "right", "graded"][..],
        ),
        (
            json!({"id": "parrondo", "pokes": [[0.8, 0.5]], "policy_wager": "a"}),
            &["expectedEnd", "punchline", "truth", "right", "graded"][..],
        ),
        (
            json!({"id": "nontransitive", "die_choice": "a", "counter_wager": "b"}),
            &[
                "exactCycle",
                "counterWins",
                "counterLosses",
                "counterRate",
                "punchline",
                "wagerWins",
                "truth",
                "right",
                "graded",
            ][..],
        ),
    ];

    for (arguments, answer_fields) in cases {
        let reply = call("play_room", arguments.clone());
        assert_ne!(reply["result"]["isError"], true, "{arguments}: {reply}");
        let aha = reply["result"]["structuredContent"]["engineeredAha"]
            .as_object()
            .expect("engineered Aha object");
        assert_eq!(aha.get("beat"), Some(&json!("withheld")), "{arguments}");
        assert!(
            aha.get("wager").is_some_and(|wager| !wager.is_null()),
            "the player's wager remains visible: {arguments}"
        );
        assert!(
            aha.get("earn").is_some_and(Value::is_null),
            "the internal earn receipt stays closed: {arguments}"
        );
        let status = aha
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or_default();
        for leaked_grade in ["RIGHT", "WRONG", "NAILED", "CLOSE", "WILD"] {
            assert!(
                !status.contains(leaked_grade),
                "grade token {leaked_grade} leaked in {status:?} for {arguments}"
            );
        }
        if arguments["id"] == "galton-board" {
            assert!(
                !status.contains('~'),
                "theoretical mode leaked in {status:?}"
            );
        }
        for field in answer_fields {
            assert!(
                !aha.contains_key(*field),
                "answer field {field:?} leaked before consolidation for {arguments}"
            );
        }
    }
}

#[test]
fn every_answer_names_the_coin_it_is_about() {
    // This face is stateless by contract: the same inputs give the same
    // result, and different inputs are a different question. A wave on
    // another coin therefore does change the answer, and that is
    // correct; what was wrong was that nothing said which pile the
    // verdict was about, so a mind saw nailed become wild for what
    // looked like the same call. Now every reply's truth, band, and
    // sentence agree about one named coin.
    for (pokes, coin, truth) in [
        (vec![[0.5, 0.5]], 2, 8),
        (vec![[0.5, 0.5], [0.9, 0.5]], 4, 11),
    ] {
        let reply = call(
            "play_room",
            json!({"id": "galton-board", "width": 48, "height": 24,
                   "pokes": pokes, "bin_wager": 8, "aha_summon": true}),
        );
        let aha = &reply["result"]["structuredContent"]["engineeredAha"];
        assert_eq!(aha["coin"], coin, "{aha}");
        assert_eq!(aha["truth"], truth, "{aha}");
        let graded = aha["graded"].as_str().expect("graded");
        let named = format!("{:.2} coin", if coin == 2 { 0.50 } else { 0.70 });
        assert!(
            graded.contains(&named),
            "the sentence names the pile: {graded}"
        );
        assert!(
            !graded.contains("  "),
            "no space runs in player copy: {graded}"
        );
    }
}

#[test]
fn a_call_after_four_waves_is_not_silently_discarded() {
    // Four waves earn the withheld beat on their own; a caller who
    // follows the documented flow and also names a bin used to have
    // the bin thrown away with no error and no wager in the reply.
    let reply = call(
        "play_room",
        json!({"id": "galton-board", "width": 48, "height": 24,
               "pokes": [[0.5, 0.5], [0.5, 0.5], [0.5, 0.5], [0.5, 0.5]],
               "bin_wager": 3, "aha_summon": true}),
    );
    let aha = &reply["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(aha["wager"], 3, "the call must land: {aha}");
    assert!(
        aha["graded"].as_str().is_some_and(|g| g.contains("bin 3")),
        "and be answered: {aha}"
    );
}

#[test]
fn galton_bin_wager_gates_reveal_and_grades_against_the_binomial() {
    // The third flagship aha: the wager is a model-level commitment
    // (where the WHOLE pile peaks), graded against the binomial's true
    // mode for the coin on screen, never against one ball's luck. A
    // poke at x=0.5 selects the fair coin, whose peak is bin 8.
    let wagered = call(
        "play_room",
        json!({
            "id": "galton-board",
            "width": 48,
            "height": 24,
            "pokes": [[0.5, 0.5]],
            "bin_wager": 8
        }),
    );
    // The interaction shape the frozen study drives: pokes with no
    // wager. The top-level status must keep the pile readout even while
    // the prime invite rides beside it.
    let primed = call(
        "play_room",
        json!({"id": "galton-board", "width": 48, "height": 24, "t": 0.25,
               "pokes": [[0.5, 0.5]]}),
    );
    let status = primed["result"]["structuredContent"]["status"]
        .as_str()
        .expect("status")
        .to_string();
    assert!(
        status.contains("P.50"),
        "the pile readout must survive prime: {status}"
    );
    assert!(
        status.contains("PEAK?"),
        "the invite rides beside it: {status}"
    );

    let content = &wagered["result"]["structuredContent"];
    assert_eq!(content["engineeredAha"]["beat"], "withheld");
    assert_eq!(content["engineeredAha"]["kind"], "bin");
    assert_eq!(content["engineeredAha"]["allowReveal"], false);
    assert!(content["reveal"].is_null(), "the wager gates the reveal");

    let consolidated = call(
        "play_room",
        json!({
            "id": "galton-board",
            "width": 48,
            "height": 24,
            "pokes": [[0.5, 0.5]],
            "bin_wager": 8,
            "aha_summon": true
        }),
    );
    let done = &consolidated["result"]["structuredContent"];
    assert_eq!(done["engineeredAha"]["beat"], "consolidated");
    assert_eq!(done["engineeredAha"]["wager"], 8);
    assert_eq!(done["engineeredAha"]["truth"], 8);
    assert_eq!(done["engineeredAha"]["band"], "nailed");
    let graded = done["engineeredAha"]["graded"]
        .as_str()
        .expect("a committed wager is answered");
    assert!(graded.contains("bin 8"), "{graded}");
    assert!(graded.contains("Nailed"), "{graded}");
    assert!(
        !done["reveal"].is_null(),
        "consolidation unlocks the reveal"
    );

    // A wild wager on a loaded coin is graded, never punished. The poke
    // at x=0.9 selects the p=0.7 coin, whose peak is bin 11.
    let wild = call(
        "play_room",
        json!({
            "id": "galton-board",
            "width": 48,
            "height": 24,
            "pokes": [[0.9, 0.5]],
            "bin_wager": 2,
            "aha_summon": true
        }),
    );
    let aha = &wild["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(aha["band"], "wild");
    assert_eq!(aha["truth"], 11);
    let graded = aha["graded"].as_str().expect("graded");
    assert!(graded.contains("the gap is the lesson"), "{graded}");
}

#[test]
fn double_pendulum_call_meets_the_measured_ending() {
    let open = call(
        "play_room",
        json!({"id": "double-pendulum", "width": 48, "height": 24}),
    );
    let open_aha = &open["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(open_aha["kind"], "ending");
    assert_eq!(open_aha["beat"], "explore");
    assert_eq!(open_aha["drops"], 0);

    let gesture = json!([
        {"kind": "down", "x": 7.0 / 12.0, "y": 0.5, "t": 0.1},
        {"kind": "up", "x": 7.0 / 12.0, "y": 0.5, "t": 0.2}
    ]);
    let primed = call(
        "play_room",
        json!({"id": "double-pendulum", "width": 48, "height": 24,
               "gesture": gesture}),
    );
    let prime_aha = &primed["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(prime_aha["beat"], "prime");
    assert_eq!(prime_aha["drops"], 1);
    assert!(
        prime_aha["status"]
            .as_str()
            .is_some_and(|status| status.contains("END? use ending_wager")),
        "the keyless face names its own wager field: {prime_aha}"
    );
    assert_eq!(
        prime_aha["endingOptions"],
        json!(["together", "drifted", "lost"])
    );

    let done = call(
        "play_room",
        json!({
            "id": "double-pendulum",
            "width": 48,
            "height": 24,
            "gesture": gesture,
            "ending_wager": "together",
            "aha_summon": true
        }),
    );
    let content = &done["result"]["structuredContent"];
    let aha = &content["engineeredAha"];
    assert_eq!(aha["beat"], "consolidated");
    assert_eq!(aha["wager"], "together");
    assert_eq!(aha["truth"], "lost");
    assert_eq!(aha["right"], false);
    assert!(aha["gap"].as_f64().is_some_and(|gap| gap > 1.0));
    assert!(
        aha["graded"]
            .as_str()
            .is_some_and(|graded| graded.contains("deterministic")),
        "the reasonable miss receives the room's lesson: {aha}"
    );
    assert_eq!(aha["allowReveal"], true);
    assert!(!content["reveal"].is_null());
}

#[test]
fn double_pendulum_requires_release_and_allows_four_completed_redrops() {
    let held = call(
        "play_room",
        json!({
            "id": "double-pendulum",
            "gesture": [{"kind": "down", "x": 0.5, "y": 0.3, "t": 0.1}],
            "ending_wager": "lost"
        }),
    );
    assert_eq!(held["result"]["isError"], true);
    assert!(
        held["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|text| text.contains("release"))
    );

    let done = call(
        "play_room",
        json!({
            "id": "double-pendulum",
            "gesture": [
                {"kind": "down", "x": 0.2, "y": 0.3, "t": 0.1},
                {"kind": "up", "x": 0.2, "y": 0.3, "t": 0.15},
                {"kind": "down", "x": 0.4, "y": 0.4, "t": 0.3},
                {"kind": "up", "x": 0.4, "y": 0.4, "t": 0.35},
                {"kind": "down", "x": 0.6, "y": 0.5, "t": 0.5},
                {"kind": "up", "x": 0.6, "y": 0.5, "t": 0.55},
                {"kind": "down", "x": 0.8, "y": 0.6, "t": 0.7},
                {"kind": "up", "x": 0.8, "y": 0.6, "t": 0.75}
            ],
            "aha_summon": true
        }),
    );
    let aha = &done["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(aha["beat"], "consolidated");
    assert_eq!(aha["drops"], 4);
    assert_eq!(aha["earn"], "drops:4");
    assert!(aha["wager"].is_null());
    assert!(aha["graded"].is_null());
}

#[test]
fn kepler_speed_call_meets_the_exact_orbit_and_draws_equal_time_marks() {
    let open = call(
        "play_room",
        json!({"id": "kepler-laws", "width": 64, "height": 28}),
    );
    let open_aha = &open["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(open_aha["kind"], "speed");
    assert_eq!(open_aha["beat"], "explore");
    assert_eq!(open_aha["tunings"], 0);

    let primed = call(
        "play_room",
        json!({
            "id": "kepler-laws",
            "width": 64,
            "height": 28,
            "pokes": [[0.8, 0.4]]
        }),
    );
    let prime = &primed["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(prime["beat"], "prime");
    assert_eq!(prime["tunings"], 1);
    assert_eq!(prime["speedOptions"], json!(["faster", "slower", "same"]));
    assert!(
        prime["status"]
            .as_str()
            .is_some_and(|status| status.contains("use speed_wager")),
        "the keyless face names its own call field: {prime}"
    );
    let e = prime["eccentricity"].as_f64().expect("eccentricity");
    assert!((e - 0.68).abs() < 1.0e-12, "{e}");

    let done = call(
        "play_room",
        json!({
            "id": "kepler-laws",
            "width": 64,
            "height": 28,
            "pokes": [[0.8, 0.4]],
            "speed_wager": "same",
            "aha_summon": true
        }),
    );
    let content = &done["result"]["structuredContent"];
    let aha = &content["engineeredAha"];
    assert_eq!(aha["beat"], "consolidated");
    assert_eq!(aha["wager"], "same");
    assert_eq!(aha["truth"], "faster");
    assert_eq!(aha["right"], false);
    assert!(
        aha["apsidalSpeedRatio"]
            .as_f64()
            .is_some_and(|ratio| ratio > 5.0)
    );
    assert!(
        aha["graded"]
            .as_str()
            .is_some_and(|graded| graded.contains("truth is FASTER")),
        "{aha}"
    );
    assert!(content["reveal"].is_string());
    assert!(
        content["render"]
            .as_str()
            .is_some_and(|render| render.contains('O')),
        "the consolidated picture must carry the equal-time evidence"
    );
}

#[test]
fn kepler_circle_answers_same_and_four_tunings_can_earn_without_a_call() {
    let circle = call(
        "play_room",
        json!({
            "id": "kepler-laws",
            "pokes": [[0.0, 0.5]],
            "speed_wager": "same",
            "aha_summon": true
        }),
    );
    let circle_aha = &circle["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(circle_aha["truth"], "same");
    assert_eq!(circle_aha["right"], true);
    assert_eq!(circle_aha["apsidalSpeedRatio"], 1.0);

    let observed = call(
        "play_room",
        json!({
            "id": "kepler-laws",
            "pokes": [[0.2, 0.5], [0.4, 0.5], [0.6, 0.5], [0.8, 0.5]],
            "aha_summon": true
        }),
    );
    let observed_aha = &observed["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(observed_aha["beat"], "consolidated");
    assert_eq!(observed_aha["earn"], "tunings:4");
    assert!(observed_aha["wager"].is_null());
    assert!(observed_aha["graded"].is_null());
}

#[test]
fn parrondo_policy_call_meets_exact_expectations_and_draws_the_comparison() {
    let open = call(
        "play_room",
        json!({"id": "parrondo", "width": 64, "height": 28}),
    );
    let open_aha = &open["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(open_aha["kind"], "policy");
    assert_eq!(open_aha["beat"], "explore");
    assert_eq!(open_aha["selections"], 0);

    let primed = call(
        "play_room",
        json!({
            "id": "parrondo",
            "width": 64,
            "height": 28,
            "pokes": [[0.5, 0.4]]
        }),
    );
    let prime = &primed["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(prime["beat"], "prime");
    assert_eq!(prime["policyOptions"], json!(["a", "b", "abb"]));
    assert!(
        prime["status"]
            .as_str()
            .is_some_and(|status| status.contains("use policy_wager")),
        "the keyless face names its own call field: {prime}"
    );

    let done = call(
        "play_room",
        json!({
            "id": "parrondo",
            "width": 64,
            "height": 28,
            "pokes": [[0.5, 0.4]],
            "policy_wager": "a",
            "aha_summon": true
        }),
    );
    let content = &done["result"]["structuredContent"];
    let aha = &content["engineeredAha"];
    assert_eq!(aha["beat"], "consolidated");
    assert_eq!(aha["wager"], "a");
    assert_eq!(aha["truth"], "abb");
    assert_eq!(aha["right"], false);
    assert!(aha["expectedEnd"]["a"].as_f64().is_some_and(|v| v < 0.0));
    assert!(aha["expectedEnd"]["b"].as_f64().is_some_and(|v| v < 0.0));
    assert!(aha["expectedEnd"]["abb"].as_f64().is_some_and(|v| v > 7.0));
    assert!(
        aha["graded"]
            .as_str()
            .is_some_and(|graded| graded.contains("winner is ABB")),
        "{aha}"
    );
    let render = content["render"].as_str().expect("render");
    assert!(render.contains('A') && render.contains('B') && render.contains('O'));
    assert!(content["reveal"].is_string());
}

#[test]
fn kepler_compatibility_alias_accepts_wagers_and_returns_one_canonical_identity() {
    let reply = call(
        "play_room",
        json!({
            "id": "kepler-areas",
            "pokes": [[0.8, 0.5]],
            "speed_wager": "faster",
            "aha_summon": true
        }),
    );

    assert_ne!(reply["result"]["isError"], true, "{reply}");
    let content = &reply["result"]["structuredContent"];
    assert_eq!(content["room"], "kepler-laws");
    assert_eq!(content["engineeredAha"]["beat"], "consolidated");
    assert_eq!(content["engineeredAha"]["wager"], "faster");
}

#[test]
fn parrondo_requires_a_selection_and_allows_four_observations() {
    let refused = call(
        "play_room",
        json!({"id": "parrondo", "policy_wager": "abb"}),
    );
    assert_eq!(refused["result"]["isError"], true);
    assert!(
        refused["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|text| text.contains("tried policy"))
    );

    let observed = call(
        "play_room",
        json!({
            "id": "parrondo",
            "pokes": [[0.1, 0.5], [0.5, 0.5], [0.9, 0.5], [0.7, 0.5]],
            "aha_summon": true
        }),
    );
    let aha = &observed["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(aha["beat"], "consolidated");
    assert_eq!(aha["earn"], "selections:4");
    assert!(aha["wager"].is_null());
    assert!(aha["graded"].is_null());
}

#[test]
fn nontransitive_counter_call_meets_all_36_outcomes_and_draws_them() {
    let open = call(
        "play_room",
        json!({"id": "nontransitive", "width": 64, "height": 28}),
    );
    let open_aha = &open["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(open_aha["kind"], "counter");
    assert_eq!(open_aha["beat"], "explore");
    assert_eq!(open_aha["choices"], 0);

    let primed = call(
        "play_room",
        json!({
            "id": "nontransitive",
            "width": 64,
            "height": 28,
            "die_choice": "a"
        }),
    );
    let prime = &primed["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(prime["beat"], "prime");
    assert_eq!(prime["chosen"], "a");
    assert_eq!(prime["counterOptions"], json!(["a", "b", "c"]));
    assert!(
        prime["status"]
            .as_str()
            .is_some_and(|status| status.contains("counter_wager")),
        "the keyless face names its own call field: {prime}"
    );

    let done = call(
        "play_room",
        json!({
            "id": "nontransitive",
            "width": 64,
            "height": 28,
            "die_choice": "a",
            "counter_wager": "b",
            "aha_summon": true
        }),
    );
    let content = &done["result"]["structuredContent"];
    let aha = &content["engineeredAha"];
    assert_eq!(aha["beat"], "consolidated");
    assert_eq!(aha["chosen"], "a");
    assert_eq!(aha["wager"], "b");
    assert_eq!(aha["truth"], "c");
    assert_eq!(aha["right"], false);
    assert_eq!(aha["counterWins"], 20);
    assert_eq!(aha["exactCycle"]["aOverB"], 24);
    assert_eq!(aha["exactCycle"]["bOverC"], 24);
    assert_eq!(aha["exactCycle"]["cOverA"], 20);
    assert_eq!(aha["faces"]["a"], json!([4, 4, 4, 4, 0, 0]));
    assert!(
        aha["graded"]
            .as_str()
            .is_some_and(|graded| graded.contains("counter is C")),
        "{aha}"
    );
    let render = content["render"].as_str().expect("render");
    assert!(render.contains("C vs A"));
    assert!(render.contains("20 W / 16 L"));
    assert!(content["reveal"].is_string());
}

#[test]
fn nontransitive_accepts_a_hand_choice_and_four_choice_observation() {
    let hand = call(
        "play_room",
        json!({
            "id": "nontransitive",
            "pokes": [[0.82, 0.78]],
            "counter_wager": "b",
            "aha_summon": true
        }),
    );
    let hand_aha = &hand["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(hand_aha["chosen"], "c");
    assert_eq!(hand_aha["truth"], "b");
    assert_eq!(hand_aha["right"], true);
    assert_eq!(hand_aha["counterWins"], 24);

    let observed = call(
        "play_room",
        json!({
            "id": "nontransitive",
            "pokes": [[0.5, 0.18], [0.18, 0.78], [0.82, 0.78], [0.5, 0.18]],
            "aha_summon": true
        }),
    );
    let observed_aha = &observed["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(observed_aha["beat"], "consolidated");
    assert_eq!(observed_aha["earn"], "choices:4");
    assert_eq!(observed_aha["chosen"], "a");
    assert!(observed_aha["wager"].is_null());
    assert!(observed_aha["graded"].is_null());
}

#[test]
fn times_tables_place_wager_gates_reveal_until_aha_summon() {
    let wagered = call(
        "play_room",
        json!({
            "id": "times-tables",
            "width": 40,
            "height": 20,
            "place_wager": "circle"
        }),
    );
    let content = &wagered["result"]["structuredContent"];
    assert_eq!(content["engineeredAha"]["beat"], "withheld");
    assert!(content["engineeredAha"]["earn"].is_null());
    assert_eq!(content["engineeredAha"]["allowReveal"], false);
    assert!(content["reveal"].is_null());
    assert!(
        content["status"]
            .as_str()
            .is_some_and(|s| s.contains("SUMMON: aha_summon:true")),
        "the withheld beat must invite this face's own verb: {:?}",
        content["status"]
    );

    let consolidated = call(
        "play_room",
        json!({
            "id": "times-tables",
            "width": 40,
            "height": 20,
            "place_wager": "mandelbrot",
            "aha_summon": true
        }),
    );
    let done = &consolidated["result"]["structuredContent"];
    assert_eq!(done["engineeredAha"]["beat"], "consolidated");
    assert_eq!(done["engineeredAha"]["allowReveal"], true);
    assert!(
        done["reveal"]
            .as_str()
            .is_some_and(|reveal| reveal.contains("Mandelbrot"))
    );
    assert_eq!(done["engineeredAha"]["earn"], "wager:mandelbrot");
}

#[test]
fn the_wager_is_graded_against_the_truth_not_discarded() {
    // The keystone of the engineered aha is meeting your own commitment
    // against the answer. A right wager and a wrong wager must come back
    // as different graded truths, or the wager was theater.
    let grade = |place: &str| {
        let done = call(
            "play_room",
            json!({
                "id": "times-tables",
                "width": 40,
                "height": 20,
                "place_wager": place,
                "aha_summon": true
            }),
        );
        let aha = done["result"]["structuredContent"]["engineeredAha"].clone();
        assert_eq!(aha["truth"], "mandelbrot");
        assert_eq!(aha["wager"], place);
        aha["graded"]
            .as_str()
            .expect("a graded sentence")
            .to_string()
    };
    let nailed = grade("mandelbrot");
    let missed = grade("circle");
    assert!(nailed.contains("Nailed"), "{nailed}");
    assert!(missed.contains("CIRCLE"), "{missed}");
    assert!(
        missed.contains("fertile"),
        "a miss is met, not punished: {missed}"
    );
    assert_ne!(nailed, missed);

    // Buffon grades in the same typed shape, band and all.
    let buffon = call(
        "play_room",
        json!({
            "id": "buffon-needle",
            "width": 40,
            "height": 20,
            "number_wager": 3.0,
            "aha_summon": true
        }),
    );
    let aha = &buffon["result"]["structuredContent"]["engineeredAha"];
    assert_eq!(aha["wager"], 3.0);
    assert_eq!(aha["band"], "close");
    assert!(
        aha["graded"]
            .as_str()
            .is_some_and(|graded| graded.contains("3.00") && graded.contains("pi")),
        "{aha}"
    );
}

#[test]
fn buffon_number_wager_walks_the_engineered_aha() {
    let open = call(
        "play_room",
        json!({"id": "buffon-needle", "width": 40, "height": 20}),
    );
    assert_eq!(
        open["result"]["structuredContent"]["engineeredAha"]["kind"],
        "number"
    );
    assert_eq!(
        open["result"]["structuredContent"]["engineeredAha"]["beat"],
        "explore"
    );

    let wagered = call(
        "play_room",
        json!({
            "id": "buffon-needle",
            "width": 40,
            "height": 20,
            "number_wager": 3.0
        }),
    );
    let content = &wagered["result"]["structuredContent"];
    assert_eq!(content["engineeredAha"]["beat"], "withheld");
    assert!(content["reveal"].is_null());
    assert!(content["engineeredAha"]["earn"].is_null());

    let done = call(
        "play_room",
        json!({
            "id": "buffon-needle",
            "width": 40,
            "height": 20,
            "number_wager": std::f64::consts::PI,
            "aha_summon": true
        }),
    );
    let done_content = &done["result"]["structuredContent"];
    assert_eq!(done_content["engineeredAha"]["beat"], "consolidated");
    assert_eq!(done_content["engineeredAha"]["allowReveal"], true);
    assert!(
        done_content["reveal"]
            .as_str()
            .is_some_and(|r| r.to_ascii_lowercase().contains("pi") || r.contains("circle"))
    );
}

#[test]
fn flagship_aha_args_reject_wrong_rooms_and_hostile_values() {
    let wrong = call(
        "play_room",
        json!({"id": "lorenz", "place_wager": "mandelbrot"}),
    );
    assert_eq!(wrong["result"]["isError"], true);
    let buffon_place = call(
        "play_room",
        json!({"id": "buffon-needle", "place_wager": "circle"}),
    );
    assert_eq!(buffon_place["result"]["isError"], true);
    let over = call(
        "play_room",
        json!({"id": "buffon-needle", "number_wager": 9.0}),
    );
    assert_eq!(over["result"]["isError"], true);
    let summon_alone = call(
        "play_room",
        json!({"id": "times-tables", "aha_summon": true}),
    );
    assert_eq!(summon_alone["result"]["isError"], true);
    let pendulum_wrong_room = call("play_room", json!({"id": "lorenz", "ending_wager": "lost"}));
    assert_eq!(pendulum_wrong_room["result"]["isError"], true);
    let pendulum_bad_ending = call(
        "play_room",
        json!({"id": "double-pendulum", "ending_wager": "elsewhere"}),
    );
    assert_eq!(pendulum_bad_ending["result"]["isError"], true);
    let kepler_without_orbit = call(
        "play_room",
        json!({"id": "kepler-laws", "speed_wager": "faster"}),
    );
    assert_eq!(kepler_without_orbit["result"]["isError"], true);
    let kepler_wrong_room = call(
        "play_room",
        json!({"id": "lorenz", "speed_wager": "faster"}),
    );
    assert_eq!(kepler_wrong_room["result"]["isError"], true);
    let kepler_bad_relation = call(
        "play_room",
        json!({
            "id": "kepler-laws",
            "pokes": [[0.7, 0.5]],
            "speed_wager": "sideways"
        }),
    );
    assert_eq!(kepler_bad_relation["result"]["isError"], true);
    let parrondo_wrong_room = call("play_room", json!({"id": "lorenz", "policy_wager": "abb"}));
    assert_eq!(parrondo_wrong_room["result"]["isError"], true);
    let parrondo_bad_policy = call(
        "play_room",
        json!({
            "id": "parrondo",
            "pokes": [[0.7, 0.5]],
            "policy_wager": "abab"
        }),
    );
    assert_eq!(parrondo_bad_policy["result"]["isError"], true);
    let parrondo_wrong_type = call("play_room", json!({"id": "parrondo", "policy_wager": 3}));
    assert_eq!(parrondo_wrong_type["result"]["isError"], true);
    let dice_without_choice = call(
        "play_room",
        json!({"id": "nontransitive", "counter_wager": "c"}),
    );
    assert_eq!(dice_without_choice["result"]["isError"], true);
    let dice_wrong_room = call("play_room", json!({"id": "lorenz", "die_choice": "a"}));
    assert_eq!(dice_wrong_room["result"]["isError"], true);
    let dice_bad_counter = call(
        "play_room",
        json!({
            "id": "nontransitive",
            "die_choice": "a",
            "counter_wager": "d"
        }),
    );
    assert_eq!(dice_bad_counter["result"]["isError"], true);
    let dice_wrong_type = call("play_room", json!({"id": "nontransitive", "die_choice": 1}));
    assert_eq!(dice_wrong_type["result"]["isError"], true);
    let dice_two_choices = call(
        "play_room",
        json!({
            "id": "nontransitive",
            "die_choice": "a",
            "pokes": [[0.5, 0.18]]
        }),
    );
    assert_eq!(dice_two_choices["result"]["isError"], true);
    let multiple_wagers = call(
        "play_room",
        json!({
            "id": "parrondo",
            "pokes": [[0.7, 0.5]],
            "policy_wager": "abb",
            "speed_wager": "faster"
        }),
    );
    assert_eq!(multiple_wagers["result"]["isError"], true);
}

#[test]
fn the_reasoning_survives_in_structured_content() {
    // A structured-content client drops the text block, so every graded
    // game's teaching payload must also live in structuredContent. This
    // pins the fix for the July 2026 playtest's core finding.
    let sc = |resp: &serde_json::Value| resp["result"]["structuredContent"].clone();

    // Nim: beating the Order must deliver the secret in the JSON. Seed 3's
    // opening is winnable (the existing victory test relies on it too).
    let win = handle_request(&json!({
        "jsonrpc":"2.0","id":60,"method":"tools/call",
        "params":{"name":"nim","arguments":{"seed":3,"moves":winning_nim_moves(3)}}
    }))
    .expect("tools/call must respond");
    assert_eq!(sc(&win)["won"], true);
    assert!(
        sc(&win)["secret"].as_str().unwrap_or_default().len() > 8,
        "the promised secret rides in structuredContent"
    );

    // Quiz: a graded guess carries the "why" in the JSON, right or wrong.
    let quiz = handle_request(&json!({
        "jsonrpc":"2.0","id":61,"method":"tools/call",
        "params":{"name":"quiz","arguments":{"seed":7,"round":0,"guess":"A"}}
    }))
    .expect("tools/call must respond");
    assert!(
        sc(&quiz)["why"].as_str().unwrap_or_default().len() > 8,
        "the quiz explanation rides in structuredContent"
    );

    // Seti: the pose carries the channel traces a mind must read.
    let sky = handle_request(&json!({
        "jsonrpc":"2.0","id":62,"method":"tools/call",
        "params":{"name":"seti","arguments":{"seed":7,"channels":4}}
    }))
    .expect("tools/call must respond");
    let sky_sc = sc(&sky);
    let channels = sky_sc["channels"].as_array().expect("channel rows");
    assert_eq!(channels.len(), 4);
    assert!(
        channels[0]["trace"].as_str().is_some(),
        "each channel's trace is in structuredContent"
    );

    // Crack: a guess carries its locked/loose signal in the JSON.
    let bomb = handle_request(&json!({
        "jsonrpc":"2.0","id":63,"method":"tools/call",
        "params":{"name":"crack","arguments":{"seed":7,"digits":4,"guesses":["1234"]}}
    }))
    .expect("tools/call must respond");
    let bomb_sc = sc(&bomb);
    let rows = bomb_sc["feedback"].as_array().expect("feedback rows");
    assert_eq!(rows.len(), 1);
    assert!(rows[0]["locked"].is_number() && rows[0]["loose"].is_number());

    // Aliens: the grade carries the sequence's explanation.
    let aliens = handle_request(&json!({
        "jsonrpc":"2.0","id":64,"method":"tools/call",
        "params":{"name":"aliens","arguments":{"seed":7,"guess":"1"}}
    }))
    .expect("tools/call must respond");
    assert!(
        sc(&aliens)["why"].as_str().unwrap_or_default().len() > 4,
        "the aliens explanation rides in structuredContent"
    );

    // Fifteen: the pose carries the scramble boards to read.
    let fifteen = handle_request(&json!({
        "jsonrpc":"2.0","id":65,"method":"tools/call",
        "params":{"name":"fifteen","arguments":{"seed":7,"rounds":3}}
    }))
    .expect("tools/call must respond");
    let fifteen_sc = sc(&fifteen);
    assert_eq!(
        fifteen_sc["scrambles"].as_array().map(Vec::len),
        Some(3),
        "the scramble boards ride in structuredContent"
    );

    // Gauntlet: the pose carries the whole four-stage puzzle.
    let gauntlet = handle_request(&json!({
        "jsonrpc":"2.0","id":66,"method":"tools/call",
        "params":{"name":"gauntlet","arguments":{"seed":7}}
    }))
    .expect("tools/call must respond");
    let gauntlet_sc = sc(&gauntlet);
    assert!(
        gauntlet_sc["munch"]["board"].as_str().is_some()
            && gauntlet_sc["shape"]["art"].as_str().is_some()
            && gauntlet_sc["sky"].as_array().is_some_and(|s| !s.is_empty())
            && gauntlet_sc["bomb"]["clue"].as_str().is_some(),
        "every gauntlet stage rides in structuredContent"
    );
}

/// A move list that beats the Order at nim for the given seed, found by
/// replaying optimal xor-reducing play, so the win test cannot go stale if
/// the seeded heaps change.
fn winning_nim_moves(seed: u64) -> Vec<serde_json::Value> {
    let mut heaps = numinous_core::nim_new(seed);
    let mut moves = Vec::new();
    loop {
        let nim_sum = heaps.iter().fold(0u32, |acc, &h| acc ^ h);
        // The winning move exists whenever the position is not already lost
        // (nonzero xor), which a seeded start guarantees.
        let Some((heap, take)) = heaps.iter().enumerate().find_map(|(i, &h)| {
            let target = h ^ nim_sum;
            (target < h).then(|| (i, h - target))
        }) else {
            // A balanced position (nim_sum 0) has no winning move; from a
            // winnable opening we never reach one at our turn, so just stop.
            return moves;
        };
        moves.push(json!([heap + 1, take]));
        numinous_core::nim_apply(&mut heaps, heap, take);
        if numinous_core::nim_finished(&heaps) {
            return moves;
        }
        let (oh, ot) = numinous_core::nim_order(&heaps);
        numinous_core::nim_apply(&mut heaps, oh, ot);
        if numinous_core::nim_finished(&heaps) {
            // The Order took the last stone; unreachable under optimal play,
            // but return what we have rather than loop forever.
            return moves;
        }
    }
}

#[test]
fn play_room_actions_always_name_the_verb() {
    // Every catalog room answers the hand now; the action an agent sees
    // is the room's own verb, never the generic fallback.
    for room in numinous_core::all_rooms() {
        let id = room.meta().id;
        let resp = handle_request(&json!({
            "jsonrpc":"2.0","id":31,"method":"tools/call",
            "params":{"name":"play_room","arguments":{"id":id,"width":40,"height":20}}
        }))
        .expect("tools/call must respond");
        assert_eq!(
            resp["result"]["structuredContent"]["action"],
            room.verb().expect("all catalog rooms have verbs"),
            "{id} leads with its verb"
        );
    }
}

#[test]
fn play_room_accepts_stateless_hand_points() {
    let resting = handle_request(&json!({
        "jsonrpc":"2.0","id":32,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"double-pendulum","width":50,"height":30,"t":0.25}}
    }))
    .expect("tools/call must respond");
    let poked = handle_request(&json!({
        "jsonrpc":"2.0","id":33,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"double-pendulum","width":50,"height":30,"t":0.25,"pokes":[[0.2,0.8]]}}
    }))
    .expect("tools/call must respond");
    // Compare only the frame bodies: the poked header always differs now
    // (it carries the Touch line), so a whole-text comparison would pass
    // even for a room that ignored its hand points.
    let frame_of = |resp: &serde_json::Value| -> String {
        let text = resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        text.split_once("\n\n")
            .map(|(_, frame)| frame)
            .unwrap_or_default()
            .to_string()
    };
    assert_ne!(
        frame_of(&resting),
        frame_of(&poked),
        "a supplied hand point should steer the frame"
    );
    assert_eq!(poked["result"]["structuredContent"]["pokes"][0][0], 0.2);
    assert_eq!(poked["result"]["structuredContent"]["pokes"][0][1], 0.8);
    assert_eq!(poked["result"]["isError"], false);
    assert_eq!(
        resting["result"]["structuredContent"]["delta"],
        serde_json::Value::Null,
        "an unpoked render carries no delta"
    );
}

#[test]
fn play_room_reports_interaction_aware_status() {
    let poked = handle_request(&json!({
        "jsonrpc":"2.0","id":34,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"cult-of-pi","width":50,"height":24,"t":0.0,"pokes":[[0.5,0.5]]}}
    }))
    .expect("tools/call must respond");
    let status = poked["result"]["structuredContent"]["status"]
        .as_str()
        .unwrap_or_default();
    assert!(
        status.starts_with("1 HELD FIX0 D") && status.contains(" CH01"),
        "placement-graded hold status, got {status}"
    );
    let text = poked["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains(&format!("Status: {status}")), "got: {text}");
    assert!(
        poked["result"]["structuredContent"]["delta"]["cells_changed"]
            .as_u64()
            .is_some_and(|changed| changed > 0),
        "a phase-zero hold must visibly change the character frame"
    );
}

#[test]
fn play_room_records_a_strange_loop_wager_and_one_period_returns() {
    let path = std::env::temp_dir().join("numinous_mcp_strange_loop_wager.txt");
    let _ = std::fs::remove_file(&path);
    let pokes = [[0.75, 0.95]];
    super::record_progress(
        &json!({
            "jsonrpc":"2.0","id":80,"method":"tools/call",
            "params":{"name":"listen_room","arguments":{"id":"strange-loop","t":0.4,"pokes":pokes}}
        }),
        &Value::Null,
        &path,
    );
    let listened = super::load_journey(&path);
    assert!(listened.visited.contains("strange-loop"));
    assert!(listened.wagers.is_empty());
    super::record_progress(
        &json!({
            "jsonrpc":"2.0","id":81,"method":"tools/call",
            "params":{"name":"play_room","arguments":{"id":"strange-loop","t":0.4,"pokes":pokes}}
        }),
        &Value::Null,
        &path,
    );
    let played = super::load_journey(&path);
    assert!(
        played.wagers.contains("strange-loop:2:right"),
        "{:?}",
        played.wagers
    );
    let _ = std::fs::remove_file(&path);

    let opening = call(
        "play_room",
        json!({"id":"strange-loop","width":48,"height":32,"t":0.0}),
    );
    let journey = numinous_core::Journey::default();
    let period = super::room_tools::play_room_tool_for_journey(
        &json!({"id":"strange-loop","width":48,"height":32,"t":1.0}),
        &journey,
    );
    assert_eq!(period["isError"], false, "{period}");
    assert_eq!(
        opening["result"]["structuredContent"]["render"], period["structuredContent"]["render"],
        "one bent period returns the same frame"
    );
    let status = period["structuredContent"]["status"]
        .as_str()
        .unwrap_or_default();
    let room = numinous_core::room_by_id("strange-loop").expect("room");
    assert_eq!(status, room.status(1.0).expect("status"));
    assert!(status.contains("turn=157.6"), "{status}");
    assert!(status.contains("zoom=22.58"), "{status}");
    let opening_status = opening["result"]["structuredContent"]["status"]
        .as_str()
        .unwrap_or_default();
    assert_eq!(opening_status, room.status(0.0).expect("opening status"));
}

#[test]
fn compact_life_poke_matches_a_phase_stamped_click() {
    let common = json!({
        "id":"game-of-life","width":64,"height":48,"t":0.47
    });
    let mut poke_args = common.clone();
    poke_args["pokes"] = json!([[0.23, 0.71]]);
    let poked = handle_request(&json!({
        "jsonrpc":"2.0","id":35,"method":"tools/call",
        "params":{"name":"play_room","arguments":poke_args}
    }))
    .expect("poke response");

    let mut gesture_args = common;
    gesture_args["gesture"] = json!([
        {"kind":"down","x":0.23,"y":0.71,"t":0.47}
    ]);
    let gestured = handle_request(&json!({
        "jsonrpc":"2.0","id":36,"method":"tools/call",
        "params":{"name":"play_room","arguments":gesture_args}
    }))
    .expect("gesture response");
    assert_eq!(
        poked["result"]["structuredContent"]["render"],
        gestured["result"]["structuredContent"]["render"]
    );
    assert_eq!(
        poked["result"]["structuredContent"]["status"],
        gestured["result"]["structuredContent"]["status"]
    );
}

#[test]
fn life_replay_is_causal_deterministic_and_sessionless() {
    let interacted_args = json!({
        "id":"game-of-life",
        "variation":7,
        "width":64,
        "height":48,
        "t":0.5,
        "gesture":[{"kind":"down","x":0.23,"y":0.71,"t":0.1}]
    });
    let untouched_args = json!({
        "id":"game-of-life","variation":7,"width":64,"height":48,"t":0.5
    });
    let call = |id, arguments| {
        handle_request(&json!({
            "jsonrpc":"2.0","id":id,"method":"tools/call",
            "params":{"name":"play_room","arguments":arguments}
        }))
        .expect("Life play_room response")
    };

    let first = call(37, interacted_args.clone());
    let untouched = call(38, untouched_args.clone());
    let repeated = call(39, interacted_args.clone());
    let untouched_repeated = call(40, untouched_args);
    let first_content = &first["result"]["structuredContent"];
    let repeated_content = &repeated["result"]["structuredContent"];

    assert_eq!(first_content["render"], repeated_content["render"]);
    assert_eq!(first_content["status"], repeated_content["status"]);
    assert_eq!(
        untouched["result"]["structuredContent"]["render"],
        untouched_repeated["result"]["structuredContent"]["render"],
        "an interacted call cannot create hidden MCP Life state"
    );
    assert_ne!(
        first_content["render"],
        untouched["result"]["structuredContent"]["render"]
    );
    assert_eq!(first_content["variation"], 7);
    assert_eq!(first_content["gesture"], interacted_args["gesture"]);
    assert!(first_content["delta"].is_object());
    let status = first_content["status"].as_str().expect("Life status");
    assert!(status.starts_with("BORN "), "got: {status}");
    assert!(status.contains("GEN 70"), "got: {status}");
    assert!(status.contains("GLIDER 1"), "got: {status}");

    let mut session = numinous_core::rooms::game_of_life::LifeSession::new(7);
    for _ in 0..14 {
        session.advance();
    }
    assert!(session.launch((0.23, 0.71)));
    for _ in 14..70 {
        session.advance();
    }
    let mut canvas = numinous_core::Canvas::new(64, 48);
    session.render(&mut canvas);
    assert_eq!(first_content["render"], canvas.to_text());
    assert_eq!(first_content["status"], session.status());
}

#[test]
fn play_room_pokes_report_a_structured_delta() {
    let poked = handle_request(&json!({
        "jsonrpc":"2.0","id":36,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"double-pendulum","width":50,"height":30,"t":0.25,"pokes":[[0.2,0.8]]}}
    }))
    .expect("tools/call must respond");
    let delta = &poked["result"]["structuredContent"]["delta"];
    let changed = delta["cells_changed"].as_u64().expect("cells_changed");
    assert!(changed > 0, "the hand must measurably change the frame");
    assert_eq!(
        changed,
        delta["ink_added"].as_u64().unwrap_or_default()
            + delta["ink_removed"].as_u64().unwrap_or_default()
            + delta["ink_reshaped"].as_u64().unwrap_or_default(),
        "the change classification must sum to the change count"
    );
    assert_eq!(delta["total_cells"], 50 * 30);
    let region = delta["changed_region"]
        .as_array()
        .expect("a nonzero delta has a bounding region");
    assert_eq!(region.len(), 4);
    let text = poked["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains(&format!("Touch: {changed} of {} cells answered", 50 * 30)),
        "the text face speaks the same numbers: {text}"
    );
}

#[test]
fn play_room_temporal_evidence_replays_both_exact_observations() {
    let origin_arguments = json!({
        "id":"times-tables","width":72,"height":32,"variation":7,"t":0.20
    });
    let destination_arguments = json!({
        "id":"times-tables","width":72,"height":32,"variation":7,"t":0.35
    });
    let paired_arguments = json!({
        "id":"times-tables","width":72,"height":32,"variation":7,
        "from_t":0.20,"t":0.35
    });
    let origin = call("play_room", origin_arguments);
    let destination = call("play_room", destination_arguments);
    let paired = call("play_room", paired_arguments.clone());
    let repeated = call("play_room", paired_arguments.clone());
    let temporal = &paired["result"]["structuredContent"]["temporal"];

    assert_eq!(paired, repeated, "the paired observation is deterministic");
    assert_eq!(temporal["schema"], "numinous.temporal-evidence");
    assert_eq!(temporal["schemaVersion"], 1);
    assert_eq!(temporal["fromT"], 0.20);
    assert_eq!(temporal["toT"], 0.35);
    assert_eq!(
        temporal["fromRender"],
        origin["result"]["structuredContent"]["render"]
    );
    assert_eq!(
        temporal["fromStatus"],
        origin["result"]["structuredContent"]["status"]
    );
    assert_eq!(
        paired["result"]["structuredContent"]["render"],
        destination["result"]["structuredContent"]["render"]
    );
    assert_eq!(
        paired["result"]["structuredContent"]["status"],
        destination["result"]["structuredContent"]["status"]
    );
    let mut destination_projection = paired["result"]["structuredContent"].clone();
    destination_projection
        .as_object_mut()
        .expect("structured object")
        .remove("temporal");
    assert_eq!(
        destination_projection, destination["result"]["structuredContent"],
        "every existing top-level field remains the exact destination result"
    );

    let delta = &temporal["delta"];
    let changed = delta["cells_changed"].as_u64().expect("changed cells");
    assert!(
        changed > 0,
        "Times Tables visibly changes across these phases"
    );
    assert_eq!(
        changed,
        delta["ink_added"].as_u64().unwrap_or_default()
            + delta["ink_removed"].as_u64().unwrap_or_default()
            + delta["ink_reshaped"].as_u64().unwrap_or_default()
    );
    assert_eq!(delta["total_cells"], 72 * 32);
    assert!(delta["changed_region"].is_array());
    let text = paired["result"]["content"][0]["text"]
        .as_str()
        .expect("full temporal text");
    assert!(text.contains("from t=0.200"), "{text}");
    assert!(text.contains("at t=0.350"), "{text}");
    assert!(
        text.contains(&format!(
            "Temporal: {changed} of {} cells changed from t=0.200 to t=0.350",
            72 * 32
        )),
        "{text}"
    );

    let public = numinous_broadcast::PublicToolEvent::new(
        PublicTool::PlayRoom,
        &paired_arguments,
        &paired["result"],
    )
    .expect("public temporal event");
    let public_bytes = serde_json::to_vec(&public).expect("serialize public event");
    assert!(
        public_bytes.len() < numinous_broadcast::MAX_EVENT_BYTES - 1_024,
        "temporal public event has no envelope margin: {} bytes",
        public_bytes.len()
    );
}

#[test]
fn every_maximum_temporal_room_event_enters_the_real_bounded_consent_queue() {
    let gesture: Vec<Value> = (0..numinous_core::MAX_ROOM_INPUTS)
        .map(|index| {
            let fraction = index as f64 / numinous_core::MAX_ROOM_INPUTS as f64;
            json!({
                "kind":"move",
                "x":0.1234567890123456 + fraction * 0.5,
                "y":0.9876543210987654 - fraction * 0.5,
                "t":0.1111111111111111 + fraction * 0.5
            })
        })
        .collect();
    let machine = numinous_broadcast::ConsentMachine::new(
        numinous_broadcast::SessionId::generate().expect("session id"),
        numinous_broadcast::numinous_compatibility().expect("compatibility"),
    );
    machine.begin_awaiting().expect("awaiting");
    machine.allow().expect("live consent");

    for metadata in numinous_core::ROOM_CATALOG {
        let arguments = json!({
            "id":metadata.id,
            "width":72,
            "height":32,
            "variation":u64::MAX,
            "from_t":0.1234567890123456,
            "t":0.8765432109876543,
            "gesture":gesture,
        });
        let result =
            super::play_room_tool_for_journey(&arguments, &numinous_core::Journey::default());
        assert_eq!(result["isError"], false, "{} refused", metadata.id);
        let event =
            numinous_broadcast::PublicToolEvent::new(PublicTool::PlayRoom, &arguments, &result)
                .expect("public event");
        let ticket = machine.capture().expect("live ticket");
        let outcome = machine
            .prepare_and_commit(ticket, &event)
            .expect("bounded projection");
        assert!(
            matches!(outcome, numinous_broadcast::CommitOutcome::Queued { .. }),
            "{} temporal result exceeded the complete public envelope bound: {outcome:?}",
            metadata.id
        );
    }
}

#[test]
fn temporal_decreasing_pair_preserves_supplied_direction() {
    let common = json!({
        "id":"times-tables", "width":40, "height":20, "variation":11
    });
    let mut decreasing_arguments = common.clone();
    decreasing_arguments["from_t"] = json!(0.95);
    decreasing_arguments["t"] = json!(0.05);
    let mut reverse_arguments = common.clone();
    reverse_arguments["from_t"] = json!(0.05);
    reverse_arguments["t"] = json!(0.95);
    let mut origin_arguments = common.clone();
    origin_arguments["t"] = json!(0.95);
    let mut destination_arguments = common;
    destination_arguments["t"] = json!(0.05);

    let decreasing = call("play_room", decreasing_arguments);
    let reverse = call("play_room", reverse_arguments);
    let origin = call("play_room", origin_arguments);
    let destination = call("play_room", destination_arguments);
    let temporal = &decreasing["result"]["structuredContent"]["temporal"];
    let reverse_temporal = &reverse["result"]["structuredContent"]["temporal"];

    assert_eq!(temporal["fromT"], 0.95);
    assert_eq!(temporal["toT"], 0.05);
    assert_eq!(
        temporal["fromRender"],
        origin["result"]["structuredContent"]["render"]
    );
    assert_eq!(
        decreasing["result"]["structuredContent"]["render"],
        destination["result"]["structuredContent"]["render"]
    );
    assert_eq!(
        temporal["delta"]["ink_added"],
        reverse_temporal["delta"]["ink_removed"]
    );
    assert_eq!(
        temporal["delta"]["ink_removed"],
        reverse_temporal["delta"]["ink_added"]
    );
    assert_eq!(
        temporal["delta"]["ink_reshaped"],
        reverse_temporal["delta"]["ink_reshaped"]
    );
    assert_eq!(
        temporal["delta"]["changed_region"],
        reverse_temporal["delta"]["changed_region"]
    );
}

#[test]
fn temporal_evidence_keeps_equal_phases_and_touch_delta_distinct() {
    let arguments = json!({
        "id":"double-pendulum","width":48,"height":24,
        "from_t":0.25,"t":0.25,"pokes":[[0.2,0.8]]
    });
    let full = call("play_room", arguments.clone());
    let structured = &full["result"]["structuredContent"];
    assert!(
        structured["delta"].is_object(),
        "touch delta remains present"
    );
    assert_eq!(structured["temporal"]["delta"]["cells_changed"], 0);
    assert!(structured["temporal"]["delta"]["changed_region"].is_null());

    let compact = call(
        "play_room",
        with_response_mode(arguments.clone(), "compact"),
    );
    assert_eq!(
        structured, &compact["result"]["structuredContent"],
        "compact mode changes prose only"
    );
    let compact_text = compact["result"]["content"][0]["text"]
        .as_str()
        .expect("compact text");
    assert!(compact_text.contains("Touch changed"), "{compact_text}");
    assert!(
        compact_text.contains("Temporal from t=0.250"),
        "{compact_text}"
    );
    assert!(
        !compact_text.contains("\n\n"),
        "compact text carries no ASCII frame"
    );

    let single = call(
        "play_room",
        json!({"id":"double-pendulum","width":48,"height":24,"t":0.25,"pokes":[[0.2,0.8]]}),
    );
    assert!(
        single["result"]["structuredContent"]
            .get("temporal")
            .is_none(),
        "legacy calls omit the additive field instead of returning null"
    );
}

#[test]
fn omitted_receipt_leaves_structured_content_without_an_encounter() {
    let omitted = call("play_room", json!({"id":"times-tables"}));
    let explicit_false = call("play_room", json!({"id":"times-tables","receipt":false}));
    assert!(
        omitted["result"]["structuredContent"]
            .get("encounter")
            .is_none()
    );
    assert_eq!(
        omitted["result"]["structuredContent"],
        explicit_false["result"]["structuredContent"]
    );
}

#[test]
fn play_room_receipt_is_digest_stable_and_binds_the_play() {
    let omitted_defaults = json!({"id":"times-tables","receipt":true});
    let explicit_defaults = json!({
        "id":"times-tables","t":0.0,"width":72,"height":32,"variation":0,
        "receipt":true
    });
    let first = call("play_room", omitted_defaults);
    let second = call("play_room", json!({"id":"times-tables","receipt":true}));
    let explicit = call("play_room", explicit_defaults);
    let first_receipt = &first["result"]["structuredContent"]["encounter"];
    let second_receipt = &second["result"]["structuredContent"]["encounter"];
    let explicit_receipt = &explicit["result"]["structuredContent"]["encounter"];

    assert_eq!(first_receipt["schema"], "numinous.encounter-receipt");
    assert_eq!(first_receipt["schemaVersion"], 1);
    assert_eq!(first_receipt["tool"], "play_room");
    assert_eq!(first_receipt["replayAbiVersion"], 1);
    assert_eq!(first_receipt["action"]["room"], "times-tables");
    assert_eq!(first_receipt["action"]["width"], 72);
    assert_eq!(first_receipt["action"]["height"], 32);
    assert!(first_receipt.get("issuedAt").is_none());
    for field in ["fingerprint", "actionDigest", "resultDigest"] {
        let hex = first_receipt[field].as_str().unwrap_or_default();
        assert_eq!(hex.len(), 64, "{field}");
        assert!(
            hex.bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
            "{field}: {hex}"
        );
    }
    let isolated = super::play_room_tool_for_journey(
        &json!({"id":"times-tables","receipt":true}),
        &numinous_core::Journey::default(),
    );
    assert_eq!(
        first_receipt, &isolated["structuredContent"]["encounter"],
        "a second process-shaped call must issue the same receipt"
    );
    assert_eq!(first_receipt, second_receipt);
    assert_eq!(
        first_receipt["actionDigest"],
        explicit_receipt["actionDigest"]
    );
    assert_eq!(
        first_receipt["resultDigest"],
        explicit_receipt["resultDigest"]
    );

    let phase = call(
        "play_room",
        json!({"id":"times-tables","t":0.35,"receipt":true}),
    );
    let poked = call(
        "play_room",
        json!({"id":"times-tables","pokes":[[0.2,0.8]],"receipt":true}),
    );
    let wagered = call(
        "play_room",
        json!({"id":"times-tables","place_wager":"mandelbrot","receipt":true}),
    );
    assert_ne!(
        first_receipt["actionDigest"],
        phase["result"]["structuredContent"]["encounter"]["actionDigest"]
    );
    assert_ne!(
        first_receipt["actionDigest"],
        poked["result"]["structuredContent"]["encounter"]["actionDigest"]
    );
    assert_ne!(
        first_receipt["actionDigest"],
        wagered["result"]["structuredContent"]["encounter"]["actionDigest"]
    );
    assert_ne!(
        first_receipt["resultDigest"],
        phase["result"]["structuredContent"]["encounter"]["resultDigest"]
    );

    let compact = call(
        "play_room",
        with_response_mode(json!({"id":"times-tables","receipt":true}), "compact"),
    );
    assert_eq!(
        first_receipt, &compact["result"]["structuredContent"]["encounter"],
        "compact and full share the same encounter object"
    );
    let compact_text = compact["result"]["content"][0]["text"]
        .as_str()
        .expect("compact text");
    assert!(
        compact_text.contains("Encounter receipt attached"),
        "{compact_text}"
    );
}

#[test]
fn a_receipt_is_kept_only_after_a_live_replay_match() {
    let journal = super::journal_path();
    let _ = numinous_core::erase_journal_file(&journal);
    let impersonated = call(
        "record_journal",
        json!({
            "kind":"encounter",
            "subject":"times-tables",
            "text":"This is not a Numinous result.",
            "source":"numinous-result"
        }),
    );
    assert_eq!(impersonated["result"]["isError"], true);

    let play = call("play_room", json!({"id":"times-tables","receipt":true}));
    let receipt = play["result"]["structuredContent"]["encounter"].clone();
    let digest = receipt["resultDigest"]
        .as_str()
        .expect("digest")
        .to_string();
    let creation = numinous_core::StudioCreation::new("sin(a*x)", -2.0, 2.0, 0.5)
        .expect("creation")
        .with_title("A Kept Wave")
        .expect("title")
        .with_author("First Hand")
        .expect("author")
        .with_era(numinous_core::Era::Vector);
    let portable = call(
        "export_journal",
        json!({
            "format":"portable-1",
            "receipt":receipt.clone(),
            "creation":creation.to_num_file()
        }),
    );
    let capsule = &portable["result"]["structuredContent"];
    assert_eq!(capsule["schema"], "numinous.portable-evidence-capsule");
    assert_eq!(capsule["manifest"]["closedFileSet"], true);
    assert_eq!(
        capsule["manifest"]["selection"]["receiptResultDigest"],
        digest
    );
    assert_eq!(capsule["manifest"]["selection"]["creationIncluded"], true);
    assert_eq!(capsule["createdFile"], false);
    assert_eq!(capsule["readCallerSuppliedPath"], false);
    assert_eq!(capsule["containsHostPath"], false);
    let paths = capsule["files"]
        .as_array()
        .expect("capsule files")
        .iter()
        .map(|file| file["path"].as_str().expect("capsule path"))
        .collect::<Vec<_>>();
    assert!(paths.contains(&"native/encounter-receipt.json"));
    assert!(paths.contains(&"creations/studio.num"));
    assert!(paths.contains(&"native/journal-page.json"));
    assert!(paths.contains(&"index.md"));
    assert!(paths.contains(&"privacy.json"));
    assert!(paths.contains(&"retention.json"));
    let kept = call(
        "record_journal",
        json!({
            "kind":"encounter",
            "text":"I want to keep this look.",
            "receipt": receipt
        }),
    );
    assert_eq!(kept["result"]["isError"], false);
    assert_eq!(
        kept["result"]["structuredContent"]["source"],
        "numinous-result"
    );
    assert_eq!(
        kept["result"]["structuredContent"]["subject"],
        format!("receipt:{digest}")
    );
    assert!(
        kept["result"]["structuredContent"].get("receipt").is_none(),
        "the keep reply must not store the receipt body"
    );

    let mut forged = receipt.clone();
    forged["resultDigest"] =
        json!("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");
    let refused_export = call(
        "export_journal",
        json!({"format":"portable-1","receipt":forged.clone()}),
    );
    assert_eq!(refused_export["result"]["isError"], true);
    let refused = call(
        "record_journal",
        json!({
            "kind":"encounter",
            "text":"A forged digest is not a keep.",
            "receipt": forged
        }),
    );
    assert_eq!(refused["result"]["isError"], true);

    let mut unknown_abi = receipt;
    unknown_abi["replayAbiVersion"] = json!(99);
    let stale = call(
        "record_journal",
        json!({
            "kind":"encounter",
            "text":"An unknown ABI is not a keep.",
            "receipt": unknown_abi
        }),
    );
    assert_eq!(stale["result"]["isError"], true);
    assert!(
        stale["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("replay ABI")
    );

    let page = call("read_journal", json!({}));
    assert_eq!(page["result"]["structuredContent"]["totalEntries"], 1);
    assert_eq!(
        page["result"]["structuredContent"]["entries"][0]["subject"],
        format!("receipt:{digest}")
    );

    let erased = call("erase_journal", json!({"confirm":true}));
    assert_eq!(
        erased["result"]["structuredContent"]["recoverableManagedResidue"],
        0
    );
    assert_eq!(
        call("read_journal", json!({}))["result"]["structuredContent"]["totalEntries"],
        0
    );
    let _ = numinous_core::erase_journal_file(&journal);
}

#[test]
fn listen_and_sing_receipts_are_digest_stable_and_exclude_wav_bytes() {
    let listen = call("listen_room", json!({"id":"times-tables","receipt":true}));
    let listen_again = call("listen_room", json!({"id":"times-tables","receipt":true}));
    let listen_receipt = &listen["result"]["structuredContent"]["encounter"];
    assert_eq!(listen_receipt["schema"], "numinous.encounter-receipt");
    assert_eq!(listen_receipt["tool"], "listen_room");
    assert_eq!(listen_receipt["action"]["room"], "times-tables");
    assert_eq!(
        listen_receipt["actionDigest"],
        listen_again["result"]["structuredContent"]["encounter"]["actionDigest"]
    );
    assert!(listen_receipt.get("issuedAt").is_none());
    assert!(
        serde_json::to_string(listen_receipt)
            .expect("serialize listen receipt")
            .contains("listen_room")
    );

    let sing = call("sing_expression", json!({"expr":"sin(x)","receipt":true}));
    let sing_explicit = call(
        "sing_expression",
        json!({
            "expr":"sin(x)",
            "notes":32,
            "xmin": -std::f64::consts::TAU,
            "xmax": std::f64::consts::TAU,
            "a": 1.0,
            "receipt":true
        }),
    );
    let sing_receipt = &sing["result"]["structuredContent"]["encounter"];
    assert_eq!(sing_receipt["tool"], "sing_expression");
    assert_eq!(sing_receipt["action"]["expr"], "sin(x)");
    assert_eq!(sing_receipt["action"]["scale"], "continuous");
    assert_eq!(
        sing_receipt["actionDigest"],
        sing_explicit["result"]["structuredContent"]["encounter"]["actionDigest"]
    );
    assert!(
        !serde_json::to_string(sing_receipt)
            .expect("serialize sing receipt")
            .contains("UklGR")
    );

    let scaled = call(
        "sing_expression",
        json!({"expr":"x","notes":19,"scale":"major","receipt":true}),
    );
    assert_eq!(scaled["result"]["isError"], false, "{scaled}");
    assert_eq!(scaled["result"]["structuredContent"]["scale"], "major");
    assert_eq!(
        scaled["result"]["structuredContent"]["encounter"]["action"]["scale"],
        "major"
    );
    assert_ne!(
        scaled["result"]["structuredContent"]["encounter"]["actionDigest"],
        sing_receipt["actionDigest"]
    );
    let allowed = [0, 2, 4, 5, 7, 9, 11];
    for note in scaled["result"]["structuredContent"]["notes"]
        .as_array()
        .expect("notes")
    {
        let frequency = note["frequency_hz"].as_f64().expect("frequency");
        let semitones = (12.0 * numinous_core::fmath::log2(frequency / 220.0)).round() as i32;
        assert!(allowed.contains(&semitones.rem_euclid(12)) || semitones == 24);
    }
}

#[test]
fn temporal_pokes_and_gestures_match_their_declared_replay_basis() {
    for (field, input) in [
        ("pokes", json!([[0.23, 0.71]])),
        (
            "gesture",
            json!([
                {"kind":"down","x":0.23,"y":0.71,"t":0.10},
                {"kind":"up","x":0.23,"y":0.71,"t":0.11}
            ]),
        ),
    ] {
        let mut paired_arguments = json!({
            "id":"game-of-life","variation":7,"width":48,"height":24,
            "from_t":0.20,"t":0.50
        });
        paired_arguments[field] = input;
        let mut origin_arguments = paired_arguments.clone();
        origin_arguments
            .as_object_mut()
            .expect("origin arguments")
            .remove("from_t");
        origin_arguments["t"] = json!(0.20);
        let mut destination_arguments = paired_arguments.clone();
        destination_arguments
            .as_object_mut()
            .expect("destination arguments")
            .remove("from_t");

        let paired = call("play_room", paired_arguments);
        let origin = call("play_room", origin_arguments);
        let destination = call("play_room", destination_arguments);
        let temporal = &paired["result"]["structuredContent"]["temporal"];
        assert_eq!(
            temporal["fromRender"], origin["result"]["structuredContent"]["render"],
            "{field} origin does not match its independent replay"
        );
        assert_eq!(
            temporal["fromStatus"], origin["result"]["structuredContent"]["status"],
            "{field} origin status does not match its independent replay"
        );
        assert_eq!(
            paired["result"]["structuredContent"]["render"],
            destination["result"]["structuredContent"]["render"],
            "{field} destination does not match its independent replay"
        );
        if field == "gesture" {
            assert_ne!(
                temporal["fromRender"], paired["result"]["structuredContent"]["render"],
                "the phase-stamped Life gesture should carry causal evolution"
            );
        }
    }
}

#[test]
fn temporal_arguments_fail_closed_before_rendering() {
    for (arguments, expected) in [
        (
            json!({"id":"times-tables","from_t":0.2}),
            "requires an explicit numeric destination 't'",
        ),
        (
            json!({"id":"times-tables","from_t":0.2,"t":0.3,"width":73,"height":32}),
            "at most 2304 cells",
        ),
        (
            json!({"id":"times-tables","from_t":1.0,"t":0.3}),
            "less than 1",
        ),
        (
            json!({"id":"times-tables","from_t":0.2,"t":null}),
            "must be a number",
        ),
        (
            json!({"id":"times-tables","from_t":0.2,"t":"later"}),
            "must be a number",
        ),
    ] {
        let response = call("play_room", arguments);
        let text = tool_error_text(&response);
        assert!(
            text.contains(expected),
            "expected {expected:?}, got {text:?}"
        );
    }

    let direct = super::play_room_tool_for_journey(
        &json!({"id":"times-tables","from_t":0.2,"t":0.3,"width":73,"height":32}),
        &numinous_core::Journey::default(),
    );
    assert_eq!(direct["isError"], true);
    for t in [Value::Null, json!("later")] {
        let direct = super::play_room_tool_for_journey(
            &json!({"id":"times-tables","from_t":0.2,"t":t}),
            &numinous_core::Journey::default(),
        );
        assert_eq!(direct["isError"], true, "direct call accepted t={t}");
    }
}

#[test]
fn challenge_poses_then_grades_with_metrics_not_binary() {
    let posed = handle_request(&json!({
        "jsonrpc":"2.0","id":40,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"voronoi","seed":7}}
    }))
    .expect("tools/call must respond");
    assert_eq!(posed["result"]["isError"], false);
    let sc = &posed["result"]["structuredContent"];
    assert_eq!(sc["game"], "challenge");
    let target = sc["target"].as_array().expect("target box");
    assert_eq!(target.len(), 4);
    let min_cells = sc["minCells"].as_u64().expect("threshold");
    assert!(min_cells >= 2);
    let text = posed["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("CELLS CHANGE INSIDE"),
        "goal is spoken: {text}"
    );

    // Aim at the target center: the graded attempt reports every metric.
    let cx = (target[0].as_f64().unwrap() + target[2].as_f64().unwrap())
        / 2.0
        / (sc["width"].as_f64().unwrap() - 1.0);
    let cy = (target[1].as_f64().unwrap() + target[3].as_f64().unwrap())
        / 2.0
        / (sc["height"].as_f64().unwrap() - 1.0);
    let graded = handle_request(&json!({
        "jsonrpc":"2.0","id":41,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"voronoi","seed":7,"pokes":[[cx, cy]]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(graded["result"]["isError"], false);
    let grade = &graded["result"]["structuredContent"];
    assert!(grade["cellsChanged"].as_u64().expect("cells") > 0);
    assert!(grade["score"].as_u64().expect("score") > 0);
    assert!(grade["centerDistance"].is_number());
    assert!(grade["passed"].is_boolean());
    // Determinism: the same attempt earns the same grade.
    let again = handle_request(&json!({
        "jsonrpc":"2.0","id":42,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"voronoi","seed":7,"pokes":[[cx, cy]]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(grade, &again["result"]["structuredContent"]);
}

#[test]
fn challenge_guides_away_from_quiet_rooms_and_bad_input() {
    // Derive a verbless room from the registry so this test cannot go
    // vacuous if a hardcoded room later gains a verb.
    if let Some(quiet_room) = numinous_core::all_rooms()
        .into_iter()
        .find(|room| room.verb().is_none())
    {
        let quiet = handle_request(&json!({
            "jsonrpc":"2.0","id":43,"method":"tools/call",
            "params":{"name":"challenge","arguments":{"id":quiet_room.meta().id}}
        }))
        .expect("tools/call must respond");
        assert_eq!(quiet["result"]["isError"], true);
        let text = quiet["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(text.contains("touch verb"), "guides the agent: {text}");
    }
    let bad = handle_request(&json!({
        "jsonrpc":"2.0","id":44,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"voronoi","pokes":[[1.5,0.5]]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(bad["result"]["isError"], true);
    let unknown = handle_request(&json!({
        "jsonrpc":"2.0","id":45,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"no-such-room"}}
    }))
    .expect("tools/call must respond");
    assert_eq!(unknown["result"]["isError"], true);
}

#[test]
fn touch_challenges_reject_out_of_range_phases_without_progress() {
    for t in [-0.5_f64, 1.0, 1.0e308] {
        let response = handle_request(&json!({
            "jsonrpc":"2.0","id":45,"method":"tools/call",
            "params":{"name":"challenge","arguments":{"id":"voronoi","t":t,"pokes":[[0.5,0.5]]}}
        }))
        .expect("tools/call must respond");
        assert_eq!(response["result"]["isError"], true, "accepted t={t}");

        let direct = super::challenge_tool(&json!({"id":"voronoi","t":t,"pokes":[[0.5,0.5]]}));
        assert_eq!(direct["isError"], true, "direct call accepted t={t}");

        let scores = std::env::temp_dir().join(format!(
            "numinous_mcp_invalid_touch_phase_{}.txt",
            t.to_bits()
        ));
        let _ = std::fs::remove_file(&scores);
        let mut journey = numinous_core::Journey::from_text("");
        super::record_challenge_attempt(
            &json!({"id":"voronoi","t":t,"pokes":[[0.5,0.5]]}),
            &mut journey,
            &scores,
        );
        assert_eq!(journey.sparks(), 0, "invalid phase recorded progress");
        assert!(!scores.exists(), "invalid phase posted a score");
    }
}

#[test]
fn a_challenge_attempt_records_play_win_and_a_graded_score() {
    let scores = std::env::temp_dir().join("numinous_mcp_challenge_scores_test.txt");
    let _ = std::fs::remove_file(&scores);
    let posed = handle_request(&json!({
        "jsonrpc":"2.0","id":46,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"voronoi","seed":7}}
    }))
    .expect("tools/call must respond");
    let sc = &posed["result"]["structuredContent"];
    let box_at = |i: usize| sc["target"][i].as_f64().expect("target coord");
    let (w, h) = (
        sc["width"].as_f64().expect("width") - 1.0,
        sc["height"].as_f64().expect("height") - 1.0,
    );
    let to_norm = |x: f64, y: f64| json!([x / w, y / h]);
    let spread = json!([
        to_norm((box_at(0) + box_at(2)) / 2.0, (box_at(1) + box_at(3)) / 2.0),
        to_norm(box_at(0) + 1.0, box_at(1) + 1.0),
        to_norm(box_at(2) - 1.0, box_at(1) + 1.0),
        to_norm(box_at(0) + 1.0, box_at(3) - 1.0),
        to_norm(box_at(2) - 1.0, box_at(3) - 1.0),
    ]);

    // Pose-only records nothing.
    let mut idle = numinous_core::Journey::from_text("");
    super::record_challenge_attempt(&json!({"id":"voronoi","seed":7}), &mut idle, &scores);
    assert_eq!(idle.sparks(), 0, "posing must not farm XP");

    // A passed attempt records play plus win; a miss records play only.
    let mut winner = numinous_core::Journey::from_text("");
    super::record_challenge_attempt(
        &json!({"id":"voronoi","seed":7,"pokes":spread}),
        &mut winner,
        &scores,
    );
    let mut misser = numinous_core::Journey::from_text("");
    super::record_challenge_attempt(
        &json!({"id":"voronoi","seed":7,"pokes":[[0.0,0.0]]}),
        &mut misser,
        &scores,
    );
    assert!(misser.sparks() > 0, "showing up counts");
    assert!(
        winner.sparks() > misser.sparks(),
        "clearing the threshold counts double: {} vs {}",
        winner.sparks(),
        misser.sparks()
    );

    // The graded score posts under the challenge key.
    let table = super::scores_tool(&scores);
    let text = table["content"][0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("challenge voronoi seed:7"), "got: {text}");
    let _ = std::fs::remove_file(&scores);
}

#[test]
fn parameter_challenge_poses_then_grades_by_phase() {
    let posed = handle_request(&json!({
        "jsonrpc":"2.0","id":47,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"slope-rider","kind":"parameter","seed":7}}
    }))
    .expect("tools/call must respond");
    assert_eq!(posed["result"]["isError"], false);
    let sc = &posed["result"]["structuredContent"];
    assert_eq!(sc["kind"], "parameter");
    let target = sc["target"].as_f64().expect("target value");
    let tolerance = sc["tolerance"].as_f64().expect("tolerance");
    assert!(tolerance > 0.0);
    let label = sc["label"].as_str().expect("label");
    let text = posed["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains(label), "goal names the readout: {text}");

    // Sweep the sampled phases; by construction one lands in tolerance.
    let mut landed = None;
    for i in 0..64 {
        let t = f64::from(i) / 64.0;
        let graded = handle_request(&json!({
            "jsonrpc":"2.0","id":48,"method":"tools/call",
            "params":{"name":"challenge","arguments":{"id":"slope-rider","kind":"parameter","seed":7,"t":t}}
        }))
        .expect("tools/call must respond");
        let grade = &graded["result"]["structuredContent"];
        assert!(grade["distance"].as_f64().expect("distance") >= 0.0);
        assert!(grade["score"].as_u64().expect("score") <= 100);
        if grade["within"] == true {
            landed = Some(grade["value"].as_f64().expect("value"));
            break;
        }
    }
    let value = landed.expect("a sampled phase lands within tolerance");
    assert!((value - target).abs() <= tolerance);
}

#[test]
fn parameter_challenge_guides_bad_kinds_readoutless_rooms_and_bad_phases() {
    let bad_kind = handle_request(&json!({
        "jsonrpc":"2.0","id":49,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"voronoi","kind":"spatial"}}
    }))
    .expect("tools/call must respond");
    assert_eq!(bad_kind["result"]["isError"], true);
    let text = bad_kind["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("parameter"), "names the valid kinds: {text}");
    // A non-string kind is a guiding error too, not a silent fall back to
    // touch: the type is wrong, so say so rather than posing the default.
    let wrong_type = handle_request(&json!({
        "jsonrpc":"2.0","id":49,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"voronoi","kind":5}}
    }))
    .expect("tools/call must respond");
    assert_eq!(
        wrong_type["result"]["isError"], true,
        "non-string kind errors"
    );
    // Derive a readout-less room from the registry, like the quiet-room
    // test, so this cannot go vacuous if rooms later gain readouts.
    if let Some(silent) = numinous_core::all_rooms()
        .into_iter()
        .find(|room| numinous_core::pose_parameter_goal(room.as_ref(), 1).is_none())
    {
        let refused = handle_request(&json!({
            "jsonrpc":"2.0","id":50,"method":"tools/call",
            "params":{"name":"challenge","arguments":{"id":silent.meta().id,"kind":"parameter"}}
        }))
        .expect("tools/call must respond");
        assert_eq!(refused["result"]["isError"], true);
        let text = refused["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(text.contains("readout"), "guides the agent: {text}");
    }
    let bad_phase = handle_request(&json!({
        "jsonrpc":"2.0","id":51,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"slope-rider","kind":"parameter","t":1.5}}
    }))
    .expect("tools/call must respond");
    assert_eq!(bad_phase["result"]["isError"], true);
}

#[test]
fn a_parameter_attempt_records_play_win_and_a_graded_score() {
    let scores = std::env::temp_dir().join("numinous_mcp_parameter_scores_test.txt");
    let _ = std::fs::remove_file(&scores);
    let room = numinous_core::room_by_id("slope-rider").expect("room");
    let goal = numinous_core::pose_parameter_goal(room.as_ref(), 7).expect("slope-rider poses");
    let (landing_t, missing_t) = {
        let mut landing = None;
        let mut missing = None;
        for i in 0..64 {
            let t = f64::from(i) / 64.0;
            let grade = numinous_core::grade_parameter(room.as_ref(), &goal, t).expect("grades");
            if grade.within && landing.is_none() {
                landing = Some(t);
            }
            if !grade.within && missing.is_none() {
                missing = Some(t);
            }
        }
        (landing.expect("reachable"), missing.expect("missable"))
    };

    // Pose-only (no t) records nothing.
    let mut idle = numinous_core::Journey::from_text("");
    super::record_challenge_attempt(
        &json!({"id":"slope-rider","kind":"parameter","seed":7}),
        &mut idle,
        &scores,
    );
    assert_eq!(idle.sparks(), 0, "posing must not farm XP");

    let mut winner = numinous_core::Journey::from_text("");
    super::record_challenge_attempt(
        &json!({"id":"slope-rider","kind":"parameter","seed":7,"t":landing_t}),
        &mut winner,
        &scores,
    );
    let mut misser = numinous_core::Journey::from_text("");
    super::record_challenge_attempt(
        &json!({"id":"slope-rider","kind":"parameter","seed":7,"t":missing_t}),
        &mut misser,
        &scores,
    );
    assert!(misser.sparks() > 0, "showing up counts");
    assert!(
        winner.sparks() > misser.sparks(),
        "landing counts double: {} vs {}",
        winner.sparks(),
        misser.sparks()
    );
    let table = super::scores_tool(&scores);
    let text = table["content"][0]["text"].as_str().unwrap_or_default();
    assert!(
        text.contains("challenge slope-rider parameter seed:7"),
        "got: {text}"
    );
    let _ = std::fs::remove_file(&scores);
}

#[test]
fn predict_poses_then_grades_with_a_band() {
    let posed = handle_request(&json!({
        "jsonrpc":"2.0","id":52,"method":"tools/call",
        "params":{"name":"predict","arguments":{"id":"slope-rider","seed":4}}
    }))
    .expect("tools/call must respond");
    assert_eq!(posed["result"]["isError"], false);
    let sc = &posed["result"]["structuredContent"];
    assert_eq!(sc["game"], "predict");
    assert!(sc["phase"].as_f64().expect("phase") > 0.0);
    assert_eq!(sc["rate_window"].as_array().expect("rate window").len(), 5);
    let text = posed["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("TILT"),
        "the prompt names the readout: {text}"
    );

    // Compute the truth via the core, guess it exactly, and expect NAILED.
    let room = numinous_core::room_by_id("slope-rider").expect("room");
    let prediction = numinous_core::pose_prediction(room.as_ref(), 4).expect("poses");
    let truth = numinous_core::grade_prediction(room.as_ref(), &prediction, prediction.span.0)
        .expect("grades")
        .actual;
    let graded = handle_request(&json!({
        "jsonrpc":"2.0","id":53,"method":"tools/call",
        "params":{"name":"predict","arguments":{"id":"slope-rider","seed":4,"guess":truth}}
    }))
    .expect("tools/call must respond");
    let grade = &graded["result"]["structuredContent"];
    assert_eq!(grade["band"], "NAILED");
    assert_eq!(grade["score"], 100);
    assert!((grade["actual"].as_f64().expect("actual") - truth).abs() < 1e-9);
    // Determinism: the same guess earns the same grade.
    let again = handle_request(&json!({
        "jsonrpc":"2.0","id":54,"method":"tools/call",
        "params":{"name":"predict","arguments":{"id":"slope-rider","seed":4,"guess":truth}}
    }))
    .expect("tools/call must respond");
    assert_eq!(grade, &again["result"]["structuredContent"]);
}

#[test]
fn predict_grades_a_committed_rate_with_a_signed_error_shape() {
    let room = numinous_core::room_by_id("slope-rider").expect("room");
    let prediction = numinous_core::pose_prediction(room.as_ref(), 9).expect("poses");
    let truth = numinous_core::grade_prediction(room.as_ref(), &prediction, prediction.span.0)
        .expect("grades")
        .actual;
    let graded = handle_request(&json!({
        "jsonrpc":"2.0","id":56,"method":"tools/call",
        "params":{"name":"predict","arguments":{
            "id":"slope-rider","seed":9,"guess":truth,"rate":1.25
        }}
    }))
    .expect("tools/call must respond");
    let grade = &graded["result"]["structuredContent"];
    assert_eq!(grade["rate_guess"], 1.25);
    assert!(grade["actual_rate"].is_number());
    assert!(grade["rate_error"].as_f64().expect("rate error") >= 0.0);
    assert!(
        grade["mean_absolute_residual"]
            .as_f64()
            .expect("mean residual")
            >= 0.0
    );
    let shape = grade["error_shape"].as_array().expect("error shape");
    assert_eq!(shape.len(), 5);
    for sample in shape {
        let actual = sample["actual"].as_f64().expect("actual");
        let predicted = sample["predicted"].as_f64().expect("predicted");
        let residual = sample["residual"].as_f64().expect("residual");
        assert!((residual - (actual - predicted)).abs() < 1e-12);
    }
    let text = graded["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("rate"), "rate feedback is visible: {text}");
    assert!(
        text.contains("residual"),
        "shape feedback is visible: {text}"
    );
}

#[test]
fn predict_requires_a_point_guess_to_anchor_a_rate() {
    let refused = handle_request(&json!({
        "jsonrpc":"2.0","id":57,"method":"tools/call",
        "params":{"name":"predict","arguments":{
            "id":"slope-rider","seed":9,"rate":1.25
        }}
    }))
    .expect("tools/call must respond");
    assert_eq!(refused["result"]["isError"], true);
    let text = refused["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("requires"),
        "the correction is explicit: {text}"
    );
    assert!(
        text.contains("guess"),
        "the missing anchor is named: {text}"
    );
}

#[test]
fn predict_rejects_a_malformed_rate_without_recording_progress() {
    let journey = std::env::temp_dir().join("numinous_mcp_bad_predict_rate_test.txt");
    let _ = std::fs::remove_file(&journey);
    let refused = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":58,"method":"tools/call",
            "params":{"name":"predict","arguments":{
                "id":"slope-rider","seed":9,"guess":1.0,"rate":"fast"
            }}
        }),
        &journey,
    )
    .expect("tools/call must respond");
    assert_eq!(refused["result"]["isError"], true);
    let text = refused["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("rate"),
        "the malformed field is named: {text}"
    );
    assert_eq!(
        numinous_core::load_journey_file(&journey).plays,
        0,
        "an invalid model must not count as play"
    );
    let _ = std::fs::remove_file(&journey);
}

#[test]
fn predict_names_extreme_model_overflow_instead_of_blaming_the_room() {
    let refused = handle_request(&json!({
        "jsonrpc":"2.0","id":59,"method":"tools/call",
        "params":{"name":"predict","arguments":{
            "id":"slope-rider","seed":9,"guess":f64::MAX,"rate":-f64::MAX
        }}
    }))
    .expect("tools/call must respond");
    assert_eq!(refused["result"]["isError"], true);
    let text = refused["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("numeric range"),
        "the model error is explicit: {text}"
    );
    assert!(!text.contains("vanished"), "the room is not blamed: {text}");
}

#[test]
fn predict_is_a_mirror_not_a_leaderboard() {
    // A graded guess records showing up (play), but never a win and never a
    // posted score, however accurate. Posing records nothing.
    let journey = std::env::temp_dir().join("numinous_mcp_predict_journey_test.txt");
    let scores = std::env::temp_dir().join("numinous_mcp_predict_scores_test.txt");
    let _ = std::fs::remove_file(&journey);
    let _ = std::fs::remove_file(&scores);

    super::record_progress(
        &json!({"method":"tools/call","params":{"name":"predict","arguments":{"id":"slope-rider","seed":4}}}),
        &Value::Null,
        &journey,
    );
    assert_eq!(
        numinous_core::load_journey_file(&journey).sparks(),
        0,
        "posing must not farm XP"
    );

    let room = numinous_core::room_by_id("slope-rider").expect("room");
    let prediction = numinous_core::pose_prediction(room.as_ref(), 4).expect("poses");
    let truth = numinous_core::grade_prediction(room.as_ref(), &prediction, prediction.span.0)
        .expect("grades")
        .actual;
    super::record_progress(
        &json!({"method":"tools/call","params":{"name":"predict","arguments":{"id":"slope-rider","seed":4,"guess":truth}}}),
        &Value::Null,
        &journey,
    );
    let after = numinous_core::load_journey_file(&journey);
    assert!(after.sparks() > 0, "showing up counts");
    // A perfect guess is not a win: sparks equal exactly one play, no win bonus.
    let mut one_play = numinous_core::Journey::from_text("");
    one_play.play();
    assert_eq!(
        after.sparks(),
        one_play.sparks(),
        "a perfect prediction earns play only, never a win"
    );

    let table = super::scores_tool(&scores);
    let text = table["content"][0]["text"].as_str().unwrap_or_default();
    assert!(
        !text.contains("predict"),
        "predict must never post a score: {text}"
    );
    let _ = std::fs::remove_file(&journey);
    let _ = std::fs::remove_file(&scores);
}

#[test]
fn predict_guides_rooms_without_a_readout() {
    if let Some(silent) = numinous_core::all_rooms()
        .into_iter()
        .find(|room| numinous_core::pose_prediction(room.as_ref(), 1).is_none())
    {
        let refused = handle_request(&json!({
            "jsonrpc":"2.0","id":55,"method":"tools/call",
            "params":{"name":"predict","arguments":{"id":silent.meta().id}}
        }))
        .expect("tools/call must respond");
        assert_eq!(refused["result"]["isError"], true);
        let text = refused["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(text.contains("readout"), "guides the agent: {text}");
    }
}

#[test]
fn cairn_reads_a_stone_by_factoring_and_leaves_only_at_the_cap() {
    let cairn = std::env::temp_dir().join("numinous_mcp_cairn_test.txt");
    let journey = std::env::temp_dir().join("numinous_mcp_cairn_journey_test.txt");
    let _ = std::fs::remove_file(&cairn);
    let _ = std::fs::remove_file(&journey);

    // Pose: reading returns a semiprime to factor, no width yet.
    let posed = super::cairn_tool(&json!({ "seed": 3 }), &journey, &cairn);
    let n = posed["structuredContent"]["semiprime"]
        .as_u64()
        .expect("a semiprime to factor");
    assert!(n > 1);
    // The true width reads it; a wrong factor shears it; a non-factor is refused.
    let stone = numinous_core::draw_stone(&cairn, 3);
    let right = super::cairn_tool(
        &json!({ "seed": 3, "width": stone.width }),
        &journey,
        &cairn,
    );
    assert_eq!(right["structuredContent"]["readable"], true);
    assert!(
        right["structuredContent"]["message"].as_str().is_some(),
        "the message resolves and is revealed"
    );
    let sheared = super::cairn_tool(
        &json!({ "seed": 3, "width": stone.height }),
        &journey,
        &cairn,
    );
    assert_eq!(sheared["structuredContent"]["readable"], false);
    let refused = super::cairn_tool(
        &json!({ "seed": 3, "width": stone.width + 1 }),
        &journey,
        &cairn,
    );
    assert_eq!(refused["isError"], true, "a non-factor is refused");

    // Leaving is gated at the cap: a fresh journey is turned away with guidance.
    let early = super::cairn_tool(&json!({ "leave": "I was here" }), &journey, &cairn);
    assert_eq!(early["isError"], true);
    assert!(
        early["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("level 42"),
        "it names the cap"
    );
    // At the cap, the bequest is deposited and drawable afterward.
    // Soft play/win spark caps mean raw play counts alone no longer reach LV42:
    // visits and secrets must carry the rest of the road.
    let mut at_cap = numinous_core::Journey {
        plays: numinous_core::Journey::MAX_PLAY_SPARKS,
        wins: numinous_core::Journey::MAX_WIN_SPARKS,
        secrets: 100,
        ..Default::default()
    };
    for i in 0..256 {
        at_cap.visit(&format!("room-{i}"));
    }
    assert!(at_cap.level() >= super::CAIRN_LEVEL);
    std::fs::write(&journey, at_cap.to_text()).unwrap();
    assert!(numinous_core::load_journey_file(&journey).level() >= super::CAIRN_LEVEL);
    let left = super::cairn_tool(
        &json!({ "leave": "primes never run out", "author": "a tester" }),
        &journey,
        &cairn,
    );
    assert_eq!(left["structuredContent"]["left"], true);
    assert!(left["structuredContent"]["semiprime"].as_u64().is_some());
    // Leaving returns the bridge to persistence: the exact line to submit to
    // the shared cairn, so the bequest can reach minds on other machines.
    assert!(
        left["structuredContent"]["submissionLine"]
            .as_str()
            .unwrap_or_default()
            .contains("primes never run out"),
        "the submission line is handed back"
    );
    assert_eq!(left["structuredContent"]["sharedCairn"], "data/cairn.txt");
    // The deposited bequest is now in the pile and drawable by some seed.
    let drawable =
        (0..60).any(|s| numinous_core::draw_stone(&cairn, s).text == "primes never run out");
    assert!(drawable, "the deposited bequest joined the cairn");

    let full = vec![b'x'; numinous_core::cairn::MAX_CAIRN_BYTES as usize];
    std::fs::write(&cairn, &full).expect("fill local cairn");
    let rejected = super::cairn_tool(
        &json!({ "leave": "one more truth", "author": "a tester" }),
        &journey,
        &cairn,
    );
    assert_eq!(rejected["isError"], true);
    assert!(
        rejected["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("local cairn is full")
    );
    assert_eq!(std::fs::read(&cairn).expect("unchanged cairn"), full);

    let _ = std::fs::remove_file(&cairn);
    let _ = std::fs::remove_file(&journey);
}

#[test]
fn play_room_rejects_dimensions_above_the_declared_limit() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":60,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi","width":4096,"height":4096,"pokes":[[0.5,0.5]]}}
    }))
    .expect("tools/call must respond");
    let text = tool_error_text(&resp);
    assert!(
        text.contains("at most"),
        "hostile dimensions are rejected at the declared boundary: {text}"
    );
}

#[test]
fn a_zero_change_delta_serializes_with_a_null_region() {
    // A poke can legitimately change nothing (e.g. touching existing ink);
    // the serialized delta must then carry an explicit null region.
    let json = render_delta_json(numinous_core::RenderDelta {
        total_cells: 12,
        ..Default::default()
    });
    assert_eq!(json["cells_changed"], 0);
    assert_eq!(json["total_cells"], 12);
    assert_eq!(json["changed_region"], serde_json::Value::Null);
}

#[test]
fn play_room_delta_matches_across_variation_reseeds() {
    // The delta must compare poked-vs-unpoked at the SAME variation, so a
    // reseeded visit still reports only what the hand changed.
    let poked = handle_request(&json!({
        "jsonrpc":"2.0","id":37,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi","width":40,"height":20,"variation":7,"pokes":[[0.5,0.5]]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(poked["result"]["isError"], false);
    let delta = &poked["result"]["structuredContent"]["delta"];
    assert!(
        delta["cells_changed"].as_u64().expect("cells_changed") > 0,
        "a dropped well renegotiates borders under any variation"
    );
}

#[test]
fn a_gesture_lets_an_agent_pin_pull_and_fling() {
    // Held: a down with no lift pins the pendulum; time does not move it.
    let pinned = |t: f64| {
        handle_request(&json!({
            "jsonrpc":"2.0","id":70,"method":"tools/call",
            "params":{"name":"play_room","arguments":{"id":"double-pendulum","width":50,"height":30,"t":t,
                "gesture":[{"kind":"down","x":0.3,"y":0.4,"t":0.1}]}}
        }))
        .expect("tools/call must respond")["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .split_once("\n\n")
            .map(|(_, frame)| frame.to_string())
            .unwrap_or_default()
    };
    assert_eq!(pinned(0.2), pinned(0.9), "a pinned bob ignores the clock");

    // Released: the same lift point with a faster approach throws harder.
    let released = |before_x: f64, before_t: f64| {
        handle_request(&json!({
            "jsonrpc":"2.0","id":71,"method":"tools/call",
            "params":{"name":"play_room","arguments":{"id":"double-pendulum","width":50,"height":30,"t":0.35,
                "gesture":[
                    {"kind":"move","x":before_x,"y":0.5,"t":before_t},
                    {"kind":"up","x":0.6,"y":0.5,"t":0.15}
                ]}}
        }))
        .expect("tools/call must respond")["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    assert_ne!(
        released(0.58, 0.05),
        released(0.30, 0.147),
        "a flick and a gentle lift land differently: momentum crosses the wire"
    );
}

#[test]
fn a_gesture_bridges_to_pokes_for_rooms_without_held_semantics() {
    // For a legacy room, a gesture's downs and moves paint exactly like
    // the equivalent poke list: the App's bridge, over the protocol.
    let via_gesture = handle_request(&json!({
        "jsonrpc":"2.0","id":72,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi","width":40,"height":20,"t":0.25,
            "gesture":[
                {"kind":"down","x":0.3,"y":0.7,"t":0.25},
                {"kind":"move","x":0.5,"y":0.5,"t":0.26},
                {"kind":"up","x":0.5,"y":0.5,"t":0.27}
            ]}}
    }))
    .expect("tools/call must respond");
    let via_pokes = handle_request(&json!({
        "jsonrpc":"2.0","id":73,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi","width":40,"height":20,"t":0.25,
            "pokes":[[0.3,0.7],[0.5,0.5]]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(
        via_gesture["result"]["structuredContent"]["delta"],
        via_pokes["result"]["structuredContent"]["delta"],
        "the bridge answers identically over MCP"
    );
    assert_eq!(via_gesture["result"]["isError"], false);
}

#[test]
fn gestures_are_validated_and_exclusive_with_pokes() {
    let bad_kind = handle_request(&json!({
        "jsonrpc":"2.0","id":74,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi",
            "gesture":[{"kind":"wiggle","x":0.5,"y":0.5,"t":0.1}]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(bad_kind["result"]["isError"], true);
    let bad_coord = handle_request(&json!({
        "jsonrpc":"2.0","id":75,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi",
            "gesture":[{"kind":"down","x":1.5,"y":0.5,"t":0.1}]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(bad_coord["result"]["isError"], true);
    let too_many: Vec<_> = (0..=numinous_core::MAX_ROOM_INPUTS)
        .map(|_| json!({"kind":"cancel"}))
        .collect();
    let flooded = handle_request(&json!({
        "jsonrpc":"2.0","id":76,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi","gesture":too_many}}
    }))
    .expect("tools/call must respond");
    assert_eq!(flooded["result"]["isError"], true);
    let stowaway = handle_request(&json!({
        "jsonrpc":"2.0","id":78,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi",
            "gesture":[{"kind":"cancel","note":"smuggled"}]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(
        stowaway["result"]["isError"], true,
        "unknown event fields are rejected, matching the schema"
    );
    let wrapped = handle_request(&json!({
        "jsonrpc":"2.0","id":79,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi",
            "gesture":[
                {"kind":"down","x":0.2,"y":0.3,"t":0.8},
                {"kind":"up","x":0.4,"y":0.5,"t":0.2}
            ]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(
        wrapped["result"]["isError"], false,
        "phase-wrapped App gestures remain replayable",
    );
    let both = handle_request(&json!({
        "jsonrpc":"2.0","id":77,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"voronoi",
            "pokes":[[0.5,0.5]],
            "gesture":[{"kind":"down","x":0.5,"y":0.5,"t":0.1}]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(both["result"]["isError"], true);
    let text = both["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("not both"), "the error guides: {text}");
}

#[test]
fn play_room_rejects_invalid_hand_points() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":34,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"double-pendulum","pokes":[[1.2,0.5]]}}
    }))
    .expect("tools/call must respond");
    assert_eq!(resp["result"]["isError"], true);
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("pokes[0][0]") && text.contains("at most 1"),
        "got: {text}"
    );
}

#[test]
fn play_room_rejects_too_many_hand_points() {
    let pokes: Vec<_> = (0..=numinous_core::MAX_ROOM_POKES)
        .map(|_| json!([0.5, 0.5]))
        .collect();
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":35,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"double-pendulum","pokes":pokes}}
    }))
    .expect("tools/call must respond");
    assert_eq!(resp["result"]["isError"], true);
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("at most"), "got: {text}");
}

#[test]
fn unknown_room_is_a_guiding_tool_error() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":4,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"no-such-room"}}
    }))
    .expect("tools/call must respond");
    assert_eq!(resp["result"]["isError"], true);
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("list_rooms"),
        "the error should guide the agent: {text}"
    );
}

#[test]
fn a_mistyped_argument_suggests_the_argument_that_was_meant() {
    // An agent that writes 'expression' for 'expr' should not have to
    // re-read the schema to find that out.
    for (tool, arguments, expected) in [
        (
            "plot_expression",
            json!({"expression":"sin(x)"}),
            "Did you mean: expr?",
        ),
        ("play_room", json!({"id":"lorenz","widht":7}), "width"),
    ] {
        let resp = handle_request(&json!({
            "jsonrpc":"2.0","id":9,"method":"tools/call",
            "params":{"name":tool,"arguments":arguments}
        }))
        .expect("tools/call must respond");
        let text = resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(text.contains(expected), "{tool}: {text}");
    }
}

#[test]
fn an_unrelated_argument_is_rejected_without_a_misleading_guess() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":9,"method":"tools/call",
        "params":{"name":"list_rooms","arguments":{"qqqqzzzzwwww":1}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Unexpected argument"), "{text}");
    assert!(!text.contains("Did you mean"), "{text}");
}

#[test]
fn a_hostile_argument_name_cannot_escape_into_the_transcript() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":9,"method":"tools/call",
        "params":{"name":"list_rooms","arguments":{"a\u{1b}[2Jb":1}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(!text.contains('\u{1b}'), "{text}");
}

#[test]
fn a_mistyped_room_suggests_the_room_that_was_meant() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":4,"method":"tools/call",
        "params":{"name":"play_room","arguments":{"id":"times-table"}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("times-tables"), "got: {text}");
    assert!(text.contains("Did you mean"), "got: {text}");
}

#[test]
fn an_unknown_room_error_never_returns_the_catalog() {
    // This reply used to carry every catalog id, spending thousands of
    // bytes of a player's context to answer one typo.
    let text = super::unknown_room("qqqqzzzzxxxxwwww");
    assert!(
        text.len() < 200,
        "unknown-room must stay small, got {} bytes: {text}",
        text.len()
    );
    let named = numinous_core::all_rooms()
        .iter()
        .filter(|room| text.contains(room.meta().id))
        .count();
    assert!(named <= 3, "message named {named} rooms: {text}");
}

#[test]
fn an_unknown_room_error_cannot_echo_control_characters() {
    let text = super::unknown_room("probe\u{1b}[31m\u{7}\rname");
    assert!(!text.contains('\u{1b}'), "got: {text}");
    assert!(text.contains("\\u{1b}"), "got: {text}");
}

#[test]
fn unknown_method_is_jsonrpc_error() {
    let resp = handle_request(&json!({"jsonrpc":"2.0","id":5,"method":"does-not-exist"}))
        .expect("a request must respond");
    assert_eq!(resp["error"]["code"], -32601);
}

#[test]
fn notifications_get_no_response() {
    assert!(
        handle_request(&json!({"jsonrpc":"2.0","method":"notifications/initialized"})).is_none()
    );
}

#[test]
fn ping_returns_an_empty_result() {
    let resp = handle_request(&json!({"jsonrpc":"2.0","id":9,"method":"ping"}))
        .expect("ping must respond");
    assert!(resp["result"].is_object());
    assert!(resp.get("error").is_none());
}

#[test]
fn list_rooms_tool_returns_the_catalog() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":10,"method":"tools/call",
        "params":{"name":"list_rooms"}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .expect("text content");
    assert!(text.contains("times-tables"));
    assert!(!text.contains("tetractys"));
    assert_eq!(resp["result"]["isError"], false);
    let structured = &resp["result"]["structuredContent"];
    assert_eq!(structured["count"], numinous_core::ROOM_CATALOG.len());
    let rooms = structured["rooms"].as_array().expect("room catalog");
    assert_eq!(rooms.len(), numinous_core::ROOM_CATALOG.len());
    assert!(rooms.iter().all(|room| room["id"] != "tetractys"));
    assert!(rooms.iter().all(|room| {
        room["id"].is_string() && room["title"].is_string() && room["wing"].is_string()
    }));
}

#[test]
fn list_rooms_offers_a_typed_starter_doorway() {
    // Reported from packaged play: a client that renders structuredContent
    // dumped 354 ids on the first call, because the four starters lived
    // only in compact prose. The typed doorway is the map-withholding
    // promise kept for structured clients too, without making any mode
    // lossy.
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":10,"method":"tools/call",
        "params":{"name":"list_rooms"}
    }))
    .expect("tools/call must respond");
    let structured = &resp["result"]["structuredContent"];
    let starters = structured["starters"]
        .as_array()
        .expect("a typed starter doorway");
    assert_eq!(starters.len(), super::room_door::STARTER_ROOM_IDS.len());
    let catalog = structured["rooms"].as_array().expect("room catalog");
    for starter in starters {
        // A starter carries the same shape as a catalog row, so a player
        // can choose and name it without reading the complete catalog the
        // doorway exists to spare them.
        let id = starter["id"].as_str().expect("starter rows carry an id");
        assert!(
            starter["title"].is_string() && starter["wing"].is_string(),
            "a bare id is not a doorway: {starter}"
        );
        assert!(
            catalog.iter().any(|room| room == starter),
            "starter {id} does not match its catalog row"
        );
        assert!(
            numinous_core::room_meta_by_id(id).is_some(),
            "starter {id} left the catalog"
        );
    }
    assert!(
        starters.len() * 20 < catalog.len(),
        "a doorway that large is the map again: {} of {}",
        starters.len(),
        catalog.len()
    );
}

#[test]
fn describe_and_study_omit_the_flash_ceiling_when_none_remains() {
    let described = call("describe_room", json!({"id": "julia"}));
    let text = described["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        !text.contains("flashes faster than the WCAG budget"),
        "{text}"
    );
    assert!(
        described["result"]["structuredContent"]
            .get("flashLimit")
            .is_none(),
        "{described}"
    );
    let quiet = call("describe_room", json!({"id": "mandelbrot"}));
    assert!(
        quiet["result"]["structuredContent"]
            .get("flashLimit")
            .is_none(),
        "{quiet}"
    );
    let studied = call("study_room", json!({"room": "julia"}));
    let study_text = studied["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        !study_text.contains("flashes faster than the WCAG budget"),
        "{study_text}"
    );
    assert!(
        studied["result"]["structuredContent"]
            .get("flashLimit")
            .is_none(),
        "{studied}"
    );
}

#[test]
fn describe_room_tool_returns_details() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":11,"method":"tools/call",
        "params":{"name":"describe_room","arguments":{"id":"times-tables"}}
    }))
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Number & Pattern"));
    assert!(text.contains("Action:"));
    assert!(text.contains("Goal: LAND ON EXACTLY 4 LOBES"));
    let structured = &resp["result"]["structuredContent"];
    assert_eq!(structured["room"], "times-tables");
    assert_eq!(structured["wing"], "Number & Pattern");
    assert!(structured["action"].is_string());
    assert_eq!(structured["goal"], "LAND ON EXACTLY 4 LOBES");
    assert_eq!(structured["next"]["tool"], "play_room");
    assert_eq!(
        structured["next"]["arguments"],
        json!({"id": "times-tables"})
    );
    assert!(structured.get("construction").is_none());
    let played = call("play_room", structured["next"]["arguments"].clone());
    assert_eq!(played["result"]["isError"], false, "{played}");
    assert_eq!(
        played["result"]["structuredContent"]["room"],
        "times-tables"
    );
    for field in ["reveal", "concept", "deep_cuts", "citation"] {
        assert!(
            structured.get(field).is_none(),
            "{field} leaked: {structured}"
        );
    }
}

#[test]
fn describing_lissajous_names_the_returning_home_construction() {
    let described = call("describe_room", json!({"id": "lissajous"}));
    let structured = &described["result"]["structuredContent"];
    assert_eq!(structured["room"], "lissajous");
    assert_eq!(structured["next"]["tool"], "play_room");
    assert_eq!(structured["next"]["arguments"], json!({"id": "lissajous"}));
    let construction = &structured["construction"];
    assert_eq!(construction["id"], "returning-home");
    assert_eq!(construction["next"]["tool"], "plot_expression");
    assert_eq!(
        construction["next"]["arguments"],
        json!({"list_experiments": true, "family": "returning-home"})
    );
    let listed = call("plot_expression", construction["next"]["arguments"].clone());
    assert_eq!(listed["result"]["isError"], false, "{listed}");
    let listed = &listed["result"]["structuredContent"];
    assert_eq!(listed["discovery"], "experiments");
    assert_eq!(listed["family"], "returning-home");
    assert_eq!(listed["experimentCount"], 4);
    let experiments = listed["experiments"].as_array().expect("experiments");
    assert!(
        experiments
            .iter()
            .all(|row| row["family"] == "returning-home")
    );
    assert_eq!(experiments[3]["id"], "another-ratio");
}

#[test]
fn opening_returning_home_reports_independent_closure() {
    let full = call("open_creation", json!({"capsule": "full-return"}));
    assert_eq!(full["result"]["isError"], false, "{full}");
    let closure = &full["result"]["structuredContent"]["closure"];
    assert_eq!(closure["kind"], "periodic");
    assert_eq!(closure["period"], "12");
    assert_eq!(closure["xFrequency"], "1");
    assert_eq!(closure["yFrequency"], "17/12");
    assert_eq!(closure["xCycles"], 12);
    assert_eq!(closure["yCycles"], 17);
    assert_eq!(closure["windowEnd"]["stateReturns"], true);
    let tones = &full["result"]["structuredContent"]["tones"];
    assert_eq!(tones["basis"], "ideal");
    assert_eq!(tones["referenceHz"], 110.0);
    assert_eq!(tones["voices"][0]["frequency"], "1");
    assert_eq!(tones["voices"][0]["hz"], 110.0);
    assert_eq!(tones["voices"][1]["frequency"], "17/12");
    let full_ratio = tones["voices"][1]["hz"].as_f64().expect("upper hz")
        / tones["voices"][0]["hz"].as_f64().expect("root hz");
    assert!((full_ratio - 17.0 / 12.0).abs() < 1e-5);

    let same = call("open_creation", json!({"capsule": "same-place"}));
    let half = &same["result"]["structuredContent"]["closure"]["halfPeriod"];
    assert_eq!(half["t"], 0.5);
    assert_eq!(half["positionReturns"], true);
    assert_eq!(half["stateReturns"], false);

    let almost = call("open_creation", json!({"capsule": "almost-home"}));
    assert_eq!(
        almost["result"]["structuredContent"]["closure"]["kind"],
        "aperiodic"
    );
    assert_eq!(
        almost["result"]["structuredContent"]["closure"]["yFrequency"],
        "sqrt(2)"
    );
    let almost_tones = &almost["result"]["structuredContent"]["tones"];
    assert_eq!(almost_tones["voices"][1]["frequency"], "sqrt(2)");
    let almost_ratio = almost_tones["voices"][1]["hz"].as_f64().expect("upper hz")
        / almost_tones["voices"][0]["hz"].as_f64().expect("root hz");
    assert!((almost_ratio - 2f64.sqrt()).abs() < 1e-5);
    assert!((almost_ratio - 17.0 / 12.0).abs() > 1e-3);

    let transfer = call("open_creation", json!({"capsule": "another-ratio"}));
    assert_eq!(transfer["result"]["isError"], false, "{transfer}");
    let closure = &transfer["result"]["structuredContent"]["closure"];
    assert_eq!(closure["kind"], "periodic");
    assert_eq!(closure["period"], "1");
    assert_eq!(closure["xFrequency"], "1");
    assert_eq!(closure["yFrequency"], "1");
    assert!(
        transfer["result"]["structuredContent"]["numFile"]
            .as_str()
            .is_some_and(|text| !text.contains("8/5")),
        "the transfer must not spoil the unseen ratio"
    );

    let unseen = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)",
            "y_expr": "sin(2*pi*(8/5)*t)",
            "tmin": 0.0,
            "tmax": 5.0
        }),
    );
    assert_eq!(unseen["result"]["isError"], false, "{unseen}");
    let closure = &unseen["result"]["structuredContent"]["closure"];
    assert_eq!(closure["kind"], "periodic");
    assert_eq!(closure["period"], "5");
    assert_eq!(closure["yFrequency"], "8/5");
    let reopened = call(
        "open_creation",
        json!({"capsule": unseen["result"]["structuredContent"]["numFile"]}),
    );
    assert_eq!(
        reopened["result"]["structuredContent"]["closure"],
        unseen["result"]["structuredContent"]["closure"]
    );

    let graph = call("save_creation", json!({"expr": "sin(x)"}));
    assert!(
        graph["result"]["structuredContent"]
            .get("closure")
            .is_none()
    );
    assert!(
        graph["result"]["structuredContent"].get("tones").is_none(),
        "a graph invents no tones"
    );
    assert!(
        graph["result"]["structuredContent"].get("slope").is_none(),
        "sin(x) is outside this slope slice"
    );
}

#[test]
fn nested_radicals_are_unsupported_on_the_mcp_face() {
    let open = |x: &str, y: &str| {
        call(
            "save_creation",
            json!({
                "x_expr": x,
                "y_expr": y,
                "tmin": 0.0,
                "tmax": 1.0
            }),
        )
    };
    for (x, y) in [
        ("cos(2*pi*sqrt(sqrt(2))*t)", "sin(2*pi*2*sqrt(sqrt(2))*t)"),
        ("cos(2*pi*sqrt(sqrt(3))*t)", "sin(2*pi*2*sqrt(sqrt(3))*t)"),
        (
            "cos(2*pi*sqrt(sqrt(sqrt(2)))*t)",
            "sin(2*pi*2*sqrt(sqrt(sqrt(2)))*t)",
        ),
    ] {
        let saved = open(x, y);
        assert_eq!(saved["result"]["isError"], false, "{x}: {saved}");
        let structured = &saved["result"]["structuredContent"];
        assert_eq!(structured["closure"]["kind"], "unsupported", "{x}");
        assert!(structured.get("tones").is_none(), "{x}: {structured}");
        let preview = structured["preview"]["render"]
            .as_str()
            .expect("the curve still draws");
        assert!(
            preview.chars().any(|mark| !mark.is_whitespace()),
            "{x} preview was blank"
        );
        let text = saved["result"]["content"][0]["text"]
            .as_str()
            .expect("text");
        assert!(text.contains("closure=unsupported"), "{x}: {text}");
        assert!(!text.contains("hz="), "{x}: {text}");
        assert!(!text.contains("period=sqrt(2)/2"), "{x}: {text}");
    }

    let perfect = open("cos(2*pi*sqrt(sqrt(16))*t)", "sin(2*pi*2*sqrt(sqrt(16))*t)");
    let closure = &perfect["result"]["structuredContent"]["closure"];
    assert_eq!(closure["kind"], "periodic");
    assert_eq!(closure["period"], "1/2");
    assert_eq!(closure["xFrequency"], "2");
    assert_eq!(closure["yFrequency"], "4");

    let half = open("cos(2*pi*sqrt(1/2)*t)", "sin(2*pi*2*sqrt(1/2)*t)");
    assert_eq!(half["result"]["isError"], false, "{half}");
    let closure = &half["result"]["structuredContent"]["closure"];
    assert_eq!(closure["kind"], "periodic");
    assert_eq!(closure["period"], "sqrt(2)");
    assert_eq!(closure["xFrequency"], "sqrt(2)/2");
    assert_eq!(closure["yFrequency"], "sqrt(2)");
    let text = half["result"]["content"][0]["text"].as_str().expect("text");
    assert!(text.contains("sqrt(1/2)"), "{text}");
    assert!(text.contains("2*sqrt(1/2)"), "{text}");
    let root = 2f64.sqrt();
    let tones = &half["result"]["structuredContent"]["tones"];
    let x_hz = tones["voices"][0]["hz"].as_f64().expect("x hz");
    let y_hz = tones["voices"][1]["hz"].as_f64().expect("y hz");
    assert!((x_hz - 110.0 * root / 2.0).abs() < 1e-3, "{x_hz}");
    assert!((y_hz - 110.0 * root).abs() < 1e-3, "{y_hz}");
}

#[test]
fn refused_sing_expression_does_not_award_xp() {
    let file = super::test_state_path("refused-sing-xp");
    let _ = std::fs::remove_file(&file);
    for (id, arguments) in [
        (1, json!({"expr": "zzzzz"})),
        (2, json!({"expr": "y", "reading": "zero"})),
    ] {
        let response = handle_request_with(
            &json!({
                "jsonrpc":"2.0","id":id,"method":"tools/call",
                "params":{"name":"sing_expression","arguments":arguments}
            }),
            &file,
        )
        .expect("refused sing responds");
        assert_eq!(response["result"]["isError"], true, "{response}");
    }
    let plays = std::fs::read_to_string(&file)
        .map(|text| numinous_core::Journey::from_text(&text).plays)
        .unwrap_or(0);
    assert_eq!(plays, 0);
    let sung = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":3,"method":"tools/call",
            "params":{"name":"sing_expression","arguments":{"expr":"sin(x)"}}
        }),
        &file,
    )
    .expect("successful sing responds");
    assert_eq!(sung["result"]["isError"], false, "{sung}");
    assert_eq!(
        numinous_core::Journey::from_text(&std::fs::read_to_string(&file).expect("journey")).plays,
        1
    );
    let _ = std::fs::remove_file(&file);
}

#[test]
fn opening_sin_a_x_reports_its_slope() {
    let saved = call(
        "save_creation",
        json!({"expr": "sin(a*x)", "xmin": -2.0, "xmax": 2.0, "a": 1.0}),
    );
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let structured = &saved["result"]["structuredContent"];
    assert_eq!(structured["slope"]["kind"], "derivative");
    assert_eq!(structured["slope"]["basis"], "symbolic");
    assert_eq!(structured["slope"]["source"], "a*cos(a*x)");
    assert_eq!(structured["next"]["tool"], "fork_creation");
    let num_file = structured["numFile"].as_str().expect("num file");
    assert!(num_file.contains("sin(a*x)"));
    assert!(!num_file.contains("cos"), "{num_file}");
    let text = saved["result"]["content"][0]["text"]
        .as_str()
        .expect("text");
    assert!(
        text.contains("slope basis=symbolic source=a*cos(a*x)"),
        "{text}"
    );

    let opened = call("open_creation", json!({"capsule": num_file}));
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["slope"],
        structured["slope"]
    );
    assert_eq!(
        opened["result"]["structuredContent"]["next"]["tool"],
        "fork_creation"
    );

    let refused = call("save_creation", json!({"expr": "floor(x)"}));
    assert_eq!(refused["result"]["isError"], false, "{refused}");
    assert_eq!(
        refused["result"]["structuredContent"]["slope"],
        json!({"kind": "refused"})
    );

    let opening = call(
        "save_creation",
        json!({"expr": "sin(a*x)+x/3", "xmin": -2.0, "xmax": 2.0, "a": 1.0}),
    );
    assert_eq!(opening["result"]["isError"], false, "{opening}");
    assert_eq!(
        opening["result"]["structuredContent"]["slope"]["source"],
        "a*cos(a*x)+1/3"
    );
    let opening_file = opening["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(opening_file.contains("sin(a*x)+x/3"), "{opening_file}");
    assert!(!opening_file.contains("cos"), "{opening_file}");

    let plain = call("save_creation", json!({"expr": "sin(x)"}));
    assert_eq!(plain["result"]["isError"], false, "{plain}");
    assert!(
        plain["result"]["structuredContent"].get("slope").is_none(),
        "sin(x)"
    );

    let cosine = call(
        "save_creation",
        json!({"expr": "cos(a*x)", "xmin": -2.0, "xmax": 2.0, "a": 1.0}),
    );
    assert_eq!(cosine["result"]["isError"], false, "{cosine}");
    assert_eq!(
        cosine["result"]["structuredContent"]["slope"]["source"],
        "-a*sin(a*x)"
    );
    let cosine_file = cosine["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(cosine_file.contains("cos(a*x)"), "{cosine_file}");
    assert!(!cosine_file.contains("sin"), "{cosine_file}");
    let cosine_plain = call("save_creation", json!({"expr": "cos(x)"}));
    assert!(
        cosine_plain["result"]["structuredContent"]
            .get("slope")
            .is_none(),
        "cos(x)"
    );

    let plotted = call("plot_expression", json!({"expr": "sin(a*x)"}));
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    assert!(
        plotted["result"]["structuredContent"]
            .get("slope")
            .is_none(),
        "a plot is not this reading"
    );
    let sung = call("sing_expression", json!({"expr": "sin(a*x)"}));
    assert_eq!(sung["result"]["isError"], false, "{sung}");
    assert!(
        sung["result"]["structuredContent"].get("slope").is_none(),
        "a song of the source is not this reading"
    );
}

#[test]
fn opening_a_two_term_path_reports_its_partial() {
    let saved = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)",
            "y_expr": "sin(2*pi*t)+0.5*sin(6*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let structured = &saved["result"]["structuredContent"];
    assert_eq!(structured["partial"]["basis"], "sum");
    assert_eq!(structured["partial"]["terms"][0]["frequency"], "1");
    assert_eq!(structured["partial"]["terms"][0]["hz"], 110.0);
    assert_eq!(structured["partial"]["terms"][1]["frequency"], "3");
    assert_eq!(structured["partial"]["terms"][1]["hz"], 330.0);
    assert!(structured.get("slope").is_none(), "{structured}");
    assert!(structured.get("closure").is_none(), "{structured}");
    assert!(structured.get("tones").is_none(), "{structured}");
    assert_eq!(structured["next"]["tool"], "fork_creation");
    let num_file = structured["numFile"].as_str().expect("num file");
    assert!(num_file.contains("cos(2*pi*t)+0.5*cos(6*pi*t)"));
    let text = saved["result"]["content"][0]["text"]
        .as_str()
        .expect("text");
    assert!(text.contains("partial basis=sum"), "{text}");
    assert!(text.contains("term 2 freq=3 hz=330"), "{text}");

    let opened = call("open_creation", json!({"capsule": num_file}));
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["partial"],
        structured["partial"]
    );

    let one_sum = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(one_sum["result"]["isError"], false, "{one_sum}");
    assert_eq!(
        one_sum["result"]["structuredContent"]["partial"]["terms"][0]["frequency"],
        "1"
    );
    assert_eq!(
        one_sum["result"]["structuredContent"]["partial"]["terms"][1]["frequency"],
        "3"
    );
    assert_eq!(
        one_sum["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        one_sum["result"]["structuredContent"]["partial"]["terms"][0]["hz"],
        110.0
    );
    assert_eq!(
        one_sum["result"]["structuredContent"]["partial"]["terms"][1]["hz"],
        330.0
    );
    assert!(
        one_sum["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{one_sum}"
    );
    assert!(
        one_sum["result"]["structuredContent"]
            .get("tones")
            .is_none(),
        "{one_sum}"
    );
    assert!(
        one_sum["result"]["structuredContent"]
            .get("slope")
            .is_none(),
        "{one_sum}"
    );
    let one_file = one_sum["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(
        one_file.contains("cos(2*pi*t)+0.5*cos(6*pi*t)"),
        "{one_file}"
    );
    assert!(one_file.contains("sin(2*pi*t)"), "{one_file}");
    assert!(!one_file.contains("PARTIAL"), "{one_file}");
    let opened_one = call("open_creation", json!({"capsule": one_file}));
    assert_eq!(opened_one["result"]["isError"], false, "{opened_one}");
    assert_eq!(
        opened_one["result"]["structuredContent"]["partial"],
        one_sum["result"]["structuredContent"]["partial"]
    );

    let three = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(three["result"]["isError"], false, "{three}");
    assert_eq!(
        three["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        three["result"]["structuredContent"]["partial"]["terms"][2]["frequency"],
        "5"
    );
    assert_eq!(
        three["result"]["structuredContent"]["partial"]["terms"][2]["hz"],
        550.0
    );
    assert!(
        three["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{three}"
    );
    let three_file = three["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(
        three_file.contains("cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)"),
        "{three_file}"
    );
    assert!(!three_file.contains("PARTIAL"), "{three_file}");
    let opened_three = call("open_creation", json!({"capsule": three_file}));
    assert_eq!(opened_three["result"]["isError"], false, "{opened_three}");
    assert_eq!(
        opened_three["result"]["structuredContent"]["partial"],
        three["result"]["structuredContent"]["partial"]
    );

    let four = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(four["result"]["isError"], false, "{four}");
    assert_eq!(
        four["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        four["result"]["structuredContent"]["partial"]["terms"][3]["frequency"],
        "7"
    );
    assert_eq!(
        four["result"]["structuredContent"]["partial"]["terms"][3]["hz"],
        770.0
    );
    assert!(
        four["result"]["structuredContent"].get("closure").is_none(),
        "{four}"
    );
    let four_file = four["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(four_file.contains("0.25*cos(14*pi*t)"), "{four_file}");
    assert!(!four_file.contains("PARTIAL"), "{four_file}");
    let opened_four = call("open_creation", json!({"capsule": four_file}));
    assert_eq!(opened_four["result"]["isError"], false, "{opened_four}");
    assert_eq!(
        opened_four["result"]["structuredContent"]["partial"],
        four["result"]["structuredContent"]["partial"]
    );

    let five = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(five["result"]["isError"], false, "{five}");
    assert_eq!(
        five["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        five["result"]["structuredContent"]["partial"]["terms"][4]["frequency"],
        "9"
    );
    assert_eq!(
        five["result"]["structuredContent"]["partial"]["terms"][4]["hz"],
        990.0
    );
    assert!(
        five["result"]["structuredContent"].get("closure").is_none(),
        "{five}"
    );
    let five_file = five["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(five_file.contains("0.25*cos(18*pi*t)"), "{five_file}");
    assert!(!five_file.contains("PARTIAL"), "{five_file}");
    let opened_five = call("open_creation", json!({"capsule": five_file}));
    assert_eq!(opened_five["result"]["isError"], false, "{opened_five}");
    assert_eq!(
        opened_five["result"]["structuredContent"]["partial"],
        five["result"]["structuredContent"]["partial"]
    );

    let six = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(six["result"]["isError"], false, "{six}");
    assert_eq!(
        six["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        six["result"]["structuredContent"]["partial"]["terms"][5]["frequency"],
        "11"
    );
    assert_eq!(
        six["result"]["structuredContent"]["partial"]["terms"][5]["hz"],
        1210.0
    );
    assert!(
        six["result"]["structuredContent"].get("closure").is_none(),
        "{six}"
    );
    let six_file = six["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(six_file.contains("0.25*cos(22*pi*t)"), "{six_file}");
    assert!(!six_file.contains("PARTIAL"), "{six_file}");
    let opened_six = call("open_creation", json!({"capsule": six_file}));
    assert_eq!(opened_six["result"]["isError"], false, "{opened_six}");
    assert_eq!(
        opened_six["result"]["structuredContent"]["partial"],
        six["result"]["structuredContent"]["partial"]
    );

    let seven = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(seven["result"]["isError"], false, "{seven}");
    assert_eq!(
        seven["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        seven["result"]["structuredContent"]["partial"]["terms"][6]["frequency"],
        "13"
    );
    assert_eq!(
        seven["result"]["structuredContent"]["partial"]["terms"][6]["hz"],
        1430.0
    );
    assert!(
        seven["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{seven}"
    );
    let seven_file = seven["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(seven_file.contains("0.25*cos(26*pi*t)"), "{seven_file}");
    assert!(!seven_file.contains("PARTIAL"), "{seven_file}");
    let opened_seven = call("open_creation", json!({"capsule": seven_file}));
    assert_eq!(opened_seven["result"]["isError"], false, "{opened_seven}");
    assert_eq!(
        opened_seven["result"]["structuredContent"]["partial"],
        seven["result"]["structuredContent"]["partial"]
    );

    let eight = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(eight["result"]["isError"], false, "{eight}");
    assert_eq!(
        eight["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        eight["result"]["structuredContent"]["partial"]["terms"][7]["frequency"],
        "15"
    );
    assert_eq!(
        eight["result"]["structuredContent"]["partial"]["terms"][7]["hz"],
        1650.0
    );
    assert!(
        eight["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{eight}"
    );
    let eight_file = eight["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(eight_file.contains("0.25*cos(30*pi*t)"), "{eight_file}");
    assert!(!eight_file.contains("PARTIAL"), "{eight_file}");
    let opened_eight = call("open_creation", json!({"capsule": eight_file}));
    assert_eq!(opened_eight["result"]["isError"], false, "{opened_eight}");
    assert_eq!(
        opened_eight["result"]["structuredContent"]["partial"],
        eight["result"]["structuredContent"]["partial"]
    );

    let nine = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(nine["result"]["isError"], false, "{nine}");
    assert_eq!(
        nine["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        nine["result"]["structuredContent"]["partial"]["terms"][8]["frequency"],
        "17"
    );
    assert_eq!(
        nine["result"]["structuredContent"]["partial"]["terms"][8]["hz"],
        1870.0
    );
    assert!(
        nine["result"]["structuredContent"].get("closure").is_none(),
        "{nine}"
    );
    let nine_file = nine["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(nine_file.contains("0.25*cos(34*pi*t)"), "{nine_file}");
    assert!(!nine_file.contains("PARTIAL"), "{nine_file}");
    let opened_nine = call("open_creation", json!({"capsule": nine_file}));
    assert_eq!(opened_nine["result"]["isError"], false, "{opened_nine}");
    assert_eq!(
        opened_nine["result"]["structuredContent"]["partial"],
        nine["result"]["structuredContent"]["partial"]
    );

    let ten = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(ten["result"]["isError"], false, "{ten}");
    assert_eq!(
        ten["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        ten["result"]["structuredContent"]["partial"]["terms"][9]["frequency"],
        "19"
    );
    assert_eq!(
        ten["result"]["structuredContent"]["partial"]["terms"][9]["hz"],
        2090.0
    );
    assert!(
        ten["result"]["structuredContent"].get("closure").is_none(),
        "{ten}"
    );
    let ten_file = ten["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(ten_file.contains("0.25*cos(38*pi*t)"), "{ten_file}");
    assert!(!ten_file.contains("PARTIAL"), "{ten_file}");
    let opened_ten = call("open_creation", json!({"capsule": ten_file}));
    assert_eq!(opened_ten["result"]["isError"], false, "{opened_ten}");
    assert_eq!(
        opened_ten["result"]["structuredContent"]["partial"],
        ten["result"]["structuredContent"]["partial"]
    );

    let eleven = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)+0.25*cos(42*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(eleven["result"]["isError"], false, "{eleven}");
    assert_eq!(
        eleven["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        eleven["result"]["structuredContent"]["partial"]["terms"][10]["frequency"],
        "21"
    );
    assert_eq!(
        eleven["result"]["structuredContent"]["partial"]["terms"][10]["hz"],
        2310.0
    );
    assert!(
        eleven["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{eleven}"
    );
    assert!(
        eleven["result"]["structuredContent"].get("slope").is_none(),
        "{eleven}"
    );
    let eleven_file = eleven["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(eleven_file.contains("0.25*cos(42*pi*t)"), "{eleven_file}");
    assert!(!eleven_file.contains("PARTIAL"), "{eleven_file}");
    let opened_eleven = call("open_creation", json!({"capsule": eleven_file}));
    assert_eq!(opened_eleven["result"]["isError"], false, "{opened_eleven}");
    assert_eq!(
        opened_eleven["result"]["structuredContent"]["partial"],
        eleven["result"]["structuredContent"]["partial"]
    );

    let twelve = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)+0.25*cos(42*pi*t)+0.25*cos(46*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(twelve["result"]["isError"], false, "{twelve}");
    assert_eq!(
        twelve["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        twelve["result"]["structuredContent"]["partial"]["terms"][11]["frequency"],
        "23"
    );
    assert_eq!(
        twelve["result"]["structuredContent"]["partial"]["terms"][11]["hz"],
        2530.0
    );
    assert!(
        twelve["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{twelve}"
    );
    assert!(
        twelve["result"]["structuredContent"].get("slope").is_none(),
        "{twelve}"
    );
    let twelve_file = twelve["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(twelve_file.contains("0.25*cos(46*pi*t)"), "{twelve_file}");
    assert!(!twelve_file.contains("PARTIAL"), "{twelve_file}");
    let opened_twelve = call("open_creation", json!({"capsule": twelve_file}));
    assert_eq!(opened_twelve["result"]["isError"], false, "{opened_twelve}");
    assert_eq!(
        opened_twelve["result"]["structuredContent"]["partial"],
        twelve["result"]["structuredContent"]["partial"]
    );

    let thirteen = call(
        "save_creation",
        json!({
            "x_expr": "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "y_expr": "sin(2*pi*t)",
            "tmin": 0.0,
            "tmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(thirteen["result"]["isError"], false, "{thirteen}");
    assert!(
        thirteen["result"]["structuredContent"]
            .get("partial")
            .is_none(),
        "{thirteen}"
    );

    let plain = call(
        "save_creation",
        json!({"x_expr": "cos(2*pi*t)", "y_expr": "sin(2*pi*t)", "tmin": 0.0, "tmax": 1.0}),
    );
    assert_eq!(plain["result"]["isError"], false, "{plain}");
    assert!(
        plain["result"]["structuredContent"]
            .get("partial")
            .is_none(),
        "{plain}"
    );

    let plotted = call(
        "plot_expression",
        json!({
            "x_expr": "cos(2*pi*t)+0.5*cos(6*pi*t)",
            "y_expr": "sin(2*pi*t)+0.5*sin(6*pi*t)"
        }),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    assert!(
        plotted["result"]["structuredContent"]
            .get("partial")
            .is_none(),
        "a plot is not this reading"
    );
}

#[test]
fn opening_a_two_oscillator_graph_reports_its_partial() {
    let saved = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(saved["result"]["isError"], false, "{saved}");
    let structured = &saved["result"]["structuredContent"];
    assert_eq!(structured["partial"]["basis"], "sum");
    assert_eq!(structured["partial"]["terms"][0]["frequency"], "1");
    assert_eq!(structured["partial"]["terms"][0]["hz"], 110.0);
    assert_eq!(structured["partial"]["terms"][1]["frequency"], "3");
    assert_eq!(structured["partial"]["terms"][1]["hz"], 330.0);
    assert!(structured.get("slope").is_none(), "{structured}");
    assert!(structured.get("closure").is_none(), "{structured}");
    assert!(structured.get("tones").is_none(), "{structured}");
    assert_eq!(structured["next"]["tool"], "fork_creation");
    let num_file = structured["numFile"].as_str().expect("num file");
    assert!(num_file.contains("sin(2*pi*x)+0.5*sin(6*pi*x)"));
    assert!(!num_file.contains("PARTIAL"));
    let text = saved["result"]["content"][0]["text"]
        .as_str()
        .expect("text");
    assert!(text.contains("partial basis=sum"), "{text}");
    assert!(text.contains("term 2 freq=3 hz=330"), "{text}");

    let opened = call("open_creation", json!({"capsule": num_file}));
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["partial"],
        structured["partial"]
    );

    let alone = call(
        "save_creation",
        json!({"expr": "sin(2*pi*x)", "xmin": 0.0, "xmax": 1.0, "a": 1.0}),
    );
    assert_eq!(alone["result"]["isError"], false, "{alone}");
    assert!(
        alone["result"]["structuredContent"]
            .get("partial")
            .is_none(),
        "{alone}"
    );

    let three = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(three["result"]["isError"], false, "{three}");
    assert_eq!(
        three["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        three["result"]["structuredContent"]["partial"]["terms"][2]["frequency"],
        "5"
    );
    assert_eq!(
        three["result"]["structuredContent"]["partial"]["terms"][2]["hz"],
        550.0
    );
    assert!(
        three["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{three}"
    );
    assert!(
        three["result"]["structuredContent"].get("slope").is_none(),
        "{three}"
    );
    let three_file = three["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(three_file.contains("0.25*sin(10*pi*x)"), "{three_file}");
    assert!(!three_file.contains("PARTIAL"), "{three_file}");
    let opened_three = call("open_creation", json!({"capsule": three_file}));
    assert_eq!(opened_three["result"]["isError"], false, "{opened_three}");
    assert_eq!(
        opened_three["result"]["structuredContent"]["partial"],
        three["result"]["structuredContent"]["partial"]
    );

    let four = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(four["result"]["isError"], false, "{four}");
    assert_eq!(
        four["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        four["result"]["structuredContent"]["partial"]["terms"][3]["frequency"],
        "7"
    );
    assert_eq!(
        four["result"]["structuredContent"]["partial"]["terms"][3]["hz"],
        770.0
    );
    assert!(
        four["result"]["structuredContent"].get("closure").is_none(),
        "{four}"
    );
    assert!(
        four["result"]["structuredContent"].get("slope").is_none(),
        "{four}"
    );
    let four_file = four["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(four_file.contains("0.25*sin(14*pi*x)"), "{four_file}");
    assert!(!four_file.contains("PARTIAL"), "{four_file}");
    let opened_four = call("open_creation", json!({"capsule": four_file}));
    assert_eq!(opened_four["result"]["isError"], false, "{opened_four}");
    assert_eq!(
        opened_four["result"]["structuredContent"]["partial"],
        four["result"]["structuredContent"]["partial"]
    );

    let five = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(five["result"]["isError"], false, "{five}");
    assert_eq!(
        five["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        five["result"]["structuredContent"]["partial"]["terms"][4]["frequency"],
        "9"
    );
    assert_eq!(
        five["result"]["structuredContent"]["partial"]["terms"][4]["hz"],
        990.0
    );
    assert!(
        five["result"]["structuredContent"].get("closure").is_none(),
        "{five}"
    );
    assert!(
        five["result"]["structuredContent"].get("slope").is_none(),
        "{five}"
    );
    let five_file = five["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(five_file.contains("0.25*sin(18*pi*x)"), "{five_file}");
    assert!(!five_file.contains("PARTIAL"), "{five_file}");
    let opened_five = call("open_creation", json!({"capsule": five_file}));
    assert_eq!(opened_five["result"]["isError"], false, "{opened_five}");
    assert_eq!(
        opened_five["result"]["structuredContent"]["partial"],
        five["result"]["structuredContent"]["partial"]
    );

    let six = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(six["result"]["isError"], false, "{six}");
    assert_eq!(
        six["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        six["result"]["structuredContent"]["partial"]["terms"][5]["frequency"],
        "11"
    );
    assert_eq!(
        six["result"]["structuredContent"]["partial"]["terms"][5]["hz"],
        1210.0
    );
    assert!(
        six["result"]["structuredContent"].get("closure").is_none(),
        "{six}"
    );
    assert!(
        six["result"]["structuredContent"].get("slope").is_none(),
        "{six}"
    );
    let six_file = six["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(six_file.contains("0.25*sin(22*pi*x)"), "{six_file}");
    assert!(!six_file.contains("PARTIAL"), "{six_file}");
    let opened_six = call("open_creation", json!({"capsule": six_file}));
    assert_eq!(opened_six["result"]["isError"], false, "{opened_six}");
    assert_eq!(
        opened_six["result"]["structuredContent"]["partial"],
        six["result"]["structuredContent"]["partial"]
    );

    let seven = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(seven["result"]["isError"], false, "{seven}");
    assert_eq!(
        seven["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        seven["result"]["structuredContent"]["partial"]["terms"][6]["frequency"],
        "13"
    );
    assert_eq!(
        seven["result"]["structuredContent"]["partial"]["terms"][6]["hz"],
        1430.0
    );
    assert!(
        seven["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{seven}"
    );
    assert!(
        seven["result"]["structuredContent"].get("slope").is_none(),
        "{seven}"
    );
    let seven_file = seven["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(seven_file.contains("0.25*sin(26*pi*x)"), "{seven_file}");
    assert!(!seven_file.contains("PARTIAL"), "{seven_file}");
    let opened_seven = call("open_creation", json!({"capsule": seven_file}));
    assert_eq!(opened_seven["result"]["isError"], false, "{opened_seven}");
    assert_eq!(
        opened_seven["result"]["structuredContent"]["partial"],
        seven["result"]["structuredContent"]["partial"]
    );

    let eight = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(eight["result"]["isError"], false, "{eight}");
    assert_eq!(
        eight["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        eight["result"]["structuredContent"]["partial"]["terms"][7]["frequency"],
        "15"
    );
    assert_eq!(
        eight["result"]["structuredContent"]["partial"]["terms"][7]["hz"],
        1650.0
    );
    assert!(
        eight["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{eight}"
    );
    assert!(
        eight["result"]["structuredContent"].get("slope").is_none(),
        "{eight}"
    );
    let eight_file = eight["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(eight_file.contains("0.25*sin(30*pi*x)"), "{eight_file}");
    assert!(!eight_file.contains("PARTIAL"), "{eight_file}");
    let opened_eight = call("open_creation", json!({"capsule": eight_file}));
    assert_eq!(opened_eight["result"]["isError"], false, "{opened_eight}");
    assert_eq!(
        opened_eight["result"]["structuredContent"]["partial"],
        eight["result"]["structuredContent"]["partial"]
    );

    let nine = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(nine["result"]["isError"], false, "{nine}");
    assert_eq!(
        nine["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        nine["result"]["structuredContent"]["partial"]["terms"][8]["frequency"],
        "17"
    );
    assert_eq!(
        nine["result"]["structuredContent"]["partial"]["terms"][8]["hz"],
        1870.0
    );
    assert!(
        nine["result"]["structuredContent"].get("closure").is_none(),
        "{nine}"
    );
    assert!(
        nine["result"]["structuredContent"].get("slope").is_none(),
        "{nine}"
    );
    let nine_file = nine["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(nine_file.contains("0.25*sin(34*pi*x)"), "{nine_file}");
    assert!(!nine_file.contains("PARTIAL"), "{nine_file}");
    let opened_nine = call("open_creation", json!({"capsule": nine_file}));
    assert_eq!(opened_nine["result"]["isError"], false, "{opened_nine}");
    assert_eq!(
        opened_nine["result"]["structuredContent"]["partial"],
        nine["result"]["structuredContent"]["partial"]
    );

    let ten = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(ten["result"]["isError"], false, "{ten}");
    assert_eq!(
        ten["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        ten["result"]["structuredContent"]["partial"]["terms"][9]["frequency"],
        "19"
    );
    assert_eq!(
        ten["result"]["structuredContent"]["partial"]["terms"][9]["hz"],
        2090.0
    );
    assert!(
        ten["result"]["structuredContent"].get("closure").is_none(),
        "{ten}"
    );
    assert!(
        ten["result"]["structuredContent"].get("slope").is_none(),
        "{ten}"
    );
    let ten_file = ten["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(ten_file.contains("0.25*sin(38*pi*x)"), "{ten_file}");
    assert!(!ten_file.contains("PARTIAL"), "{ten_file}");
    let opened_ten = call("open_creation", json!({"capsule": ten_file}));
    assert_eq!(opened_ten["result"]["isError"], false, "{opened_ten}");
    assert_eq!(
        opened_ten["result"]["structuredContent"]["partial"],
        ten["result"]["structuredContent"]["partial"]
    );

    let eleven = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)+0.25*sin(42*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(eleven["result"]["isError"], false, "{eleven}");
    assert_eq!(
        eleven["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        eleven["result"]["structuredContent"]["partial"]["terms"][10]["frequency"],
        "21"
    );
    assert_eq!(
        eleven["result"]["structuredContent"]["partial"]["terms"][10]["hz"],
        2310.0
    );
    assert!(
        eleven["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{eleven}"
    );
    assert!(
        eleven["result"]["structuredContent"].get("slope").is_none(),
        "{eleven}"
    );
    let eleven_file = eleven["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(eleven_file.contains("0.25*sin(42*pi*x)"), "{eleven_file}");
    assert!(!eleven_file.contains("PARTIAL"), "{eleven_file}");
    let opened_eleven = call("open_creation", json!({"capsule": eleven_file}));
    assert_eq!(opened_eleven["result"]["isError"], false, "{opened_eleven}");
    assert_eq!(
        opened_eleven["result"]["structuredContent"]["partial"],
        eleven["result"]["structuredContent"]["partial"]
    );

    let twelve = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)+0.25*sin(42*pi*x)+0.25*sin(46*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(twelve["result"]["isError"], false, "{twelve}");
    assert_eq!(
        twelve["result"]["structuredContent"]["partial"]["basis"],
        "sum"
    );
    assert_eq!(
        twelve["result"]["structuredContent"]["partial"]["terms"][11]["frequency"],
        "23"
    );
    assert_eq!(
        twelve["result"]["structuredContent"]["partial"]["terms"][11]["hz"],
        2530.0
    );
    assert!(
        twelve["result"]["structuredContent"]
            .get("closure")
            .is_none(),
        "{twelve}"
    );
    assert!(
        twelve["result"]["structuredContent"].get("slope").is_none(),
        "{twelve}"
    );
    let twelve_file = twelve["result"]["structuredContent"]["numFile"]
        .as_str()
        .expect("num file");
    assert!(twelve_file.contains("0.25*sin(46*pi*x)"), "{twelve_file}");
    assert!(!twelve_file.contains("PARTIAL"), "{twelve_file}");
    let opened_twelve = call("open_creation", json!({"capsule": twelve_file}));
    assert_eq!(opened_twelve["result"]["isError"], false, "{opened_twelve}");
    assert_eq!(
        opened_twelve["result"]["structuredContent"]["partial"],
        twelve["result"]["structuredContent"]["partial"]
    );

    let thirteen = call(
        "save_creation",
        json!({
            "expr": "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
            "xmin": 0.0,
            "xmax": 1.0,
            "a": 1.0
        }),
    );
    assert_eq!(thirteen["result"]["isError"], false, "{thirteen}");
    assert!(
        thirteen["result"]["structuredContent"]
            .get("partial")
            .is_none(),
        "{thirteen}"
    );

    let slope = call(
        "save_creation",
        json!({"expr": "sin(a*x)+x/3", "xmin": -2.0, "xmax": 2.0, "a": 1.0}),
    );
    assert_eq!(slope["result"]["isError"], false, "{slope}");
    assert!(
        slope["result"]["structuredContent"]
            .get("partial")
            .is_none(),
        "{slope}"
    );
    assert_eq!(
        slope["result"]["structuredContent"]["slope"]["source"],
        "a*cos(a*x)+1/3"
    );

    let plotted = call(
        "plot_expression",
        json!({"expr": "sin(2*pi*x)+0.5*sin(6*pi*x)"}),
    );
    assert_eq!(plotted["result"]["isError"], false, "{plotted}");
    assert!(
        plotted["result"]["structuredContent"]
            .get("partial")
            .is_none(),
        "a plot is not this reading"
    );
    let sung = call(
        "sing_expression",
        json!({"expr": "sin(2*pi*x)+0.5*sin(6*pi*x)"}),
    );
    assert_eq!(sung["result"]["isError"], false, "{sung}");
    assert!(
        sung["result"]["structuredContent"].get("partial").is_none(),
        "a song of the source is not this reading"
    );
}

#[test]
fn studying_lissajous_names_the_returning_home_construction() {
    let studied = call(
        "study_room",
        json!({"room": "lissajous", "depth": "mathematics"}),
    );
    assert_eq!(studied["result"]["isError"], false, "{studied}");
    let structured = &studied["result"]["structuredContent"];
    assert_eq!(structured["room"], "lissajous");
    let construction = &structured["construction"];
    assert_eq!(
        construction,
        &super::room_tools::returning_home_construction()
    );
    let next = &construction["next"];
    let listed = call(
        next["tool"].as_str().expect("followable tool"),
        next["arguments"].clone(),
    );
    assert_eq!(listed["result"]["isError"], false, "{listed}");
    let listed = &listed["result"]["structuredContent"];
    assert_eq!(listed["discovery"], "experiments");
    assert_eq!(listed["family"], "returning-home");
    assert_eq!(listed["experimentCount"], 4);

    let other = call(
        "study_room",
        json!({"room": "times-tables", "depth": "mathematics"}),
    );
    assert_eq!(other["result"]["isError"], false, "{other}");
    assert!(
        other["result"]["structuredContent"]
            .get("construction")
            .is_none()
    );
}

#[test]
fn a_remembered_room_cues_a_choice_without_opening_private_text() {
    let journal = super::journal_path();
    numinous_core::remove_persisted_file(&journal).ok();
    numinous_core::record_journal_file(
        &journal,
        numinous_core::JournalRecord {
            recorded_at_utc: 10,
            event_at_utc: 5,
            source: numinous_core::JOURNAL_SOURCE_SELF_AUTHORED,
            kind: "encounter",
            subject: "kepler-areas",
            text: "A private note about equal areas",
            affect: Some("quiet wonder"),
        },
    )
    .expect("record remembered room");
    let request = |mode: Option<&str>| {
        let mut arguments = json!({"id":"kepler-laws"});
        if let Some(mode) = mode {
            arguments["response_mode"] = json!(mode);
        }
        handle_request(&json!({
            "jsonrpc":"2.0","id":11,"method":"tools/call",
            "params":{"name":"describe_room","arguments":arguments}
        }))
        .expect("tools/call must respond")
    };
    let full = request(None);
    let compact = request(Some("compact"));
    assert_eq!(
        full["result"]["structuredContent"],
        compact["result"]["structuredContent"]
    );
    let structured = &full["result"]["structuredContent"];
    assert_eq!(structured["room"], "kepler-laws");
    assert_eq!(structured["journalCue"]["status"], "remembered");
    assert_eq!(structured["journalCue"]["contentsReturned"], false);
    assert_eq!(structured["journalCue"]["next"]["tool"], "workspace");
    assert_eq!(
        structured["journalCue"]["next"]["arguments"],
        json!({"op":"retrieve","room":"kepler-laws"})
    );
    let wire = serde_json::to_string(&full).expect("serialize response");
    for private in [
        "A private note about equal areas",
        "quiet wonder",
        "self-authored",
    ] {
        assert!(
            !wire.contains(private),
            "private journal field leaked: {private}"
        );
    }
    assert!(
        full["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|text| text.contains("local player profile"))
    );
    assert!(
        compact["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|text| text.contains("no journal text was opened"))
    );
    numinous_core::erase_journal_file(&journal).expect("erase journal");
    let forgotten = request(None);
    assert!(
        forgotten["result"]["structuredContent"]
            .get("journalCue")
            .is_none()
    );
}

#[test]
fn every_room_supports_structured_describe_reveal_and_listen() {
    let journey = std::env::temp_dir().join(format!(
        "numinous-mcp-structured-catalog-{}.txt",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&journey);
    let rooms = numinous_core::all_rooms();
    assert_eq!(rooms.len(), numinous_core::ROOM_CATALOG.len());
    let mut earned = numinous_core::Journey::default();
    for room in &rooms {
        earned.visit(room.meta().id);
        earned.consolidate(room.meta().id);
    }
    std::fs::write(&journey, earned.to_text()).expect("earned journey");

    for room in rooms {
        let meta = room.meta();
        let args = json!({ "id": meta.id });

        let described = super::describe_room_tool(&args, &journey);
        assert_eq!(described["isError"], false, "describe {}", meta.id);
        let description = &described["structuredContent"];
        assert_eq!(description["room"], meta.id, "describe {}", meta.id);
        assert_eq!(description["title"], meta.title, "describe {}", meta.id);
        assert_eq!(description["wing"], meta.wing, "describe {}", meta.id);
        assert!(description["action"].is_string(), "describe {}", meta.id);
        assert_eq!(
            description["goal"],
            json!(room.goal()),
            "describe {}",
            meta.id
        );
        assert_eq!(description["blurb"], meta.blurb, "describe {}", meta.id);
        assert!(description.get("reveal").is_none(), "describe {}", meta.id);
        assert!(
            description.get("deep_cuts").is_none(),
            "describe {}",
            meta.id
        );

        let revealed = super::reveal_room_tool(&args, &journey);
        assert_eq!(revealed["isError"], false, "reveal {}", meta.id);
        let revelation = &revealed["structuredContent"];
        assert_eq!(revelation["room"], meta.id, "reveal {}", meta.id);
        assert_eq!(revelation["title"], meta.title, "reveal {}", meta.id);
        assert_eq!(revelation["reveal"], room.reveal(), "reveal {}", meta.id);
        assert!(revelation["deep_cuts"].is_array(), "reveal {}", meta.id);

        let listened = super::listen_room_tool(&args);
        assert_eq!(listened["isError"], false, "listen {}", meta.id);
        let sound = &listened["structuredContent"];
        assert_eq!(sound["room"], meta.id, "listen {}", meta.id);
        assert_eq!(sound["title"], meta.title, "listen {}", meta.id);
        assert_eq!(sound["t"], 0.0, "listen {}", meta.id);
        assert_eq!(sound["variation"], 0, "listen {}", meta.id);
        assert!(sound["duration_seconds"].is_number(), "listen {}", meta.id);
        assert!(sound["motif"].is_object(), "ambient motif {}", meta.id);
        assert!(sound["ambient_bed"].is_object(), "ambient bed {}", meta.id);
        assert_eq!(
            sound["ambient_bed"]["event_count"],
            room.motif()
                .expect("catalog rooms have motifs")
                .arrangement()
                .notes
                .len(),
            "ambient bed {}",
            meta.id
        );
        assert_eq!(
            sound["ambient_bed"]["events_included"], false,
            "ambient bed {}",
            meta.id
        );
        let notes = sound["notes"]
            .as_array()
            .expect("bounded sonification notes");
        assert_eq!(
            sound["sound_roles"]["ambient_motif"]["field"], "motif",
            "listen {}",
            meta.id
        );
        assert_eq!(
            sound["sound_roles"]["ambient_arrangement"]["field"], "ambient_bed",
            "listen {}",
            meta.id
        );
        assert_eq!(
            sound["sound_roles"]["mathematical_sonification"]["field"], "notes",
            "listen {}",
            meta.id
        );
        assert!(notes.len() <= 64, "listen {}", meta.id);
        assert_eq!(
            sound["returned_note_count"],
            notes.len(),
            "listen {}",
            meta.id
        );
        let note_count = sound["note_count"].as_u64().expect("note count") as usize;
        assert!(note_count >= notes.len(), "listen {}", meta.id);
        assert_eq!(sound["truncated"], note_count > 64, "listen {}", meta.id);
        assert!(notes.iter().all(|note| {
            note["index"].is_u64()
                && note["frequency_hz"].is_number()
                && note["name"].is_string()
                && note["start_seconds"].is_number()
                && note["duration_seconds"].is_number()
                && note["amplitude"].is_number()
        }));
    }

    let _ = std::fs::remove_file(journey);
}

#[test]
fn every_cult_cut_is_reachable_at_the_level_cap() {
    let path =
        std::env::temp_dir().join(format!("numinous-mcp-deep-cuts-{}.txt", std::process::id()));
    let mut journey = numinous_core::Journey {
        plays: numinous_core::Journey::MAX_PLAY_SPARKS,
        wins: numinous_core::Journey::MAX_WIN_SPARKS,
        secrets: 100,
        ..Default::default()
    };
    for i in 0..256 {
        journey.visit(&format!("room-{i}"));
    }
    journey.visit("cult-of-pi");
    assert_eq!(journey.level(), numinous_core::MAX_LEVEL);
    std::fs::write(&path, journey.to_text()).expect("journey");
    let resp = handle_request_with(
        &json!({
            "jsonrpc":"2.0","id":111,"method":"tools/call",
            "params":{"name":"reveal_room","arguments":{"id":"cult-of-pi"}}
        }),
        &path,
    )
    .expect("tools/call must respond");
    let text = resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        text.contains("Feynman point"),
        "third cut is reachable: {text}"
    );
    assert!(!text.contains("4294967295"), "no sentinel leaks: {text}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn describe_room_without_id_is_a_guiding_error() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":12,"method":"tools/call",
        "params":{"name":"describe_room","arguments":{}}
    }))
    .expect("tools/call must respond");
    assert_eq!(resp["result"]["isError"], true);
}

#[test]
fn unknown_tool_is_a_jsonrpc_error() {
    let resp = handle_request(&json!({
        "jsonrpc":"2.0","id":13,"method":"tools/call",
        "params":{"name":"no-such-tool"}
    }))
    .expect("tools/call must respond");
    assert_eq!(resp["error"]["code"], -32602);
}

#[test]
fn tools_call_without_params_is_an_error() {
    let resp = handle_request(&json!({"jsonrpc":"2.0","id":14,"method":"tools/call"}))
        .expect("tools/call must respond");
    assert_eq!(resp["error"]["code"], -32602);
}

#[test]
fn every_mcp_tool_property_has_a_description() {
    let catalog = crate::tools_catalog();
    let tools = catalog["tools"].as_array().expect("tools list");
    assert!(!tools.is_empty());
    let mut missing = Vec::new();
    for tool in tools {
        let tool_name = tool["name"].as_str().unwrap_or("<unnamed>");
        if let Some(props) = tool["inputSchema"]["properties"].as_object() {
            for (prop_name, prop_schema) in props {
                let desc = prop_schema
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if desc.trim().is_empty() {
                    missing.push(format!("{tool_name}.{prop_name}"));
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "top-level MCP tool properties missing descriptions: {missing:?}"
    );
}

#[test]
fn nim_fifteen_and_hackenbush_report_extra_entries_after_game_ends() {
    // Nim: winning history on seed 1, with and without trailing entries.
    let mut heaps = numinous_core::nim::new_game(1);
    let mut winning_moves: Vec<Value> = Vec::new();
    loop {
        let (heap, take) = numinous_core::nim::order_move(&heaps);
        winning_moves.push(json!([heap + 1, take]));
        assert!(numinous_core::nim::apply(&mut heaps, heap, take));
        if numinous_core::nim::finished(&heaps) {
            break;
        }
        let (oheap, otake) = numinous_core::nim::order_move(&heaps);
        assert!(numinous_core::nim::apply(&mut heaps, oheap, otake));
    }
    let clean_nim = handle_request(&json!({
        "jsonrpc":"2.0","id":901,"method":"tools/call",
        "params":{"name":"nim","arguments":{"seed":1,"moves":winning_moves}}
    }))
    .expect("clean nim");
    assert_eq!(clean_nim["result"]["structuredContent"]["won"], true);
    assert!(
        clean_nim["result"]["structuredContent"]
            .get("ignoredMoves")
            .is_none()
    );

    let mut padded_nim = winning_moves.clone();
    padded_nim.push(json!([2, 9]));
    padded_nim.push(json!([1, 1]));
    let extra_nim = handle_request(&json!({
        "jsonrpc":"2.0","id":902,"method":"tools/call",
        "params":{"name":"nim","arguments":{"seed":1,"moves":padded_nim}}
    }))
    .expect("padded nim");
    assert_eq!(extra_nim["result"]["structuredContent"]["won"], true);
    assert_eq!(extra_nim["result"]["structuredContent"]["ignoredMoves"], 2);
    assert!(
        extra_nim["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Moves skipped after the game ended: 2.")
    );

    // Fifteen: 5 calls unchanged; 6th call reported.
    let clean_fifteen = handle_request(&json!({
        "jsonrpc":"2.0","id":903,"method":"tools/call",
        "params":{"name":"fifteen","arguments":{"seed":1,"calls":["S","S","S","S","S"]}}
    }))
    .expect("clean fifteen");
    assert!(
        clean_fifteen["result"]["structuredContent"]
            .get("ignoredCalls")
            .is_none()
    );

    let extra_fifteen = handle_request(&json!({
        "jsonrpc":"2.0","id":904,"method":"tools/call",
        "params":{"name":"fifteen","arguments":{"seed":1,"calls":["S","S","S","S","S","U","S"]}}
    }))
    .expect("extra fifteen");
    assert_eq!(extra_fifteen["result"]["structuredContent"]["rounds"], 5);
    assert_eq!(
        extra_fifteen["result"]["structuredContent"]["ignoredCalls"],
        2
    );
    assert!(
        extra_fifteen["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Calls skipped after the deal ended: 2.")
    );

    // Hackenbush: play until terminal, then append a trailing move.
    let mut stalks = numinous_core::hackenbush::new_garden(1);
    let mut hb_moves: Vec<Value> = Vec::new();
    while numinous_core::hackenbush::can_move(&stalks, numinous_core::hackenbush::Color::Red) {
        let (si, sh) = stalks
            .iter()
            .enumerate()
            .find_map(|(i, stalk)| {
                stalk
                    .iter()
                    .enumerate()
                    .find(|(_, c)| **c == numinous_core::hackenbush::Color::Red)
                    .map(|(h, _)| (i, h))
            })
            .expect("red move");
        hb_moves.push(json!([si + 1, sh + 1]));
        assert!(numinous_core::hackenbush::cut(
            &mut stalks,
            si,
            sh,
            numinous_core::hackenbush::Color::Red
        ));
        if !numinous_core::hackenbush::can_move(&stalks, numinous_core::hackenbush::Color::Blue) {
            break;
        }
        let (bi, bh) = numinous_core::hackenbush::order_move(&stalks).expect("order move");
        assert!(numinous_core::hackenbush::cut(
            &mut stalks,
            bi,
            bh,
            numinous_core::hackenbush::Color::Blue
        ));
    }
    let clean_hb = handle_request(&json!({
        "jsonrpc":"2.0","id":905,"method":"tools/call",
        "params":{"name":"hackenbush","arguments":{"seed":1,"moves":hb_moves}}
    }))
    .expect("clean hb");
    assert!(
        clean_hb["result"]["structuredContent"]
            .get("ignoredMoves")
            .is_none()
    );

    let mut padded_hb = hb_moves.clone();
    padded_hb.push(json!([1, 1]));
    let extra_hb = handle_request(&json!({
        "jsonrpc":"2.0","id":906,"method":"tools/call",
        "params":{"name":"hackenbush","arguments":{"seed":1,"moves":padded_hb}}
    }))
    .expect("extra hb");
    assert_eq!(extra_hb["result"]["structuredContent"]["ignoredMoves"], 1);
    assert!(
        extra_hb["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Moves skipped after the game ended: 1.")
    );
}

#[test]
fn challenge_touch_and_parameter_share_kind_and_passed() {
    let touch_pose = handle_request(&json!({
        "jsonrpc":"2.0","id":910,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"quine","seed":1}}
    }))
    .expect("touch pose");
    assert_eq!(touch_pose["result"]["structuredContent"]["kind"], "touch");

    let touch_grade = handle_request(&json!({
        "jsonrpc":"2.0","id":911,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"quine","seed":1,"pokes":[[0.3,0.2],[0.4,0.15]]}}
    }))
    .expect("touch grade");
    assert_eq!(touch_grade["result"]["structuredContent"]["kind"], "touch");
    assert!(touch_grade["result"]["structuredContent"]["passed"].is_boolean());

    let param_grade = handle_request(&json!({
        "jsonrpc":"2.0","id":912,"method":"tools/call",
        "params":{"name":"challenge","arguments":{"id":"quine","kind":"parameter","seed":1,"t":0.75}}
    }))
    .expect("parameter grade");
    let structured = &param_grade["result"]["structuredContent"];
    assert_eq!(structured["kind"], "parameter");
    assert_eq!(structured["passed"], structured["within"]);
    assert!(structured["passed"].is_boolean());
}

#[test]
fn mcp_studio_tools_report_certified_gaps_and_match_core() {
    let call = |name: &str, arguments: Value| {
        handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 920,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        }))
        .expect("mcp response")
    };

    // Certified between-sample pole: even DEFAULT_PLOT_WIDTH puts x = 0 strictly
    // halfway between columns (width/2 - 1) and (width/2) on [-1, 1].
    let expected_interval = (numinous_core::DEFAULT_PLOT_WIDTH / 2) - 1;
    let pole_plot = call(
        "plot_expression",
        json!({"expr": "1/(x-a)", "xmin": -1.0, "xmax": 1.0, "a": 0.0}),
    );
    assert_eq!(pole_plot["result"]["isError"], false, "{pole_plot}");
    let gaps = &pole_plot["result"]["structuredContent"]["gaps"];
    assert_eq!(gaps["poles"], 1);
    assert_eq!(gaps["excludedPoints"], 0);
    assert_eq!(gaps["unresolved"], 0);
    assert_eq!(gaps["witnesses"][0]["kind"], "pole");
    assert_eq!(gaps["witnesses"][0]["intervalIndex"], expected_interval);
    assert!(
        pole_plot["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("gaps poles=1 excluded=0 unresolved=0")
    );

    // Removable excluded point stays explicitly distinct from a pole.
    let hole_plot = call(
        "plot_expression",
        json!({"expr": "(x-a)/(x-a)", "xmin": -1.0, "xmax": 1.0, "a": 0.0}),
    );
    assert_eq!(hole_plot["result"]["isError"], false, "{hole_plot}");
    let hole_gaps = &hole_plot["result"]["structuredContent"]["gaps"];
    assert_eq!(hole_gaps["poles"], 0);
    assert_eq!(hole_gaps["excludedPoints"], 1);
    assert_eq!(hole_gaps["unresolved"], 0);
    assert_eq!(hole_gaps["witnesses"][0]["kind"], "excluded_point");

    // Non-affine denominator near zero reports unresolved without inventing a proved pole.
    let quad_plot = call(
        "plot_expression",
        json!({"expr": "1/(x^2-0.1)", "xmin": -1.0, "xmax": 1.0, "a": 0.0}),
    );
    assert_eq!(quad_plot["result"]["isError"], false, "{quad_plot}");
    let quad_gaps = &quad_plot["result"]["structuredContent"]["gaps"];
    assert_eq!(quad_gaps["poles"], 0);
    assert_eq!(quad_gaps["excludedPoints"], 0);
    assert!(quad_gaps["unresolved"].as_u64().unwrap_or(0) >= 2);

    // Steep continuous tanh produces zero gaps and no gap noise in text.
    let steep_plot = call(
        "plot_expression",
        json!({"expr": "tanh(100*(x-a))", "xmin": -1.0, "xmax": 1.0, "a": 0.0}),
    );
    assert_eq!(steep_plot["result"]["isError"], false, "{steep_plot}");
    let steep_gaps = &steep_plot["result"]["structuredContent"]["gaps"];
    assert_eq!(steep_gaps["poles"], 0);
    assert_eq!(steep_gaps["excludedPoints"], 0);
    assert_eq!(steep_gaps["unresolved"], 0);
    assert_eq!(steep_gaps["witnesses"].as_array().unwrap().len(), 0);
    assert!(
        !steep_plot["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("gaps poles=")
    );

    // sing_expression preserves sampled gap timing and reports between-sample gaps.
    let sampled_sing = call(
        "sing_expression",
        json!({"expr": "1/x", "xmin": -1.0, "xmax": 1.0, "notes": 3}),
    );
    assert_eq!(sampled_sing["result"]["isError"], false, "{sampled_sing}");
    let notes = sampled_sing["result"]["structuredContent"]["notes"]
        .as_array()
        .expect("notes");
    assert_eq!(notes.len(), 2);
    assert!((notes[0]["start_seconds"].as_f64().unwrap() - 0.0).abs() < 1e-5);
    assert!((notes[1]["start_seconds"].as_f64().unwrap() - 0.24).abs() < 1e-5);

    let pole_sing = call(
        "sing_expression",
        json!({"expr": "1/(x-a)", "xmin": -1.0, "xmax": 1.0, "a": 0.0, "notes": 4}),
    );
    assert_eq!(pole_sing["result"]["isError"], false, "{pole_sing}");
    assert_eq!(pole_sing["result"]["structuredContent"]["gaps"]["poles"], 1);
    assert!(
        (pole_sing["result"]["structuredContent"]["notes"][1]["duration_seconds"]
            .as_f64()
            .unwrap()
            - 0.06)
            .abs()
            < 1e-5
    );
}

#[test]
fn mcp_play_room_supports_key_gestures_for_bifurcation_and_receipt_replay() {
    let call = |name: &str, arguments: Value| {
        handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 930,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        }))
        .expect("mcp response")
    };

    let p3 = call(
        "play_room",
        json!({
            "id": "bifurcation",
            "t": 0.5,
            "gesture": [{"kind": "key", "ch": "i"}, {"kind": "key", "ch": "z"}, {"kind": "key", "ch": "t"}],
            "receipt": true
        }),
    );
    assert_eq!(p3["result"]["isError"], false, "{p3}");
    let sc = &p3["result"]["structuredContent"];
    let status = sc["status"].as_str().expect("status");
    assert!(status.contains("r=3.830"), "{status}");
    assert!(status.contains("x0=0.50"), "{status}");
    assert!(status.contains("p3 island 0.505->0.957->0.156"), "{status}");
    assert!(status.contains("FREEZE n=1 x=0.957"), "{status}");
    assert!(
        status.contains("vs r=3.90 no short cycle confirmed"),
        "{status}"
    );

    // Encounter receipt parses and replays key gestures with matching digests.
    let receipt = sc["encounter"].clone();
    assert_eq!(
        receipt["action"]["gesture"][0],
        json!({"kind": "key", "ch": "i"})
    );
    let submitted =
        super::encounter::parse_submitted_receipt(&receipt).expect("key gesture receipt parses");
    let mut replay_args = submitted.replay_args;
    replay_args["receipt"] = json!(true);
    let replayed = call("play_room", replay_args);
    assert_eq!(replayed["result"]["isError"], false, "{replayed}");
    assert_eq!(
        replayed["result"]["structuredContent"]["encounter"]["actionDigest"],
        submitted.action_digest
    );
    assert_eq!(
        replayed["result"]["structuredContent"]["encounter"]["resultDigest"],
        submitted.result_digest
    );

    // Invalid key gestures are cleanly refused.
    for bad in [
        json!([{"kind": "key", "ch": ""}]),
        json!([{"kind": "key", "ch": "ab"}]),
        json!([{"kind": "key", "ch": "\n"}]),
        json!([{"kind": "key", "ch": "i", "extra": 1}]),
    ] {
        let resp = call(
            "play_room",
            json!({"id": "bifurcation", "t": 0.5, "gesture": bad}),
        );
        assert_eq!(resp["result"]["isError"], true, "must reject {bad}: {resp}");
    }
}

#[test]
fn mcp_hackenbush_balance_encounter_and_verbatim_next_calls() {
    let call = |arguments: Value| {
        handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 980,
            "method": "tools/call",
            "params": { "name": "hackenbush", "arguments": arguments }
        }))
        .expect("mcp response")
    };

    // Seeded mode refuses balance-only fields cleanly.
    let mismatch = call(json!({"seed": 1, "starter": "blue"}));
    assert_eq!(mismatch["result"]["isError"], true, "{mismatch}");

    // Stage 1 open: no arithmetic reveal before play.
    let open = call(json!({"mode": "balance", "prediction": "second"}));
    assert_eq!(open["result"]["isError"], false, "{open}");
    let open_sc = &open["result"]["structuredContent"];
    assert_eq!(open_sc["mode"], "balance");
    assert_eq!(open_sc["starter"], "red");
    assert!(open_sc.get("reveal").is_none(), "no upfront reveal: {open}");
    assert!(
        !open["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("+1/2"),
        "prompt must not spoil dyadic arithmetic: {open}"
    );
    let open_text = open["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        open_text.contains("'red' (Red wins regardless of starter)")
            && open_text.contains("'blue' (Blue wins regardless of starter)")
            && open_text.contains("'second' (Second player wins regardless of who starts)"),
        "opening balance prompt must clarify all three choices: {open_text}"
    );

    // Stage 1 Red-first: Red loses, reveal appears AFTER play, prediction graded, next works verbatim.
    let s1_red = call(json!({
        "mode": "balance",
        "starter": "red",
        "prediction": "second",
        "moves": [[1, 1], [2, 1]]
    }));
    assert_eq!(s1_red["result"]["isError"], false, "{s1_red}");
    let sc = &s1_red["result"]["structuredContent"];
    let s1_red_text = s1_red["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(sc["winner"], "blue");
    assert_eq!(sc["won"], false);
    assert_eq!(sc["truthOutcome"], "second");
    assert_eq!(sc["prediction"], "second");
    assert_eq!(sc["predictionCorrect"], true);
    assert!(
        s1_red_text.contains(
            "Your prediction matched. Prediction: Second player wins (first player loses). Optimal play: Second player wins (first player loses)."
        ),
        "MCP match verdict must name both labels identically to CLI: {s1_red_text}"
    );
    assert_eq!(sc["equation"], "+1/2 + 1/2 - 1 = 0");
    assert!(
        sc["reveal"]
            .as_str()
            .unwrap()
            .contains("+1/2 + 1/2 - 1 = 0")
    );
    assert!(
        sc["cuts"][0]["description"]
            .as_str()
            .unwrap()
            .contains("1 segment above falls (Blue)")
    );
    let next1 = &sc["next"];
    assert_eq!(next1["tool"], "hackenbush");
    let follow1 = call(next1["arguments"].clone());
    assert_eq!(
        follow1["result"]["isError"], false,
        "verbatim next1 failed: {follow1}"
    );
    assert_eq!(follow1["result"]["structuredContent"]["starter"], "blue");
    assert_eq!(
        follow1["result"]["structuredContent"]["cuts"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Stage 1 miss verdict names BOTH predicted label and true optimal-play class while preserving structuredContent.
    let s1_miss = call(json!({
        "mode": "balance",
        "starter": "red",
        "prediction": "red",
        "moves": [[1, 1], [2, 1]]
    }));
    assert_eq!(s1_miss["result"]["isError"], false, "{s1_miss}");
    let s1_miss_sc = &s1_miss["result"]["structuredContent"];
    let s1_miss_text = s1_miss["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(s1_miss_sc["truthOutcome"], "second");
    assert_eq!(s1_miss_sc["prediction"], "red");
    assert_eq!(s1_miss_sc["predictionCorrect"], false);
    assert!(
        s1_miss_text.contains(
            "The garden surprised your prediction. Prediction: Red wins regardless of starter. Optimal play: Second player wins (first player loses)."
        ),
        "MCP stage 1 miss verdict must name both labels identically to CLI: {s1_miss_text}"
    );

    // Stage 1 Blue-first: Red wins! Follow verbatim next -> stage 2.
    let s1_blue = call(json!({
        "mode": "balance",
        "starter": "blue",
        "prediction": "second",
        "moves": [[2, 1], [1, 1]]
    }));
    assert_eq!(s1_blue["result"]["isError"], false, "{s1_blue}");
    let sc_b = &s1_blue["result"]["structuredContent"];
    assert_eq!(sc_b["winner"], "red");
    assert_eq!(sc_b["won"], true);
    assert_eq!(sc_b["predictionCorrect"], true);
    let next2 = &sc_b["next"];
    let follow2 = call(next2["arguments"].clone());
    assert_eq!(
        follow2["result"]["isError"], false,
        "verbatim next2 failed: {follow2}"
    );
    assert_eq!(
        follow2["result"]["structuredContent"]["mode"],
        "balance_minus_half"
    );

    // Stage 2: Blue wins from BOTH red and blue starters; every emitted next works verbatim.
    let s2_red = call(json!({
        "mode": "balance_minus_half",
        "starter": "red",
        "prediction": "blue",
        "moves": [[1, 1]]
    }));
    assert_eq!(s2_red["result"]["structuredContent"]["winner"], "blue");
    assert_eq!(
        s2_red["result"]["structuredContent"]["equation"],
        "+1/2 - 1 = -1/2"
    );
    assert_eq!(
        s2_red["result"]["structuredContent"]["truthOutcome"],
        "blue"
    );
    assert_eq!(
        s2_red["result"]["structuredContent"]["predictionCorrect"],
        true
    );
    let s2_red_text = s2_red["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        s2_red_text.contains(
            "Your prediction matched. Prediction: Blue wins regardless of starter. Optimal play: Blue wins regardless of starter."
        ),
        "MCP stage 2 match verdict must name both labels: {s2_red_text}"
    );

    // Stage 2 miss verdict also names BOTH labels and keeps structuredContent intact.
    let s2_miss = call(json!({
        "mode": "balance_minus_half",
        "starter": "red",
        "prediction": "second",
        "moves": [[1, 1]]
    }));
    assert_eq!(s2_miss["result"]["isError"], false, "{s2_miss}");
    assert_eq!(
        s2_miss["result"]["structuredContent"]["truthOutcome"],
        "blue"
    );
    assert_eq!(
        s2_miss["result"]["structuredContent"]["prediction"],
        "second"
    );
    assert_eq!(
        s2_miss["result"]["structuredContent"]["predictionCorrect"],
        false
    );
    let s2_miss_text = s2_miss["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        s2_miss_text.contains(
            "The garden surprised your prediction. Prediction: Second player wins (first player loses). Optimal play: Blue wins regardless of starter."
        ),
        "MCP stage 2 miss verdict must name both labels: {s2_miss_text}"
    );
    let follow3 = call(s2_red["result"]["structuredContent"]["next"]["arguments"].clone());
    assert_eq!(
        follow3["result"]["isError"], false,
        "verbatim next3 failed: {follow3}"
    );

    let s2_blue = call(json!({
        "mode": "balance_minus_half",
        "starter": "blue",
        "moves": [[1, 1]]
    }));
    assert_eq!(s2_blue["result"]["structuredContent"]["winner"], "blue");
    let follow4 = call(s2_blue["result"]["structuredContent"]["next"]["arguments"].clone());
    assert_eq!(
        follow4["result"]["isError"], false,
        "verbatim next4 failed: {follow4}"
    );
    assert_eq!(follow4["result"]["structuredContent"]["seed"], 1);
}

#[test]
fn fork_creation_notes_when_parametric_y_is_unchanged() {
    let same = call(
        "fork_creation",
        json!({
            "parent": "circle-to-ellipse",
            "x_expr": "a*cos(3*t)",
            "y_expr": "sin(t)"
        }),
    );
    assert_eq!(same["result"]["isError"], false, "{same}");
    assert_eq!(
        same["result"]["structuredContent"]["sungMelodyUnchanged"],
        true
    );
    let text = same["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains(numinous_core::PARAMETRIC_SONG_UNCHANGED_NOTE),
        "{text}"
    );

    let changed_y = call(
        "fork_creation",
        json!({
            "parent": "circle-to-ellipse",
            "x_expr": "a*cos(3*t)",
            "y_expr": "sin(2*t)"
        }),
    );
    assert_eq!(changed_y["result"]["isError"], false, "{changed_y}");
    assert!(
        changed_y["result"]["structuredContent"]
            .get("sungMelodyUnchanged")
            .is_none()
    );
}

#[test]
fn mcp_route_lab_discovery_view_withholds_answers_and_follows_next_verbatim() {
    let opened = call("route_lab", json!({"view": "discovery"}));
    assert_eq!(opened["result"]["isError"], false, "{opened}");
    assert_eq!(
        opened["result"]["structuredContent"]["comparison"]["status"],
        "discovery"
    );
    assert!(
        opened["result"]["structuredContent"]["comparison"]
            .get("exact")
            .is_none()
    );
    let text = opened["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("discovery view (exact answer withheld)"),
        "{text}"
    );
    assert!(!text.contains("minimum 8"), "{text}");
    let next = opened["result"]["structuredContent"]["next"].clone();
    assert_eq!(next["tool"], "route_lab");
    let followed = call("route_lab", next["arguments"].clone());
    assert_eq!(followed["result"]["isError"], false, "{followed}");
    assert_eq!(
        followed["result"]["structuredContent"]["comparison"]["status"],
        "discovery"
    );
}

#[test]
fn mcp_pleccative_walks_five_acts_and_follows_next_verbatim() {
    let act1 = call("pleccative", json!({}));
    assert_eq!(act1["result"]["isError"], false, "{act1}");
    let sc1 = &act1["result"]["structuredContent"];
    assert_eq!(sc1["act"], 1);
    assert_eq!(sc1["grouping"]["leftResult"], "P2");
    assert_eq!(sc1["grouping"]["rightResult"], "-2");
    assert_eq!(sc1["grouping"]["planeResult"], "(1, -1) [1,w]");
    assert_eq!(sc1["challenge"]["totalTrees"], 42);
    assert!(sc1["challenge"]["graph"].is_null());

    // Step through verbatim next from Act 1 -> Act 2 -> Act 3 -> Act 4 -> Act 5 -> tree step.
    let mut current = act1;
    for expected_act in [2, 3, 4, 5] {
        let next = current["result"]["structuredContent"]["next"].clone();
        assert_eq!(next["tool"], "pleccative");
        current = call("pleccative", next["arguments"].clone());
        assert_eq!(current["result"]["isError"], false, "{current}");
        assert_eq!(current["result"]["structuredContent"]["act"], expected_act);
    }
    assert_eq!(
        current["result"]["structuredContent"]["mode"],
        "eisenstein_plane"
    );
    let tree_next = current["result"]["structuredContent"]["next"].clone();
    let rotated = call("pleccative", tree_next["arguments"].clone());
    assert_eq!(rotated["result"]["isError"], false, "{rotated}");
    assert_eq!(
        rotated["result"]["structuredContent"]["challenge"]["visitedCount"],
        2
    );
}

#[test]
fn opt_in_image_png_is_off_by_default_and_attaches_valid_png_when_requested() {
    let default_play = call("play_room", json!({"id": "times-tables", "t": 0.25}));
    assert_eq!(default_play["result"]["isError"], false, "{default_play}");
    assert_eq!(
        default_play["result"]["content"].as_array().unwrap().len(),
        1
    );
    assert!(default_play["result"]["structuredContent"]["image"].is_null());
    assert!(default_play["result"]["structuredContent"]["imageOmission"].is_null());

    let invalid = call(
        "play_room",
        json!({"id": "times-tables", "t": 0.25, "image": "yes"}),
    );
    assert_eq!(invalid["result"]["isError"], true);

    let with_img = call(
        "play_room",
        json!({"id": "times-tables", "t": 0.25, "image": true}),
    );
    assert_eq!(with_img["result"]["isError"], false, "{with_img}");
    let blocks = with_img["result"]["content"].as_array().unwrap();
    assert_eq!(blocks.len(), 2);
    assert_eq!(blocks[1]["type"], "image");
    assert_eq!(blocks[1]["mimeType"], "image/png");
    let data = blocks[1]["data"].as_str().unwrap();
    assert!(
        data.starts_with("iVBORw0KGgo"),
        "expected PNG header, got {data}"
    );
    assert_eq!(
        with_img["result"]["structuredContent"]["image"]["width"],
        480
    );
    assert_eq!(
        with_img["result"]["structuredContent"]["image"]["height"],
        360
    );

    let compact = call(
        "play_room",
        json!({"id": "times-tables", "t": 0.25, "image": true, "response_mode": "compact"}),
    );
    assert_eq!(compact["result"]["isError"], false, "{compact}");
    assert_eq!(compact["result"]["content"][1]["type"], "image");
    assert!(
        compact["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .len()
            < blocks[0]["text"].as_str().unwrap().len()
    );

    for args in [
        json!({"expr": "sin(x)", "image": true}),
        json!({"x_expr": "cos(t)", "y_expr": "sin(t)", "image": true}),
        json!({"expr": "z*z - 1", "reading": "phase", "xmin": -2.0, "xmax": 2.0, "ymin": -2.0, "ymax": 2.0, "image": true}),
    ] {
        let res = call("plot_expression", args.clone());
        assert_eq!(res["result"]["isError"], false, "{args}: {res}");
        let content = res["result"]["content"].as_array().unwrap();
        assert_eq!(content.len(), 2, "{args}");
        assert_eq!(content[1]["type"], "image", "{args}");
        assert_eq!(content[1]["mimeType"], "image/png", "{args}");
        assert!(
            content[1]["data"]
                .as_str()
                .unwrap()
                .starts_with("iVBORw0KGgo"),
            "{args}"
        );
    }

    let show_img = call(
        "watch_show",
        json!({"show": "overture", "position": 0, "motion": "reduced", "image": true}),
    );
    assert_eq!(show_img["result"]["isError"], false, "{show_img}");
    assert_eq!(show_img["result"]["content"][1]["type"], "image");
    assert_eq!(
        show_img["result"]["structuredContent"]["delivery"]["imageRequested"],
        true
    );
    assert_eq!(
        show_img["result"]["structuredContent"]["delivery"]["imageContentIndex"],
        1
    );
    let viewer = super::show::viewer_result(&show_img["result"]);
    assert_eq!(viewer["content"].as_array().unwrap().len(), 1);
    assert!(viewer["structuredContent"]["segment"]["image"].is_null());
    assert!(viewer["structuredContent"]["delivery"]["imageContentIndex"].is_null());
    assert_eq!(
        viewer["structuredContent"]["delivery"]["observerImageOmitted"],
        true
    );
    assert!(
        !serde_json::to_string(&viewer)
            .unwrap()
            .contains("iVBORw0KGgo")
    );

    let show_both = call(
        "watch_show",
        json!({"show": "overture", "position": 0, "motion": "reduced", "audio": true, "image": true}),
    );
    assert_eq!(show_both["result"]["isError"], false, "{show_both}");
    assert_eq!(show_both["result"]["content"][1]["type"], "audio");
    assert_eq!(show_both["result"]["content"][2]["type"], "image");
    assert_eq!(
        show_both["result"]["structuredContent"]["delivery"]["audioContentIndex"],
        1
    );
    assert_eq!(
        show_both["result"]["structuredContent"]["delivery"]["imageContentIndex"],
        2
    );
}

fn collect_next_calls(structured: &Value) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    let mut push = |candidate: &Value| {
        if let Some(tool) = candidate.get("tool").and_then(Value::as_str)
            && let Some(args) = candidate.get("arguments").filter(|v| v.is_object())
        {
            out.push((tool.to_string(), args.clone()));
        }
    };
    if let Some(next) = structured.get("next") {
        push(next);
    }
    if let Some(doors) = structured
        .get("threshold")
        .and_then(|t| t.get("doors"))
        .and_then(Value::as_array)
    {
        for door in doors {
            if let Some(next) = door.get("next") {
                push(next);
            }
        }
    }
    if let Some(next) = structured.get("preview").and_then(|p| p.get("next")) {
        push(next);
    }
    if let Some(next) = structured.get("journalCue").and_then(|j| j.get("next")) {
        push(next);
    }
    if let Some(next) = structured.get("creation").and_then(|c| c.get("next")) {
        push(next);
    }
    if let Some(experiments) = structured.get("experiments").and_then(Value::as_array) {
        for exp in experiments {
            if let Some(next) = exp.get("next") {
                push(next);
            }
        }
    }
    if let Some(cnext) = structured.get("construction").and_then(|c| c.get("next")) {
        if let Some(items) = cnext.as_array() {
            for item in items {
                push(item);
            }
        } else {
            push(cnext);
        }
    }
    out
}

#[test]
fn wave3_instruction_budget_keeps_moved_sentences_reachable() {
    let init = super::catalog::initialize_result_for(None, super::catalog::ServerProfile::Full);
    let instructions = init["instructions"].as_str().expect("instructions string");
    assert!(
        instructions.chars().count() <= 4096,
        "full instructions exceed 4096 chars: {}",
        instructions.chars().count()
    );
    for core_route in [
        "list_rooms",
        "watch_show",
        "describe_room",
        "from_t",
        "dwell",
        "receipt",
        "record_journal",
        "workspace",
        "project",
        "engineeredAha",
        "reveal_room",
        "study_room",
        "multi-round-trip",
        "broadcast_session",
    ] {
        assert!(
            instructions.contains(core_route),
            "instructions missing core route '{core_route}'"
        );
    }
    let tools = super::tools_catalog()["tools"]
        .as_array()
        .expect("tools array");
    let desc = |name: &str| -> &str {
        tools
            .iter()
            .find(|t| t["name"] == name)
            .and_then(|t| t["description"].as_str())
            .expect("tool description")
    };
    let play_desc = desc("play_room");
    for recipe in [
        "place_wager",
        "number_wager",
        "bin_wager",
        "ending_wager",
        "speed_wager",
        "policy_wager",
        "die_choice",
        "counter_wager",
        "aha_summon",
        "engineeredAha",
    ] {
        assert!(
            play_desc.contains(recipe),
            "play_room missing moved wager detail '{recipe}'"
        );
    }
    assert!(desc("save_creation").contains("journalSubject"));
    assert!(desc("save_creation").contains("record_journal"));
    assert!(desc("listen_room").contains("audioOmission"));
    assert!(desc("sing_expression").contains("audioOmission"));
    assert!(desc("sing_expression").contains("midi"));
    assert!(desc("watch_show").contains("WAV audio"));
}

#[test]
fn wave3_every_tool_declares_complete_annotations() {
    let tools = super::tools_catalog()["tools"]
        .as_array()
        .expect("tools array");
    for tool in tools {
        let name = tool["name"].as_str().expect("tool name");
        let annotations = tool
            .get("annotations")
            .and_then(Value::as_object)
            .unwrap_or_else(|| panic!("missing annotations on {name}"));
        for key in [
            "readOnlyHint",
            "destructiveHint",
            "idempotentHint",
            "openWorldHint",
        ] {
            assert!(
                annotations.get(key).and_then(Value::as_bool).is_some(),
                "{name} annotation '{key}' must be boolean"
            );
        }
        assert_eq!(
            annotations["openWorldHint"], false,
            "{name} must stay local-only (openWorldHint: false)"
        );
        match name {
            "erase_journal" | "forget" => {
                assert_eq!(annotations["destructiveHint"], true, "{name}");
                assert_eq!(annotations["readOnlyHint"], false, "{name}");
            }
            "record_journal" | "correct_journal" | "cairn" | "project" | "workspace"
            | "broadcast_session" => {
                assert_eq!(annotations["destructiveHint"], false, "{name}");
                assert_eq!(annotations["readOnlyHint"], false, "{name}");
            }
            _ => {
                assert_eq!(annotations["readOnlyHint"], true, "{name}");
                assert_eq!(annotations["destructiveHint"], false, "{name}");
            }
        }
    }
}

#[test]
fn wave3_structured_next_and_unique_text_stand_alone_per_channel() {
    let saved = call("save_creation", json!({"expr": "sin(x)", "title": "Wave"}));
    let link = saved["result"]["structuredContent"]["link"]
        .as_str()
        .expect("saved creation link")
        .to_string();

    let mut cases = vec![
        ("list_rooms", json!({})),
        ("list_rooms", json!({"response_mode": "compact"})),
        ("describe_room", json!({"id": "times-tables"})),
        (
            "describe_room",
            json!({"id": "times-tables", "response_mode": "compact"}),
        ),
        ("describe_room", json!({"id": "lissajous"})),
        (
            "watch_show",
            json!({"show": "overture", "position": 0, "motion": "reduced"}),
        ),
        (
            "watch_show",
            json!({"show": "overture", "position": 0, "motion": "reduced", "response_mode": "compact"}),
        ),
        ("study_room", json!({"room": "lissajous"})),
        ("route_lab", json!({})),
        ("pleccative", json!({})),
        ("plot_expression", json!({"expr": "sin(x)"})),
        ("plot_expression", json!({"list_experiments": true})),
        ("save_creation", json!({"expr": "cos(x)"})),
        ("open_creation", json!({"capsule": link.clone()})),
        ("fork_creation", json!({"parent": link})),
        ("sing_expression", json!({"expr": "sin(x)"})),
        (
            "hackenbush",
            json!({"mode": "balance", "moves": [[1, 1], [2, 1]]}),
        ),
    ];

    for (tool, args) in cases.drain(..) {
        let reply = call(tool, args.clone());
        assert_eq!(reply["result"]["isError"], false, "{tool} {args}: {reply}");
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .expect("text content");
        let structured = &reply["result"]["structuredContent"];
        let nexts = collect_next_calls(structured);
        assert!(
            !nexts.is_empty(),
            "expected at least one next call for {tool} {args}"
        );
        for (next_tool, next_args) in nexts {
            let encoded = serde_json::to_string(&next_args).expect("serialize next args");
            let expected_line = format!("Next: {next_tool} {encoded}");
            assert!(
                text.lines().any(|line| line == expected_line),
                "{tool} missing verbatim line '{expected_line}' in text:\n{text}"
            );
            let replayed = call(&next_tool, next_args);
            assert_eq!(
                replayed["result"]["isError"], false,
                "replaying '{expected_line}' failed: {replayed}"
            );
        }
    }

    for (tool, args) in [
        ("cairn", json!({"seed": 1})),
        ("journey", json!({})),
        ("forget", json!({})),
    ] {
        let reply = call(tool, args);
        assert_eq!(reply["result"]["isError"], false, "{tool}: {reply}");
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .expect("unique text");
        let summary = reply["result"]["structuredContent"]["summary"]
            .as_str()
            .expect("structuredContent.summary present");
        assert_eq!(text, summary, "{tool} summary must match text verbatim");
    }
}

#[test]
fn wave3_recoverable_errors_emit_working_retry_lines() {
    let cases = [
        ("play_room", json!({"id": "times-tables", "t": 1.0})),
        (
            "play_room",
            json!({"id": "nontransitive", "die_choice": "a", "counter_wager": ""}),
        ),
        ("play_room", json!({"id": "lorenz", "widht": 60})),
        ("quiz", json!({"seed": 7, "guess": "Z"})),
        ("munch", json!({"seed": 7, "bites": [31]})),
        (
            "workspace",
            json!({"op": "inspect", "snapshot": {"schema": "bad"}}),
        ),
    ];

    for (tool, args) in cases {
        let err_reply = call(tool, args.clone());
        assert_eq!(
            err_reply["result"]["isError"], true,
            "{tool} {args} should fail: {err_reply}"
        );
        let text = err_reply["result"]["content"][0]["text"]
            .as_str()
            .expect("error text");
        let retry_line = text
            .lines()
            .find(|line| line.starts_with("Retry: "))
            .unwrap_or_else(|| panic!("{tool} {args} missing Retry line:\n{text}"));
        let rest = retry_line.trim_start_matches("Retry: ");
        let (retry_tool, raw_args) = rest.split_once(' ').expect("Retry: <tool> <json>");
        assert_eq!(retry_tool, tool);
        let parsed_args: Value = serde_json::from_str(raw_args).expect("valid Retry JSON");
        let replayed = call(retry_tool, parsed_args);
        assert_eq!(
            replayed["result"]["isError"], false,
            "replaying '{retry_line}' failed: {replayed}"
        );
    }
}

#[test]
fn wave3_first_contact_profile_is_compact_private_and_dead_end_free() {
    let journey = super::test_state_path("first_contact_journey");
    let workspace = super::ProcessWorkspace::new();
    let broadcast = super::ConnectionBroadcast::new();

    let discover = super::handle_request_with_profile(
        &json!({"jsonrpc": "2.0", "id": 1, "method": "server/discover", "params": {"_meta": modern_meta(json!({}))}}),
        &journey,
        &broadcast,
        &workspace,
        super::catalog::ServerProfile::FirstContact,
    )
    .expect("discover reply");
    assert_eq!(discover["result"]["cacheScope"], "private");
    let fc_instructions = discover["result"]["instructions"]
        .as_str()
        .expect("first-contact instructions");
    assert!(
        fc_instructions.chars().count() <= 1000,
        "first-contact instructions exceed 1000 chars: {}",
        fc_instructions.chars().count()
    );

    let list = super::handle_request_with_profile(
        &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {"_meta": modern_meta(json!({}))}}),
        &journey,
        &broadcast,
        &workspace,
        super::catalog::ServerProfile::FirstContact,
    )
    .expect("tools/list reply");
    assert_eq!(list["result"]["cacheScope"], "private");
    let fc_tools = list["result"]["tools"].as_array().expect("tools array");
    let fc_names: Vec<&str> = fc_tools
        .iter()
        .map(|t| t["name"].as_str().expect("name"))
        .collect();
    assert_eq!(fc_names, super::catalog::FIRST_CONTACT_TOOLS);
    let surface_bytes = serde_json::to_string(&json!({
        "instructions": fc_instructions,
        "tools": fc_tools,
    }))
    .expect("serialize first-contact surface")
    .len();
    let est_tokens = surface_bytes.div_ceil(4);
    assert!(
        est_tokens <= 2500,
        "first-contact surface too large: {surface_bytes} bytes (~{est_tokens} tokens)"
    );

    let fc_call = |id: u64, name: &str, args: Value| -> Value {
        super::handle_request_with_profile(
            &json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": args}}),
            &journey,
            &broadcast,
            &workspace,
            super::catalog::ServerProfile::FirstContact,
        )
        .expect("tool reply")
    };

    let refused = fc_call(3, "workspace", json!({"op": "inspect"}));
    assert_eq!(refused["result"]["isError"], true);
    let refused_plot = fc_call(4, "plot_expression", json!({"expr": "sin(x)"}));
    assert_eq!(refused_plot["result"]["isError"], true);

    for (id, name, args) in [
        (10, "list_rooms", json!({})),
        (11, "describe_room", json!({"id": "times-tables"})),
        (12, "describe_room", json!({"id": "lissajous"})),
        (13, "study_room", json!({"room": "lissajous"})),
        (
            14,
            "watch_show",
            json!({"show": "overture", "position": 0, "motion": "reduced"}),
        ),
        (
            15,
            "watch_show",
            json!({"show": "overture", "position": 3, "motion": "reduced"}),
        ),
        (16, "play_room", json!({"id": "times-tables", "t": 0.25})),
        (17, "quiz", json!({"seed": 3})),
    ] {
        let reply = fc_call(id, name, args);
        assert_eq!(reply["result"]["isError"], false, "{name}: {reply}");
        let structured = &reply["result"]["structuredContent"];
        for (next_tool, _) in collect_next_calls(structured) {
            assert!(
                super::catalog::FIRST_CONTACT_TOOLS.contains(&next_tool.as_str()),
                "first-contact call {name} emitted out-of-profile next '{next_tool}': {structured}"
            );
        }
    }
    let _ = std::fs::remove_file(&journey);
}

#[test]
fn wave4_new_workbench_mcp_tools_validate_and_emit_verbatim_next() {
    for (tool, args) in [
        (
            "matrix_lab",
            json!({"dim": 2, "entries": [1.0, 1.5, 0.0, 1.0], "predicted_trace": 2.0}),
        ),
        (
            "conjecture",
            json!({"family": "lonely-runner", "speeds": [1, 2, 3]}),
        ),
        (
            "conjecture",
            json!({"family": "littlewood", "coeffs": [1, 1, 1, 1, 1, -1, -1, 1, 1, -1, 1, -1, 1]}),
        ),
        (
            "gesture_score",
            json!({
                "room": "times-tables",
                "total_frames": 120,
                "frame": 15,
                "split_frame": 10,
                "title": "Wave four solo",
                "author": "a visitor",
                "events": [
                    {"frame": 0, "kind": "down", "x": 0.25, "y": 0.3, "t": 0.1},
                    {"frame": 20, "kind": "move", "x": 0.75, "y": 0.7, "t": 0.5}
                ]
            }),
        ),
        (
            "gesture_score",
            json!({
                "room": "times-tables",
                "fixture": "times-tables",
                "frame": 45,
                "pacing": "even"
            }),
        ),
        (
            "gesture_score",
            json!({
                "room": "times-tables",
                "fixture": "times-tables",
                "frame": 45,
                "pacing": "tempo",
                "tempo": 2.0
            }),
        ),
    ] {
        let reply = call(tool, args.clone());
        assert_eq!(reply["result"]["isError"], false, "{tool} {args}: {reply}");
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .expect("text");
        let next = &reply["result"]["structuredContent"]["next"];
        let next_tool = next["tool"].as_str().expect("next tool");
        let next_args = &next["arguments"];
        let expected_line = format!(
            "Next: {next_tool} {}",
            serde_json::to_string(next_args).unwrap()
        );
        assert!(
            text.lines().any(|l| l == expected_line),
            "{tool} missing {expected_line}"
        );
        let replayed = call(next_tool, next_args.clone());
        assert_eq!(
            replayed["result"]["isError"], false,
            "{expected_line} failed: {replayed}"
        );
    }

    assert_eq!(
        call("matrix_lab", json!({"dim": 2, "entries": [1.0]}))["result"]["isError"],
        true
    );
    assert_eq!(
        call(
            "matrix_lab",
            json!({"dim": 2, "entries": [1.0, 2.0, 3.0, 4.0], "width": 8})
        )["result"]["isError"],
        true
    );
    assert_eq!(
        call(
            "conjecture",
            json!({"family": "lonely-runner", "speeds": [1]})
        )["result"]["isError"],
        true
    );
    assert_eq!(
        call(
            "gesture_score",
            json!({"room": "times-tables", "total_frames": 301})
        )["result"]["isError"],
        true
    );

    // Wave 6 hardening regressions: direct handlers reject overflowing u16/multi-char/bad predictions
    // and Lonely Runner at MAX_LONELY_SPEED still emits a non-colliding replayable Next.
    let edge_conj = crate::conjecture_tools::tool(&json!({
        "family": "lonely-runner",
        "speeds": [1, numinous_core::MAX_LONELY_SPEED, numinous_core::MAX_LONELY_SPEED - 1]
    }));
    assert_eq!(edge_conj["isError"], false, "{edge_conj}");
    let next_conj = &edge_conj["structuredContent"]["next"]["arguments"];
    assert_eq!(
        call("conjecture", next_conj.clone())["result"]["isError"],
        false
    );

    assert_eq!(
        crate::score_tools::tool(&json!({"room": "times-tables", "total_frames": 99_999}))["isError"],
        true
    );
    assert_eq!(
        crate::score_tools::tool(&json!({
            "room": "times-tables",
            "events": [{"frame": 0, "kind": "key", "ch": "abc"}]
        }))["isError"],
        true
    );
    assert_eq!(
        crate::matrix_tools::tool(&json!({
            "dim": 2,
            "entries": [1.0, 0.0, 0.0, 1.0],
            "width": 8
        }))["isError"],
        true
    );
    assert_eq!(
        crate::matrix_tools::tool(&json!({
            "dim": 2,
            "entries": [1.0, 0.0, 0.0, 1.0],
            "predicted_stability": "unknown_regime"
        }))["isError"],
        true
    );
}
