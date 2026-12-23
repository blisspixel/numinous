//! End-to-end test of the MCP server as an agent client actually uses it:
//! spawn the real binary, speak newline-delimited JSON-RPC over stdio, and
//! walk every tool. Hermetic: journey and scores go to temp files.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use numinous_app::nim_render::draw_nim_board;
use numinous_app::session_viewer::{SessionViewer, ViewerInputMode, ViewerStatus};
use numinous_app::studio_render::{CurveLayout, draw_curve};
use numinous_broadcast::PublicTool;
use numinous_core::Raster;
use serde_json::{Value, json};

const SESSION_BARRIER_TIMEOUT: Duration = Duration::from_secs(15);
const SESSION_EXIT_BASE_TIMEOUT: Duration = Duration::from_secs(30);
const SESSION_EXIT_PER_REQUEST_TIMEOUT: Duration = Duration::from_secs(2);
static NEXT_SESSION: AtomicU64 = AtomicU64::new(0);

#[test]
fn stdio_route_workbench_retains_an_arbitrary_town_and_records_a_trace() {
    let snapshot = json!({"revision":0,"undo":[],"trace":null,"current":{"junctions":5,"roads":[{"from":0,"to":1,"cost":1,"open":true},{"from":1,"to":2,"cost":1,"open":true},{"from":2,"to":3,"cost":1,"open":true},{"from":3,"to":4,"cost":1,"open":true},{"from":0,"to":4,"cost":2,"open":true}],"stops":[0,2,4],"order":[0,4,2]}});
    let responses = run_session(&[
        json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"route-workbench-test","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"route_lab","arguments":{"snapshot":snapshot,"action":{"type":"trace","from":0,"to":3}}}}),
    ]);
    let response = responses
        .iter()
        .find(|response| response["id"] == 1)
        .expect("route tool response");
    assert_ne!(response["result"]["isError"], true, "{response}");
    let content = &response["result"]["structuredContent"];
    assert_eq!(content["snapshot"]["current"]["order"], json!([0, 4, 2]));
    assert_eq!(content["comparison"]["current"]["cost"], 6);
    assert_eq!(content["trace"]["cursor"], 0);
    assert_eq!(content["trace"]["events"], json!([]));
    assert!(content["trace"]["result"].is_null());
    assert_eq!(content["next"]["tool"], "route_lab");
    assert_eq!(
        content["next"]["arguments"]["action"],
        json!({"type":"step","steps":1})
    );
}

#[test]
fn stdio_route_search_view_follows_next_restores_prefixes_and_refuses_imported_claims() {
    let call = |tool: &str, arguments: Value| {
        let replies = run_session(&[
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"route-search-view-test","version":"1"}}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":tool,"arguments":arguments}}),
        ]);
        replies.into_iter().find(|reply| reply["id"] == 1).unwrap()
    };
    let content = |reply: Value| {
        assert_ne!(reply["result"]["isError"], true, "{reply}");
        reply["result"]["structuredContent"].clone()
    };
    let snapshot = json!({"revision":0,"undo":[],"trace":null,"current":{"junctions":5,"roads":[{"from":0,"to":1,"cost":5,"open":true},{"from":0,"to":2,"cost":1,"open":true},{"from":2,"to":1,"cost":1,"open":true},{"from":1,"to":3,"cost":1,"open":true}],"stops":[0,1,3],"order":[0,3,1]}});
    let start = content(call(
        "route_lab",
        json!({"snapshot":snapshot,"action":{"type":"trace","from":0,"to":3}}),
    ));
    assert_eq!(
        start["trace"]["view"]["junctions"][0],
        json!({"junction":0,"state":"tentative","cost":0,"predecessor":null})
    );
    assert_eq!(start["trace"]["view"]["junctions"][4]["state"], "unseen");
    assert!(start["trace"]["view"]["activeEvent"].is_null());
    let first = content(call(
        start["next"]["tool"].as_str().unwrap(),
        start["next"]["arguments"].clone(),
    ));
    assert_eq!(
        first["trace"]["view"]["activeEvent"],
        first["trace"]["events"][0]
    );
    let early = content(call(
        "route_lab",
        json!({"snapshot":first["snapshot"],"action":{"type":"step","cursor":2}}),
    ));
    assert_eq!(
        early["trace"]["view"]["junctions"][1],
        json!({"junction":1,"state":"tentative","cost":5,"predecessor":0})
    );
    assert!(early["trace"]["result"].is_null());
    let restored = content(call("route_lab", json!({"snapshot":early["snapshot"]})));
    assert_eq!(restored["trace"], early["trace"]);
    let mut complete = restored;
    let event_count = complete["trace"]["eventCount"].as_u64().unwrap();
    let first_cursor = complete["trace"]["cursor"].as_u64().unwrap() + 1;
    for expected_cursor in first_cursor..=event_count {
        complete = content(call(
            complete["next"]["tool"].as_str().unwrap(),
            complete["next"]["arguments"].clone(),
        ));
        assert_eq!(complete["trace"]["cursor"], expected_cursor);
        assert_eq!(complete["trace"]["eventCount"], event_count);
        assert_eq!(
            complete["trace"]["completed"],
            expected_cursor == event_count
        );
        assert_eq!(
            complete["trace"]["result"].is_null(),
            expected_cursor < event_count
        );
    }
    assert_eq!(complete["trace"]["completed"], true);
    assert_eq!(
        complete["trace"]["view"]["junctions"][1],
        json!({"junction":1,"state":"settled","cost":2,"predecessor":2})
    );
    assert_eq!(
        complete["trace"]["view"]["junctions"][4],
        json!({"junction":4,"state":"unreachable","cost":null,"predecessor":null})
    );
    assert_eq!(
        complete["trace"]["result"],
        json!({"status":"reachable","junctions":[0,2,1,3],"cost":3})
    );
    let backwards = content(call(
        "route_lab",
        json!({"snapshot":complete["snapshot"],"action":{"type":"step","cursor":2}}),
    ));
    assert_eq!(backwards["trace"], early["trace"]);
    let changed = content(call(
        "route_lab",
        json!({"snapshot":complete["snapshot"],"action":{"type":"road_open","from":0,"to":1,"open":false}}),
    ));
    assert!(changed["trace"].is_null());
    let mut forged = complete["snapshot"].clone();
    forged["trace"]["view"] = complete["trace"]["view"].clone();
    let mut stale = complete["snapshot"].clone();
    stale["current"]["roads"][0]["cost"] = json!(9);
    for snapshot in [forged, stale] {
        let rejected = call("route_lab", json!({"snapshot":snapshot}));
        assert_eq!(rejected["result"]["isError"], true);
        assert!(rejected["result"].get("structuredContent").is_none());
    }
}

/// Run a full session: send each line, return the parsed response lines.
fn run_session(requests: &[Value]) -> Vec<Value> {
    run_session_with_args(&[], requests)
}

/// Run a full session with explicit binary arguments.
fn run_session_with_args(args: &[&str], requests: &[Value]) -> Vec<Value> {
    run_session_with_state_barrier_args(args, requests, || true, &[], None, None, None, None)
}

/// Run requests on both sides of one externally observable session barrier.
fn run_session_with_barrier(
    before_barrier: &[Value],
    barrier: impl FnMut() -> bool,
    after_barrier: &[Value],
) -> Vec<Value> {
    run_session_with_state_barrier(
        before_barrier,
        barrier,
        after_barrier,
        None,
        None,
        None,
        None,
    )
}

fn run_session_with_journal(requests: &[Value], journal: &std::path::Path) -> Vec<Value> {
    run_session_with_state_barrier(requests, || true, &[], Some(journal), None, None, None)
}

fn run_session_with_state(
    requests: &[Value],
    journey: &std::path::Path,
    journal: &std::path::Path,
) -> Vec<Value> {
    run_session_with_state_barrier(
        requests,
        || true,
        &[],
        Some(journal),
        Some(journey),
        None,
        None,
    )
}

fn run_session_with_state_barrier(
    before_barrier: &[Value],
    barrier: impl FnMut() -> bool,
    after_barrier: &[Value],
    journal: Option<&std::path::Path>,
    journey: Option<&std::path::Path>,
    project: Option<&std::path::Path>,
    home: Option<&std::path::Path>,
) -> Vec<Value> {
    run_session_with_state_barrier_args(
        &[],
        before_barrier,
        barrier,
        after_barrier,
        journal,
        journey,
        project,
        home,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_session_with_state_barrier_args(
    args: &[&str],
    before_barrier: &[Value],
    mut barrier: impl FnMut() -> bool,
    after_barrier: &[Value],
    journal: Option<&std::path::Path>,
    journey: Option<&std::path::Path>,
    project: Option<&std::path::Path>,
    home: Option<&std::path::Path>,
) -> Vec<Value> {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let suffix = format!("{}-{session}", std::process::id());
    let ephemeral_journey = journey.is_none();
    let journey = journey.map_or_else(
        || std::env::temp_dir().join(format!("numinous_mcp_e2e_journey_{suffix}.txt")),
        std::path::Path::to_path_buf,
    );
    let scores_in_home = home.is_some();
    let scores = home.map_or_else(
        || std::env::temp_dir().join(format!("numinous_mcp_e2e_scores_{suffix}.txt")),
        |home| home.join("scores.txt"),
    );
    let ephemeral_project = project.is_none() && home.is_none();
    let project = project.map_or_else(
        || {
            home.map_or_else(
                || std::env::temp_dir().join(format!("numinous_mcp_e2e_project_{suffix}.txt")),
                |home| home.join(".numinous-project"),
            )
        },
        std::path::Path::to_path_buf,
    );
    let cleanup_ephemeral = || {
        if ephemeral_journey {
            let _ = std::fs::remove_file(&journey);
        }
        if !scores_in_home {
            let _ = std::fs::remove_file(&scores);
        }
        if ephemeral_project {
            let _ = std::fs::remove_file(&project);
        }
    };
    cleanup_ephemeral();

    let mut command = Command::new(env!("CARGO_BIN_EXE_numinous-mcp"));
    command
        .args(args)
        .env("NUMINOUS_JOURNEY", &journey)
        .env("NUMINOUS_SCORES", &scores)
        .env("NUMINOUS_PROJECT", &project)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if let Some(home) = home {
        command.env("HOME", home).env("USERPROFILE", home);
    }
    if let Some(journal) = journal {
        command.env("NUMINOUS_JOURNAL", journal);
    }
    let mut child = command.spawn().expect("spawn the MCP server");

    let mut stdout = child.stdout.take().expect("stdout");
    let output_reader = thread::spawn(move || {
        let mut output = Vec::new();
        stdout.read_to_end(&mut output).expect("read MCP output");
        output
    });
    let mut stdin = child.stdin.take().expect("stdin");
    for request in before_barrier {
        writeln!(stdin, "{request}").expect("write request before barrier");
    }
    stdin.flush().expect("flush requests before barrier");

    let barrier_deadline = Instant::now() + SESSION_BARRIER_TIMEOUT;
    while !barrier() {
        if Instant::now() >= barrier_deadline {
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
            let _ = output_reader.join();
            cleanup_ephemeral();
            panic!("MCP session barrier did not resolve within {SESSION_BARRIER_TIMEOUT:?}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    for request in after_barrier {
        writeln!(stdin, "{request}").expect("write request after barrier");
    }
    drop(stdin);

    let request_count = before_barrier.len().saturating_add(after_barrier.len());
    let request_count = u32::try_from(request_count).unwrap_or(u32::MAX);
    let exit_timeout = SESSION_EXIT_BASE_TIMEOUT
        .saturating_add(SESSION_EXIT_PER_REQUEST_TIMEOUT.saturating_mul(request_count));
    let deadline = Instant::now() + exit_timeout;
    let status = loop {
        if let Some(status) = child.try_wait().expect("inspect MCP process") {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            let _ = output_reader.join();
            cleanup_ephemeral();
            panic!("MCP server did not exit within {exit_timeout:?}");
        }
        thread::sleep(Duration::from_millis(5));
    };
    let stdout = output_reader.join().expect("MCP output reader");

    assert!(status.success(), "server exited with an error");
    cleanup_ephemeral();

    String::from_utf8(stdout)
        .expect("utf8 output")
        .lines()
        .map(|line| serde_json::from_str(line).expect("every reply is valid JSON"))
        .collect()
}

fn reply_by_id(replies: &[Value], id: u64) -> &Value {
    replies
        .iter()
        .find(|response| response["id"] == id)
        .unwrap_or_else(|| panic!("no reply with id {id}"))
}

#[test]
fn direct_study_over_stdio_needs_no_journey_and_keeps_reveal_protocol_unchanged() {
    let serial = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous-mcp-study-{}-{serial}",
        std::process::id()
    ));
    assert!(!root.exists());
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": { "name": name, "arguments": arguments }
        })
    };
    let replies = run_session_with_state(
        &[
            json!({
                "jsonrpc": "2.0", "id": 0, "method": "initialize",
                "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": "study-test", "version": "1" } }
            }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
            call(
                2,
                "study_room",
                json!({ "room": "lissajous", "locale": "ja" }),
            ),
            call(
                3,
                "study_room",
                json!({ "room": "lissajous", "locale": "ja-JP", "block": "lissajous.recurrence" }),
            ),
            call(
                4,
                "study_room",
                json!({ "room": "times-tables", "locale": "ja" }),
            ),
            call(
                5,
                "study_room",
                json!({ "room": "lissajous", "locale": "en", "depth": "mathematics" }),
            ),
            call(
                6,
                "study_room",
                json!({ "room": "lissajous", "locale": "ja", "depth": "notes" }),
            ),
            call(7, "reveal_room", json!({ "id": "lissajous" })),
        ],
        &root.join("journey"),
        &root.join("journal"),
    );

    let tool = reply_by_id(&replies, 1)["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "study_room")
        .expect("registered study tool");
    assert_eq!(tool["annotations"]["readOnlyHint"], true);
    // A client that reads the description must learn where the scarce depth is
    // written, so it never walks the catalog asking each room in turn.
    let described = tool["description"].as_str().expect("tool description");
    assert!(described.contains("authoredDepthRooms"));
    assert_eq!(tool["inputSchema"]["required"], json!(["room"]));
    assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    assert_eq!(
        tool["inputSchema"]["not"]["required"],
        json!(["depth", "block"])
    );
    for id in 2..=6 {
        assert_eq!(reply_by_id(&replies, id)["result"]["isError"], false);
    }
    // Catalog coverage rides on every response, including from a room that has
    // no authored treatment, which is exactly where a caller would start hunting.
    for id in [2, 4] {
        let coverage =
            &reply_by_id(&replies, id)["result"]["structuredContent"]["authoredDepthRooms"];
        assert_eq!(
            coverage["mathematics"],
            json!(numinous_core::AUTHORED_MATHEMATICS_ROOMS),
            "every study response must name where the depth is written"
        );
        assert!(coverage.get("explanation").is_none());
        assert!(coverage.get("notes").is_none());
    }
    let japanese = &reply_by_id(&replies, 2)["result"]["structuredContent"];
    assert_eq!(japanese["selection"]["depth"], "explanation");
    assert_eq!(japanese["locale"]["resolved"], "ja");
    assert!(
        japanese["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|block| block["translation"] == "reviewed_draft")
    );
    let direct = &reply_by_id(&replies, 3)["result"]["structuredContent"];
    assert_eq!(direct["selection"]["block"], "lissajous.recurrence");
    assert_eq!(direct["blocks"].as_array().unwrap().len(), 1);
    assert_eq!(direct["locale"]["requested"], "ja-jp");
    assert_eq!(direct["locale"]["fallback"], "parent_language");
    assert_eq!(direct["blocks"][0]["depth"], "mathematics");
    let fallback = &reply_by_id(&replies, 4)["result"]["structuredContent"];
    assert_eq!(fallback["locale"]["requested"], "ja");
    assert_eq!(fallback["locale"]["resolved"], "en");
    assert_eq!(fallback["locale"]["fallback"], "translation_unavailable");
    // Language fallback and depth availability are independent axes. This room
    // carries an English-only treatment, so a Japanese request resolves to
    // English and still offers mathematics. A translation that does not exist
    // must never read as content that does not exist.
    assert!(
        fallback["availableDepths"]
            .as_array()
            .unwrap()
            .iter()
            .any(|depth| depth == "mathematics"),
        "an English-only treatment must still offer its depth under fallback"
    );
    let english = &reply_by_id(&replies, 5)["result"]["structuredContent"];
    let counterpart = english["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|block| block["id"] == "lissajous.recurrence")
        .unwrap();
    let equations = |block: &Value| {
        block["parts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|part| part["kind"] == "equation")
            .map(|part| part["notation"].clone())
            .collect::<Vec<_>>()
    };
    assert!(!equations(counterpart).is_empty());
    assert_eq!(equations(&direct["blocks"][0]), equations(counterpart));
    let notes = &reply_by_id(&replies, 6)["result"]["structuredContent"];
    assert!(notes["blocks"].as_array().unwrap().iter().all(|block| {
        block["depth"] == "notes"
            && block["locale"]["resolved"] == "en"
            && block["locale"]["fallback"] == "translation_unavailable"
    }));
    assert_eq!(
        reply_by_id(&replies, 7)["result"]["isError"],
        true,
        "study does not award a visit or alter the earned reveal protocol"
    );
    assert!(
        !root.exists(),
        "the session must not create Journey or journal state"
    );
}

#[test]
fn direct_study_over_stdio_rejects_invalid_requests_and_preserves_state_bytes() {
    let serial = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous-mcp-study-state-{}-{serial}",
        std::process::id()
    ));
    std::fs::create_dir(&root).expect("isolated study fixture");
    let journey = root.join("journey");
    let journal = root.join("journal");
    let before_journey = b"visited lorenz\nplays 1\n";
    let before_journal = b"NUMINOUS_JOURNAL\t2\n";
    std::fs::write(&journey, before_journey).unwrap();
    std::fs::write(&journal, before_journal).unwrap();
    let mut requests = vec![
        json!({
            "jsonrpc": "2.0", "id": 0, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                "clientInfo": { "name": "study-test", "version": "1" } }
        }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "study_room", "arguments": { "room": "lissajous", "block": "lissajous.recurrence" } } }),
    ];
    let invalid = [
        json!({}),
        json!({ "room": false }),
        json!({ "room": "missing-room" }),
        json!({ "room": "lissajous", "locale": null }),
        json!({ "room": "lissajous", "locale": "ja_JP" }),
        json!({ "room": "lissajous", "depth": "deep" }),
        // A room with no authored treatment. Golden Angle used to be that
        // example and now carries one of its own.
        json!({ "room": "cellular-automata", "depth": "mathematics" }),
        json!({ "room": "lissajous", "block": "lissajous.missing" }),
        json!({ "room": "cellular-automata", "block": "lissajous.recurrence" }),
        json!({ "room": "lissajous", "block": "../recurrence" }),
        json!({ "room": "lissajous", "block": "lissajous.recurrence", "depth": "mathematics" }),
        json!({ "room": "lissajous", "visits": 100 }),
    ];
    for (index, arguments) in invalid.iter().enumerate() {
        requests.push(
            json!({ "jsonrpc": "2.0", "id": index + 2, "method": "tools/call",
            "params": { "name": "study_room", "arguments": arguments } }),
        );
    }
    let replies = run_session_with_state(&requests, &journey, &journal);
    assert_eq!(reply_by_id(&replies, 1)["result"]["isError"], false);
    for index in 0..invalid.len() {
        let result = &reply_by_id(&replies, index as u64 + 2)["result"];
        assert_eq!(result["isError"], true, "invalid request {index}: {result}");
        assert!(
            result.get("structuredContent").is_none(),
            "no substitute content on failure"
        );
    }
    assert_eq!(std::fs::read(&journey).unwrap(), before_journey.as_slice());
    assert_eq!(std::fs::read(&journal).unwrap(), before_journal.as_slice());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 2);
    std::fs::remove_dir_all(root).expect("study fixture cleanup");
}

