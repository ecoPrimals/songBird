// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2024-2026 ecoPrimals

//! Cross-gate capability dispatch via mesh peers.
//!
//! Handles `capability.call` routing beyond the local registry:
//! 1. Direct TCP to a peer's Songbird JSON-RPC endpoint
//! 2. TURN relay fallback for NAT'd peers (CGNAT, double-NAT residential)
//!
//! This module owns the network I/O for remote dispatch — the registry
//! handler delegates here when local resolution fails and `routing != "local"`.

use super::{CapabilityCallParams, CapabilityCallResult, IpcServiceHandler};
use serde_json::Value;
use songbird_http_client::lineage;
use songbird_types::defaults::timeouts::DEFAULT_SOCKET_IO_TIMEOUT;
use std::net::SocketAddr;
use std::time::Duration;
use tracing::{debug, info, warn};

/// How long a gate's proof at its address is taken on trust before a call that names the
/// gate asks it to prove itself again.
const GATE_PROOF_FRESH: Duration = Duration::from_secs(60);

/// The address a JSON-RPC URL points at, as a lineage proof names it. `None` for a host
/// name: a proof is made for an address.
pub(super) fn proof_audience(uri: &hyper::Uri) -> Option<String> {
    let ip: std::net::IpAddr = uri.host()?.trim_matches(['[', ']']).parse().ok()?;
    Some(lineage::addr_text(SocketAddr::new(ip, uri.port_u16()?)))
}

/// A named gate's answer to `capability.call`, as this gate hands it on: the provider that
/// served it there, the gate's name, and the provider's result (not a result in a result).
fn named_gate_result(device: &str, answer: Value) -> CapabilityCallResult {
    let served_by = answer.get("provider").and_then(Value::as_str).map(str::to_string);
    match (served_by, answer.get("result")) {
        (Some(provider), Some(result)) if answer.get("gate").is_some() => CapabilityCallResult {
            provider,
            gate: device.to_string(),
            result: result.clone(),
        },
        _ => CapabilityCallResult {
            provider: format!("remote:{device}"),
            gate: device.to_string(),
            result: answer,
        },
    }
}

impl IpcServiceHandler {
    /// Whether `name` means the gate this songBird runs on.
    pub(super) fn is_this_gate(name: &str) -> bool {
        name == "local"
            || lineage::gate().device_id().is_some_and(|own| own.eq_ignore_ascii_case(name))
    }

    /// Send a capability call to the gate called `name`, and to no other.
    ///
    /// With the lineage gate on, `name` is a device name in the family and the address is
    /// the one that device last proved itself at. The call goes out with this gate's own
    /// proof (see [`Self::http_post_jsonrpc`]), so the far door serves it.
    pub(super) async fn forward_to_named_gate(
        &self,
        name: &str,
        call: &CapabilityCallParams,
    ) -> Result<Value, String> {
        let (device, addr) = self.resolve_named_gate(name).await?;
        let endpoint = songbird_types::constants::jsonrpc_endpoint_url(&addr);
        let answer = self
            .forward_to_remote_tcp(&endpoint, call)
            .await
            .map_err(|e| format!("gate '{device}': {e}"))?;
        serde_json::to_value(named_gate_result(&device, answer))
            .map_err(|e| format!("Serialization error: {e}"))
    }

    /// Where the gate called `name` is: its device name and its address.
    async fn resolve_named_gate(&self, name: &str) -> Result<(String, SocketAddr), String> {
        let gate = lineage::gate();
        if gate.mode() == lineage::GateMode::Off {
            // No family to prove: the mesh's own name for the peer is all there is.
            use songbird_types::defaults::ports::DEFAULT_HTTP_PORT;
            let mesh_guard = self.mesh_handler.mesh().await;
            let mesh = mesh_guard.as_ref().ok_or_else(|| {
                format!("gate '{name}': the lineage gate is off and the mesh is not initialized")
            })?;
            let path = mesh
                .get_best_path(name)
                .await
                .ok_or_else(|| format!("gate '{name}' is not a reachable mesh peer"))?;
            let addr = path.endpoint_type.socket_addr().or_else(|| {
                path.endpoint_type.address().map(|ip| SocketAddr::new(ip, DEFAULT_HTTP_PORT))
            });
            return addr
                .map(|addr| (name.to_string(), addr))
                .ok_or_else(|| format!("gate '{name}' has no address on the mesh"));
        }

        let Some(peer) = gate.proven_peer(name) else {
            let known = gate.proven_devices();
            return Err(format!(
                "gate '{name}' has not proved the family to this gate (proven so far: {})",
                if known.is_empty() { String::from("none") } else { known.join(", ") }
            ));
        };
        if peer.age > GATE_PROOF_FRESH {
            let now = self.challenge_gate(peer.addr).await.map_err(|e| {
                format!("gate '{}' no longer proves the family at its address: {e}", peer.device_id)
            })?;
            if now != peer.device_id {
                gate.forget_peer(&peer.device_id);
                return Err(format!(
                    "the address of gate '{}' now answers as '{now}'",
                    peer.device_id
                ));
            }
        }
        Ok((peer.device_id, peer.addr))
    }

