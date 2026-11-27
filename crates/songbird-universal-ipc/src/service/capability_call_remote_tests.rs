// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2024-2026 ecoPrimals

//! Tests for cross-gate `capability.call` remote dispatch (`remote_dispatch.rs`).

#![allow(clippy::unwrap_used, clippy::expect_used, reason = "test assertions")]

use super::{CapabilityCallParams, IpcServiceHandler};
use crate::endpoint::NativeEndpoint;
use crate::registry::ServiceRegistry;
use crate::tower_atomic::JsonRpcHandler;
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use uuid::Uuid;

fn ipc_handler() -> IpcServiceHandler {
    IpcServiceHandler::new(Arc::new(tokio::sync::RwLock::new(ServiceRegistry::new())))
}

fn endpoint_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}/jsonrpc")
}

/// Mock remote Songbird JSON-RPC gate (HTTP/1.1 server on `/jsonrpc`).
struct MockRemoteGate {
    port: u16,
    connections: Arc<AtomicUsize>,
    _handle: JoinHandle<()>,
}

impl MockRemoteGate {
    async fn spawn(
        caps_list_response: Option<Value>,
        call_result: Value,
        captured_calls: Option<Arc<Mutex<Vec<Value>>>>,
    ) -> Self {
        let listener =
            tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind mock remote gate");
        let port = listener.local_addr().expect("local addr").port();
        let connections = Arc::new(AtomicUsize::new(0));
        let conn_counter = Arc::clone(&connections);

        let handle = tokio::spawn(async move {
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    break;
                };
                let caps = caps_list_response.clone();
                let result = call_result.clone();
                let capture = captured_calls.clone();
                let counter = Arc::clone(&conn_counter);

                tokio::spawn(async move {
                    counter.fetch_add(1, Ordering::SeqCst);
                    let io = TokioIo::new(stream);
                    let svc = service_fn(move |req: Request<hyper::body::Incoming>| {
                        let caps = caps.clone();
                        let result = result.clone();
                        let capture = capture.clone();
                        async move {
                            let body_bytes = req.collect().await.unwrap().to_bytes();
                            let Ok(req_json) = serde_json::from_slice::<Value>(&body_bytes) else {
                                let resp = json!({"jsonrpc":"2.0","error":{"code":-32700,"message":"parse error"},"id":null});
                                return Ok::<_, hyper::Error>(Response::new(Full::new(
                                    Bytes::from(serde_json::to_vec(&resp).unwrap()),
                                )));
                            };
                            let method =
                                req_json.get("method").and_then(Value::as_str).unwrap_or("");
                            let id = req_json.get("id").cloned().unwrap_or_else(|| json!(1));

                            let response = match method {
                                "capabilities.list" => {
                                    if let Some(body) = caps {
                                        json!({ "jsonrpc": "2.0", "result": body, "id": id })
                                    } else {
                                        json!({ "jsonrpc": "2.0", "error": { "code": -32000, "message": "no list" }, "id": id })
                                    }
                                }
                                "capability.call" => {
                                    if let Some(cap) = &capture {
                                        cap.lock().await.push(
                                            req_json.get("params").cloned().unwrap_or(Value::Null),
                                        );
                                    }
                                    json!({
                                        "jsonrpc": "2.0",
                                        "result": {
                                            "provider": "remote-mock",
                                            "gate": "remote-mock",
                                            "result": result
                                        },
                                        "id": id
                                    })
                                }
                                _ => json!({
                                    "jsonrpc": "2.0",
                                    "error": { "code": -32601, "message": format!("unknown: {method}") },
                                    "id": id
                                }),
                            };
                            let bytes = serde_json::to_vec(&response).unwrap();
                            Ok::<_, hyper::Error>(Response::new(Full::new(Bytes::from(bytes))))
                        }
                    });
                    let _ = http1::Builder::new().serve_connection(io, svc).await;
                });
            }
        });

        Self {
            port,
            connections,
            _handle: handle,
        }
    }

    fn addr(&self) -> SocketAddr {
        format!("127.0.0.1:{}", self.port).parse().expect("parse addr")
    }

    fn connection_count(&self) -> usize {
        self.connections.load(Ordering::SeqCst)
    }
}

fn sample_call(capability: &str) -> CapabilityCallParams {
    CapabilityCallParams {
        capability: String::from(capability),
        operation: String::from("test.op"),
        params: json!({ "k": 1 }),
        routing: String::from("any"),
        gate: None,
    }
}

// ── a call that names its gate ────────────────────────────────────────
//
// These run with no family in the environment (lineage gate off), so a gate's name is the
// mesh's name for the peer. With a family, the name is a device name whose address was
// proved to the lineage gate (`lineage::tests`, and the two-gate rehearsal).