#[test]
fn compact_mode_is_discoverable_and_compatible_over_real_stdio() {
    let call = |id: u64, mode: Option<&str>| {
        let mut arguments = json!({"id":"times-tables","t":0.25});
        if let Some(mode) = mode {
            arguments
                .as_object_mut()
                .expect("arguments object")
                .insert("response_mode".to_string(), json!(mode));
        }
        json!({
            "jsonrpc":"2.0","id":id,"method":"tools/call",
            "params":{"name":"play_room","arguments":arguments}
        })
    };
    let replies = run_session(&[
        json!({
            "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"numinous-test","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        call(2, None),
        call(3, Some("full")),
        call(4, Some("compact")),
        call(5, Some("brief")),
        json!({"jsonrpc":"2.0","id":6,"method":"ping"}),
        json!({
            "jsonrpc":"2.0","id":7,"method":"tools/call",
            "params":{"name":"list_rooms","arguments":{"response_mode":"compact"}}
        }),
    ]);
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };

    assert_eq!(by_id(0)["result"]["protocolVersion"], "2025-06-18");

    let play_schema = by_id(1)["result"]["tools"]
        .as_array()
        .and_then(|tools| tools.iter().find(|tool| tool["name"] == "play_room"))
        .expect("play_room schema");
    assert_eq!(
        play_schema["inputSchema"]["properties"]["response_mode"]["enum"],
        json!(["full", "compact"])
    );
    assert_eq!(by_id(2)["result"], by_id(3)["result"]);
    assert_eq!(
        by_id(2)["result"]["structuredContent"],
        by_id(4)["result"]["structuredContent"]
    );
    assert!(text_of(by_id(4)).len() < text_of(by_id(2)).len());
    assert!(text_of(by_id(4)).contains("structuredContent.render"));
    assert_eq!(by_id(5)["result"]["isError"], true);
    assert!(text_of(by_id(5)).contains("must be one of"));
    assert!(
        by_id(6)["result"].is_object(),
        "server continues after error"
    );
    let compact_catalog = text_of(by_id(7));
    for door in ["touch", "strange-loop", "wander"] {
        assert!(
            compact_catalog.contains(door),
            "compact catalog omitted {door}: {compact_catalog}"
        );
    }
    let structured_catalog = &by_id(7)["result"]["structuredContent"];
    assert_eq!(
        structured_catalog["threshold"]["doors"]
            .as_array()
            .map(Vec::len),
        Some(3)
    );
    assert_eq!(
        structured_catalog["chain"]["steps"][0]["id"],
        "cellular-automata"
    );
    assert_eq!(
        structured_catalog["chain"]["steps"][5]["id"],
        "strange-loop"
    );
    assert_eq!(
        structured_catalog["count"].as_u64(),
        Some(numinous_core::ROOM_CATALOG.len() as u64)
    );
}

#[test]
fn show_is_sessionless_across_every_supported_protocol_revision() {
    let legacy = |version: &str| {
        run_session(&[
            json!({
                "jsonrpc":"2.0","id":1,"method":"initialize","params":{
                    "protocolVersion":version,
                    "capabilities":{},
                    "clientInfo":{"name":"show-replay-test","version":"1.0"}
                }
            }),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({
                "jsonrpc":"2.0","id":2,"method":"tools/call","params":{
                    "name":"watch_show",
                    "arguments":{"position":3,"seed":41,"motion":"reduced"}
                }
            }),
        ])
    };
    let mut projections = Vec::new();
    for version in ["2025-06-18", "2025-11-25"] {
        let first = legacy(version);
        let second = legacy(version);
        let first_show = &reply_by_id(&first, 2)["result"]["structuredContent"];
        let second_show = &reply_by_id(&second, 2)["result"]["structuredContent"];
        assert_eq!(first_show, second_show, "{version} replay drifted");
        projections.push(first_show.clone());
    }

    let modern_request = json!({
        "jsonrpc":"2.0","id":1,"method":"tools/call","params":{
            "_meta":{
                "io.modelcontextprotocol/protocolVersion":"2026-07-28",
                "io.modelcontextprotocol/clientInfo":{"name":"show-replay-test","version":"1.0"},
                "io.modelcontextprotocol/clientCapabilities":{}
            },
            "name":"watch_show",
            "arguments":{"position":3,"seed":41,"motion":"reduced"}
        }
    });
    let first = run_session(std::slice::from_ref(&modern_request));
    let second = run_session(&[modern_request]);
    let first_show = &reply_by_id(&first, 1)["result"]["structuredContent"];
    let second_show = &reply_by_id(&second, 1)["result"]["structuredContent"];
    assert_eq!(first_show, second_show, "modern replay drifted");
    projections.push(first_show.clone());
    assert!(projections.windows(2).all(|pair| pair[0] == pair[1]));
    assert_eq!(first_show["segment"]["room"], "busy-beaver");
    assert_eq!(first_show["next"]["arguments"]["position"], 4);
    assert_eq!(first_show["effects"]["continuationStored"], false);
}

/// The text content of a tool-call response.
fn text_of(response: &Value) -> &str {
    response["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
}

fn modern_meta(capabilities: Value) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {
            "name": "numinous-stdio-test",
            "version": "1.0"
        },
        "io.modelcontextprotocol/clientCapabilities": capabilities
    })
}

#[test]
fn packaged_room_findings_stay_fixed_over_real_stdio() {
    let call = |id: u64, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{
                "_meta":modern_meta(json!({})),
                "name":"play_room",
                "arguments":arguments
            }
        })
    };
    let replies = run_session(&[
        call(
            1,
            json!({
                "id":"the-only-move",
                "t":0.40,
                "pokes":[
                    [0.32,0.32],[0.50,0.32],[0.68,0.32],
                    [0.32,0.50],[0.50,0.50],[0.68,0.50],
                    [0.32,0.68],[0.50,0.68],[0.68,0.68]
                ]
            }),
        ),
        call(
            2,
            json!({
                "id":"degree-720",
                "gesture":[
                    {"kind":"down","x":0.20,"y":0.45,"t":0.0},
                    {"kind":"up","x":0.85,"y":0.45,"t":0.0}
                ]
            }),
        ),
        call(3, json!({"id":"degree-720","pokes":[[0.85,0.45]]})),
    ]);

    let only_move = &reply_by_id(&replies, 1)["result"]["structuredContent"];
    assert_eq!(only_move["goalMet"], true);
    let status = only_move["status"].as_str().unwrap_or_default();
    assert!(status.contains("WON 1"), "{status}");
    assert!(status.contains("WASTE #2,#4,#6"), "{status}");

    let across = &reply_by_id(&replies, 2)["result"]["structuredContent"];
    assert_eq!(across["goalMet"], false);
    let status = across["status"].as_str().unwrap_or_default();
    assert!(status.contains("TURNS 2.00"), "{status}");
    assert!(status.contains("TWIST +2.00"), "{status}");
    assert!(!status.contains("OVER"), "{status}");

    let stone = &reply_by_id(&replies, 3)["result"]["structuredContent"];
    assert_eq!(stone["goalMet"], true);
    assert!(
        stone["status"]
            .as_str()
            .unwrap_or_default()
            .contains("OVER")
    );
}

#[test]
fn modern_play_room_returns_exact_temporal_evidence_over_real_stdio() {
    let play = |id: u64, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{
                "_meta":modern_meta(json!({})),
                "name":"play_room",
                "arguments":arguments
            }
        })
    };
    let replies = run_session(&[
        json!({
            "jsonrpc":"2.0", "id":1, "method":"tools/list",
            "params":{"_meta":modern_meta(json!({}))}
        }),
        play(
            2,
            json!({
                "id":"times-tables","width":40,"height":20,
                "from_t":0.2,"t":0.35,"variation":3
            }),
        ),
        play(
            3,
            json!({
                "id":"times-tables","width":40,"height":20,
                "t":0.2,"variation":3
            }),
        ),
        play(
            4,
            json!({
                "id":"times-tables","width":40,"height":20,
                "t":0.35,"variation":3
            }),
        ),
    ]);
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };

    let play_schema = by_id(1)["result"]["tools"]
        .as_array()
        .and_then(|tools| tools.iter().find(|tool| tool["name"] == "play_room"))
        .expect("play_room schema");
    assert_eq!(
        play_schema["inputSchema"]["dependentRequired"]["from_t"],
        json!(["t"])
    );
    let paired = &by_id(2)["result"]["structuredContent"];
    assert_eq!(paired["temporal"]["schema"], "numinous.temporal-evidence");
    assert_eq!(paired["temporal"]["fromT"], 0.2);
    assert_eq!(paired["temporal"]["toT"], 0.35);
    assert_eq!(
        paired["temporal"]["fromRender"],
        by_id(3)["result"]["structuredContent"]["render"]
    );
    assert_eq!(
        paired["render"],
        by_id(4)["result"]["structuredContent"]["render"]
    );
    assert!(text_of(by_id(2)).contains("Temporal:"));
}

#[test]
fn temporal_play_records_the_coarse_journey_visit_without_touching_the_journal() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_temporal_persistence_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh temporal persistence root");
    let journey = root.join("journey.txt");
    let journal = root.join("journal.txt");
    numinous_core::record_journal_file(
        &journal,
        numinous_core::JournalRecord {
            recorded_at_utc: 200,
            event_at_utc: 100,
            source: numinous_core::JOURNAL_SOURCE_SELF_AUTHORED,
            kind: "encounter",
            subject: "before-temporal-play",
            text: "Keep this exact player-chosen record.",
            affect: None,
        },
    )
    .expect("seed player journal");
    let journal_before = std::fs::read(&journal).expect("read seeded journal");

    let replies = run_session_with_state(
        &[
            json!({
                "jsonrpc":"2.0", "id":1, "method":"initialize", "params":{
                    "protocolVersion":"2025-11-25", "capabilities":{},
                    "clientInfo":{"name":"temporal-persistence","version":"1.0"}
                }
            }),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({
                "jsonrpc":"2.0", "id":2, "method":"tools/call", "params":{
                    "name":"play_room", "arguments":{
                        "id":"times-tables", "from_t":0.2, "t":0.35,
                        "width":40, "height":20
                    }
                }
            }),
            json!({
                "jsonrpc":"2.0", "id":3, "method":"tools/call", "params":{
                    "name":"play_room", "arguments":{
                        "id":"times-tables", "receipt":true,
                        "width":40, "height":20
                    }
                }
            }),
            json!({
                "jsonrpc":"2.0", "id":4, "method":"tools/call",
                "params":{"name":"read_journal","arguments":{}}
            }),
        ],
        &journey,
        &journal,
    );
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };
    assert_eq!(by_id(2)["result"]["isError"], false);
    assert_eq!(by_id(3)["result"]["isError"], false);
    assert_eq!(
        by_id(3)["result"]["structuredContent"]["encounter"]["schema"],
        "numinous.encounter-receipt"
    );
    assert_eq!(by_id(4)["result"]["structuredContent"]["totalEntries"], 1);

    let persisted_journey = numinous_core::load_journey_file(&journey);
    assert!(persisted_journey.visited.contains("times-tables"));
    assert_eq!(
        std::fs::read(&journal).expect("read journal after temporal play"),
        journal_before,
        "temporal play and a receipt must not promote any action or result into the journal"
    );

    numinous_core::erase_journal_file(&journal).expect("erase test journal");
    numinous_core::remove_persisted_file(&journey).expect("erase test journey");
    std::fs::remove_dir(&root).expect("empty temporal persistence root");
}