    /// Ask the songBird at `addr` to prove the family: it signs our fresh nonce for the
    /// address we dialled. Returns its device name.
    async fn challenge_gate(&self, addr: SocketAddr) -> Result<String, String> {
        let nonce = lineage::new_nonce();
        let request = serde_json::json!({
            "jsonrpc": "2.0",
            "method": lineage::METHOD_PROVE,
            "params": { "nonce": nonce },
            "id": 1
        });
        let endpoint = songbird_types::constants::jsonrpc_endpoint_url(&addr);
        let response = self.http_post_jsonrpc(&endpoint, &request).await?;
        if let Some(error) = response.get("error").filter(|e| !e.is_null()) {
            return Err(format!(
                "it refused to prove: {}",
                error.get("message").and_then(Value::as_str).unwrap_or("error")
            ));
        }
        let answer = response.get("result").ok_or("it gave no answer")?;
        lineage::gate().check_prove_answer(answer, addr, &nonce).await.map(|peer| peer.device_id)
    }

    /// Dispatch a capability call to a remote gate via mesh.
    ///
    /// Resolution strategy:
    /// 1. Check cached `peer_capabilities` for a known holder (path-optimal selection)
    /// 2. If known, target that peer directly via best path
    /// 3. If unknown, fall back to probing reachable peers
    /// 4. TURN relay as final fallback for NAT'd peers
    pub(super) async fn forward_to_remote_gate(
        &self,
        call: &CapabilityCallParams,
    ) -> Result<Value, String> {
        use songbird_types::defaults::ports::DEFAULT_HTTP_PORT;

        let mesh_guard = self.mesh_handler.mesh().await;
        let mesh =
            mesh_guard.as_ref().ok_or("Mesh not initialized — cannot discover remote gates")?;

        // Fast path: resolve from cached capability announcements (path-optimal)
        if let Some((holder_id, _)) =
            self.mesh_handler.find_peer_with_capability(&call.capability).await
            && let Some(path) = mesh.get_best_path(&holder_id).await
        {
            let peer_sock = path.endpoint_type.socket_addr().unwrap_or_else(|| {
                let ip = path
                    .endpoint_type
                    .address()
                    .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
                std::net::SocketAddr::new(ip, DEFAULT_HTTP_PORT)
            });

            let tcp_endpoint = songbird_types::constants::jsonrpc_endpoint_url(&peer_sock);

            match self.forward_to_remote_tcp(&tcp_endpoint, call).await {
                Ok(result) => {
                    let response = CapabilityCallResult {
                        provider: format!("remote:{holder_id}"),
                        gate: holder_id,
                        result,
                    };
                    return serde_json::to_value(response)
                        .map_err(|e| format!("Serialization error: {e}"));
                }
                Err(e) => {
                    debug!(
                        peer = %holder_id,
                        error = %e,
                        "Direct dispatch to cached capability holder failed, falling through"
                    );
                }
            }
        }

        // Slow path: discover by probing reachable peers
        self.discover_and_dispatch(mesh, call).await
    }