#[tokio::test]
async fn a_call_that_names_a_gate_goes_to_that_gate_and_no_other() {
    let h = ipc_handler();
    let other_calls = Arc::new(Mutex::new(Vec::new()));
    let named_calls = Arc::new(Mutex::new(Vec::new()));
    // Both peers have the capability; the first would win a search by capability.
    let other = MockRemoteGate::spawn(
        Some(json!({ "capabilities": ["storage.list"] })),
        json!({ "from": "other" }),
        Some(Arc::clone(&other_calls)),
    )
    .await;
    let named = MockRemoteGate::spawn(
        Some(json!({ "capabilities": ["storage.list"] })),
        json!({ "from": "named" }),
        Some(Arc::clone(&named_calls)),
    )
    .await;
    h.test_init_mesh_with_peers(
        "gate-n",
        &[
            (String::from("other-gate"), other.addr(), true),
            (String::from("named-gate"), named.addr(), true),
        ],
    )
    .await;

    let result = h
        .handle_capability_call(json!({
            "capability": "storage.list",
            "operation": "storage.list",
            "params": { "family_id": "default" },
            "gate": "named-gate",
        }))
        .await
        .expect("the named gate serves the call");

    // The provider's answer comes back once, under the far provider's name and the gate's.
    assert_eq!(result["gate"], "named-gate");
    assert_eq!(result["provider"], "remote-mock");
    assert_eq!(result["result"], json!({ "from": "named" }));
    assert_eq!(other.connection_count(), 0, "the other gate is not even dialled");
    assert!(other_calls.lock().await.is_empty());
    let seen = named_calls.lock().await;
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0]["operation"], "storage.list");
    assert_eq!(seen[0]["params"], json!({ "family_id": "default" }));
    assert_eq!(seen[0]["routing"], "local", "the far gate serves it itself or not at all");
    assert!(seen[0].get("gate").is_none(), "the far gate is not told to forward it again");
}

#[tokio::test]
async fn a_call_that_names_an_unknown_gate_fails_and_reaches_nobody() {
    let h = ipc_handler();
    let peer =
        MockRemoteGate::spawn(Some(json!({ "capabilities": ["cap"] })), json!({}), None).await;
    h.test_init_mesh_with_peers("gate-n", &[(String::from("known-gate"), peer.addr(), true)]).await;

    let err = h
        .handle_capability_call(json!({"capability": "cap", "operation": "op", "gate": "nowhere"}))
        .await
        .expect_err("an unknown gate cannot serve");
    assert!(err.contains("'nowhere'"), "unexpected: {err}");
    assert_eq!(peer.connection_count(), 0, "no other gate answers in its place");

    for bad in ["", "two\nlines"] {
        let err = h
            .handle_capability_call(json!({"capability": "cap", "operation": "op", "gate": bad}))
            .await
            .expect_err("an unusable gate name");
        assert_eq!(err, "Invalid gate name");
    }
}

#[tokio::test]
async fn a_call_that_names_a_gate_but_must_stay_local_is_refused() {
    let h = ipc_handler();
    let peer =
        MockRemoteGate::spawn(Some(json!({ "capabilities": ["cap"] })), json!({}), None).await;
    h.test_init_mesh_with_peers("gate-n", &[(String::from("far-gate"), peer.addr(), true)]).await;

    let err = h
        .handle_capability_call(json!({
            "capability": "cap", "operation": "op", "gate": "far-gate", "routing": "local",
        }))
        .await
        .expect_err("routing=local and another gate cannot both hold");
    assert!(err.contains("routing=local"), "unexpected: {err}");
    assert_eq!(peer.connection_count(), 0);
}

#[tokio::test]
async fn a_call_that_names_this_gate_is_served_here() {
    let h = ipc_handler();
    let peer =
        MockRemoteGate::spawn(Some(json!({ "capabilities": ["cap"] })), json!({}), None).await;
    h.test_init_mesh_with_peers("gate-n", &[(String::from("far-gate"), peer.addr(), true)]).await;

    // Nothing here provides it, and the call was for this gate: it is not sent on, whatever
    // the routing says.
    for routing in ["local", "any"] {
        let err = h
            .handle_capability_call(json!({
                "capability": "cap", "operation": "op", "gate": "local", "routing": routing,
            }))
            .await
            .expect_err("no local provider");
        assert!(err.contains("No local provider"), "routing={routing}: {err}");
        assert_eq!(peer.connection_count(), 0, "routing={routing}: sent to another gate");
    }
}