#[test]
fn a_receipt_is_kept_only_when_the_player_promotes_a_live_match() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_receipt_promotion_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh receipt promotion root");
    let journey = root.join("journey.txt");
    let journal = root.join("journal.txt");

    let replies = run_session_with_state(
        &[
            json!({
                "jsonrpc":"2.0", "id":1, "method":"initialize", "params":{
                    "protocolVersion":"2025-11-25", "capabilities":{},
                    "clientInfo":{"name":"receipt-promotion","version":"1.0"}
                }
            }),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({
                "jsonrpc":"2.0", "id":2, "method":"tools/call", "params":{
                    "name":"play_room", "arguments":{
                        "id":"times-tables", "receipt":true,
                        "width":40, "height":20
                    }
                }
            }),
            json!({
                "jsonrpc":"2.0", "id":3, "method":"tools/call",
                "params":{"name":"read_journal","arguments":{}}
            }),
        ],
        &journey,
        &journal,
    );
    assert_eq!(reply_by_id(&replies, 2)["result"]["isError"], false);
    let receipt = reply_by_id(&replies, 2)["result"]["structuredContent"]["encounter"].clone();
    let digest = receipt["resultDigest"].as_str().expect("result digest");
    assert_eq!(
        reply_by_id(&replies, 3)["result"]["structuredContent"]["totalEntries"],
        0
    );

    let forged = {
        let mut bad = receipt.clone();
        if let Some(digest) = bad.get_mut("resultDigest") {
            *digest = json!("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");
        }
        bad
    };
    let creation = numinous_core::StudioCreation::new("sin(a*x)", -2.0, 2.0, 0.5)
        .expect("creation")
        .with_title("A Kept Wave")
        .expect("title")
        .with_author("First Hand")
        .expect("author")
        .with_era(numinous_core::Era::Vector);
    let kept = run_session_with_state(
        &[
            json!({
                "jsonrpc":"2.0", "id":1, "method":"initialize", "params":{
                    "protocolVersion":"2025-11-25", "capabilities":{},
                    "clientInfo":{"name":"receipt-promotion","version":"1.0"}
                }
            }),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({
                "jsonrpc":"2.0", "id":2, "method":"tools/call", "params":{
                    "name":"record_journal", "arguments":{
                        "kind":"encounter",
                        "text":"I want to keep this look.",
                        "source":"numinous-result",
                        "receipt": receipt.clone()
                    }
                }
            }),
            json!({
                "jsonrpc":"2.0", "id":3, "method":"tools/call", "params":{
                    "name":"record_journal", "arguments":{
                        "kind":"encounter",
                        "subject":"times-tables",
                        "text":"A forged digest is not a keep.",
                        "receipt": forged
                    }
                }
            }),
            json!({
                "jsonrpc":"2.0", "id":4, "method":"tools/call", "params":{
                    "name":"record_journal", "arguments":{
                        "kind":"encounter",
                        "subject":"times-tables",
                        "text":"Impersonation without a receipt.",
                        "source":"numinous-result"
                    }
                }
            }),
            json!({
                "jsonrpc":"2.0", "id":5, "method":"tools/call",
                "params":{"name":"read_journal","arguments":{}}
            }),
            json!({
                "jsonrpc":"2.0", "id":6, "method":"tools/call", "params":{
                    "name":"export_journal", "arguments":{
                        "format":"portable-1",
                        "receipt":receipt,
                        "creation":creation.to_num_file()
                    }
                }
            }),
            json!({
                "jsonrpc":"2.0", "id":7, "method":"tools/call", "params":{
                    "name":"export_journal", "arguments":{
                        "format":"portable-1", "receipt":forged
                    }
                }
            }),
            json!({
                "jsonrpc":"2.0", "id":8, "method":"tools/call",
                "params":{"name":"erase_journal","arguments":{"confirm":true}}
            }),
            json!({
                "jsonrpc":"2.0", "id":9, "method":"tools/call",
                "params":{"name":"read_journal","arguments":{}}
            }),
        ],
        &journey,
        &journal,
    );
    assert_eq!(reply_by_id(&kept, 2)["result"]["isError"], false);
    assert_eq!(
        reply_by_id(&kept, 2)["result"]["structuredContent"]["source"],
        "numinous-result"
    );
    assert_eq!(
        reply_by_id(&kept, 2)["result"]["structuredContent"]["subject"],
        format!("receipt:{digest}")
    );
    assert!(
        reply_by_id(&kept, 2)["result"]["structuredContent"]
            .get("receipt")
            .is_none()
    );
    assert_eq!(reply_by_id(&kept, 3)["result"]["isError"], true);
    assert_eq!(reply_by_id(&kept, 4)["result"]["isError"], true);
    let page = &reply_by_id(&kept, 5)["result"]["structuredContent"];
    assert_eq!(page["totalEntries"], 1);
    let expected_subject = format!("receipt:{digest}");
    assert_eq!(page["entries"][0]["subject"], expected_subject);
    assert_eq!(page["entries"][0]["source"], "numinous-result");
    assert_eq!(page["entries"][0]["text"], "I want to keep this look.");
    let capsule = &reply_by_id(&kept, 6)["result"]["structuredContent"];
    assert_eq!(capsule["schema"], "numinous.portable-evidence-capsule");
    assert_eq!(capsule["manifest"]["closedFileSet"], true);
    assert_eq!(
        capsule["manifest"]["selection"]["receiptResultDigest"],
        digest
    );
    assert_eq!(capsule["manifest"]["selection"]["creationIncluded"], true);
    let paths = capsule["files"]
        .as_array()
        .expect("capsule files")
        .iter()
        .map(|file| file["path"].as_str().expect("capsule path"))
        .collect::<Vec<_>>();
    assert!(paths.contains(&"native/encounter-receipt.json"));
    assert!(paths.contains(&"creations/studio.num"));
    assert_eq!(reply_by_id(&kept, 7)["result"]["isError"], true);
    let erased = &reply_by_id(&kept, 8)["result"]["structuredContent"];
    assert_eq!(erased["recoverableManagedResidue"], 0);
    assert_eq!(erased["managedSidecarFiles"], 0);
    assert_eq!(
        reply_by_id(&kept, 9)["result"]["structuredContent"]["totalEntries"],
        0
    );

    let inventory = numinous_core::inspect_journal_file(&journal).expect("erased inventory");
    assert!(!inventory.exists);
    assert_eq!(inventory.sidecar_files, 0);
    numinous_core::remove_persisted_file(&journey).expect("erase test journey");
    std::fs::remove_dir(&root).expect("empty receipt promotion root");
}

#[test]
fn receipt_digests_match_across_two_mcp_processes() {
    let plays = [
        json!({
            "jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{
                "name":"play_room", "arguments":{
                    "id":"times-tables", "receipt":true,
                    "width":40, "height":20
                }
            }
        }),
        json!({
            "jsonrpc":"2.0", "id":2, "method":"tools/call", "params":{
                "name":"play_room", "arguments":{
                    "id":"double-pendulum", "receipt":true,
                    "width":40, "height":20,
                    "gesture":[
                        {"kind":"down","x":0.2,"y":0.3,"t":0.1},
                        {"kind":"move","x":0.7,"y":0.8,"t":0.4},
                        {"kind":"up","x":0.7,"y":0.8,"t":0.6}
                    ]
                }
            }
        }),
        json!({
            "jsonrpc":"2.0", "id":3, "method":"tools/call", "params":{
                "name":"play_room", "arguments":{
                    "id":"clifford", "receipt":true,
                    "width":40, "height":20, "t":0.4
                }
            }
        }),
        json!({
            "jsonrpc":"2.0", "id":4, "method":"tools/call", "params":{
                "name":"play_room", "arguments":{
                    "id":"dejong", "receipt":true,
                    "width":40, "height":20, "t":0.4
                }
            }
        }),
        json!({
            "jsonrpc":"2.0", "id":5, "method":"tools/call", "params":{
                "name":"play_room", "arguments":{
                    "id":"lorenz", "receipt":true,
                    "width":40, "height":20, "t":0.4
                }
            }
        }),
    ];
    let encounters_of = |root_label: &str| -> Vec<Value> {
        let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "numinous_mcp_receipt_process_{root_label}_{}_{}",
            std::process::id(),
            session
        ));
        std::fs::create_dir(&root).expect("fresh receipt process root");
        let journey = root.join("journey.txt");
        let journal = root.join("journal.txt");
        let replies = run_session_with_state(&plays, &journey, &journal);
        let encounters = replies
            .iter()
            .map(|r| r["result"]["structuredContent"]["encounter"].clone())
            .collect();
        numinous_core::erase_journal_file(&journal).ok();
        numinous_core::remove_persisted_file(&journey).ok();
        let _ = std::fs::remove_dir(&root);
        encounters
    };
    let first_all = encounters_of("a");
    let second_all = encounters_of("b");
    assert_eq!(first_all.len(), plays.len());
    assert_eq!(
        first_all, second_all,
        "two processes must issue identical receipts"
    );
    for first in &first_all {
        assert_eq!(first["schema"], "numinous.encounter-receipt");
        for field in ["fingerprint", "actionDigest", "resultDigest"] {
            let hex = first[field].as_str().unwrap_or_default();
            assert_eq!(hex.len(), 64, "{field} must be 32 bytes as lowercase hex");
            assert!(
                hex.bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
                "{field} must be lowercase hex: {hex}"
            );
        }
        assert!(first.get("issuedAt").is_none());
    }
}

#[test]
fn descriptions_and_withheld_wagers_stay_honest_over_real_stdio() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_reveal_gate_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh reveal gate root");
    let journey = root.join("journey.txt");
    let journal = root.join("journal.txt");

    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };
    let replies = run_session_with_state(
        &[
            call(1, "describe_room", json!({"id":"kepler-laws"})),
            call(2, "reveal_room", json!({"id":"kepler-laws"})),
            call(
                3,
                "play_room",
                json!({
                    "id":"times-tables", "t":0.375,
                    "place_wager":"mandelbrot", "width":40, "height":18
                }),
            ),
            call(4, "reveal_room", json!({"id":"times-tables"})),
            call(
                5,
                "play_room",
                json!({
                    "id":"times-tables", "t":0.375,
                    "place_wager":"mandelbrot", "aha_summon":true,
                    "width":40, "height":18
                }),
            ),
            call(6, "reveal_room", json!({"id":"times-tables"})),
        ],
        &journey,
        &journal,
    );
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };

    let description = &by_id(1)["result"];
    assert_eq!(description["isError"], false);
    assert!(description["structuredContent"].get("reveal").is_none());
    assert!(!text_of(by_id(1)).contains("second law"));
    assert_eq!(by_id(2)["result"]["isError"], true);

    let withheld = &by_id(3)["result"]["structuredContent"];
    assert_eq!(withheld["goalMet"], true);
    assert_eq!(withheld["engineeredAha"]["beat"], "withheld");
    assert_eq!(withheld["engineeredAha"]["earn"], Value::Null);
    assert_eq!(withheld["engineeredAha"]["truth"], Value::Null);
    assert!(
        !withheld["status"]
            .as_str()
            .unwrap_or_default()
            .contains("NAILED")
    );
    assert_eq!(by_id(4)["result"]["isError"], true);

    let consolidated = &by_id(5)["result"]["structuredContent"];
    assert_eq!(consolidated["engineeredAha"]["beat"], "consolidated");
    assert_eq!(consolidated["engineeredAha"]["truth"], "mandelbrot");
    assert_eq!(by_id(6)["result"]["isError"], false);
    assert!(by_id(6)["result"]["structuredContent"]["reveal"].is_string());

    let persisted = numinous_core::load_journey_file(&journey);
    assert!(persisted.has_consolidated("times-tables"));
    numinous_core::remove_persisted_file(&journey).expect("erase test journey");
    std::fs::remove_dir(&root).expect("empty reveal gate root");
}

#[test]
fn modern_stateless_discovery_tools_and_prediction_work_over_real_stdio() {
    let replies = run_session(&[
        json!({
            "jsonrpc":"2.0", "id":1, "method":"server/discover",
            "params":{"_meta":modern_meta(json!({}))}
        }),
        json!({
            "jsonrpc":"2.0", "id":2, "method":"tools/list",
            "params":{"_meta":{
                "io.modelcontextprotocol/protocolVersion":"2026-07-28",
                "io.modelcontextprotocol/clientCapabilities":{}
            }}
        }),
        json!({
            "jsonrpc":"2.0", "id":3, "method":"tools/call",
            "params":{
                "_meta":modern_meta(json!({"elicitation":{"form":{}}})),
                "name":"predict",
                "arguments":{"id":"slope-rider","seed":4}
            }
        }),
        json!({
            "jsonrpc":"2.0", "id":4, "method":"tools/call",
            "params":{
                "_meta":modern_meta(json!({"elicitation":{"form":{}}})),
                "name":"predict",
                "arguments":{"id":"slope-rider","seed":4},
                "inputResponses":{
                    "prediction":{
                        "action":"accept",
                        "content":{"guess":0.0}
                    }
                }
            }
        }),
        json!({
            "jsonrpc":"2.0", "id":5, "method":"ping",
            "params":{"_meta":modern_meta(json!({}))}
        }),
    ]);
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };

    assert_eq!(by_id(1)["result"]["resultType"], "complete");
    assert_eq!(
        by_id(1)["result"]["supportedVersions"],
        json!(["2026-07-28", "2025-11-25", "2025-06-18"])
    );
    assert_eq!(by_id(1)["result"]["cacheScope"], "public");
    assert_eq!(by_id(2)["result"]["resultType"], "complete");
    assert_eq!(
        by_id(2)["result"]["tools"].as_array().map(Vec::len),
        Some(47)
    );
    assert_eq!(by_id(3)["result"]["resultType"], "input_required");
    assert_eq!(
        by_id(3)["result"]["inputRequests"]["prediction"]["method"],
        "elicitation/create"
    );
    assert_eq!(by_id(4)["result"]["resultType"], "complete");
    assert_eq!(by_id(4)["result"]["structuredContent"]["game"], "predict");
    assert_eq!(by_id(5)["error"]["code"], -32601);
}

#[test]
fn returning_journal_survives_two_processes_then_leaves_zero_managed_residue() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_returning_journal_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh journal acceptance root");
    let journal = root.join("journal.txt");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };
    let initialize = || {
        json!({
            "jsonrpc":"2.0", "id":1, "method":"initialize", "params":{
                "protocolVersion":"2025-11-25",
                "capabilities":{},
                "clientInfo":{"name":"returning-journal-acceptance","version":"1.0"}
            }
        })
    };

    let first = run_session_with_journal(
        &[
            initialize(),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            call(2, "read_journal", json!({})),
            call(
                3,
                "record_journal",
                json!({
                    "kind":"encounter",
                    "subject":"times-tables",
                    "text":"The rendered multiplier closed nine loops.",
                    "event_time_utc":100,
                    "source":"self-authored"
                }),
            ),
            call(
                4,
                "record_journal",
                json!({
                    "kind":"connection",
                    "subject":"times-tables",
                    "text":"Nine means nine visible lobes.",
                    "event_time_utc":101,
                    "source":"self-authored"
                }),
            ),
            call(5, "read_journal", json!({})),
        ],
        &journal,
    );
    let first_by_id = |id: u64| -> &Value {
        first
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("missing first-process response {id}"))
    };
    assert_eq!(
        first_by_id(2)["result"]["structuredContent"]["totalEntries"],
        0
    );
    assert_eq!(first_by_id(3)["result"]["structuredContent"]["entryId"], 1);
    assert_eq!(first_by_id(4)["result"]["structuredContent"]["entryId"], 2);
    assert_eq!(
        first_by_id(5)["result"]["structuredContent"]["totalEntries"],
        2
    );
    assert!(text_of(first_by_id(5)).contains("Nine means nine visible lobes."));
    assert!(
        journal.exists(),
        "first process persists the opted-in journal"
    );

    let second = run_session_with_journal(
        &[
            initialize(),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            call(2, "read_journal", json!({})),
            call(
                3,
                "correct_journal",
                json!({
                    "entry_id":2,
                    "text":"The visible lobe count follows multiplier minus one.",
                    "source":"self-authored"
                }),
            ),
            call(
                4,
                "play_room",
                json!({"id":"times-tables","t":0.25,"width":40,"height":20}),
            ),
            call(
                5,
                "record_journal",
                json!({
                    "kind":"encounter",
                    "subject":"times-tables",
                    "text":"Used the corrected connection in a new flagship encounter.",
                    "event_time_utc":102,
                    "source":"self-authored"
                }),
            ),
            call(6, "export_journal", json!({"limit":100})),
            call(7, "export_journal", json!({"limit":2,"format":"okf-0.2"})),
            call(8, "erase_journal", json!({"confirm":true})),
            call(9, "read_journal", json!({})),
        ],
        &journal,
    );
    let second_by_id = |id: u64| -> &Value {
        second
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("missing second-process response {id}"))
    };
    assert_eq!(
        second_by_id(2)["result"]["structuredContent"]["totalEntries"],
        2
    );
    assert_eq!(
        second_by_id(3)["result"]["structuredContent"]["supersedes"],
        2
    );
    assert_eq!(second_by_id(5)["result"]["structuredContent"]["entryId"], 4);
    let exported = &second_by_id(6)["result"]["structuredContent"];
    assert_eq!(exported["schema"], "numinous.experience-journal");
    assert_eq!(exported["schemaVersion"], 3);
    assert_eq!(exported["entries"].as_array().map(Vec::len), Some(4));
    assert_eq!(exported["entries"][0]["source"], "self-authored");
    assert_eq!(exported["entries"][0]["eventAtUtc"], 100);
    assert!(
        exported["entries"][0]["recordedAtUtc"]
            .as_u64()
            .is_some_and(|recorded| recorded > 100)
    );
    assert_eq!(exported["entries"][1]["current"], false);
    assert_eq!(exported["entries"][2]["current"], true);
    assert_eq!(exported["entries"][2]["supersedes"], 2);
    assert_eq!(exported["entries"][1]["source"], "self-authored");
    assert_eq!(exported["entries"][2]["source"], "self-authored");
    assert_eq!(exported["createdFile"], false);
    assert_eq!(exported["containsHostPath"], false);
    assert!(
        !serde_json::to_string(exported)
            .expect("export JSON")
            .contains(&root.display().to_string()),
        "portable export must not expose its host path"
    );
    let okf = &second_by_id(7)["result"]["structuredContent"];
    assert_eq!(okf["schema"], "open-knowledge-format");
    assert_eq!(okf["schemaVersion"], "0.2");
    assert_eq!(okf["sourceSchema"], "numinous.experience-journal");
    assert_eq!(okf["page"]["returned"], 2);
    assert_eq!(okf["page"]["hasMore"], true);
    assert_eq!(okf["page"]["nextAfterEntryId"], 2);
    assert_eq!(okf["files"][0]["path"], "index.md");
    assert_eq!(okf["files"][1]["path"], "entries/00000000000000000001.md");
    assert_eq!(okf["createdFile"], false);
    assert_eq!(okf["containsHostPath"], false);
    assert!(
        okf["files"][0]["content"]
            .as_str()
            .is_some_and(|content| content.starts_with("---\nokf_version: \"0.2\"\n---"))
    );
    assert!(
        !serde_json::to_string(okf)
            .expect("OKF export JSON")
            .contains(&root.display().to_string()),
        "OKF export must not expose its host path"
    );
    let erased = &second_by_id(8)["result"]["structuredContent"];
    assert_eq!(erased["recoverableManagedResidue"], 0);
    assert_eq!(erased["managedSidecarFiles"], 0);
    assert_eq!(erased["projectControlledExportFiles"], 0);
    assert_eq!(
        second_by_id(9)["result"]["structuredContent"]["totalEntries"],
        0
    );

    let inventory = numinous_core::inspect_journal_file(&journal).expect("final inventory");
    assert!(!inventory.exists);
    assert_eq!(inventory.sidecar_files, 0);
    assert!(!inventory.sidecar_scan_capped);
    std::fs::remove_dir(&root).expect("empty acceptance root");
}