    /// Slow-path discovery: iterate reachable peers, probe capabilities, dispatch.
    async fn discover_and_dispatch(
        &self,
        mesh: &std::sync::Arc<songbird_onion_relay::mesh::BeaconMesh>,
        call: &CapabilityCallParams,
    ) -> Result<Value, String> {
        use songbird_types::defaults::ports::DEFAULT_HTTP_PORT;

        let reachable = mesh.get_reachable_nodes().await;
        if reachable.is_empty() {
            return Err(format!(
                "No local provider for '{}' and no reachable mesh peers for remote dispatch",
                call.capability
            ));
        }

        let mut last_tcp_error = String::new();
        let mut peer_addrs: Vec<(String, std::net::SocketAddr)> = Vec::new();

        // Sort peers by best-path priority: LAN (0) first, then overlay (1), direct (2), etc.
        // This ensures same-switch peers are tried before tunnel-routed peers.
        let mut prioritized: Vec<(String, u8, std::net::SocketAddr)> = Vec::new();
        for node_id in &reachable {
            let Some(path) = mesh.get_best_path(node_id).await else {
                continue;
            };
            let priority = path.endpoint_type.priority();
            let peer_sock = path.endpoint_type.socket_addr().unwrap_or_else(|| {
                let ip = path
                    .endpoint_type
                    .address()
                    .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
                std::net::SocketAddr::new(ip, DEFAULT_HTTP_PORT)
            });
            prioritized.push((node_id.clone(), priority, peer_sock));
        }
        prioritized.sort_by_key(|(_, prio, _)| *prio);

        for (node_id, _, peer_sock) in &prioritized {
            peer_addrs.push((node_id.clone(), *peer_sock));

            let tcp_endpoint = songbird_types::constants::jsonrpc_endpoint_url(peer_sock);

            if self.peer_has_capability(&tcp_endpoint, &call.capability).await == Ok(false) {
                debug!(peer = %node_id, "Peer lacks capability '{}', skipping", call.capability);
                continue;
            }

            match self.forward_to_remote_tcp(&tcp_endpoint, call).await {
                Ok(result) => {
                    let response = CapabilityCallResult {
                        provider: format!("remote:{node_id}"),
                        gate: node_id.clone(),
                        result,
                    };
                    return serde_json::to_value(response)
                        .map_err(|e| format!("Serialization error: {e}"));
                }
                Err(e) => {
                    debug!(
                        peer = %node_id,
                        error = %e,
                        "Direct TCP dispatch failed, trying next peer"
                    );
                    last_tcp_error = e;
                }
            }
        }

        // TURN relay fallback for NAT'd peers
        for (node_id, peer_addr) in &peer_addrs {
            match self.forward_to_remote_via_turn(*peer_addr, call).await {
                Ok(result) => {
                    let response = CapabilityCallResult {
                        provider: format!("remote:{node_id}"),
                        gate: node_id.clone(),
                        result,
                    };
                    return serde_json::to_value(response)
                        .map_err(|e| format!("Serialization error: {e}"));
                }
                Err(e) => {
                    debug!(
                        peer = %node_id,
                        error = %e,
                        "TURN relay dispatch also failed"
                    );
                }
            }
        }

        Err(format!(
            "No local or remote provider found for capability '{}' \
             (tried {} mesh peers via TCP and TURN relay; last error: {last_tcp_error})",
            call.capability,
            reachable.len()
        ))
    }

    /// Forward a capability call over a TURN relay (RFC 5766).
    ///
    /// Used when direct TCP fails (CGNAT, double-NAT). Allocates a TURN
    /// session to the peer's address, sends the JSON-RPC request as bytes
    /// through the relay, and reads the response.
    ///
    /// Requires `SONGBIRD_TURN_SERVER`, `SONGBIRD_TURN_USERNAME`, and
    /// `SONGBIRD_TURN_KEY` environment variables.
    pub(super) async fn forward_to_remote_via_turn(
        &self,
        peer_addr: std::net::SocketAddr,
        call: &CapabilityCallParams,
    ) -> Result<Value, String> {
        use songbird_turn_client::{TurnSession, TurnSessionConfig};

        let config = TurnSessionConfig::from_env(peer_addr)
            .map_err(|e| format!("TURN not configured: {e}"))?;

        let session = TurnSession::connect(config)
            .await
            .map_err(|e| format!("TURN allocation failed: {e}"))?;

        let request = serde_json::json!({
            "jsonrpc": "2.0",
            "method": "capability.call",
            "params": {
                "capability": call.capability,
                "operation": call.operation,
                "params": call.params,
                "routing": "local"
            },
            "id": 1
        });

        let mut request_bytes = serde_json::to_vec(&request)
            .map_err(|e| format!("Failed to serialize TURN request: {e}"))?;
        request_bytes.push(b'\n');

        session.send(&request_bytes).await.map_err(|e| format!("TURN send failed: {e}"))?;

        let mut buf = vec![0u8; 65536];
        let n = session.recv(&mut buf).await.map_err(|e| format!("TURN recv failed: {e}"))?;

        let response_str = std::str::from_utf8(&buf[..n])
            .map_err(|e| format!("Invalid UTF-8 from TURN relay: {e}"))?;

        let response: Value = serde_json::from_str(response_str.trim())
            .map_err(|e| format!("Invalid JSON from TURN relay: {e}"))?;

        let _ = session.close().await;

        if let Some(error) = response.get("error") {
            return Err(format!(
                "Remote gate error (via TURN): {}",
                error.get("message").and_then(Value::as_str).unwrap_or("unknown")
            ));
        }

        Ok(response.get("result").cloned().unwrap_or(Value::Null))
    }