#[tokio::test]
async fn relay_forward_delivers_to_the_peer_it_names() {
    let h = ipc_handler();
    let other_calls = Arc::new(Mutex::new(Vec::new()));
    let named_calls = Arc::new(Mutex::new(Vec::new()));
    let other = MockRemoteGate::spawn(
        Some(json!({ "capabilities": ["storage"] })),
        json!({ "from": "other" }),
        Some(Arc::clone(&other_calls)),
    )
    .await;
    let named = MockRemoteGate::spawn(
        Some(json!({ "capabilities": ["storage"] })),
        json!({ "from": "named" }),
        Some(Arc::clone(&named_calls)),
    )
    .await;
    h.test_init_mesh_with_peers(
        "gate-n",
        &[
            (String::from("other-gate"), other.addr(), true),
            (String::from("named-gate"), named.addr(), true),
        ],
    )
    .await;

    let payload = json!({
        "jsonrpc": "2.0", "method": "storage.list", "params": { "family_id": "default" }, "id": 7,
    });
    let answer = h
        .handle_relay_forward(json!({
            "peer_id": "named-gate",
            "capability": "storage",
            "payload": payload.to_string(),
        }))
        .await
        .expect("the envelope is delivered");

    assert_eq!(answer["gate"], "named-gate");
    assert_eq!(answer["result"], json!({ "from": "named" }));
    assert_eq!(other.connection_count(), 0, "the envelope went to the peer it names");
    let seen = named_calls.lock().await;
    assert_eq!(seen.len(), 1);
    // The payload's own method and params are what the far gate is asked to run.
    assert_eq!(seen[0]["capability"], "storage");
    assert_eq!(seen[0]["operation"], "storage.list");
    assert_eq!(seen[0]["params"], json!({ "family_id": "default" }));

    let err = h
        .handle_relay_forward(json!({
            "peer_id": "nowhere", "capability": "storage", "payload": payload.to_string(),
        }))
        .await
        .expect_err("an unknown peer");
    assert!(err.contains("nowhere"), "unexpected: {err}");
    assert_eq!(other.connection_count(), 0);
}

#[test]
fn a_proof_is_made_for_an_address_and_never_for_a_host_name() {
    use super::remote_dispatch::proof_audience;
    let audience = |url: &str| proof_audience(&url.parse().expect("uri"));
    assert_eq!(audience("http://192.0.2.10:7700/jsonrpc").as_deref(), Some("192.0.2.10:7700"));
    assert_eq!(audience("http://[2001:db8::1]:7700/jsonrpc").as_deref(), Some("[2001:db8::1]:7700"));
    // An IPv4 address written the IPv6 way is named as the far gate sees itself: IPv4.
    assert_eq!(
        audience("http://[::ffff:192.0.2.10]:7700/jsonrpc").as_deref(),
        Some("192.0.2.10:7700")
    );
    assert_eq!(audience("http://gate.example:7700/jsonrpc"), None);
    assert_eq!(audience("http://192.0.2.10/jsonrpc"), None, "no port, no audience");
}

// ── peer_has_capability ───────────────────────────────────────────────

#[tokio::test]
async fn peer_has_capability_matches_flat_capabilities_array() {
    let h = ipc_handler();
    let mock = MockRemoteGate::spawn(
        Some(json!({ "capabilities": ["echo", "storage"] })),
        json!({}),
        None,
    )
    .await;

    let has = h
        .peer_has_capability(&endpoint_url(mock.port), "echo")
        .await
        .expect("probe should succeed");
    assert!(has);
}

#[tokio::test]
async fn peer_has_capability_matches_provided_capabilities_strings() {
    let h = ipc_handler();
    let mock = MockRemoteGate::spawn(
        Some(json!({ "provided_capabilities": ["crypto", "compute"] })),
        json!({}),
        None,
    )
    .await;

    let has = h
        .peer_has_capability(&endpoint_url(mock.port), "crypto")
        .await
        .expect("probe should succeed");
    assert!(has);
}

#[tokio::test]
async fn peer_has_capability_matches_provided_capabilities_structured() {
    let h = ipc_handler();
    let mock = MockRemoteGate::spawn(
        Some(json!({
            "provided_capabilities": [
                { "type": "content", "version": "1" },
                "legacy-cap"
            ]
        })),
        json!({}),
        None,
    )
    .await;

    assert!(
        h.peer_has_capability(&endpoint_url(mock.port), "content")
            .await
            .expect("structured type match")
    );
    assert!(
        h.peer_has_capability(&endpoint_url(mock.port), "legacy-cap")
            .await
            .expect("structured string match")
    );
}