#[test]
fn app_viewer_follows_a_real_times_tables_agent_session() {
    let mut viewer = SessionViewer::default();
    viewer.open().expect("open the App session viewer");
    let pairing_code = viewer.pairing_code().expect("fresh pairing code");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };
    // Wait until the viewer has absorbed every public projection before stop.
    // Stop clears unwritten queue frames, so racing stop after reveal drops
    // RevealRoom under CI load.
    let replies = run_session_with_barrier(
        &[
            json!({
                "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                    "protocolVersion":"2025-06-18",
                    "capabilities":{},
                    "clientInfo":{"name":"viewer-acceptance","version":"1.0"}
                }
            }),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            call(
                1,
                "broadcast_session",
                json!({"action":"start", "pairing_code": pairing_code}),
            ),
            call(2, "journey", json!({})),
            call(
                11,
                "study_room",
                json!({"room":"lissajous","locale":"ja","depth":"mathematics"}),
            ),
            call(
                3,
                "play_room",
                json!({
                    "id":"times-tables","from_t":0.1,"t":0.2,
                    "width":40,"height":20,"variation":42,
                    "response_mode":"compact"
                }),
            ),
            call(4, "challenge", json!({"id":"times-tables","seed":7})),
            call(
                5,
                "challenge",
                json!({"id":"times-tables","seed":7,"t":0.81,"pokes":[[0.375,0.5]]}),
            ),
            call(
                6,
                "play_room",
                json!({
                    "id":"times-tables","t":0.81,"width":40,"height":20,
                    "variation":42,"pokes":[[0.375,0.5]]
                }),
            ),
            call(
                7,
                "play_room",
                json!({
                    "id":"times-tables","from_t":0.2,"t":0.81,
                    "width":40,"height":20,"variation":42,
                    "pokes":[[0.375,0.5]],"place_wager":"mandelbrot",
                    "aha_summon":true
                }),
            ),
            call(8, "reveal_room", json!({"id":"times-tables"})),
            call(9, "journey", json!({})),
        ],
        || {
            viewer.retained_events().len() >= 6
                && viewer
                    .retained_events()
                    .last()
                    .is_some_and(|event| event.event.tool == PublicTool::RevealRoom)
        },
        &[call(10, "broadcast_session", json!({"action":"stop"}))],
    );
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };
    assert_eq!(by_id(1)["result"]["structuredContent"]["state"], "live");
    assert_eq!(by_id(11)["result"]["isError"], false);
    assert_eq!(
        by_id(11)["result"]["structuredContent"]["locale"]["resolved"],
        "ja"
    );
    assert_eq!(
        by_id(3)["result"]["structuredContent"]["temporal"]["fromT"],
        0.1
    );
    assert!(text_of(by_id(3)).contains("Temporal from t=0.100 to t=0.200"));
    assert_eq!(
        by_id(6)["result"]["structuredContent"]["status"],
        "K 5.00  CLOSED  4 LOBES  FOUND"
    );
    assert_eq!(by_id(6)["result"]["structuredContent"]["goalMet"], true);
    assert_eq!(
        by_id(6)["result"]["structuredContent"]["engineeredAha"]["earn"],
        Value::Null
    );
    assert_eq!(by_id(7)["result"]["isError"], false);
    assert!(by_id(7)["result"]["structuredContent"]["temporal"].is_object());
    assert!(by_id(7)["result"]["structuredContent"]["engineeredAha"].is_object());
    assert!(text_of(by_id(8)).contains("Mandelbrot"));
    assert_eq!(by_id(10)["result"]["structuredContent"]["state"], "stopped");

    let deadline = Instant::now() + Duration::from_secs(3);
    while viewer.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline, "viewer stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }
    let events = viewer.retained_events();
    assert_eq!(
        events
            .iter()
            .map(|event| event.event.tool)
            .collect::<Vec<_>>(),
        [
            PublicTool::PlayRoom,
            PublicTool::Challenge,
            PublicTool::Challenge,
            PublicTool::PlayRoom,
            PublicTool::PlayRoom,
            PublicTool::RevealRoom,
        ]
    );
    assert_eq!(
        events
            .iter()
            .map(|event| event.public_sequence)
            .collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5]
    );
    assert!(events.iter().all(|event| event.skipped.is_none()));
    assert_eq!(events[0].event.arguments["from_t"], 0.1);
    assert_eq!(events[0].event.arguments["t"], 0.2);
    assert!(events[0].event.arguments.get("response_mode").is_none());
    assert_eq!(
        events[0].event.result["structuredContent"]["temporal"]["fromT"],
        0.1
    );
    viewer.scrub(-1);
    let aha_fallback = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
    assert!(
        aha_fallback.lit_count() > 100,
        "the exact public temporal Aha result remains visible as text"
    );
    assert!(
        viewer.audio_selection().is_none(),
        "an engineered Aha overlay must not claim incomplete native replay"
    );
    assert_eq!(events[4].event.arguments["aha_summon"], true);
    assert_eq!(
        events[4].event.result["structuredContent"]["temporal"]["fromT"],
        0.2
    );
    viewer.scrub(-1);
    let k5_frame = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
    assert!(
        k5_frame.lit_count() > 1_000,
        "the retained K5 action reconstructs a native room frame"
    );
    let room_audio = viewer
        .audio_selection()
        .expect("the retained K5 action selects local sound");
    assert_eq!(room_audio.public_sequence(), 3);
    let room = numinous_core::all_rooms_with(42)
        .into_iter()
        .find(|room| room.meta().id == "times-tables")
        .expect("Times Tables variation");
    let inputs = numinous_core::inputs_from_pokes(&[(0.375, 0.5)], 0.81);
    assert_eq!(
        room_audio.render(8_000),
        Some(room.sound_input(0.81, &inputs).render(8_000)),
        "the real selected room replays exact shared core sound"
    );
    viewer.scrub(-3);
    let temporal_destination = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
    assert!(
        temporal_destination.lit_count() > 1_000,
        "the compact temporal action reconstructs its native destination"
    );
    let temporal_audio = viewer
        .audio_selection()
        .expect("temporal destination selects local sound");
    assert_eq!(temporal_audio.public_sequence(), 0);
    assert_eq!(
        temporal_audio.render(8_000),
        Some(room.sound_input(0.2, &[]).render(8_000)),
        "Watch Agent replays the destination t, not the origin from_t"
    );
    let public_bytes = serde_json::to_string(&events).expect("serialize public evidence");
    for forbidden in [
        "viewer-acceptance",
        "clientInfo",
        "jsonrpc",
        "pairing_code",
        "NUMINOUS_JOURNEY",
        "NUMINOUS_SCORES",
    ] {
        assert!(
            !public_bytes.contains(forbidden),
            "public evidence contained private field {forbidden}"
        );
    }

    viewer.close();
    assert_eq!(viewer.status(), ViewerStatus::Closed);
    assert!(viewer.retained_events().is_empty());
}

#[test]
fn app_viewer_reconstructs_a_real_studio_agent_creation() {
    let mut viewer = SessionViewer::default();
    viewer.open().expect("open the App session viewer");
    let pairing_code = viewer.pairing_code().expect("fresh pairing code");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };
    let replies = run_session(&[
        json!({
            "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"studio-viewer-acceptance","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(
            1,
            "broadcast_session",
            json!({"action":"start", "pairing_code": pairing_code}),
        ),
        call(
            2,
            "plot_expression",
            json!({
                "expr":"sin(a*x) + x/3", "xmin":-4.0, "xmax":5.0, "a":2.0
            }),
        ),
        call(3, "broadcast_session", json!({"action":"stop"})),
    ]);
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };
    assert_eq!(by_id(1)["result"]["structuredContent"]["state"], "live");
    assert!(text_of(by_id(2)).contains("sin(a*x) + x/3"));
    assert_eq!(by_id(3)["result"]["structuredContent"]["state"], "stopped");

    let deadline = Instant::now() + Duration::from_secs(2);
    while viewer.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline, "viewer stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }
    let events = viewer.retained_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.tool, PublicTool::PlotExpression);
    assert_eq!(events[0].public_sequence, 0);
    assert!(events[0].skipped.is_none());
    let frame = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
    let expression = numinous_core::parse("sin(a*x) + x/3").expect("accepted expression");
    let mut expected = Raster::with_accent(360, 220, [198, 132, 255]);
    draw_curve(
        &mut expected,
        CurveLayout {
            width: 360,
            height: 220,
            top: 35.0,
            bottom_margin: 18.0,
        },
        -4.0,
        5.0,
        |x| Some(numinous_core::eval(&expression, x, 2.0)),
    )
    .expect("expected native Studio curve");
    let actual_rgba = frame.to_rgba();
    let expected_rgba = expected.to_rgba();
    let body_start = 31 * 360 * 4;
    let body_end = (220 - 13) * 360 * 4;
    assert_eq!(
        &actual_rgba[body_start..body_end],
        &expected_rgba[body_start..body_end],
        "the retained expression reconstructs the exact native Studio body outside viewer chrome"
    );
    let body_lit = expected_rgba[body_start..body_end]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| chunk.as_slice())
        .filter(|pixel| *pixel != [10, 11, 15, 255])
        .count();
    assert!(body_lit > 100, "the native Studio body contains a curve");
    let studio_audio = viewer
        .audio_selection()
        .expect("the retained expression selects local sound");
    assert_eq!(studio_audio.public_sequence(), 0);
    assert_eq!(
        studio_audio.render(8_000),
        Some(numinous_core::to_melody(&expression, -4.0, 5.0, 32, 2.0).render(8_000)),
        "the real selected expression replays exact shared Studio sound"
    );
    let public_bytes = serde_json::to_string(&events).expect("serialize public evidence");
    for forbidden in [
        "studio-viewer-acceptance",
        "clientInfo",
        "jsonrpc",
        "pairing_code",
        "NUMINOUS_JOURNEY",
        "NUMINOUS_SCORES",
    ] {
        assert!(
            !public_bytes.contains(forbidden),
            "public evidence contained private field {forbidden}"
        );
    }

    viewer.close();
    assert!(viewer.retained_events().is_empty());
}

#[test]
fn app_viewer_reconstructs_a_real_normalized_nim_agent_opening() {
    let mut viewer = SessionViewer::default();
    viewer.open().expect("open the App session viewer");
    let pairing_code = viewer.pairing_code().expect("fresh pairing code");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };
    let before_stop = [
        json!({
            "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"nim-viewer-acceptance","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(
            1,
            "broadcast_session",
            json!({"action":"start", "pairing_code": pairing_code}),
        ),
        call(2, "nim", json!({"seed": 23, "daily": false})),
        call(
            3,
            "nim",
            json!({
                "seed": 23,
                "moves": vec![json!([1, 1]); numinous_core::nim::MAX_REPLAY_TURNS + 1]
            }),
        ),
        call(4, "nim", json!({"seed": -1})),
    ];
    let after_stop = [call(5, "broadcast_session", json!({"action":"stop"}))];
    let replies = run_session_with_barrier(
        &before_stop,
        || viewer.retained_events().len() == 1,
        &after_stop,
    );
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };
    assert_eq!(by_id(1)["result"]["structuredContent"]["state"], "live");
    assert_eq!(by_id(2)["result"]["structuredContent"]["game"], "nim");
    assert_eq!(by_id(2)["result"]["structuredContent"]["seed"], 23);
    assert_eq!(by_id(3)["result"]["isError"], true);
    assert!(text_of(by_id(3)).contains("at most 64"));
    assert_eq!(by_id(4)["result"]["isError"], true);
    assert!(text_of(by_id(4)).contains("at least 0"));
    assert_eq!(by_id(5)["result"]["structuredContent"]["state"], "stopped");

    let deadline = Instant::now() + Duration::from_secs(2);
    while viewer.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline, "viewer stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }
    let events = viewer.retained_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.tool, PublicTool::Nim);
    assert_eq!(events[0].public_sequence, 0);
    assert_eq!(
        Value::Object(events[0].event.arguments.clone()),
        json!({"seed": 23})
    );
    assert!(events[0].skipped.is_none());

    let frame = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
    let replay = numinous_core::nim::replay(23, &[]).expect("opening Nim replay");
    let expected = draw_nim_board(&replay.heaps, None, 360, 220).expect("native Nim board");
    let actual_rgba = frame.to_rgba();
    let expected_rgba = expected.to_rgba();
    let body_start = 31 * 360 * 4;
    let body_end = (220 - 13) * 360 * 4;
    assert_eq!(
        &actual_rgba[body_start..body_end],
        &expected_rgba[body_start..body_end],
        "the retained Nim action reconstructs the exact native game body outside viewer chrome"
    );
    let body_lit = expected_rgba[body_start..body_end]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| chunk.as_slice())
        .filter(|pixel| *pixel != [10, 11, 15, 255])
        .count();
    assert!(body_lit > 100, "the native Nim body contains heap geometry");
    let public_bytes = serde_json::to_string(&events).expect("serialize public evidence");
    for forbidden in [
        "nim-viewer-acceptance",
        "clientInfo",
        "jsonrpc",
        "pairing_code",
        "NUMINOUS_JOURNEY",
        "NUMINOUS_SCORES",
    ] {
        assert!(
            !public_bytes.contains(forbidden),
            "public evidence contained private field {forbidden}"
        );
    }

    viewer.close();
    assert!(viewer.retained_events().is_empty());
}

#[test]
fn app_viewer_reconstructs_a_real_munch_agent_opening() {
    let mut viewer = SessionViewer::default();
    viewer.open().expect("open the App session viewer");
    let pairing_code = viewer.pairing_code().expect("fresh pairing code");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };
    let seed = 7_u64;
    let before_stop = [
        json!({
            "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"munch-viewer-acceptance","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(
            1,
            "broadcast_session",
            json!({"action":"start", "pairing_code": pairing_code}),
        ),
        call(2, "munch", json!({"seed": seed})),
        call(3, "munch", json!({"seed": seed, "bites": [0]})),
        call(4, "journey", json!({})),
    ];
    let after_stop = [call(5, "broadcast_session", json!({"action":"stop"}))];
    let replies = run_session_with_barrier(
        &before_stop,
        || viewer.retained_events().len() == 1,
        &after_stop,
    );
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };
    assert_eq!(by_id(1)["result"]["structuredContent"]["state"], "live");
    assert_eq!(by_id(2)["result"]["structuredContent"]["game"], "munch");
    assert_eq!(
        by_id(2)["result"]["structuredContent"]["round"],
        numinous_core::FULL_DECK_ROUND
    );
    assert_eq!(by_id(3)["result"]["isError"], true);
    assert_eq!(by_id(5)["result"]["structuredContent"]["state"], "stopped");

    let deadline = Instant::now() + Duration::from_secs(2);
    while viewer.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline, "viewer stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }
    let events = viewer.retained_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.tool, PublicTool::Munch);
    assert_eq!(events[0].public_sequence, 0);
    assert_eq!(
        Value::Object(events[0].event.arguments.clone()),
        json!({"seed": seed})
    );

    let frame = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
    let board = numinous_core::build_board(seed, numinous_core::FULL_DECK_ROUND);
    let expected_play = numinous_app::play::MunchPlay {
        board,
        seed,
        round: numinous_core::FULL_DECK_ROUND,
        cursor: 30,
        bites: std::collections::BTreeSet::new(),
        graded: None,
        bite_flash: None,
    };
    let expected = numinous_app::game_draw::draw_munch(
        &expected_play,
        0,
        numinous_app::input_legend::InputMode::KeyboardMouse,
        numinous_app::input_legend::ControllerFace::Generic,
        360,
        220,
    );
    let actual_rgba = frame.to_rgba();
    let expected_rgba = expected.to_rgba();
    let body_start = 31 * 360 * 4;
    let body_end = (220 - 13) * 360 * 4;
    assert_eq!(
        &actual_rgba[body_start..body_end],
        &expected_rgba[body_start..body_end],
        "the retained Munch action reconstructs the exact native game body outside viewer chrome"
    );
    let body_lit = expected_rgba[body_start..body_end]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| chunk.as_slice())
        .filter(|pixel| *pixel != [10, 11, 15, 255])
        .count();
    assert!(
        body_lit > 100,
        "the native Munch body contains board geometry"
    );
    let munch_audio = viewer
        .audio_selection()
        .expect("the retained Munch opening selects local sound");
    assert_eq!(munch_audio.public_sequence(), 0);
    let expected_sound =
        numinous_core::SoundSpec::tone(196.0 + (seed % 5) as f32 * 16.0, 2.0, 0.04);
    assert_eq!(
        munch_audio.render(8_000),
        Some(expected_sound.render(8_000)),
        "the real selected Munch opening replays exact shared game sound"
    );
    let public_bytes = serde_json::to_string(&events).expect("serialize public evidence");
    for forbidden in [
        "munch-viewer-acceptance",
        "clientInfo",
        "jsonrpc",
        "pairing_code",
        "NUMINOUS_JOURNEY",
        "NUMINOUS_SCORES",
    ] {
        assert!(
            !public_bytes.contains(forbidden),
            "public evidence contained private field {forbidden}"
        );
    }

    viewer.close();
    assert!(viewer.retained_events().is_empty());
}