    /// Probe whether a remote peer advertises a given capability.
    ///
    /// Sends `capabilities.list` via HTTP POST and checks `provided_capabilities`.
    /// Returns `Ok(true)` if the peer has it, `Ok(false)` if it doesn't, or `Err`
    /// if the probe itself failed (treat as "unknown — try anyway").
    pub(super) async fn peer_has_capability(
        &self,
        http_endpoint: &str,
        capability: &str,
    ) -> Result<bool, String> {
        let request = serde_json::json!({
            "jsonrpc": "2.0",
            "method": "capabilities.list",
            "params": {},
            "id": 1
        });

        let resp = self
            .http_post_jsonrpc(http_endpoint, &request)
            .await
            .map_err(|e| format!("probe: {e}"))?;

        let caps = resp
            .get("result")
            .and_then(|r| r.get("provided_capabilities"))
            .and_then(Value::as_array);

        caps.map_or_else(
            || {
                let flat = resp
                    .get("result")
                    .and_then(|r| r.get("capabilities"))
                    .and_then(Value::as_array);
                flat.map_or_else(
                    || Err(String::from("no provided_capabilities in response")),
                    |arr| Ok(arr.iter().any(|c| c.as_str() == Some(capability))),
                )
            },
            |arr| {
                Ok(arr.iter().any(|c| {
                    c.as_str() == Some(capability)
                        || c.get("type").and_then(Value::as_str) == Some(capability)
                }))
            },
        )
    }

    /// Send a `capability.call` to a remote Songbird instance via HTTP POST.
    ///
    /// The remote peer runs an axum HTTP server on its mesh port. We POST
    /// JSON-RPC to `/jsonrpc` with `Content-Type: application/json`.
    pub(super) async fn forward_to_remote_tcp(
        &self,
        endpoint: &str,
        call: &CapabilityCallParams,
    ) -> Result<Value, String> {
        let request = serde_json::json!({
            "jsonrpc": "2.0",
            "method": "capability.call",
            "params": {
                "capability": call.capability,
                "operation": call.operation,
                "params": call.params,
                "routing": "local"
            },
            "id": 1
        });

        let response = self
            .http_post_jsonrpc(endpoint, &request)
            .await
            .map_err(|e| format!("Remote gate HTTP error: {e}"))?;

        if let Some(error) = response.get("error") {
            return Err(format!(
                "Remote gate error: {}",
                error.get("message").and_then(Value::as_str).unwrap_or("unknown")
            ));
        }

        Ok(response.get("result").cloned().unwrap_or(Value::Null))
    }