#[tokio::test]
async fn peer_has_capability_returns_false_when_peer_lacks_capability() {
    let h = ipc_handler();
    let mock = MockRemoteGate::spawn(
        Some(json!({ "provided_capabilities": ["other-only"] })),
        json!({}),
        None,
    )
    .await;

    let has = h
        .peer_has_capability(&endpoint_url(mock.port), "missing-cap")
        .await
        .expect("probe should succeed with false");
    assert!(!has);
}

#[tokio::test]
async fn peer_has_capability_probe_failure_returns_err() {
    let h = ipc_handler();
    let err = h
        .peer_has_capability("http://127.0.0.1:1/jsonrpc", "any-cap")
        .await
        .expect_err("unreachable port should fail probe");
    assert!(err.contains("probe:") || err.contains("Connect"), "unexpected probe error: {err}");
}

#[tokio::test]
async fn peer_has_capability_missing_capabilities_field_returns_err() {
    let h = ipc_handler();
    let mock = MockRemoteGate::spawn(Some(json!({ "note": "empty" })), json!({}), None).await;

    let err = h
        .peer_has_capability(&endpoint_url(mock.port), "cap")
        .await
        .expect_err("missing capabilities should error");
    assert!(err.contains("no provided_capabilities"), "unexpected: {err}");
}

// ── forward_to_remote_gate decision logic ─────────────────────────────

#[tokio::test]
async fn forward_to_remote_gate_errors_when_mesh_uninitialized() {
    let h = ipc_handler();
    let err = h
        .forward_to_remote_gate(&sample_call("remote-cap"))
        .await
        .expect_err("mesh not initialized");
    assert!(err.contains("Mesh not initialized"), "unexpected: {err}");
}

#[tokio::test]
async fn forward_to_remote_gate_errors_when_no_reachable_peers() {
    let h = ipc_handler();
    h.test_init_mesh_with_peers("solo-gate", &[]).await;

    let err = h.forward_to_remote_gate(&sample_call("remote-cap")).await.expect_err("no peers");
    assert!(err.contains("no reachable mesh peers"), "unexpected: {err}");
}

#[tokio::test]
async fn forward_to_remote_gate_skips_unreachable_mesh_peers() {
    let h = ipc_handler();
    let live = MockRemoteGate::spawn(
        Some(json!({ "provided_capabilities": ["target-cap"] })),
        json!({ "status": "ok" }),
        None,
    )
    .await;
    let dead_port: u16 = 9;
    h.test_init_mesh_with_peers(
        "gate-a",
        &[
            (
                String::from("dead-peer"),
                format!("127.0.0.1:{dead_port}").parse().expect("addr"),
                false,
            ),
            (String::from("live-peer"), live.addr(), true),
        ],
    )
    .await;

    let result = h
        .forward_to_remote_gate(&sample_call("target-cap"))
        .await
        .expect("reachable peer should serve capability");
    assert_eq!(result["gate"], "live-peer");
    assert_eq!(result["provider"], "remote:live-peer");
    assert!(live.connection_count() >= 2, "probe + call should hit live peer only");
}

#[tokio::test]
async fn forward_to_remote_gate_iterates_peers_and_prefers_tcp_match() {
    let h = ipc_handler();
    let skip = MockRemoteGate::spawn(
        Some(json!({ "provided_capabilities": ["other-cap"] })),
        json!({ "status": "wrong" }),
        None,
    )
    .await;
    let hit = MockRemoteGate::spawn(
        Some(json!({ "capabilities": ["target-cap"] })),
        json!({ "status": "hit" }),
        None,
    )
    .await;

    h.test_init_mesh_with_peers(
        "gate-b",
        &[
            (String::from("skip-peer"), skip.addr(), true),
            (String::from("hit-peer"), hit.addr(), true),
        ],
    )
    .await;

    let result = h.forward_to_remote_gate(&sample_call("target-cap")).await.expect("remote hit");
    assert_eq!(result["gate"], "hit-peer");
    assert_eq!(result["result"]["result"]["status"], "hit");
    assert!(skip.connection_count() <= 1, "skipped peer should not receive capability.call");
    assert!(hit.connection_count() >= 2, "selected peer should be probed and called");
}

#[tokio::test]
async fn forward_to_remote_gate_tcp_failure_without_turn_returns_error() {
    let h = ipc_handler();
    let dead: SocketAddr = "127.0.0.1:1".parse().expect("addr");
    h.test_init_mesh_with_peers("gate-c", &[(String::from("dead-peer"), dead, true)]).await;

    let err = h
        .forward_to_remote_gate(&sample_call("any-cap"))
        .await
        .expect_err("TCP + TURN should fail");
    assert!(
        err.contains("No local or remote provider") && err.contains("TURN relay"),
        "unexpected: {err}"
    );
    assert!(err.contains("tried 1 mesh peers"), "unexpected: {err}");
}