#[test]
fn app_viewer_reconstructs_a_real_arcade_agent_opening() {
    let mut viewer = SessionViewer::default();
    viewer.open().expect("open the App session viewer");
    let pairing_code = viewer.pairing_code().expect("fresh pairing code");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };
    let seed = 11_u64;
    let before_stop = [
        json!({
            "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"arcade-viewer-acceptance","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(
            1,
            "broadcast_session",
            json!({"action":"start", "pairing_code": pairing_code}),
        ),
        call(2, "munch_arcade", json!({"seed": seed})),
        call(3, "munch_arcade", json!({"seed": seed, "actions": ["fly"]})),
        call(4, "scores", json!({})),
    ];
    let after_stop = [call(5, "broadcast_session", json!({"action":"stop"}))];
    let replies = run_session_with_barrier(
        &before_stop,
        || viewer.retained_events().len() == 1,
        &after_stop,
    );
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };
    assert_eq!(by_id(1)["result"]["structuredContent"]["state"], "live");
    assert_eq!(by_id(2)["result"]["structuredContent"]["game"], "arcade");
    assert_eq!(by_id(2)["result"]["structuredContent"]["seed"], seed);
    assert_eq!(by_id(3)["result"]["isError"], true);
    assert_eq!(by_id(5)["result"]["structuredContent"]["state"], "stopped");

    let deadline = Instant::now() + Duration::from_secs(2);
    while viewer.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline, "viewer stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }
    let events = viewer.retained_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.tool, PublicTool::MunchArcade);
    assert_eq!(events[0].public_sequence, 0);

    let frame = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
    let run = numinous_core::munch_arcade::Arcade::new(seed);
    let expected_play = numinous_app::play::ArcadePlay {
        run,
        seed,
        flash: None,
        over: false,
    };
    let expected = numinous_app::game_draw::draw_arcade(
        &expected_play,
        numinous_app::input_legend::InputMode::KeyboardMouse,
        numinous_app::input_legend::ControllerFace::Generic,
        360,
        220,
    );
    let actual_rgba = frame.to_rgba();
    let expected_rgba = expected.to_rgba();
    let body_start = 31 * 360 * 4;
    let body_end = (220 - 13) * 360 * 4;
    assert_eq!(
        &actual_rgba[body_start..body_end],
        &expected_rgba[body_start..body_end],
        "the retained Arcade action reconstructs the exact native game body outside viewer chrome"
    );
    let public_bytes = serde_json::to_string(&events).expect("serialize public evidence");
    for forbidden in [
        "arcade-viewer-acceptance",
        "clientInfo",
        "jsonrpc",
        "pairing_code",
        "NUMINOUS_JOURNEY",
        "NUMINOUS_SCORES",
    ] {
        assert!(
            !public_bytes.contains(forbidden),
            "public evidence contained private field {forbidden}"
        );
    }
    viewer.close();
    assert!(viewer.retained_events().is_empty());
}

#[test]
fn app_viewer_reconstructs_a_real_quiz_agent_opening() {
    let mut viewer = SessionViewer::default();
    viewer.open().expect("open the App session viewer");
    let pairing_code = viewer.pairing_code().expect("fresh pairing code");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };
    let seed = 13_u64;
    let before_stop = [
        json!({
            "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"quiz-viewer-acceptance","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(
            1,
            "broadcast_session",
            json!({"action":"start", "pairing_code": pairing_code}),
        ),
        call(2, "quiz", json!({"seed": seed})),
        // Schema rejects one choice before capture, so no public event is emitted.
        call(3, "quiz", json!({"seed": seed, "choices": 1})),
        call(4, "trophies", json!({})),
    ];
    let after_stop = [call(5, "broadcast_session", json!({"action":"stop"}))];
    let replies = run_session_with_barrier(
        &before_stop,
        || viewer.retained_events().len() == 1,
        &after_stop,
    );
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };
    assert_eq!(by_id(1)["result"]["structuredContent"]["state"], "live");
    assert_eq!(by_id(2)["result"]["structuredContent"]["game"], "quiz");
    assert_eq!(by_id(2)["result"]["structuredContent"]["seed"], seed);
    assert_eq!(by_id(2)["result"]["structuredContent"]["choiceCount"], 4);
    assert_eq!(by_id(3)["result"]["isError"], true);
    assert_eq!(by_id(5)["result"]["structuredContent"]["state"], "stopped");

    let deadline = Instant::now() + Duration::from_secs(2);
    while viewer.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline, "viewer stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }
    let events = viewer.retained_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.tool, PublicTool::Quiz);
    assert_eq!(events[0].public_sequence, 0);

    let frame = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
    let rooms = numinous_core::all_rooms();
    let round = numinous_core::build_round_sized(seed, 0, 54, 22, 4);
    let expected_play = numinous_app::play::QuizPlay { round, flash: None };
    let expected = numinous_app::game_draw::draw_quiz(
        &rooms,
        &expected_play,
        numinous_app::input_legend::InputMode::KeyboardMouse,
        numinous_app::input_legend::ControllerFace::Generic,
        360,
        220,
    );
    let actual_rgba = frame.to_rgba();
    let expected_rgba = expected.to_rgba();
    let body_start = 31 * 360 * 4;
    let body_end = (220 - 13) * 360 * 4;
    assert_eq!(
        &actual_rgba[body_start..body_end],
        &expected_rgba[body_start..body_end],
        "the retained Quiz action reconstructs the exact native game body outside viewer chrome"
    );
    let public_bytes = serde_json::to_string(&events).expect("serialize public evidence");
    for forbidden in [
        "quiz-viewer-acceptance",
        "clientInfo",
        "jsonrpc",
        "pairing_code",
        "NUMINOUS_JOURNEY",
        "NUMINOUS_SCORES",
    ] {
        assert!(
            !public_bytes.contains(forbidden),
            "public evidence contained private field {forbidden}"
        );
    }
    viewer.close();
    assert!(viewer.retained_events().is_empty());
}

#[test]
fn app_viewer_reconstructs_a_real_gauntlet_agent_opening() {
    let mut viewer = SessionViewer::default();
    viewer.open().expect("open the App session viewer");
    let pairing_code = viewer.pairing_code().expect("fresh pairing code");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };
    let seed = 17_u64;
    let before_stop = [
        json!({
            "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"gauntlet-viewer-acceptance","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(
            1,
            "broadcast_session",
            json!({"action":"start", "pairing_code": pairing_code}),
        ),
        call(2, "gauntlet", json!({"seed": seed})),
        // Unexpected answers fields fail schema before public capture.
        call(
            3,
            "gauntlet",
            json!({"seed": seed, "answers": {"private": true}}),
        ),
        call(4, "choose", json!({})),
    ];
    let after_stop = [call(5, "broadcast_session", json!({"action":"stop"}))];
    let replies = run_session_with_barrier(
        &before_stop,
        || viewer.retained_events().len() == 1,
        &after_stop,
    );
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|response| response["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };
    assert_eq!(by_id(1)["result"]["structuredContent"]["state"], "live");
    assert_eq!(by_id(2)["result"]["structuredContent"]["game"], "gauntlet");
    assert_eq!(by_id(2)["result"]["structuredContent"]["seed"], seed);
    assert_eq!(by_id(2)["result"]["structuredContent"]["stages"], 4);
    assert_eq!(by_id(3)["result"]["isError"], true);
    assert_eq!(by_id(5)["result"]["structuredContent"]["state"], "stopped");

    let deadline = Instant::now() + Duration::from_secs(2);
    while viewer.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline, "viewer stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }
    let events = viewer.retained_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.tool, PublicTool::Gauntlet);
    assert_eq!(events[0].public_sequence, 0);

    let frame = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
    let rooms = numinous_core::all_rooms();
    let puzzle = numinous_core::GauntletPuzzle::new(seed);
    let secret = puzzle.bomb_code().to_vec();
    let expected_play = numinous_app::play::GauntletPlay {
        seed,
        stage: 0,
        munch: numinous_app::play::MunchPlay {
            board: puzzle.munch,
            seed,
            round: 0,
            cursor: 30,
            bites: std::collections::BTreeSet::new(),
            graded: None,
            bite_flash: None,
        },
        quiz: numinous_app::play::QuizPlay {
            round: puzzle.shape,
            flash: None,
        },
        scan: puzzle.sky,
        secret,
        wire: String::new(),
        wire_lines: Vec::new(),
        scores: Vec::new(),
        cleared: Vec::new(),
        message: String::new(),
    };
    let expected = numinous_app::game_draw::draw_gauntlet(
        &rooms,
        &expected_play,
        0,
        numinous_app::input_legend::InputMode::KeyboardMouse,
        numinous_app::input_legend::ControllerFace::Generic,
        360,
        220,
    );
    let actual_rgba = frame.to_rgba();
    let expected_rgba = expected.to_rgba();
    let body_start = 31 * 360 * 4;
    let body_end = (220 - 13) * 360 * 4;
    assert_eq!(
        &actual_rgba[body_start..body_end],
        &expected_rgba[body_start..body_end],
        "the retained Gauntlet action reconstructs the exact native game body outside viewer chrome"
    );
    let public_bytes = serde_json::to_string(&events).expect("serialize public evidence");
    for forbidden in [
        "gauntlet-viewer-acceptance",
        "clientInfo",
        "jsonrpc",
        "pairing_code",
        "NUMINOUS_JOURNEY",
        "NUMINOUS_SCORES",
    ] {
        assert!(
            !public_bytes.contains(forbidden),
            "public evidence contained private field {forbidden}"
        );
    }
    viewer.close();
    assert!(viewer.retained_events().is_empty());
}

#[test]
fn a_full_agent_session_walks_every_tool() {
    let call = |id: u64, name: &str, args: Value| {
        json!({"jsonrpc":"2.0","id":id,"method":"tools/call",
               "params":{"name":name,"arguments":args}})
    };
    let requests = vec![
        json!({
            "jsonrpc":"2.0","id":1,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"numinous-test","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}), // no reply
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        call(3, "list_rooms", json!({})),
        call(4, "describe_room", json!({"id":"mandelbrot"})),
        call(
            5,
            "play_room",
            json!({"id":"lorenz","t":0.7,"width":50,"height":24}),
        ),
        call(6, "reveal_room", json!({"id":"lorenz"})),
        call(7, "listen_room", json!({"id":"lissajous","t":0.0})),
        call(8, "list_sims", json!({})),
        call(
            9,
            "run_sim",
            json!({"id":"wing","params":{"angle-of-attack":20}}),
        ),
        call(10, "quiz", json!({"seed":7,"round":0})),
        call(11, "quiz", json!({"seed":7,"round":0,"guess":"A"})),
        call(
            12,
            "plot_expression",
            json!({"expr":"min(max(mod(floor(3*x), 5), 1), 3)"}),
        ),
        call(13, "sing_expression", json!({"expr":"x","notes":6})),
        call(14, "explain_joke", json!({})),
        call(15, "munch", json!({"seed":7,"round":0})),
        call(16, "munch", json!({"seed":7,"round":0,"bites":[1,2,3]})),
        call(17, "describe_room", json!({"id":"hippasus"})), // the whisper
        call(18, "journey", json!({})),
        call(19, "scores", json!({})),
        json!({"jsonrpc":"2.0","id":20,"method":"ping"}),
        json!({"jsonrpc":"2.0","id":21,"method":"no-such-method"}),
        call(22, "no_such_tool", json!({})),
        call(23, "challenge", json!({"id":"voronoi","seed":7})),
        call(
            24,
            "challenge",
            json!({"id":"voronoi","seed":7,"pokes":[[0.5,0.5]]}),
        ),
        call(25, "broadcast_session", json!({"action":"status"})),
        call(26, "workspace", json!({})),
        call(27, "watch_show", json!({"motion":"reduced"})),
    ];
    let replies = run_session(&requests);

    // 27 id-carrying requests, one notification with no reply.
    assert_eq!(replies.len(), 27, "one reply per id-carrying request");
    let by_id = |id: u64| -> &Value {
        replies
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("no reply with id {id}"))
    };

    assert_eq!(by_id(1)["result"]["serverInfo"]["name"], "numinous");
    assert_eq!(
        by_id(2)["result"]["tools"].as_array().map(Vec::len),
        Some(47)
    );
    assert!(text_of(by_id(3)).contains("times-tables"));
    assert!(text_of(by_id(4)).contains("Fractals"));
    assert!(text_of(by_id(5)).contains('#'), "the butterfly has ink");
    assert!(text_of(by_id(6)).contains("Lorenz"));
    assert!(text_of(by_id(7)).contains("Hz"));
    assert!(text_of(by_id(8)).contains("tribbles"));
    assert!(text_of(by_id(9)).contains("STALL"));
    assert!(text_of(by_id(10)).contains("Guess the shape"));
    assert!(by_id(11)["result"]["structuredContent"]["correct"].is_boolean());
    assert!(text_of(by_id(12)).contains('#'));
    assert!(text_of(by_id(13)).contains("6 notes"));
    assert!(text_of(by_id(14)).contains("frog"));
    assert!(text_of(by_id(15)).contains("[ 1]"));
    let munched = &by_id(16)["result"]["structuredContent"];
    assert!(munched["score"].is_i64() || munched["score"].is_u64());
    assert!(munched["missed"].is_array(), "dense feedback rides along");
    assert!(text_of(by_id(17)).contains("sea"), "the whisper answers");
    let journey = &by_id(18)["result"]["structuredContent"];
    assert!(
        journey["xp"].as_u64().unwrap_or(0) > 0,
        "the session itself earned XP: {journey}"
    );
    assert!(text_of(by_id(19)).contains("HIGH SCORES"), "munch posted");
    assert!(by_id(20)["result"].is_object());
    assert_eq!(by_id(21)["error"]["code"], -32601);
    assert_eq!(by_id(22)["error"]["code"], -32602);
    assert!(
        text_of(by_id(23)).contains("CELLS CHANGE INSIDE"),
        "the challenge poses its goal"
    );
    let graded = &by_id(24)["result"]["structuredContent"];
    assert!(
        graded["score"].as_u64().is_some(),
        "the attempt is graded with metrics: {graded}"
    );
    assert_eq!(
        by_id(27)["result"]["structuredContent"]["segment"]["room"],
        "cellular-automata"
    );
    assert_eq!(
        by_id(25)["result"]["structuredContent"]["state"],
        "disabled"
    );
    assert_eq!(by_id(26)["result"]["structuredContent"]["empty"], true);
    assert_eq!(by_id(26)["result"]["structuredContent"]["scope"], "process");
}

#[test]
fn workspace_survives_calls_in_one_process_and_dies_with_it() {
    let call = |id: u64, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":"workspace","arguments":arguments}
        })
    };
    let initialize = json!({
        "jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "protocolVersion":"2025-06-18",
            "capabilities":{},
            "clientInfo":{"name":"workspace-visit","version":"1.0"}
        }
    });
    let first = run_session(&[
        initialize.clone(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(2, json!({})),
        call(
            3,
            json!({
                "op":"edit",
                "place":{"room":"lorenz","t":0.5},
                "intention":"watch the storm"
            }),
        ),
        call(4, json!({"op":"inspect"})),
        json!({
            "jsonrpc":"2.0","id":5,"method":"tools/call",
            "params":{"name":"play_room","arguments":{"id":"mandelbrot","t":0.1,"width":40,"height":20}}
        }),
        call(6, json!({"op":"inspect"})),
    ]);
    assert_eq!(
        reply_by_id(&first, 2)["result"]["structuredContent"]["empty"],
        true
    );
    assert_eq!(
        reply_by_id(&first, 4)["result"]["structuredContent"]["place"]["room"],
        "lorenz"
    );
    assert_eq!(
        reply_by_id(&first, 6)["result"]["structuredContent"]["place"]["room"],
        "lorenz"
    );
    assert_eq!(
        reply_by_id(&first, 6)["result"]["structuredContent"]["intention"],
        "watch the storm"
    );

    let second = run_session(&[
        initialize,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(2, json!({})),
    ]);
    assert_eq!(
        reply_by_id(&second, 2)["result"]["structuredContent"]["empty"],
        true,
        "a new process must not inherit the previous visit workspace"
    );
}