    /// HTTP POST a JSON-RPC request to a remote peer's `/jsonrpc` endpoint.
    ///
    /// Uses hyper for HTTP/1.1 transport — the remote peer is an axum server,
    /// not a raw NDJSON stream.
    ///
    /// The request goes out with this gate's lineage proof, made for the peer's address and
    /// for this very method and params. A peer with its lineage gate on serves nothing but
    /// its public methods without one. A gate outside any family attaches nothing.
    pub(super) async fn http_post_jsonrpc(
        &self,
        url: &str,
        request: &Value,
    ) -> Result<Value, String> {
        use http_body_util::{BodyExt, Full};
        use hyper::Request;
        use hyper::body::Bytes;
        use hyper_util::client::legacy::Client;
        use hyper_util::rt::TokioExecutor;

        let uri: hyper::Uri =
            url.parse().map_err(|e| format!("Invalid endpoint URI '{url}': {e}"))?;

        let mut request = request.clone();
        if let Some(audience) = proof_audience(&uri)
            && let Err(e) = lineage::gate().attach_to_rpc(&mut request, &audience).await
        {
            debug!(url = %url, error = %e, "No lineage proof attached to the outgoing call");
        }

        let body_bytes =
            serde_json::to_vec(&request).map_err(|e| format!("Serialization error: {e}"))?;

        let http_request = Request::builder()
            .method(hyper::Method::POST)
            .uri(&uri)
            .header("content-type", "application/json")
            .body(Full::new(Bytes::from(body_bytes)))
            .map_err(|e| format!("Failed to build HTTP request: {e}"))?;

        let client = Client::builder(TokioExecutor::new()).build_http::<Full<Bytes>>();

        let response =
            tokio::time::timeout(DEFAULT_SOCKET_IO_TIMEOUT, client.request(http_request))
                .await
                .map_err(|_| format!("Timeout posting to remote gate at {url}"))?
                .map_err(|e| format!("HTTP request to {url} failed: {e}"))?;

        let status = response.status();
        let body = response
            .into_body()
            .collect()
            .await
            .map_err(|e| format!("Failed to read response body from {url}: {e}"))?
            .to_bytes();

        if !status.is_success() {
            let snippet = String::from_utf8_lossy(&body[..body.len().min(200)]);
            return Err(format!("Remote gate returned HTTP {status} from {url}: {snippet}"));
        }

        serde_json::from_slice(&body)
            .map_err(|e| format!("Invalid JSON from remote gate at {url}: {e}"))
    }

    /// Handle `relay.forward` — the transport graduation entry point.
    ///
    /// cellMembrane's `call_via_relay` sends `{peer_id, capability, payload}` to
    /// the local songBird socket. This handler resolves the peer via the mesh,
    /// then forwards the raw JSON-RPC payload to the target gate's songBird
    /// instance using the existing remote dispatch infrastructure (TCP direct,
    /// TURN relay fallback).
    ///
    /// This closes the integration gap between `TransportEndpoint::MeshRelay`
    /// resolution in cellMembrane and songBird's cross-gate transport.
    pub async fn handle_relay_forward(&self, params: Value) -> Result<Value, String> {
        let peer_id = params
            .get("peer_id")
            .and_then(Value::as_str)
            .ok_or("relay.forward: missing 'peer_id' parameter")?;

        let capability = params
            .get("capability")
            .and_then(Value::as_str)
            .ok_or("relay.forward: missing 'capability' parameter")?;

        let payload_str = params
            .get("payload")
            .and_then(Value::as_str)
            .ok_or("relay.forward: missing 'payload' parameter (raw JSON-RPC string)")?;

        info!(
            peer = %peer_id,
            capability = %capability,
            payload_len = payload_str.len(),
            "relay.forward: routing envelope to remote gate"
        );

        // A payload that is itself a JSON-RPC request names the operation and its params.
        let payload: Value = serde_json::from_str(payload_str)
            .unwrap_or_else(|_| serde_json::json!({ "_raw_payload": payload_str }));
        let (operation, call_params) = match payload.get("method").and_then(Value::as_str) {
            Some(method) => {
                (method.to_string(), payload.get("params").cloned().unwrap_or(Value::Null))
            }
            None => (String::from("forward"), payload),
        };

        let call = CapabilityCallParams {
            capability: capability.to_string(),
            operation,
            params: call_params,
            routing: "any".to_string(),
            gate: Some(peer_id.to_string()),
        };

        // The envelope is addressed: it goes to `peer_id`, not to whichever peer has the
        // capability. An envelope addressed to this gate is served here.
        let delivery = if Self::is_this_gate(peer_id) {
            self.handle_capability_call(serde_json::json!({
                "capability": call.capability,
                "operation": call.operation,
                "params": call.params,
                "routing": "local",
            }))
            .await
        } else {
            self.forward_to_named_gate(peer_id, &call).await
        };

        match delivery {
            Ok(result) => {
                info!(peer = %peer_id, "relay.forward: delivery successful");
                Ok(result)
            }
            Err(e) => {
                warn!(peer = %peer_id, error = %e, "relay.forward: delivery failed");
                Err(format!("relay.forward to {peer_id}: {e}"))
            }
        }
    }
}