#[tokio::test]
async fn forward_to_remote_gate_tries_tcp_when_capability_probe_fails() {
    let h = ipc_handler();
    let mock =
        MockRemoteGate::spawn(None, json!({ "via": "probe-failed-still-called" }), None).await;

    h.test_init_mesh_with_peers("gate-d", &[(String::from("try-peer"), mock.addr(), true)]).await;

    let result = h
        .forward_to_remote_gate(&sample_call("target-cap"))
        .await
        .expect("probe failure should not block TCP attempt");
    assert_eq!(result["gate"], "try-peer");
    assert_eq!(result["result"]["result"]["via"], "probe-failed-still-called");
}

// ── remote dispatch error handling & request shape ────────────────────

#[tokio::test]
async fn forward_to_remote_tcp_adds_routing_local_to_prevent_loops() {
    let h = ipc_handler();
    let captured = Arc::new(Mutex::new(Vec::new()));
    let mock = MockRemoteGate::spawn(
        Some(json!({ "capabilities": ["loop-cap"] })),
        json!({ "ok": true }),
        Some(Arc::clone(&captured)),
    )
    .await;

    let call = sample_call("loop-cap");
    h.forward_to_remote_tcp(&endpoint_url(mock.port), &call).await.expect("forward");

    let params = captured.lock().await;
    assert_eq!(params.len(), 1);
    assert_eq!(params[0]["routing"], "local");
    assert_eq!(params[0]["capability"], "loop-cap");
    assert_eq!(params[0]["operation"], "test.op");
}

#[tokio::test]
async fn capability_call_invalid_params_returns_deserialization_error() {
    let h = ipc_handler();
    let err = h
        .handle(
            "capability.call",
            json!({
                "capability": 42,
                "operation": ["not", "a", "string"]
            }),
        )
        .await
        .expect_err("invalid params");
    assert!(err.contains("Invalid params"), "unexpected: {err}");
}

#[tokio::test]
async fn capability_call_provider_without_connectable_socket_errors() {
    let registry = Arc::new(tokio::sync::RwLock::new(ServiceRegistry::new()));
    registry
        .write()
        .await
        .register(
            "inprocess-only",
            NativeEndpoint::InProcess(42),
            vec![String::from("wasm-cap")],
            None,
            None,
        )
        .await
        .expect("register inprocess provider");

    let h = IpcServiceHandler::new(registry);
    let err = h
        .handle(
            "capability.call",
            json!({
                "capability": "wasm-cap",
                "operation": "run",
                "params": {},
                "routing": "local"
            }),
        )
        .await
        .expect_err("no connectable socket");
    assert!(
        err.contains("no connectable socket") && err.contains("inprocess-only"),
        "unexpected: {err}"
    );
}

#[tokio::test]
async fn capability_call_end_to_end_remote_dispatch_via_mesh() {
    let h = ipc_handler();
    let captured = Arc::new(Mutex::new(Vec::new()));
    let mock = MockRemoteGate::spawn(
        Some(json!({ "provided_capabilities": ["enroll"] })),
        json!({ "enrolled": true }),
        Some(Arc::clone(&captured)),
    )
    .await;

    h.test_init_mesh_with_peers("enroll-gate", &[(String::from("remote-gate"), mock.addr(), true)])
        .await;

    let result = h
        .handle(
            "capability.call",
            json!({
                "capability": "enroll",
                "operation": "enroll.submit",
                "params": { "node": "child-1" }
            }),
        )
        .await
        .expect("remote capability.call");

    assert_eq!(result["gate"], "remote-gate");
    assert_eq!(result["provider"], "remote:remote-gate");
    assert_eq!(result["result"]["result"]["enrolled"], true);

    let params = captured.lock().await;
    assert_eq!(params.len(), 1);
    assert_eq!(params[0]["routing"], "local");
}

// ── mesh.announce UDS routing parity ──────────────────────────────────

#[tokio::test]
async fn mesh_announce_routes_via_ipc_handler() {
    let h = ipc_handler();
    h.handle("mesh.init", json!({ "node_id": format!("announce-{}", Uuid::new_v4()) }))
        .await
        .expect("mesh.init");

    let result = h.handle("mesh.announce", json!({ "as_relay": true })).await;

    match result {
        Ok(response) => {
            assert!(response.is_object(), "response should be object");
            assert_eq!(response["announced"], true);
        }
        Err(err) => panic!("mesh.announce must route through dispatch, got: {err}"),
    }
}