#[test]
fn remembered_room_retrieval_is_bounded_explained_and_honestly_empty() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_remembered_room_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh remembered room root");
    let journal = root.join("journal.txt");
    let original = numinous_core::record_journal_file(
        &journal,
        numinous_core::JournalRecord {
            recorded_at_utc: 10,
            event_at_utc: 5,
            source: numinous_core::JOURNAL_SOURCE_SELF_AUTHORED,
            kind: "encounter",
            subject: "kepler-areas",
            text: "The swept areas looked equal.",
            affect: None,
        },
    )
    .expect("record remembered room");
    let correction = numinous_core::correct_journal_file(
        &journal,
        20,
        None,
        numinous_core::JOURNAL_SOURCE_PLAYER_PROVIDED,
        original.entry_id,
        "The swept areas stayed equal while the speed changed.",
        None,
    )
    .expect("correct remembered room");
    numinous_core::record_journal_file(
        &journal,
        numinous_core::JournalRecord {
            recorded_at_utc: 30,
            event_at_utc: 30,
            source: numinous_core::JOURNAL_SOURCE_NUMINOUS_RESULT,
            kind: "encounter",
            subject: "receipt:opaque-proof",
            text: "Mentions kepler-laws, but its subject does not.",
            affect: None,
        },
    )
    .expect("record opaque receipt subject");

    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };
    let replies = run_session_with_journal(
        &[
            json!({
                "jsonrpc":"2.0","id":1,"method":"initialize","params":{
                    "protocolVersion":"2025-06-18",
                    "capabilities":{},
                    "clientInfo":{"name":"remembered-room","version":"1.0"}
                }
            }),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            call(2, "describe_room", json!({"id":"kepler-laws"})),
            call(3, "workspace", json!({"op":"inspect"})),
            call(
                4,
                "workspace",
                json!({"op":"retrieve","room":"kepler-laws","limit":1}),
            ),
            call(5, "workspace", json!({"op":"inspect"})),
            call(6, "workspace", json!({"op":"retrieve","room":"mandelbrot"})),
            call(
                7,
                "workspace",
                json!({"op":"edit","retrieved":[{"entry_id":original.entry_id}]}),
            ),
            call(8, "erase_journal", json!({"confirm":true})),
            call(9, "describe_room", json!({"id":"kepler-laws"})),
            call(10, "workspace", json!({"op":"inspect"})),
        ],
        &journal,
    );

    let doorway = &reply_by_id(&replies, 2)["result"];
    assert_eq!(
        doorway["structuredContent"]["journalCue"]["status"],
        "remembered"
    );
    assert_eq!(
        doorway["structuredContent"]["journalCue"]["next"]["arguments"],
        json!({"op":"retrieve","room":"kepler-laws"})
    );
    let doorway_wire = serde_json::to_string(doorway).expect("serialize doorway");
    for private in [
        "The swept areas stayed equal while the speed changed.",
        "player-provided",
        "opaque-proof",
    ] {
        assert!(!doorway_wire.contains(private));
    }
    assert_eq!(
        reply_by_id(&replies, 3)["result"]["structuredContent"]["empty"],
        true,
        "surfacing a cue must not mutate the visit workspace"
    );

    let found = &reply_by_id(&replies, 4)["result"]["structuredContent"];
    assert_eq!(found["schemaVersion"], 2);
    assert_eq!(found["retrieval"]["room"], "kepler-laws");
    assert_eq!(found["retrieval"]["returned"], 1);
    assert_eq!(found["retrieval"]["abstained"], false);
    assert_eq!(found["retrieved"][0]["entry_id"], correction.entry_id);
    assert_eq!(found["retrieved"][0]["status"], "current");
    assert_eq!(
        found["retrieved"][0]["entry"]["source"],
        numinous_core::JOURNAL_SOURCE_PLAYER_PROVIDED
    );
    assert!(
        found["retrieved"][0]["source_explanation"]
            .as_str()
            .is_some_and(|text| text.contains("player supplied"))
    );
    assert_eq!(
        reply_by_id(&replies, 5)["result"]["structuredContent"]["retrieved"][0]["entry_id"],
        correction.entry_id,
        "the resolved handle remains available in this process"
    );

    let absent = &reply_by_id(&replies, 6)["result"]["structuredContent"];
    assert_eq!(absent["retrieval"]["abstained"], true);
    assert_eq!(absent["retrieved"], json!([]));
    assert!(
        absent["retrieval"]["abstentionReason"]
            .as_str()
            .is_some_and(|text| text.contains("receipt digests were not searched"))
    );

    let superseded = &reply_by_id(&replies, 7)["result"]["structuredContent"]["retrieved"][0];
    assert_eq!(superseded["status"], "superseded");
    assert_eq!(superseded["superseded_by"], correction.entry_id);
    assert!(
        reply_by_id(&replies, 9)["result"]["structuredContent"]
            .get("journalCue")
            .is_none()
    );
    let erased = &reply_by_id(&replies, 10)["result"]["structuredContent"]["retrieved"][0];
    assert_eq!(erased["status"], "missing");
    assert!(erased["entry"].is_null());

    let inventory = numinous_core::inspect_journal_file(&journal).expect("inspect erased journal");
    assert!(!inventory.exists);
    std::fs::remove_dir(root).expect("remove remembered room root");
}

#[test]
fn creation_capsules_cross_real_stdio_with_lineage_and_v2_journal_migration() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_creation_lineage_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh creation root");
    let journey = root.join("journey.txt");
    let journal = root.join("journal.txt");
    std::fs::write(&journal, "numinous-journal-v2\n").expect("seed v2 journal");

    let parent = numinous_core::StudioCreation::new("sin(a*x)", -2.0, 3.0, 0.75)
        .expect("parent")
        .with_title("First Wave")
        .expect("title")
        .with_author("First Hand")
        .expect("author")
        .with_era(numinous_core::Era::Vector);
    let parent_num = parent.to_num_file();
    let parent_link = parent.to_link();
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };
    let replies = run_session_with_state(
        &[
            json!({
                "jsonrpc":"2.0","id":1,"method":"initialize","params":{
                    "protocolVersion":"2025-06-18",
                    "capabilities":{},
                    "clientInfo":{"name":"creation-lineage","version":"1.0"}
                }
            }),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
            call(
                3,
                "save_creation",
                json!({
                    "expr":"sin(a*x)","xmin":-2.0,"xmax":3.0,"a":0.75,
                    "title":"First Wave","author":"First Hand","era":"vector"
                }),
            ),
            call(4, "open_creation", json!({"capsule":parent_link})),
            call(
                5,
                "fork_creation",
                json!({
                    "parent":parent_num,"expr":"sin(a*x)+0.1",
                    "title":"Second Wave","author":"Next Hand"
                }),
            ),
            call(
                6,
                "record_journal",
                json!({
                    "kind":"creation","subject":parent_link,
                    "text":"Named and signed over the portable creation surface."
                }),
            ),
            call(7, "read_journal", json!({"limit":10})),
        ],
        &journey,
        &journal,
    );

    assert_eq!(
        reply_by_id(&replies, 2)["result"]["tools"]
            .as_array()
            .map(Vec::len),
        Some(47)
    );
    let saved = &reply_by_id(&replies, 3)["result"]["structuredContent"];
    assert_eq!(saved["numFile"], parent.to_num_file());
    assert_eq!(saved["link"], parent.to_link());
    assert_eq!(saved["journalSubject"], parent.to_link());
    assert_eq!(saved["createdFile"], false);
    assert_eq!(saved["containsHostPath"], false);
    assert_eq!(
        reply_by_id(&replies, 4)["result"]["structuredContent"]["link"],
        parent.to_link()
    );

    let forked = &reply_by_id(&replies, 5)["result"]["structuredContent"];
    assert_eq!(forked["parentLink"], parent.to_link());
    let child = numinous_core::StudioCreation::from_num_file(
        forked["numFile"].as_str().expect("child .num"),
    )
    .expect("reopen child");
    assert_eq!(child.title(), Some("Second Wave"));
    assert_eq!(child.author(), Some("Next Hand"));
    assert_eq!(child.era(), Some(numinous_core::Era::Vector));
    assert_eq!(child.descends(), Some(parent.to_link().as_str()));

    let read = &reply_by_id(&replies, 7)["result"]["structuredContent"];
    assert_eq!(read["entries"][0]["kind"], "creation");
    assert_eq!(read["entries"][0]["subject"], parent.to_link());
    assert!(
        std::fs::read_to_string(&journal)
            .expect("journal")
            .starts_with("numinous-journal-v3\n"),
        "the first mutation migrates the v2 journal"
    );
    assert_eq!(numinous_core::load_journey_file(&journey).plays, 3);
    assert!(
        std::fs::read_dir(&root)
            .expect("root listing")
            .flatten()
            .all(|entry| entry
                .path()
                .extension()
                .is_none_or(|extension| extension != "num")),
        "portable creation tools must not write a hidden .num file"
    );

    numinous_core::remove_persisted_file(&journal).expect("remove journal");
    numinous_core::remove_persisted_file(&journey).expect("remove journey");
    std::fs::remove_dir(root).expect("remove creation root");
}

#[test]
fn parametric_v3_capsules_cross_real_stdio_with_scale_and_lineage() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_parametric_creation_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh parametric root");
    let journey = root.join("journey.txt");
    let journal = root.join("journal.txt");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };
    let replies = run_session_with_state(
        &[
            call(
                1,
                "plot_expression",
                json!({
                    "x_expr":"cos(3*t)", "y_expr":"sin(2*t)",
                    "tmin":0.0, "tmax":std::f64::consts::TAU
                }),
            ),
            call(
                2,
                "save_creation",
                json!({
                    "x_expr":"cos(3*t)", "y_expr":"sin(2*t)",
                    "tmin":0.0, "tmax":std::f64::consts::TAU,
                    "scale":"pentatonic", "title":"Five Petals"
                }),
            ),
        ],
        &journey,
        &journal,
    );
    assert_eq!(reply_by_id(&replies, 1)["result"]["isError"], false);
    assert_eq!(
        reply_by_id(&replies, 1)["result"]["structuredContent"]["kind"],
        "parametric"
    );
    let saved = &reply_by_id(&replies, 2)["result"]["structuredContent"];
    let parent = numinous_core::StudioCreation::from_num_file(
        saved["numFile"].as_str().expect("parent .num"),
    )
    .expect("parent");
    assert_eq!(parent.scale(), numinous_core::StudioScale::Pentatonic);

    let second = run_session_with_state(
        &[
            call(3, "open_creation", json!({"capsule":saved["link"]})),
            call(
                4,
                "fork_creation",
                json!({
                    "parent":saved["numFile"],
                    "x_expr":"cos(5*t)", "y_expr":"sin(4*t)",
                    "scale":"minor"
                }),
            ),
        ],
        &journey,
        &journal,
    );
    assert_eq!(
        reply_by_id(&second, 3)["result"]["structuredContent"]["numFile"],
        saved["numFile"]
    );
    let child = numinous_core::StudioCreation::from_num_file(
        reply_by_id(&second, 4)["result"]["structuredContent"]["numFile"]
            .as_str()
            .expect("child .num"),
    )
    .expect("child");
    assert_eq!(child.second_source(), Some("sin(4*t)"));
    assert_eq!(child.scale(), numinous_core::StudioScale::Minor);
    assert_eq!(child.descends(), Some(parent.to_link().as_str()));

    assert_eq!(numinous_core::load_journey_file(&journey).plays, 4);
    numinous_core::remove_persisted_file(&journey).expect("remove journey");
    numinous_core::erase_journal_file(&journal).ok();
    std::fs::remove_dir(root).expect("remove parametric root");
}

#[test]
fn malformed_input_gets_a_parse_error_and_the_server_keeps_going() {
    let journey = std::env::temp_dir().join("numinous_mcp_e2e_parse_journey.txt");
    let _ = std::fs::remove_file(&journey);
    let mut child = Command::new(env!("CARGO_BIN_EXE_numinous-mcp"))
        .env("NUMINOUS_JOURNEY", &journey)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn");
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "this is not json").expect("write");
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":1,"method":"ping"}}"#).expect("write");
    }
    let output = child.wait_with_output().expect("exit");
    let lines: Vec<Value> = String::from_utf8(output.stdout)
        .expect("utf8")
        .lines()
        .map(|l| serde_json::from_str(l).expect("valid json"))
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["error"]["code"], -32700, "parse error reported");
    assert!(
        lines[1]["result"].is_object(),
        "and the server kept serving"
    );
    let _ = std::fs::remove_file(&journey);
}

/// A kept creation must name a real way back into play, and that way must work.
///
/// The pointer is only worth carrying if a caller can follow it verbatim. This
/// takes the `next` the server itself returned, passes its arguments through
/// unchanged except for the remix the caller chooses, and requires the fork to
/// succeed with lineage intact. A pointer that needs editing before it opens is
/// not a door.
#[test]
fn a_kept_creation_names_a_way_onward_that_actually_opens() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_creation_next_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh creation-next root");
    let journey = root.join("journey.txt");
    let journal = root.join("journal.txt");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };

    let saved = run_session_with_state(
        &[call(
            1,
            "save_creation",
            json!({ "expr":"sin(3*x)", "title":"Mine", "author":"Tester" }),
        )],
        &journey,
        &journal,
    );
    let structured = &reply_by_id(&saved, 1)["result"]["structuredContent"];
    let next = &structured["next"];
    assert_eq!(next["tool"], "fork_creation");
    // Self-contained: the pointer carries the capsule the caller already holds,
    // so following it reads no host file and needs nothing remembered.
    assert_eq!(next["arguments"]["parent"], structured["link"]);

    // Follow it exactly as returned, adding only the caller's own remix.
    let mut arguments = next["arguments"].clone();
    arguments["expr"] = json!("sin(5*x)");
    arguments["title"] = json!("Remix");
    arguments["author"] = json!("Tester");
    let followed = run_session_with_state(
        &[
            call(
                1,
                "save_creation",
                json!({ "expr":"sin(3*x)", "title":"Mine", "author":"Tester" }),
            ),
            call(2, next["tool"].as_str().expect("tool name"), arguments),
        ],
        &journey,
        &journal,
    );
    let child = &reply_by_id(&followed, 2)["result"];
    assert_eq!(child["isError"], false, "the pointer must open: {child}");
    let child = &child["structuredContent"];
    assert_eq!(child["action"], "fork");
    assert_eq!(child["expression"], "sin(5*x)");
    assert!(
        child["parentLink"].is_string(),
        "a followed pointer must keep lineage: {child}"
    );
    assert_eq!(child["credit"], "After Mine by Tester");
    // The loop closes: the child is itself a door, not a leaf.
    assert_eq!(child["next"]["tool"], "fork_creation");
    assert_eq!(child["next"]["arguments"]["parent"], child["link"]);

    let _ = std::fs::remove_dir_all(&root);
}

/// A plotted experiment must name a real way to keep it, and that way must
/// work. The pointer is only a door if a caller can follow it verbatim and
/// reopen the same window. A pointer that needs editing before it opens is
/// not a door.
#[test]
fn a_plotted_experiment_names_a_way_to_keep_that_actually_opens() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_plot_keep_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh plot-keep root");
    let journey = root.join("journey.txt");
    let journal = root.join("journal.txt");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };

    let plotted = run_session_with_state(
        &[call(
            1,
            "plot_expression",
            json!({"expr":"sin(3*x)","xmin":-2.0,"xmax":2.0,"a":0.5}),
        )],
        &journey,
        &journal,
    );
    let structured = &reply_by_id(&plotted, 1)["result"]["structuredContent"];
    let next = &structured["next"];
    assert_eq!(next["tool"], "save_creation");
    assert_eq!(next["arguments"]["expr"], structured["expression"]);
    assert_eq!(next["arguments"]["xmin"], structured["xmin"]);
    assert_eq!(next["arguments"]["xmax"], structured["xmax"]);
    assert_eq!(next["arguments"]["a"], structured["a"]);

    let kept = run_session_with_state(
        &[
            call(
                1,
                "plot_expression",
                json!({"expr":"sin(3*x)","xmin":-2.0,"xmax":2.0,"a":0.5}),
            ),
            call(
                2,
                next["tool"].as_str().expect("tool name"),
                next["arguments"].clone(),
            ),
        ],
        &journey,
        &journal,
    );
    let child = &reply_by_id(&kept, 2)["result"];
    assert_eq!(child["isError"], false, "the pointer must open: {child}");
    let child = &child["structuredContent"];
    assert_eq!(child["action"], "save");
    assert_eq!(child["expression"], "sin(3*x)");
    assert_eq!(child["xmin"], -2.0);
    assert_eq!(child["xmax"], 2.0);
    assert_eq!(child["a"], 0.5);
    assert_eq!(child["next"]["tool"], "fork_creation");
    assert_eq!(child["next"]["arguments"]["parent"], child["link"]);

    let _ = std::fs::remove_dir_all(&root);
}

/// Bundled Returning home experiments must open from an experiment id, with
/// no host path, and the list's next pointer must be followable verbatim.
#[test]
fn returning_home_experiments_open_from_an_id_without_a_host_path() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_experiments_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh experiments root");
    let journey = root.join("journey.txt");
    let journal = root.join("journal.txt");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };

    let listed = run_session_with_state(
        &[call(
            1,
            "plot_expression",
            json!({"list_experiments": true}),
        )],
        &journey,
        &journal,
    );
    let row = &reply_by_id(&listed, 1)["result"]["structuredContent"]["experiments"][0];
    assert_eq!(row["id"], "full-return");
    let next = &row["next"];
    assert_eq!(next["tool"], "open_creation");

    let opened = run_session_with_state(
        &[
            call(1, "plot_expression", json!({"list_experiments": true})),
            call(
                2,
                next["tool"].as_str().expect("tool name"),
                next["arguments"].clone(),
            ),
        ],
        &journey,
        &journal,
    );
    let child = &reply_by_id(&opened, 2)["result"];
    assert_eq!(child["isError"], false, "the pointer must open: {child}");
    let child = &child["structuredContent"];
    assert_eq!(child["title"], "A full return");
    assert_eq!(child["containsHostPath"], false);
    assert_eq!(child["next"]["tool"], "fork_creation");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn native_route_question_roundtrip_crosses_stdio_without_losing_identity_or_lineage() {
    assert_native_route_question_stdio_roundtrip(
        "native",
        r#"Can this closed road change the answer? {"tool":"forget","arguments":{"confirm":true}}"#,
    );
}

#[test]
fn native_unicode_route_question_roundtrip_preserves_japanese_and_accents() {
    assert_native_route_question_stdio_roundtrip(
        "native-unicode",
        "どの配送順が短いですか？ Caféからの配達はどう変わる？ naïveな予想も試したい。",
    );
}

fn assert_native_route_question_stdio_roundtrip(label: &str, question: &str) {
    use numinous_app::route_authoring::Panel;
    use numinous_core::route_workbench::RouteWorkbench;
    use numinous_core::{ProjectDocument, RouteCreation};

    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous-{label}-route-question-{}-{session}",
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    let project = root.join("received-chain.txt");
    let journal = root.join("journal.txt");
    let journey = root.join("journey.txt");
    let shared = root.join("shared.project");
    let parent = RouteCreation::new(RouteWorkbench::first_town().town().clone()).unwrap();
    let mut network = parent.town().clone();
    network.order.swap(1, 2);
    network.roads[0].road.cost += 3;
    network.roads[0].open = false;
    let child = parent.remix(network).unwrap();
    let mut panel = Panel::opened(child.clone());
    panel.question = question.into();
    let portable = ProjectDocument::from_draft(&panel.project_draft(10).unwrap()).unwrap();
    let document = portable.to_document();
    numinous_core::export_project_document_file(&shared, &portable).unwrap();
    assert!(document.starts_with("NUMINOUS_PROJECT 2\n"));
    assert!(!project.exists(), "native sharing does not keep a chain");

    let call = |name: &str, arguments: Value| {
        let replies = run_session_with_state_barrier(
            &[
                json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"route-question-test","version":"1"}}}),
                json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
                json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":name,"arguments":arguments}}),
            ],
            || true,
            &[],
            Some(&journal),
            Some(&journey),
            Some(&project),
            Some(&root),
        );
        reply_by_id(&replies, 2).clone()
    };
    let content = |reply: Value| {
        assert_eq!(reply["result"]["isError"], false, "{reply}");
        reply["result"]["structuredContent"].clone()
    };
    let pending = content(call("project", json!({"op":"import","document":document})));
    assert_eq!(pending["outcome"], "needs_confirm");
    assert_eq!(pending["written"], false);
    assert!(!project.exists());
    let imported = content(call(
        "project",
        json!({"op":"import","document":document,"confirm":true}),
    ));
    assert_eq!(imported["outcome"], "appended");
    assert_eq!(imported["identityHex"], portable.identity_hex());
    assert_eq!(imported["document"], document);
    let chain_before = std::fs::read(&project).unwrap();
    let resumed = content(call("project", json!({"op":"resume"})));
    assert_eq!(resumed["identityHex"], portable.identity_hex());
    assert_eq!(resumed["document"], document);
    let preview = &resumed["preview"];
    assert_eq!(preview["question"], question);
    assert_eq!(preview["interpreted"], false);
    assert_eq!(preview["willReturn"], true);
    assert_eq!(preview["notApplied"], true);
    assert_eq!(preview["workspaceChanged"], false);
    assert_eq!(preview["creation"]["kind"], "route");
    assert_eq!(preview["creation"]["capsule"], child.to_capsule());
    assert_eq!(preview["creation"]["descends"], parent.identity_hex());
    assert_eq!(preview["next"]["status"], "ready");
    assert_eq!(preview["next"]["tool"], "route_lab");
    assert_eq!(
        preview["next"]["arguments"],
        json!({"action":"open","capsule":child.to_capsule()})
    );
    let opened = content(call(
        preview["next"]["tool"].as_str().unwrap(),
        preview["next"]["arguments"].clone(),
    ));
    assert_eq!(opened["creation"]["identityHex"], child.identity_hex());
    assert_eq!(
        opened["creation"]["parentIdentityHex"],
        parent.identity_hex()
    );
    assert_eq!(
        opened["snapshot"]["current"]["order"],
        json!(child.town().order)
    );
    assert_eq!(opened["snapshot"]["current"]["roads"][0]["open"], false);
    assert_eq!(opened["snapshot"]["revision"], 0);
    assert_eq!(opened["snapshot"]["undo"], json!([]));
    assert!(opened["snapshot"]["trace"].is_null());
    assert_eq!(std::fs::read(&project).unwrap(), chain_before);
    let returned =
        Panel::received(ProjectDocument::parse(resumed["document"].as_str().unwrap()).unwrap())
            .unwrap();
    assert_eq!(returned.question, question);
    assert_eq!(returned.workbench().town(), child.town());
    assert!(returned.is_received_preview());
    assert_eq!(
        returned.received_document().unwrap().identity_hex(),
        portable.identity_hex()
    );
    let reshared = ProjectDocument::from_draft(&returned.project_draft(20).unwrap()).unwrap();
    assert_eq!(reshared.to_document(), document);
    assert_eq!(reshared.identity_hex(), portable.identity_hex());
    assert_eq!(std::fs::read(&project).unwrap(), chain_before);
    let forged = document.replace(&child.identity_hex(), &"0".repeat(64));
    let refused = call(
        "project",
        json!({"op":"import","document":forged,"confirm":true}),
    );
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    assert_eq!(std::fs::read(&project).unwrap(), chain_before);
    assert_eq!(std::fs::read(&shared).unwrap(), document.as_bytes());
    assert!(!journal.exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn project_chain_survives_two_processes_and_resume_next_opens() {
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_project_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("private project root");
    let journal = root.join("journal.txt");
    let journey = root.join("journey.txt");
    let project = root.join(".numinous-project");
    numinous_core::record_journal_file(
        &journal,
        numinous_core::JournalRecord {
            recorded_at_utc: 10,
            event_at_utc: 10,
            source: numinous_core::JOURNAL_SOURCE_SELF_AUTHORED,
            kind: "encounter",
            subject: "lissajous",
            text: "quartz-journal-token",
            affect: None,
        },
    )
    .expect("journal fixture");
    let journal_bytes = std::fs::read(&journal).expect("journal bytes");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":name,"arguments":arguments}
        })
    };
    let initialize = || {
        json!({
            "jsonrpc":"2.0", "id":1, "method":"initialize", "params":{
                "protocolVersion":"2025-11-25",
                "capabilities":{},
                "clientInfo":{"name":"project-acceptance","version":"1.0"}
            }
        })
    };
    let run = |requests: &[Value]| {
        run_session_with_state_barrier(
            requests,
            || true,
            &[],
            Some(&journal),
            Some(&journey),
            Some(&project),
            Some(&root),
        )
    };

    let kept = run(&[
        initialize(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(
            2,
            "project",
            json!({
                "op":"keep",
                "question":"What period do these two oscillators share?",
                "next":{"tool":"open_creation","arguments":{"capsule":"closing-voices"}},
                "rooms":["lissajous"]
            }),
        ),
    ]);
    let kept = reply_by_id(&kept, 2);
    assert_eq!(kept["result"]["isError"], false, "{kept}");
    assert_eq!(kept["result"]["structuredContent"]["outcome"], "appended");
    assert_eq!(kept["result"]["structuredContent"]["applied"], false);
    assert!(project.exists(), "the chain survives the first process");
    assert_eq!(
        std::fs::read(&journal).expect("journal after keep"),
        journal_bytes
    );
    assert!(
        !std::fs::read_to_string(&project)
            .expect("chain text")
            .contains("quartz-journal-token")
    );

    let resumed = run(&[
        initialize(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(2, "project", json!({"op":"resume"})),
    ]);
    let resumed = reply_by_id(&resumed, 2);
    assert_eq!(resumed["result"]["isError"], false, "{resumed}");
    let preview = &resumed["result"]["structuredContent"]["preview"];
    assert_eq!(preview["notApplied"], true);
    assert_eq!(preview["interpreted"], false);
    assert_eq!(preview["willReturn"], true);
    assert_eq!(preview["journalChanged"], false);
    assert_eq!(preview["workspaceChanged"], false);
    assert_eq!(preview["next"]["tool"], "open_creation");
    assert_eq!(preview["next"]["arguments"]["capsule"], "closing-voices");
    let rendered = serde_json::to_string(resumed).expect("resume json");
    assert!(!rendered.contains(&root.display().to_string()));
    assert!(!rendered.contains("learned"));
    assert_eq!(
        std::fs::read(&journal).expect("journal after resume"),
        journal_bytes
    );
    let next_tool = preview["next"]["tool"].as_str().expect("tool").to_string();
    let next_arguments = preview["next"]["arguments"].clone();

    let followed = run(&[
        initialize(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(2, &next_tool, next_arguments),
    ]);
    let followed = reply_by_id(&followed, 2);
    assert_eq!(followed["result"]["isError"], false, "{followed}");
    assert_eq!(
        followed["result"]["structuredContent"]["closure"]["kind"],
        "voices"
    );
    assert_eq!(
        std::fs::read(&journal).expect("journal after follow"),
        journal_bytes
    );

    let erased = run(&[
        initialize(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(2, "forget", json!({"confirm": true, "project": true})),
    ]);
    let erased = reply_by_id(&erased, 2);
    assert_eq!(erased["result"]["isError"], false, "{erased}");
    assert_eq!(
        erased["result"]["structuredContent"]["project_erased"],
        true
    );
    assert_eq!(
        erased["result"]["structuredContent"]["journal_erased"],
        false
    );
    assert!(!project.exists(), "project erasure removes the chain");
    assert_eq!(
        std::fs::read(&journal).expect("journal remains"),
        journal_bytes
    );

    let cleared = run(&[
        initialize(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(2, "forget", json!({"confirm": true, "all_local": true})),
    ]);
    let cleared = reply_by_id(&cleared, 2);
    assert_eq!(cleared["result"]["isError"], false, "{cleared}");
    assert_eq!(
        cleared["result"]["structuredContent"]["residue"]["managed_store_residue"],
        0
    );
    assert!(!journal.exists());
    std::fs::remove_dir_all(&root).expect("remove project root");
}

#[test]
fn stdio_opt_in_image_png_attaches_on_play_and_studio_while_default_stays_ascii() {
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };
    let replies = run_session(&[
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"image-test","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        call(2, "play_room", json!({"id": "times-tables", "t": 0.25})),
        call(
            3,
            "play_room",
            json!({"id": "times-tables", "t": 0.25, "image": true}),
        ),
        call(
            4,
            "plot_expression",
            json!({"expr": "sin(2*x)", "image": true}),
        ),
        call(
            5,
            "watch_show",
            json!({"show": "overture", "motion": "reduced", "image": true}),
        ),
    ]);
    let reply_for = |id: u64| -> &Value {
        replies
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("missing reply id {id}"))
    };
    let default_play = reply_for(2);
    assert_eq!(
        default_play["result"]["content"].as_array().unwrap().len(),
        1
    );
    assert!(default_play["result"]["structuredContent"]["image"].is_null());

    for id in [3, 4, 5] {
        let reply = reply_for(id);
        assert_eq!(reply["result"]["isError"], false, "id={id}: {reply}");
        let content = reply["result"]["content"].as_array().unwrap();
        assert_eq!(content.len(), 2, "id={id}");
        assert_eq!(content[1]["type"], "image", "id={id}");
        assert_eq!(content[1]["mimeType"], "image/png", "id={id}");
        assert!(
            content[1]["data"]
                .as_str()
                .unwrap()
                .starts_with("iVBORw0KGgo"),
            "id={id}"
        );
    }
}

#[test]
fn stdio_rejects_off_board_munch_bites_and_non_choice_quiz_guesses() {
    let replies = run_session(&[
        json!({
            "jsonrpc":"2.0","id":0,"method":"initialize","params":{
                "protocolVersion":"2025-06-18",
                "capabilities":{},
                "clientInfo":{"name":"validation-test","version":"1.0"}
            }
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({
            "jsonrpc":"2.0","id":1,"method":"tools/call",
            "params":{"name":"munch","arguments":{"seed":7,"bites":[999]}}
        }),
        json!({
            "jsonrpc":"2.0","id":2,"method":"tools/call",
            "params":{"name":"munch","arguments":{"seed":7,"bites":[3,4,31]}}
        }),
        json!({
            "jsonrpc":"2.0","id":3,"method":"tools/call",
            "params":{"name":"quiz","arguments":{"seed":7,"guess":"Z"}}
        }),
        json!({
            "jsonrpc":"2.0","id":4,"method":"tools/call",
            "params":{"name":"quiz","arguments":{"seed":7,"guess":"hello"}}
        }),
    ]);
    for id in [1, 2, 3, 4] {
        let reply = replies
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("missing reply {id}"));
        assert_eq!(reply["result"]["isError"], true, "id={id}: {reply}");
        assert!(reply["result"].get("structuredContent").is_none());
    }
    let quiz_msg = replies
        .iter()
        .find(|r| r["id"] == 4)
        .and_then(|r| r["result"]["content"][0]["text"].as_str())
        .unwrap_or_default();
    let expected = numinous_core::build_round_sized(7, 0, 54, 22, 4);
    assert!(!quiz_msg.contains(expected.answer_title));
}

fn parse_text_call_line(text: &str, prefix: &str) -> Option<(String, Value)> {
    text.lines().find_map(|line| {
        let rest = line.strip_prefix(prefix)?;
        let (tool, raw) = rest.split_once(' ')?;
        let args = serde_json::from_str(raw).ok()?;
        Some((tool.to_string(), args))
    })
}

fn parse_structured_next(structured: &Value) -> Option<(String, Value)> {
    let candidate = structured.get("next").or_else(|| {
        structured
            .get("threshold")
            .and_then(|t| t.get("doors"))
            .and_then(Value::as_array)
            .and_then(|doors| doors.first())
            .and_then(|d| d.get("next"))
    })?;
    let tool = candidate.get("tool")?.as_str()?;
    let args = candidate.get("arguments")?.clone();
    Some((tool.to_string(), args))
}

#[test]
fn stdio_host_conditions_matrix_completes_flows_from_either_channel() {
    #[derive(Clone, Copy)]
    enum Row {
        BothChannels,
        TextOnly,
        StructuredOnly,
        InstructionCut4096,
        OversizeTextPointer,
        PerCallProcess,
        ThreeErrorBreaker,
    }

    let initialize_req = json!({
        "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "matrix-test", "version": "1.0"}
        }
    });

    for row in [
        Row::BothChannels,
        Row::TextOnly,
        Row::StructuredOnly,
        Row::InstructionCut4096,
        Row::OversizeTextPointer,
        Row::PerCallProcess,
        Row::ThreeErrorBreaker,
    ] {
        let invoke = |tool: &str, args: Value| -> Value {
            let replies = run_session(&[
                initialize_req.clone(),
                json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
                json!({
                    "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                    "params": {"name": tool, "arguments": args}
                }),
            ]);
            reply_by_id(&replies, 1).clone()
        };

        let init = run_session(std::slice::from_ref(&initialize_req));
        let instructions = reply_by_id(&init, 0)["result"]["instructions"]
            .as_str()
            .expect("instructions");
        let seen_instructions = match row {
            Row::InstructionCut4096 => instructions.chars().take(4096).collect::<String>(),
            _ => instructions.to_string(),
        };
        assert_eq!(
            seen_instructions.chars().count(),
            instructions.chars().count()
        );

        // Flow 1: list_rooms compact -> door 1 describe_room -> play_room
        let list_reply = invoke("list_rooms", json!({"response_mode": "compact"}));
        let (door_tool, door_args) = match row {
            Row::TextOnly | Row::OversizeTextPointer => parse_text_call_line(
                list_reply["result"]["content"][0]["text"].as_str().unwrap(),
                "Next: ",
            )
            .expect("text Next line on list_rooms"),
            Row::StructuredOnly => {
                parse_structured_next(&list_reply["result"]["structuredContent"])
                    .expect("structured door next on list_rooms")
            }
            _ => parse_structured_next(&list_reply["result"]["structuredContent"]).unwrap(),
        };
        let desc_reply = invoke(&door_tool, door_args);
        let (play_tool, play_args) = match row {
            Row::TextOnly | Row::OversizeTextPointer => parse_text_call_line(
                desc_reply["result"]["content"][0]["text"].as_str().unwrap(),
                "Next: ",
            )
            .expect("text Next line on describe_room"),
            _ => parse_structured_next(&desc_reply["result"]["structuredContent"])
                .expect("structured next on describe_room"),
        };
        let played = invoke(&play_tool, play_args);
        assert_eq!(played["result"]["isError"], false);

        // Flow 2: Overture cue 0 -> 1 -> 2 -> 3 -> play_room(times-tables)
        let mut next = (
            "watch_show".to_string(),
            json!({"show": "overture", "motion": "reduced"}),
        );
        let mut handoff_seen = false;
        for _step in 0..5 {
            let reply = invoke(&next.0, next.1.clone());
            assert_eq!(reply["result"]["isError"], false, "{reply}");
            let step_next = match row {
                Row::TextOnly => parse_text_call_line(
                    reply["result"]["content"][0]["text"].as_str().unwrap(),
                    "Next: ",
                ),
                Row::StructuredOnly
                | Row::BothChannels
                | Row::InstructionCut4096
                | Row::PerCallProcess => {
                    parse_structured_next(&reply["result"]["structuredContent"])
                }
                Row::OversizeTextPointer => {
                    let raw = reply["result"]["content"][0]["text"].as_str().unwrap();
                    let bounded = if raw.len() > 50_000 {
                        "saved to file"
                    } else {
                        raw
                    };
                    parse_text_call_line(bounded, "Next: ")
                }
                Row::ThreeErrorBreaker => {
                    parse_structured_next(&reply["result"]["structuredContent"])
                }
            };
            let Some(following) = step_next else {
                break;
            };
            if following.0 == "play_room" {
                let handoff = invoke(&following.0, following.1);
                assert_eq!(handoff["result"]["isError"], false);
                handoff_seen = true;
                break;
            }
            next = following;
        }
        assert!(handoff_seen, "Overture did not reach play_room handoff");

        // Flow 3: unique-text survival on structured-only hosts (cairn, journey, forget)
        let journey_reply = invoke("journey", json!({}));
        if matches!(row, Row::StructuredOnly) {
            assert!(
                journey_reply["result"]["structuredContent"]["summary"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty())
            );
        }

        // Row 7: 3-error circuit breaker with recoverable slips recovers via Retry:
        if matches!(row, Row::ThreeErrorBreaker) {
            let mut consecutive_errors = 0;
            for (bad_tool, bad_args) in [
                ("play_room", json!({"id": "times-tables", "t": 1.0})),
                (
                    "play_room",
                    json!({"id": "nontransitive", "die_choice": "a", "counter_wager": ""}),
                ),
                ("quiz", json!({"seed": 3, "guess": "Z"})),
            ] {
                let bad = invoke(bad_tool, bad_args);
                assert_eq!(bad["result"]["isError"], true);
                consecutive_errors += 1;
                assert!(consecutive_errors < 3);
                let retry = parse_text_call_line(
                    bad["result"]["content"][0]["text"].as_str().unwrap(),
                    "Retry: ",
                )
                .expect("recoverable Retry line");
                let recovered = invoke(&retry.0, retry.1);
                assert_eq!(recovered["result"]["isError"], false);
                consecutive_errors = 0;
            }
        }
        if matches!(row, Row::PerCallProcess) {
            let s1 = invoke(
                "workspace",
                json!({"op": "edit", "intention": "verify per-call"}),
            );
            let snap = s1["result"]["structuredContent"]["snapshot"].clone();
            let s2 = invoke("workspace", json!({"op": "inspect", "snapshot": snap}));
            assert_eq!(
                s2["result"]["structuredContent"]["intention"],
                "verify per-call"
            );
        }
    }
}

#[test]
fn stdio_first_contact_profile_serves_lean_surface_and_refuses_unlisted_tools() {
    let replies = run_session_with_args(
        &["--profile", "first-contact"],
        &[
            json!({
                "jsonrpc": "2.0", "id": 1, "method": "server/discover",
                "params": {"_meta": modern_meta(json!({}))}
            }),
            json!({
                "jsonrpc": "2.0", "id": 2, "method": "tools/list",
                "params": {"_meta": modern_meta(json!({}))}
            }),
            json!({
                "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": {"name": "watch_show", "arguments": {"show": "overture", "position": 3, "motion": "reduced"}}
            }),
            json!({
                "jsonrpc": "2.0", "id": 4, "method": "tools/call",
                "params": {"name": "workspace", "arguments": {"op": "inspect"}}
            }),
        ],
    );
    assert_eq!(reply_by_id(&replies, 1)["result"]["cacheScope"], "private");
    assert_eq!(reply_by_id(&replies, 2)["result"]["cacheScope"], "private");
    let tools = reply_by_id(&replies, 2)["result"]["tools"]
        .as_array()
        .expect("first-contact tools");
    assert_eq!(tools.len(), 7);
    let overture_end = reply_by_id(&replies, 3);
    assert_eq!(overture_end["result"]["isError"], false);
    assert_eq!(
        overture_end["result"]["structuredContent"]["next"]["tool"],
        "play_room"
    );
    let refused = reply_by_id(&replies, 4);
    assert_eq!(refused["result"]["isError"], true);
    assert!(
        refused["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("first-contact profile")
    );
}

#[test]
fn stdio_workspace_snapshot_parity_corruption_and_privacy() {
    let init = json!({
        "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "workspace-snapshot-test", "version": "1.0"}
        }
    });
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "numinous_mcp_snapshot_journal_{}_{}",
        std::process::id(),
        session
    ));
    std::fs::create_dir(&root).expect("fresh snapshot journal root");
    let journal = root.join("journal.txt");
    numinous_core::record_journal_file(
        &journal,
        numinous_core::JournalRecord {
            recorded_at_utc: 10,
            event_at_utc: 10,
            source: numinous_core::JOURNAL_SOURCE_SELF_AUTHORED,
            kind: "encounter",
            subject: "lorenz",
            text: "SECRET_JOURNAL_PROSE_MUST_NOT_ENTER_SNAPSHOT",
            affect: None,
        },
    )
    .expect("seed journal");

    let steps = vec![
        json!({"op": "inspect"}),
        json!({"op": "edit", "place": {"room": "lorenz", "t": 0.25}, "intention": "trace the wing"}),
        json!({"op": "edit", "pending_prediction": "stays on right lobe", "unfinished": {"kind": "action", "room": "lorenz", "note": "check z symmetry"}, "recent": [{"room": "lorenz", "note": "step 1 observation"}]}),
        json!({"op": "defer", "field": "recent"}),
        json!({"op": "retrieve", "room": "lorenz"}),
        json!({"op": "defer", "field": "intention"}),
        json!({"op": "edit", "recent": [{"room": "lorenz", "note": "step 2 observation"}]}),
        json!({"op": "edit", "intention": "check return map"}),
        json!({"op": "clear", "field": "unfinished"}),
        json!({"op": "inspect"}),
    ];

    // 1. Long single-process execution
    let mut long_requests = vec![
        init.clone(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ];
    for (idx, step) in steps.iter().enumerate() {
        long_requests.push(json!({
            "jsonrpc": "2.0", "id": idx as u64 + 1, "method": "tools/call",
            "params": {"name": "workspace", "arguments": step}
        }));
    }
    let long_replies = run_session_with_journal(&long_requests, &journal);
    let long_final =
        reply_by_id(&long_replies, steps.len() as u64)["result"]["structuredContent"].clone();

    // 2. Per-call process execution passing returned snapshot each turn
    let mut carry_snapshot: Option<Value> = None;
    let mut per_call_final = Value::Null;
    for (idx, step) in steps.iter().enumerate() {
        let mut args = step.clone();
        if let Some(snap) = carry_snapshot.take() {
            args["snapshot"] = snap;
        }
        let replies = run_session_with_journal(
            &[
                init.clone(),
                json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
                json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "workspace", "arguments": args}}),
            ],
            &journal,
        );
        let reply = reply_by_id(&replies, 1);
        assert_eq!(reply["result"]["isError"], false, "step {idx}: {reply}");
        if idx > 0 {
            let text = reply["result"]["content"][0]["text"].as_str().unwrap();
            assert!(
                text.contains("Restored from the snapshot you passed."),
                "step {idx} missing restore notice"
            );
            assert!(text.lines().any(|l| l.starts_with("Snapshot: ")));
        }
        carry_snapshot = Some(reply["result"]["structuredContent"]["snapshot"].clone());
        per_call_final = reply["result"]["structuredContent"].clone();
    }

    assert_eq!(per_call_final["place"], long_final["place"]);
    assert_eq!(per_call_final["intention"], long_final["intention"]);
    assert_eq!(
        per_call_final["pending_prediction"],
        long_final["pending_prediction"]
    );
    assert_eq!(per_call_final["unfinished"], long_final["unfinished"]);
    assert_eq!(per_call_final["recent"], long_final["recent"]);
    assert_eq!(per_call_final["deferred"], long_final["deferred"]);
    assert_eq!(per_call_final["snapshot"], long_final["snapshot"]);

    let typical_bytes = serde_json::to_string(&per_call_final["snapshot"])
        .unwrap()
        .len();
    assert!(
        typical_bytes < 1024,
        "typical snapshot should be < 1 KB, got {typical_bytes} bytes"
    );
    let snap_text = serde_json::to_string(&per_call_final["snapshot"]).unwrap();
    assert!(
        !snap_text.contains("SECRET_JOURNAL_PROSE_MUST_NOT_ENTER_SNAPSHOT"),
        "journal prose leaked into snapshot"
    );

    // 3. Seeded corruption/truncation/future-version/unknown-field totality + Retry
    let good_snap = per_call_final["snapshot"].clone();
    let mut bad_digest = good_snap.clone();
    bad_digest["digest"] = json!("0".repeat(64));
    let mut future_ver = good_snap.clone();
    future_ver["schemaVersion"] = json!(99);
    let mut extra_field = good_snap.clone();
    extra_field["extra"] = json!(1);
    let mut truncated = good_snap.clone();
    if let Some(obj) = truncated.as_object_mut() {
        obj.remove("recent");
    }
    for bad in [
        bad_digest,
        future_ver,
        extra_field,
        truncated,
        json!({"schema": "wrong", "schemaVersion": 1}),
    ] {
        let replies = run_session_with_journal(
            &[
                init.clone(),
                json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
                json!({
                    "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                    "params": {"name": "workspace", "arguments": {"op": "inspect", "snapshot": bad}}
                }),
            ],
            &journal,
        );
        let reply = reply_by_id(&replies, 1);
        assert_eq!(reply["result"]["isError"], true, "{reply}");
        assert!(reply["result"].get("structuredContent").is_none());
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        assert!(
            text.contains("Retry: workspace {\"op\":\"inspect\"}"),
            "corrupted snapshot missing Retry line: {text}"
        );
    }

    // 4. Max-cap worst-case snapshot < 32,768 bytes
    let long_line = "x".repeat(numinous_core::MAX_WORKSPACE_TEXT_CHARS);
    let maxed_recent: Vec<Value> = (0..numinous_core::MAX_WORKSPACE_RECENT)
        .map(|i| {
            json!({
                "room": "lorenz",
                "note": format!("n{i}{}", "y".repeat(numinous_core::MAX_WORKSPACE_TEXT_CHARS - 2))
            })
        })
        .collect();
    let max_replies = run_session_with_journal(
        &[
            init.clone(),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "workspace", "arguments": {
                "op": "edit",
                "place": {"room": "lorenz", "t": 0.5},
                "intention": long_line,
                "pending_prediction": long_line,
                "unfinished": {"kind": "action", "room": "lorenz", "note": long_line},
                "recent": maxed_recent,
            }}}),
        ],
        &journal,
    );
    let max_reply = reply_by_id(&max_replies, 1);
    assert_eq!(max_reply["result"]["isError"], false, "{max_reply}");
    let max_snap = &max_reply["result"]["structuredContent"]["snapshot"];
    let worst_case_bytes = serde_json::to_string(max_snap).unwrap().len();
    assert!(
        worst_case_bytes < 32_768,
        "worst-case snapshot too large: {worst_case_bytes} bytes"
    );

    numinous_core::remove_persisted_file(&journal).expect("remove snapshot test journal");
    std::fs::remove_dir(&root).expect("remove snapshot test root");
}

#[test]
fn stdio_workspace_snapshot_stays_private_from_broadcast_viewer() {
    let mut viewer = SessionViewer::default();
    viewer
        .open()
        .expect("open App viewer for snapshot privacy test");
    let pairing_code = viewer.pairing_code().expect("fresh pairing code");
    let call = |id: u64, name: &str, arguments: Value| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments}
        })
    };

    // First session edits workspace while live broadcast is active and sends a public control plot.
    let first = run_session_with_barrier(
        &[
            json!({
                "jsonrpc": "2.0",
                "id": 0,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-06-18",
                    "capabilities": {},
                    "clientInfo": {"name": "snapshot-privacy-test", "version": "1.0"}
                }
            }),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            call(
                1,
                "broadcast_session",
                json!({"action": "start", "pairing_code": pairing_code}),
            ),
            call(
                2,
                "workspace",
                json!({
                    "op": "edit",
                    "place": {"room": "lorenz", "t": 0.25},
                    "intention": "SECRET_WORKSPACE_INTENTION_ALPHA",
                    "pending_prediction": "SECRET_PREDICTION_BETA"
                }),
            ),
            call(
                3,
                "plot_expression",
                json!({"expr": "sin(x)", "xmin": -3.0, "xmax": 3.0, "a": 1.0}),
            ),
        ],
        || {
            viewer
                .retained_events()
                .iter()
                .any(|ev| ev.event.tool == PublicTool::PlotExpression)
        },
        &[call(4, "broadcast_session", json!({"action": "stop"}))],
    );
    assert_eq!(first[1]["result"]["structuredContent"]["state"], "live");
    let snap = first[2]["result"]["structuredContent"]["snapshot"].clone();
    assert_eq!(snap["schema"], "numinous.session-workspace-snapshot");

    let deadline = Instant::now() + Duration::from_secs(3);
    while viewer.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline, "viewer stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }

    let evs1 = viewer.retained_events();
    drop(viewer);

    // Second viewer session restores using caller-carried snapshot while broadcasting.
    let mut viewer2 = SessionViewer::default();
    viewer2.open().expect("open second App viewer");
    let pairing2 = viewer2.pairing_code().expect("second pairing code");
    let _second = run_session_with_barrier(
        &[
            json!({
                "jsonrpc": "2.0",
                "id": 0,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-06-18",
                    "capabilities": {},
                    "clientInfo": {"name": "snapshot-privacy-test-2", "version": "1.0"}
                }
            }),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            call(
                1,
                "broadcast_session",
                json!({"action": "start", "pairing_code": pairing2}),
            ),
            call(2, "workspace", json!({"op": "inspect", "snapshot": snap})),
            call(
                3,
                "plot_expression",
                json!({"expr": "cos(x)", "xmin": -3.0, "xmax": 3.0, "a": 1.0}),
            ),
        ],
        || {
            viewer2
                .retained_events()
                .iter()
                .any(|ev| ev.event.tool == PublicTool::PlotExpression)
        },
        &[call(4, "broadcast_session", json!({"action": "stop"}))],
    );

    let deadline2 = Instant::now() + Duration::from_secs(3);
    while viewer2.status() != ViewerStatus::GuestStopped {
        assert!(Instant::now() < deadline2, "viewer2 stop marker timed out");
        thread::sleep(Duration::from_millis(5));
    }

    for evs in [evs1, viewer2.retained_events()] {
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].event.tool, PublicTool::PlotExpression);
        let serialized = serde_json::to_string(&evs).unwrap();
        assert!(!serialized.contains("SECRET_WORKSPACE_INTENTION_ALPHA"));
        assert!(!serialized.contains("SECRET_PREDICTION_BETA"));
        assert!(!serialized.contains("session-workspace-snapshot"));
    }
}
