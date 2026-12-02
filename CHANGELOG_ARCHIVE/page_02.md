# CHANGELOG ARCHIVE — page 2 of 7

## [v0.2.1-wave38] - 2026-05-22 - Cross-Gate TURN Relay Dispatch & NAT Field Test

### Added
- **TURN relay fallback for `capability.call` remote dispatch** — when direct TCP to mesh peers
  fails (CGNAT, double-NAT, symmetric NAT), `forward_to_remote_via_turn()` allocates a TURN
  session via sovereign relay (`SONGBIRD_TURN_*` env vars) and sends JSON-RPC bytes through it.
  Two-phase dispatch: TCP direct first, TURN relay second.
- **Capability-aware peer filtering** — `peer_has_capability()` probes remote peers via
  `capabilities.list` before dispatching `capability.call`. Checks both flat `capabilities`
  array and structured `provided_capabilities` entries. Skips peers that lack the target
  capability, eliminating blind fan-out across the mesh.
- **NAT field test harness** (`songbird-lineage-relay::nat_field_test`) — structured test
  framework for validating TURN relay paths under residential NAT scenarios (CGNAT, double-NAT,
  symmetric). `probe_turn_path()` tests individual scenarios; `run_field_test_matrix()` runs
  the full matrix. Live TURN tests gated behind `--ignored`. Unit tests validate graceful
  failure when TURN env is unconfigured.
- New dependency: `songbird-turn-client` added to `songbird-universal-ipc` for relay-backed
  cross-gate dispatch.

### Changed
- `forward_to_remote_gate()` now collects peer addresses during the TCP direct phase and
  attempts TURN relay for all of them if direct connections fail. Error messages include
  both TCP and TURN failure context.

---

## [v0.2.1-wave214] - 2026-05-20 - Deep Debt: Stub Evolution & Lint Narrowing

### Added
- **`DirectConnection::recv()`** — receive path for direct UDP connections.
- **`DirectConnection::from_socket()`** — infallible constructor for pre-established sockets.
- **`DirectConnection::address()`** — accessor for the peer's socket address.

### Changed
- **`DirectConnection` evolved from no-op stub to real UDP I/O** — `send()` now performs actual `UdpSocket::send()` via a connected socket. `connect()` replaces the old `new()` constructor and binds an ephemeral UDP socket.
- **`udp_hole_punch` now passes socket ownership** to `DirectConnection::from_socket()`, eliminating the "socket dropped here" comment.
- **Production HTTPS uses `CertificateGenerator`** — replaced `generate_test_certificate()` (test-utils) with the production `CertificateGenerator::generate_self_signed()` in `http_server.rs`.
- **Protocol upgrade endpoint is live** — `upgrade_connection()` now resolves the target protocol endpoint from `AvailableProtocols` state and returns the upgraded endpoint URL (was a stub returning `success: false`).
- **6 hardcoded `"0.0.0.0:0"` eliminated** — replaced with `songbird_types::constants::EPHEMERAL_BIND_ADDR` in `shadow_comparator.rs`, `songbird-igd`, `songbird-onion-relay` (punch + relay), `songbird-orchestrator` (binding + route_detect).
- **Crate-level `clippy::too_many_lines` removed** from `songbird-config`, `songbird-discovery`, `songbird-orchestrator` — replaced with 12 targeted function-level `#[allow(...)]` annotations with specific reasons.

## [v0.2.1-wave213] - 2026-05-20 - Full NAT Traversal Data Plane & Shadow Comparator

### Added
- **TURN allocation refresh lifecycle** — `TurnSession::spawn_keepalive()` spawns a background task that refreshes the allocation at 80% of its lifetime, preventing expiry during long-running sessions.
- **`TurnRelayedConnection`** — full data-plane `ConnectionSession::TurnRelayed` variant wrapping a `TurnSession` with stats tracking, send/recv, and automatic keepalive. Drops cleanly via `JoinHandle::abort()`.
- **`ConnectionType::TurnRelayed`** — new enum variant across `types.rs` and `universal_coordinator_adapter.rs`.
- **`CloudflaredTunnel`** — Tier 5 emergency tunnel orchestration. Spawns `cloudflared tunnel --url localhost:<port>`, parses the `*.trycloudflare.com` URL from stderr, provides `endpoint()` accessor, and kill-on-drop cleanup.
- **`shadow_comparator` module** — dual-path shadow run infrastructure. `compare_paths(peer_addr)` probes both TURN and cloudflared in parallel, records `PathMetrics` (setup time, relay address, success/error), and recommends the faster tier. Structured `ShadowComparisonReport` for downstream analysis.
- **Cross-gate `capability.call` integration tests** — 3 new tests: local UDS dispatch with mock provider (multi-connection), routing=local error path, and no-provider error handling.
- **`extract_trycloudflare_url` unit tests** — URL parser coverage for cloudflared log lines.
- **`recommend_tier` unit tests** — decision logic coverage for the shadow comparator.

### Changed
- `try_emergency_tunnel()` in `MultiTierCoordinator` now spawns a real `cloudflared` process (was previously a stub).
- `ConnectionSession::attempt_upgrade()` handles `TurnRelayed` variant (returns `false`, same as `Relayed`).
- `songbird-lineage-relay` now depends on `songbird-turn-client` and `chrono`.

## [v0.2.1-wave211] - 2026-05-19 - Cross-Gate Dispatch (CG-8 Resolution)

### Added
- **`capability.call` JSON-RPC method** — cross-gate capability dispatch handler. Receives `{ capability, operation, params, routing }`, resolves the provider locally (same gate) or remotely (via mesh peer's Songbird TCP endpoint), forwards the operation, and returns `{ provider, gate, result }`. This is the routing glue that enables biomeOS multi-gate compositions (CG-8).
- **`CapabilityCallParams` / `CapabilityCallResult`** types in `service_types.rs` — stable wire format for cross-gate dispatch.
- **Local provider forwarding** — connects to the local primal's UDS socket, sends the operation as JSON-RPC, and returns the result with timeout handling.
- **Remote gate forwarding** — discovers reachable mesh peers, connects to their Songbird TCP endpoint, sends `capability.call` with `routing: "local"` (prevents infinite forwarding loops), and returns the remote result.
- **`EndpointType::address()`** — extracts the IP address from Direct/Local endpoint types for TCP connection.
- **`MeshHandler::mesh()`** — public accessor for cross-gate dispatch to query mesh topology.
- **`capability.call` and `capability.resolve` in `rpc.methods`/`rpc.discover`** method lists.

### Changed
- **`CapabilitiesMethod` enum** — added `Call` variant for `capability.call` wire string.
- **Dispatch table** — routes `capability.call` to the new `handle_capability_call` handler.

### Architecture
```
biomeOS gate A → capability.call("crypto", "sign", {...})
    → Songbird A: resolve locally? Yes → UDS forward to bearDog.sock → return
    → Songbird A: resolve locally? No → mesh.peers → TCP to Songbird B
        → Songbird B: capability.call(routing="local") → local dispatch → return
```

### Reference
- primalSpring `PRIMAL_GAPS.md` line 558: "Cross-gate dispatch via songBird (CG-8)"
- `REMAINING_WORK.md` §Cross-Gate Dispatch (Phase 2)

---

## [v0.2.1-wave210] - 2026-05-19 - Shadow Run Readiness (S2 Sovereignty Parity Proofs)

### Added
- **`TurnRelayStats` periodic emission** — relay server now emits structured stats every 60s via `tracing::info!` (uptime, active allocations, packets/bytes relayed, auth failures). Consumable by journalctl, log aggregators, and membrane telemetry pipelines. `TurnRelayStats` now derives `serde::Serialize` with computed `uptime_seconds` field.
- **`TurnSessionConfig::from_env(peer_addr)`** — resolves `SONGBIRD_TURN_SERVER`, `SONGBIRD_TURN_USERNAME`, `SONGBIRD_TURN_KEY` env vars into a ready-to-connect session config. Provides the client-side discovery path for shadow runs.
- **`LineageRelayCoordinator::probe_turn_relay(peer_addr)`** — performs full TURN Allocate → CreatePermission handshake and returns `(relay_addr, setup_duration)`. Used for shadow metric collection (S2 connection setup time parity measurement).
- **`LineageRelayCoordinator::turn_relay_configured()`** — env-gated check for TURN relay availability.
- **`TurnSessionError::Config` variant** — for env var / address parsing errors in `from_env()`.

### Changed
- **Deployment README** — updated monitoring section with stats field descriptions; added `from_env()` and `probe_turn_relay()` references for shadow run consumers.

### Reference
- primalSpring Wave 24: Shadow Run Execution — Sovereignty Parity Proofs (S2: NAT traversal)
- `deployment/relay/README.md` updated with stats monitoring guidance

---

## [v0.2.1-wave209] - 2026-05-18 - Stale Socket Cleanup (primalSpring R10)

### Added
- **`cleanup_stale_sockets()`** — scans `$XDG_RUNTIME_DIR/biomeos/` and `/tmp/` for stale `.sock` files (no listener) and removes them on startup. Uses connect-probe to distinguish live vs dead sockets. Prevents downstream consumers from wasting ~100ms per failed connection attempt on dead socket files left behind by crashes.
- **Stale socket scan on server startup** — called before any socket binding, eliminating accumulated dead socket files.

### Fixed
- **`songbird-universal-ipc` unlink-before-bind** — `UnixIPC::listen()` now removes pre-existing socket file before `bind()`, preventing `EADDRINUSE` errors after crash restarts. All production socket bind sites now follow the unlink-before-bind pattern.

### Verified
- All production `UnixListener::bind` sites audited — 4/4 do unlink-before-bind (bin_interface, pure_rust_server, http_gateway, universal-ipc).
- Shutdown cleanup: `stop()` + `Drop` impl in `UnixSocketServer` remove socket files.
- Domain symlink cleanup: `remove_domain_socket_symlink_if_matches()` cleans up `network.sock` → `songbird.sock` links.

### Reference
- `infra/wateringHole/handoffs/STALE_SOCKET_CLEANUP_UPSTREAM_MAY18_2026.md`
- `CAPABILITY_BASED_DISCOVERY_STANDARD.md` v1.3.0 §5-6

---

## [v0.2.1-wave208] - 2026-05-18 - Deep Debt: Test Extraction, Dead Feature Removal, Dead Code Narrowing

### Removed
- **Dead `full-discovery` feature flag** from `songbird-universal` Cargo.toml — was never referenced in source code (`cfg(feature = "full-discovery")` had zero hits). Individual backend features (`mdns`, `dns-sd`, `k8s`, `docker`) remain and are properly gated.

### Refactored
- **`primal_discovery.rs`** (763→419 lines) — test module extracted to `primal_discovery_tests.rs` via `#[path]` include. 22 tests preserved, all passing.
- **`json_rpc_method/mod.rs`** (639→487 lines) — test module extracted to `json_rpc_method/tests.rs` via `#[path]` include. 12 tests preserved, all passing.
- **Blanket `#![allow(dead_code)]` removed** from orchestrator `app/mod.rs` — replaced with 9 targeted per-item `#[allow(dead_code, reason = "...")]` annotations with specific justifications.

### Fixed
- **`PortAllocator::is_allocated()`** — pre-existing test compile error in `service_registry_tests.rs` fixed by adding the missing method (gated with `#[cfg(test)]`).

### Verified
- 0 clippy warnings (workspace `-D warnings`, 31 crates)
- 556 songbird-types + 883 songbird-config + 887 songbird-universal + 1646 songbird-orchestrator lib tests pass
- `cargo fmt --check` clean
- Largest `.rs` file: 767 lines (well under 800L threshold)

---

## [v0.2.1-wave207] - 2026-05-17 - Stadial Readiness: BTSP Capabilities, deny.toml Hardening, Composition Docs

### Added
- **`btsp.capabilities` JSON-RPC method** — returns supported BTSP transport security features (cipher suites, KDF, handshake mode, wire formats). Wired through full dispatch chain (`BtspMethod` enum + `JsonRpcMethod::Btsp` variant).
- **`btsp.negotiate` in dispatch enum** — now parseable by `JsonRpcMethod::parse_ipc()` (still handled at transport layer; dispatch returns informational error directing callers to connection-level negotiation).
- **`network.btsp` capability token** — 15th capability in `SONGBIRD_CAPABILITY_STRINGS`, registered in `CAPABILITY_METHOD_MAP` with methods `btsp.negotiate` + `btsp.capabilities`.
- **`capabilities.list` envelope enrichment** — response now includes `"capabilities"` (flat token string array) and `"count"` (total callable method count) alongside existing `provided_capabilities` L3 envelope.
- **`aws-lc-sys` ban in `deny.toml`** — stadial gate requirement: no C/ASM crypto dependencies.
- **Stadial composition documentation** — method stability tiers (Stable/Operational/Introspection/Passthrough), degradation behavior table (what breaks when Songbird is down), downstream pairing map (cellMembrane, lithoSpore, springs, gardens).

### Changed
- **Method count**: 46 → 48 callable methods (`btsp.negotiate`, `btsp.capabilities` added).
- **Capability count**: 14 → 15 tokens (`network.btsp` added).
- **`normalize_json_rpc_method_name()`**: `"network.btsp"` now normalizes to `"btsp.capabilities"`.

### Verified
- 0 clippy warnings (workspace `-D warnings`)
- 506 tests pass in `songbird-universal-ipc` + `songbird-types`
- `cargo deny check` fully passing (advisories ok, bans ok, licenses ok, sources ok)
- `cargo fmt --check` clean

---

## [v0.2.1-wave206] - 2026-05-15 - Deep Debt Cleanup: Smart Refactors, Bug Fixes, Production Hardening

### Fixed
- **Bug: `handle_refresh` used `RefreshSuccess` as error message type** — now correctly uses `RefreshError` (0x0114).
- **Bug: `send_error()` discarded error code and reason** — now emits proper ERROR-CODE attribute (RFC 5389 §15.6) with class/number and reason phrase.

### Refactored
- **`turn_server.rs`: 898L → 679L** — Extracted `turn_attrs.rs` (281L) with shared TURN attribute parsing/construction helpers. Deduplicated XOR address encoding (was duplicated between `build_allocate_success` and `build_data_indication`, now uses single `encode_xor_peer_address`). Centralized RFC 5766 attribute type codes as named constants.
- **`bin_interface/server.rs`: 878L → 360L** — Extracted `ipc_session.rs` (317L) for per-connection protocol stack (BTSP auto-detect, JSON-RPC dispatch, encrypted framing). Extracted `server_tests.rs` (151L). Created shared `dispatch_gated()` function that unifies bearer token extraction + method gate + handler dispatch across plaintext and encrypted sessions (was duplicated in two places).

### Added
- **`MessageType::RefreshError` (0x0114)**, **`CreatePermissionError` (0x0118)**, **`ChannelBindError` (0x0119)** — RFC 5766 error response types for TURN operations.
- **`TurnAttrs::build_error_code()`** — RFC 5389 §15.6 compliant ERROR-CODE attribute builder.
- **`TurnAttrs::parse_peer_addr()`, `parse_lifetime()`, `parse_channel()`, `parse_data()`** — Centralized attribute extraction replacing 5 inline `Unknown(0x00XX, ...)` patterns.
- **10 new unit tests in `turn_attrs.rs`** — lifecycle roundtrip, error code formatting, wire value verification.

### Changed
- **`NoopVerifier` gated behind `#[cfg(test)]`** — no longer available in production builds; production must wire `BearDogVerifier`.
- **Legacy socket constants deprecated**: `LEGACY_SECURITY_SOCKET_FILENAME`, `LEGACY_COMPUTE_SOCKET_FILENAME`, `LEGACY_AI_SOCKET_FILENAME` all marked `#[deprecated]` with guidance to use capability-based `security.sock`, `compute.sock`, `ai.sock`. All 5 backward-compat call sites annotated with `allow(deprecated, reason = ...)`.

### Removed
- **Dead function `validate_security_provider_2fa`** — zero call sites, never wired.
- **Dead function `integrate_plugins`** — zero call sites in composition engine.
- **Dead function `check_system_health`** in registry — zero call sites (note: distinct from `server/mod.rs` health check which is live).
- **Dead function `calculate_metrics`** — empty no-op, zero call sites.
- **Dead function `is_allocated`** — zero call sites.

### Verified
- 0 clippy warnings (workspace `--exclude songbird-types -D warnings`)
- All existing tests pass across `songbird-stun`, `songbird-orchestrator`, `songbird-registry`
- `cargo fmt -- --check` clean

---

## [v0.2.1-wave205] - 2026-05-15 - UB-1 songbird-turn-client crate + primal.announce adoption

### Added
- **`songbird-turn-client` crate** (UB-1 HIGH): Reusable TURN relay client library for downstream consumers (lithoSpore). `TurnSession` wraps full lifecycle: Allocate → CreatePermission → ChannelBind → send/recv data. Supports both `ChannelData` framing (efficient) and `SendIndication`/`DataIndication` (fallback). 7 unit tests + 1 doctest.
- **`TurnSessionConfig`**: Builder-pattern configuration with sensible defaults (ChannelData enabled, 5s control timeout, 30s recv timeout).
- **`TurnClient::server_addr()`**: Public accessor for the TURN server address.
- **`encode_xor_peer_address()`**: Now public in `songbird-stun` for data-plane framing.
- **`StunAttribute::decode_address()`**: Now public in `songbird-stun` for external consumers.
- **`PrimalMethod::Announce`** (biomeOS v3.57): Atomic registration replacing separate `lifecycle.register` + `capability.register` + `method.register`. Wire name `"primal.announce"`.
- **`primal_announce()` handler**: Returns `{primal, version, domain, license, provided_capabilities, consumed_capabilities, signal_tiers, endpoints, methods, status}`.
- **Signal-tier membership**: Songbird declares `signal_tiers: ["tower"]` in announce payload.
- **`primal.info` and `primal.capabilities`**: Now routed on the orchestrator UDS (were previously only on TCP IPC).
- **3 new socket routing tests**: `primal.announce`, `primal.info`, `primal.capabilities` on canonical UDS.
- **`callable_methods_list()`**: Public function returning all callable methods as `Vec<Value>`.

### Changed
- `songbird-turn-client` registered as workspace member (#31 crate).
- `PrimalMethod` enum extended with `Announce` variant.
- `CALLABLE_METHODS` list includes `"primal.announce"`.
- Orchestrator UDS handler now dispatches `primal.*` methods directly (Info, Capabilities, Announce).

### Verified
- 0 clippy warnings (full workspace `--exclude songbird-types -D warnings`)
- 27 socket routing tests pass + 5 IPC handler tests + 7 turn-client tests
- `cargo fmt -- --check` clean

---

## [v0.2.1-wave204] - 2026-05-13 - GAP-16 Tower Atomic: mesh.* on canonical UDS

### Added
- **Mesh method dispatch on orchestrator UDS** (GAP-16): `mesh.init`, `mesh.status`, `mesh.find_path`, `mesh.announce`, `mesh.peers`, `mesh.topology`, `mesh.health_check`, `mesh.auto_discover` now routed through the canonical `songbird.sock` / `network.sock` socket. Previously these methods were only available on the TCP IPC transport — ludoSpring Tower atomic validation was blocked.
- **`IpcHandlers::mesh_dispatch()`**: Single-entrypoint adapter mapping `MeshMethod` variants to `MeshHandler` with `Result<Value, String>` → `Result<Value, JsonRpcError>` conversion.
- **15 new unit tests**: 11 socket-level routing tests covering full Tower atomic validation path (mesh init/status/peers/topology/health_check/auto_discover, capability.resolve, discover_capabilities, ipc.register, invalid jsonrpc version), 4 mesh handler dispatch unit tests.

### Changed
- `IpcHandlers` struct now holds `mesh_handler: Arc<MeshHandler>` — initialized as uninitialized handler, becomes active after `mesh.init` call.
- `handle_jsonrpc_request` match expanded with `Ok(JsonRpcMethod::Mesh(m))` arm before catch-all.

### Verified
- 0 clippy warnings (full workspace `--exclude songbird-types -D warnings`)
- 29 socket routing tests pass (24 in `server::tests` + 5 in `ipc_handlers_tests`)
- `cargo fmt -- --check` clean

---

## [v0.2.1-wave201] - 2026-05-12 - Pass 12/14 sentinel resolution: VPS relay + capability.resolve parity

### Added
- **`songbird relay` CLI subcommand**: First-class VPS relay startup via `songbird relay --bind 0.0.0.0 --port 3478`. Resolves Pass 12 "no startup path" gap.
- **Send Indication handling** (RFC 5766 §10): `TurnRelayServer` now processes client→peer data relay via XOR-PEER-ADDRESS + DATA attributes.
- **ChannelData handling** (RFC 5766 §11.6): Framed `[channel][length][data]` packets from clients forwarded to bound peers.
- **Data Indication generation**: Peer→client traffic now wrapped in proper Data Indication STUN messages (or ChannelData frames when channel bindings exist).
- **`SendIndication` / `DataIndication` message types** added to `MessageType` enum.
- **`RelayArgs`** (`songbird-stun::RelayArgs`): Clap-derived struct for relay CLI configuration.

### Changed
- **`CapabilityResolveResponse` harmonized**: Orchestrator path now emits `socket`, `native_endpoint`, `virtual_endpoint` fields matching universal-ipc `CapabilityResolveResult`. Wire-format parity across both transport paths. Resolves Pass 14 `capability.resolve` gap.
- **`relay_forward_loop` evolved**: Now wraps peer→client data in ChannelData (if binding exists) or Data Indication (RFC-compliant framing) instead of raw bytes.

### Verified
- 0 clippy warnings (`--workspace -D warnings`)
- 111 songbird-stun tests pass (including bidirectional relay tests)
- 27 root songbird lib tests pass (including new `relay` subcommand parsing)
- 4 capability_resolve tests pass (including new wire-format assertions)
- `cargo fmt -- --check` clean

---

## [v0.2.1-wave200] - 2026-05-12 - Deep debt cleanup & documentation reconciliation

### Changed
- **`method_gate.rs` (944L) → directory module**: Split monolith into `caller.rs`, `classification.rs`, `gate.rs`, `token.rs`, `tests.rs`, `mod.rs` under `method_gate/`. 45 unit tests preserved.
- **`BearDogVerifier` evolution**: Stub ("Unavailable JH-11") → live IPC via `SecurityRpcClient::verify_ionic()`. Graceful fallback on IPC failure.
- **Hardcoding elimination**: 7× `"0.0.0.0:0"` → `songbird_types::constants::EPHEMERAL_BIND_ADDR` across 5 crates.
- **Dependency audit**: `hickory-resolver` 0.24→0.26 attempted, reverted (API breaking); `RUSTSEC-2026-0119` tracked in `deny.toml` ignore.

### Removed
- **`examples/future/`** (5 files): Stale examples referencing deleted types (`CapabilityPortDiscovery`, `PrimalSelfKnowledge`). Non-compilable debris.

### Fixed
- **README.md**: Corrected CI/cargo-deny enforcement claim (locally enforced, not in CI); updated largest-file metric (2 deferred >800L).
- **CONTEXT.md**: Same metric/date fixes. Date bumped to May 12.
- **REMAINING_WORK.md**: Wave 200 current; files >800L corrected; cargo-deny claim fixed.
- **STUN spec**: Status updated from "Ready for Implementation" to "Implemented (Waves 196-199)".
- **specs/00_SPECIFICATIONS_INDEX.md**: Date bumped to May 12; STUN entry updated.
- **docs/ENVIRONMENT_VARIABLES.md**: Date bumped to May 12.
- **wateringHole README.md**: Handoff count (5→6→7), removed false "currently empty" claim, fixed broken PROJECTNUCLEUS links (archived to fossilRecord).

### Verified
- 0 clippy warnings (`--workspace -D warnings`)
- `cargo fmt -- --check` clean
- `cargo deny check` fully passing

---

## [v0.2.1-wave199] - 2026-05-12 - Pass 12 VPS relay server + Pass 14 capability.resolve enrichment

### Added
- **`TurnRelayServer`** (`songbird-stun::turn_server`): RFC 5766 sovereign VPS relay for NAT traversal (Pass 12 Sentinel Escalation). Handles Allocate, Refresh, CreatePermission, ChannelBind. `CredentialStore` trait for BearDog beacon-tier authentication (`StaticCredentialStore` for testing). Per-allocation ephemeral relay sockets with permission-gated data forwarding. Periodic cleanup of expired allocations. STUN Binding Request compatibility (responds with XOR-MAPPED-ADDRESS). `TurnRelayStats` for observability.
- **`primal_name` field in `CapabilityResolveResponse`** (Pass 14 Convergence): `capability.resolve` on the orchestrator path now returns the owning primal's name, achieving parity with the universal-ipc path's `primal_id`.

### Verified
- 0 clippy warnings (`--workspace -D warnings`)
- All 112 songbird-stun tests pass (including 4 new TURN server integration tests: allocate+refresh, binding, auth rejection, stats)
- All 1625 songbird-orchestrator lib tests pass
- `cargo fmt -- --check` clean

---

## [v0.2.1-wave192] - 2026-05-06 - Frame size guard, stale Future import removal

### Changed
- **Sovereign onion frame guard**: Added `MAX_ONION_FRAME` (16 MiB) size validation in `sovereign-onion/service.rs` before allocating wire-frame buffers from untrusted `u32` lengths. Prevents memory-bomb attacks via oversized frame headers.
- **Removed stale `use std::future::Future` import** from `songbird-network-federation/src/btsp/provider.rs` — trait already uses inline `std::future::Future` path in RPITIT signatures.

### Verified
- 0 clippy warnings (`-D warnings`)
- All 69 sovereign-onion tests pass
- All 132 network-federation tests pass
- All 44 tower_atomic tests pass

---

## [v0.2.1-wave191] - 2026-05-06 - ipc.register identity verification, whitespace-tolerant protocol detection

### Added
- **`ipc.register` identity verification**: Registration now probes the registering primal's endpoint via `identity.get` (async, NDJSON). Hard-rejects identity mismatch (spoofed primal names). Gracefully degrades to trust-on-first-use when endpoint is unreachable (handles primals still starting up). Resolves primalSpring Phase 55 audit item.
- **Whitespace-tolerant protocol detection**: UDS multiplexer now skips leading ASCII whitespace before classifying the first meaningful byte as JSON-RPC (`{`) or binary BTSP. Matches sweetGrass-style robustness.
- **BufReader post-negotiate safety documentation**: Explicit comments in `connection.rs` and `bin_interface/server.rs` documenting why Songbird is NOT affected by the barraCuda/coralReef BufReader bug class (we pass the BufReader itself to the encrypted frame handler, never calling `into_inner()`).

### Verified
- 0 clippy warnings (`-D warnings`)
- All 506 universal-ipc lib tests pass
- All 57 orchestrator connection tests pass (including BTSP negotiate → encrypted session)

---

## [v0.2.1-wave190] - 2026-05-05 - Hardcoded literal cleanup, redundant clone, robust endpoint parsing

### Changed
- **IP literals centralized**: `endpoint.rs` `TcpLocal` display/socket_path use `LOCALHOST` constant instead of repeated `"127.0.0.1"` literal. `udp_hole_punch.rs` uses `EPHEMERAL_BIND_ADDR` constant.
- **Redundant clone eliminated**: `circuit_breaker.rs` `stats()` computed `current_failures` from `&state` reference then moved `state` into struct — removing an unnecessary `.clone()`.
- **Robust endpoint parsing**: Replaced fragile `split(':').nth(1).unwrap_or(0)` in `tarpc_server.rs` and `websocket_api.rs` with `parse_endpoint()` helper that handles IPv6 `[::1]:port`, scheme-prefixed `tcp://host:port`, and port-less hostnames.
- **Test Duration literals centralized**: `concurrent_helpers.rs` timeout defaults extracted to named constants (`DEFAULT_READINESS_TIMEOUT`, `DEFAULT_COMPLETION_TIMEOUT`, `DEFAULT_BARRIER_TIMEOUT`).
- **Integration test fix**: `load_balancer_comprehensive_tests.rs` updated to work with `anyhow::Result` (was comparing `anyhow::Error == &str`).

### Verified
- 0 clippy warnings (`-D warnings`)
- All 506 lib tests pass, all 13 load_balancer integration tests pass

---

## [v0.2.1-wave189] - 2026-05-05 - ipc.resolve `socket` field for primalSpring tier-1 discovery

### Added
- **`socket` field** in `ipc.resolve`, `ipc.discover`, and `capability.resolve` responses — bare filesystem path (e.g. `/run/user/1000/biomeos/network.sock`) without transport scheme prefix. Enables primalSpring's `CompositionContext::discover()` tier-1 Songbird routing to connect directly via `PathBuf::from(socket)`.
- **`NativeEndpoint::socket_path()`** — extracts connect-ready path from any endpoint variant (Unix → bare path, Abstract → `@name`, TCP → `addr:port`).

### Context
primalSpring v0.9.21 `CompositionContext::discover()` checks `result.get("socket").or_else(|| result.get("native_endpoint"))` — the `native_endpoint` field returns `unix:///path` (with scheme prefix), which is not a valid filesystem path for `PathBuf::from()`. The new `socket` field provides the bare path, giving highest-fidelity routing as tier-1 in primalSpring's discovery escalation hierarchy.

### Verified
- 0 clippy warnings (`-D warnings`)
- All 506 universal-ipc lib tests pass
- Full workspace tests pass (883 songbird-config, 506 universal-ipc, etc.)

---

## [v0.2.1-wave188] - 2026-05-04 - Timeout centralization (wave 2), JSONRPC_VERSION consolidation, Box<dyn Error> elimination

### Changed
- **15 new timeout constants** in `songbird-types/defaults/timeouts.rs`: `DEFAULT_TLS_HANDSHAKE_TIMEOUT`, `DEFAULT_TLS_RECORD_READ_TIMEOUT`, `DEFAULT_POST_HANDSHAKE_READ_WINDOW`, `DEFAULT_IPC_JSON_READ_TIMEOUT`, `DEFAULT_POOL_MAX_IDLE_TIME`, `DEFAULT_POOL_ACQUIRE_TIMEOUT`, `DEFAULT_SECURITY_RPC_TIMEOUT`, `DEFAULT_NEURAL_API_TIMEOUT`, `DEFAULT_MDNS_TIMEOUT`, `DEFAULT_DNSSD_TIMEOUT`, `DEFAULT_HOLE_PUNCH_ATTEMPT_TIMEOUT`, `DEFAULT_HOLE_PUNCH_ATTEMPT_DELAY`, `DEFAULT_RELAY_WAIT_CYCLE`, `DEFAULT_CONTAINER_API_TIMEOUT`.
- **10+ scattered Duration literals replaced** across: `handshake_flow.rs`, `post_handshake.rs`, `client_impl.rs`, `security_provider/rpc.rs`, `security_rpc_client/rpc.rs`, `mdns.rs`, `dnssd.rs`, `coordinator.rs`, `docker.rs`, `security_provider.rs`.
- **JSONRPC_VERSION constant** consolidated in `unix_listener.rs` (14 sites), `security_rpc_client/rpc.rs` (2 sites), `crypto-provider/rpc.rs` (4 sites) — eliminating 20 `"2.0".to_string()` allocations.
- **`Box<dyn Error>` eliminated** in `songbird-test-utils`: `concurrent_helpers.rs` type alias evolved to `anyhow::Result`, 4 mock providers (`security_provider.rs`, `compute_provider.rs`, `ai_provider.rs`, `storage_provider.rs`), `capability_mocks.rs`, and `chaos_activation_test.rs` all evolved from `Box<dyn Error>` to `anyhow::Result`.
- **Primal-name evolution**: "BearDog" comment in `security_rpc_client/rpc.rs` evolved to "security provider".
- **`cargo update`**: `serde_with` 3.18→3.19, `tokio` 1.52.1→1.52.2.

### Verified
- 0 `Box<dyn Error>` anywhere in the workspace (production or test)
- 0 clippy warnings (`-D warnings`)
- All 506 lib tests pass
- All songbird-test-utils tests pass (16 passed, 12 ignored doctests)

---

## [v0.2.1-wave187] - 2026-05-03 - Smart refactor, primal-name evolution, timeout centralization

### Changed
- **Smart refactor `connection.rs`**: 1043L → 694L by extracting test module to `connection_tests.rs` via `#[path]` attribute. Zero files >800L in workspace.
- **Primal-name evolution**: 15 "BearDog" references in BTSP error messages and doc comments evolved to "security provider" — Songbird only has self-knowledge, discovers providers at runtime.
- **Duration centralization**: 4 new constants (`DEFAULT_BTSP_HANDSHAKE_TIMEOUT`, `DEFAULT_FEDERATION_HEARTBEAT_INTERVAL`, `DEFAULT_FEDERATION_RENDEZVOUS_INTERVAL`, `DEFAULT_SECURITY_ADAPTER_TIMEOUT`), replacing 4 scattered literals in `btsp.rs`, `federation.rs`, `security.rs`.

### Verified
- Mock isolation confirmed: both `songbird-network-federation` and `songbird-lineage-relay` security modules gate `Mock` variants behind `#[cfg(any(test, feature = "test-mocks"))]`
- 0 unsafe code across all 30 crates
- 0 `Box<dyn Error>` in production code
- 0 bare `#[allow]` without `reason`
- 0 clippy warnings

---

## [v0.2.1-wave186] - 2026-05-03 - BTSP Phase 3 live connection verification

### Added
- **4 new tests** in `connection.rs` verifying post-negotiate encrypted frame loop on live async duplex streams:
  - `encrypted_session_loop_on_live_duplex`: full multi-request encrypted exchange
  - `encrypted_session_notifications_produce_no_response`: notification semantics in encrypted mode
  - `ndjson_negotiate_dispatch_null_cipher_fallback`: null cipher path when security provider unavailable
  - `ndjson_negotiate_to_encrypted_session_live`: full E2E negotiate → encrypted transition with mock security provider

### Verified
- **GAP-06** (`discovery.register` naming): confirmed closed — zero occurrences of `"discovery.register"` as JSON-RPC method in Songbird production code (Squirrel resolved Apr 29)
- 32 total BTSP Phase 3 tests (28 existing + 4 new)
- 0 clippy warnings across all 30 crates

---

## [v0.2.1-wave185] - 2026-05-02 - Deep debt: timeout centralization, JSON-RPC constructors, hardcoded elimination

### Added
- **11 new timeout constants** in `songbird-types/defaults/timeouts.rs`: `DEFAULT_STARTUP_TIMEOUT`, `DEFAULT_SOCKET_IO_TIMEOUT`, `DEFAULT_CONNECTIVITY_CHECK_TIMEOUT`, `DEFAULT_CIRCUIT_BREAKER_TIMEOUT`, `DEFAULT_RATE_LIMIT_WINDOW`, `DEFAULT_CLEANUP_INTERVAL`, `DEFAULT_RETRY_INITIAL_BACKOFF`, `DEFAULT_RETRY_MAX_BACKOFF`, `DEFAULT_ACCEPT_POLL_INTERVAL`.
- **`JsonRpcResponse::success`/`::error` constructors** and `JSONRPC_VERSION` constant in `pure_rust_server/protocol.rs` — eliminates 9 scattered `"2.0".to_string()` construction patterns.

### Changed
- **15+ production `Duration` literals replaced** with named constants: `connection.rs` (accept poll, idle timeout), `discovery_bridge.rs` (connectivity check), `core/mod.rs` (wait_ready, TTL cleanup), `task_lifecycle/manager/mod.rs` (cleanup interval), `universal_adapter.rs` (timeout, cache TTL), `http_gateway/mod.rs` (rate limiter window), `socket_auto_discovery.rs` + `unix_transport.rs` (socket I/O), `consent_management/enforcement.rs` + `trust/lineage_auth.rs` (cache TTL), `error_recovery/retry.rs` + `error_recovery/circuit_breaker.rs` (retry/circuit defaults), `resilience/circuit_breaker.rs` (timeout), `integration/mod.rs` (startup/shutdown).
- **`doctor.rs`**: "ToadStool (Storage)" evolved to "Compute provider (GPU/shader)" — capability-based, no primal codenames.
- **4 bare `#[allow(dead_code)]`** in `examples/future/` given `reason` strings.
- **Unused `std::time::Duration` imports** cleaned from `socket_auto_discovery.rs` and `unix_transport.rs`.

---

## [v0.2.1-wave184] - 2026-05-02 - BTSP Phase 3 dispatch fix: binary-framed path wired

### Fixed
- **`handle_btsp_frames`**: `btsp.negotiate` now intercepted in the binary-framed BTSP session loop, not just the NDJSON path. Clients connecting via length-prefixed binary BTSP framing previously received "method not found" for `btsp.negotiate`. On successful cipher negotiation, the binary-framed session transitions to encrypted framing via `tokio::io::split`. This completes Phase 3 coverage across all 3 transport paths (NDJSON session, binary-framed BTSP, bin_interface).
- **`handle_btsp_on_stream`**: signature evolved from `&mut S` to owned `S` (with `Send + 'static` bounds) to enable `tokio::io::split` for encrypted session transition.

---

## [v0.2.1-wave183] - 2026-05-02 - Deep debt: lint evolution, timeout centralization, hardcoded elimination

### Added
- **8 timeout constants** in `songbird-types/defaults/timeouts.rs`: `DEFAULT_HEALTH_CHECK_INTERVAL`, `DEFAULT_COMPUTE_TIMEOUT`, `DEFAULT_CACHE_TTL`, `DEFAULT_AUTH_VALIDATION_TIMEOUT`, `DEFAULT_PEEK_TIMEOUT`, `DEFAULT_DISCOVERY_POLL_INTERVAL`, `DEFAULT_SHUTDOWN_TIMEOUT`.
- **`PRODUCTION_BIND_ADDRESS_IPV6`** constant (`[::]`) in `songbird-types/constants.rs`.

### Changed
- **8 crate `lib.rs` lint blocks** evolved: `#![cfg_attr(test, allow(...))]` blocks in `songbird-network-federation`, `songbird-config`, `songbird-cli`, `songbird-registry`, `songbird-universal`, `songbird-nfc`, `songbird-observability`, `songbird-canonical` now include `reason = "test code: relaxed lints for assertions, mock construction, and test ergonomics"`.
- **10 hardcoded `Duration::from_secs(N)` replaced** with canonical constants: `server/mod.rs` health check, `connection.rs` peek timeout, `compute_handlers.rs` compute timeout, `auth.rs` SSO + 2FA + service validation timeouts, `health.rs` heartbeat, `discovery_bridge.rs` poll interval, `enhanced_router.rs` + `execution.rs` compute timeouts.
- **`protocol_api.rs`**: `"8080"` fallback → `orchestrator_port()`, `"http://[::]"` → `PRODUCTION_BIND_ADDRESS_IPV6` constant.
- **`legacy_beardog_socket_path_in_biomeos_runtime`**: formally `#[deprecated]` with migration guidance.
- **Unused imports** cleaned: `Duration` in `enhanced_router.rs` and `execution.rs`.
- **`cargo update`**: refreshed all compatible dep versions (rustls, tokio, libc, etc.).

---

## [v0.2.1-wave182] - 2026-05-02 - BTSP Phase 3 spec alignment (primalSpring audit)

### Added
- **`bond_type` parameter** in `NegotiateParams`: accepts `BondingPolicy` type from `BTSP_PROTOCOL_STANDARD.md`; cipher floor enforcement per bond type (Covalent allows all, Ionic/Weak/ZeroTrust require `chacha20-poly1305`).
- **`preferred_cipher` parameter** in `NegotiateParams`: backward compat with BTSP Protocol Standard format (single cipher string vs `ciphers` array).
- **`select_cipher()` function**: BondingPolicy-aware cipher selection with underscore variant normalization (`chacha20_poly1305` ↔ `chacha20-poly1305`).
- **`effective_ciphers()` method** on `NegotiateParams`: merges `ciphers` array with `preferred_cipher` fallback.
- **10 new tests**: `negotiate_params_deserialize_preferred_cipher_format`, `negotiate_params_ciphers_takes_precedence_over_preferred`, `negotiate_params_empty_ciphers_and_no_preferred`, `select_cipher_chacha_covalent`, `select_cipher_chacha_ionic_allowed`, `select_cipher_null_only_ionic_rejected`, `select_cipher_no_bond_type_defaults_to_chacha_if_offered`, `select_cipher_underscore_variant_accepted`, `select_cipher_empty_offers_returns_null` — total 28 btsp_phase3 tests.

### Changed
- **Server nonce size**: 32 bytes → 12 bytes to align with primalSpring audit spec and ecosystem convention.
- **PRIMAL_REGISTRY.md**: Songbird entry updated from "BTSP Phase 2 complete" to "BTSP Phase 3 complete" with current test count.
- **Module doc** in `btsp_phase3.rs`: updated protocol description to document `bond_type`, `preferred_cipher`, 12-byte nonce, and `BondingPolicy` cipher floor rules.

---

## [v0.2.1-wave181] - 2026-05-02 - Port canonicalization, hardcoded elimination & deep debt

### Added
- **8 new port constants** in `songbird-types/defaults/ports.rs`: `DEFAULT_DISCOVERY_SERVICE_PORT` (8081), `DEFAULT_OBSERVABILITY_PORT` (9090), `DEFAULT_DASHBOARD_UI_PORT` (3000), `DEFAULT_FEDERATION_COORDINATION_PORT` (8082), `DEFAULT_TARPC_RPC_PORT` (8091), `DEFAULT_GAMING_BASE_PORT` (6112), `EPHEMERAL_BIND_ADDR` ("127.0.0.1:0").
- **`songbird-types`** dep added to `songbird-compute-bridge` for constant access.

### Fixed
- **`discovery_port()` bug**: was falling back to `DEFAULT_METRICS_PORT` (wrong constant); now correctly uses `DEFAULT_DISCOVERY_SERVICE_PORT`.
- **Tarpc port harmonization**: three conflicting defaults (8001, 8081, 8091) across `TarpcConfig`, `protocols_simple()`, `protocol_api.rs` — all now use canonical `tarpc_port()` → `DEFAULT_TARPC_RPC_PORT` (8091).
- **`manual_string_new` clippy lint** (Rust 1.94): fixed `"".to_string()` → `String::new()` in `songbird-compute-bridge` tests.

### Changed
- **6 `SafeEnv::get_port()` calls** replaced with canonical port functions: `tarpc_server/mod.rs`, `tarpc_server/dispatch.rs` (2×), `security.rs` adapter, `unified/core.rs` metrics, `network_extras.rs` discovery.
- **5 hardcoded IPs evolved**: `memory_optimized.rs` (`"localhost"`, `"127.0.0.1"` → `crate::constants::is_loopback_host()` + `LOCALHOST`), `capability_port_config.rs` (`"127.0.0.1:0"` → `EPHEMERAL_BIND_ADDR`), `compute-bridge/types.rs` (`"0.0.0.0"` → `PRODUCTION_BIND_ADDRESS`, `"9000"` → `DEFAULT_COMPUTE_PORT`), CLI `tower.rs` (`"8080"` → `DEFAULT_ORCHESTRATOR_PORT`, `"0.0.0.0"` → `PRODUCTION_BIND_ADDRESS`).
- **Duplicate mDNS constant removed**: `"224.0.0.251:5353"` in `cli/commands/quick/discovery.rs` replaced with function deriving from `MDNS_MULTICAST_GROUP` + `MDNS_PORT`.
- **`#[serde(alias = "BearDog")]`** in `tokens.rs` evolved: added `alias = "security_provider"` as capability-based canonical name; `"BearDog"` retained for backward compat.
- **Discovery HTTP port** in CLI: `discovery_http_port()` now delegates to `songbird_config::defaults::ports::discovery_port()` instead of `default_orchestrator_port()`.
- **Port function magic numbers** in `songbird-config/defaults/ports.rs`: `dashboard_port()`, `metrics_port()`, `federation_port()`, `gaming_port()`, `tarpc_port()`, `discovery_port()` all wired to canonical constants.

---

## [v0.2.1-wave180] - 2026-05-02 - BTSP Phase 3: `btsp.negotiate` server-side encrypted framing

### Added
- **BTSP Phase 3 server handler** (`btsp.negotiate` JSON-RPC method): after Phase 1 handshake, clients can upgrade to ChaCha20-Poly1305 encrypted framing. Handles `session_id`, `ciphers`, `client_nonce` params; generates `server_nonce`; derives directional session keys via HKDF-SHA256 (`btsp-session-v1-c2s`/`btsp-session-v1-s2c`); switches to encrypted frame loop `[4B len][12B nonce][ciphertext + Poly1305 tag]`. Graceful NULL cipher fallback when BearDog unavailable or cipher unsupported.
- **`btsp_phase3` module** (`songbird-orchestrator/src/ipc/btsp_phase3.rs`): `SessionKeys` (derive/encrypt/decrypt), `NegotiateParams`/`NegotiateResult` types, `handle_negotiate()` handler, `read_encrypted_frame()`/`write_encrypted_frame()` I/O helpers.
- **`SecurityRpcClient::btsp_export_keys()`** in `songbird-http-client`: retrieves handshake key from BearDog via `btsp.server.export_keys` for local HKDF derivation.
- **Encrypted session loops**: wired in both `pure_rust_server/server/connection.rs` (`handle_encrypted_session`) and `bin_interface/server.rs` (`handle_encrypted_json_rpc`).
- **19 new tests**: SessionKeys derivation (directional, deterministic, different-nonces), encrypt/decrypt round-trip (bidirectional, empty plaintext, tamper rejection, cross-key rejection, unique nonces), negotiate params/result serde, encrypted frame I/O round-trip, frame size limits, full encrypted session round-trip.

### Changed
- **Dependencies**: added `chacha20poly1305 = "0.10"` and `hkdf = "0.12"` to `songbird-orchestrator` (already had `sha2`, `getrandom`, `base64`).
- **`handle_ndjson_session`** (`connection.rs`): now intercepts `btsp.negotiate` inline, processes Phase 3 negotiation, sends NDJSON response, then switches to encrypted frame loop if cipher negotiated.
- **`handle_json_rpc_lines`** (`bin_interface/server.rs`): same negotiate-then-switch logic for the bin_interface TCP/UDS path.

---

## [v0.2.1-wave179] - 2026-04-30 - Deep Debt + Coverage Expansion: +92 tests across 8 crates

### Added
- **Coverage expansion**: 92 new tests across 15+ files in 8 crates targeting 0%-35% coverage modules:
  - `songbird-orchestrator`: `server/mod.rs` (ServerManager, HealthCheckService, ServiceMonitor, env-driven health checks), `server/tarpc_server.rs` (ServiceInfo/DiscoveryQuery/FederationStatus serde, ServiceError display, endpoint parsing, TarpcServer creation)
  - `songbird-cli`: `commands/quick/resources.rs` (network speed env detection, platform/arch), `commands/status.rs` (JSON serialization edges, status label branches), `commands/tower.rs` (bind env override), `commands/quick/discovery.rs` (parse edges, port env override, compatibility score)
  - `songbird-config`: `capability_based_runtime_discovery/mdns.rs` (fixture-backed service parsing, priority selection, IPv4/IPv6 preference), `capability_based_runtime_discovery/dnssd.rs` (TXT record parsing, protocol detection, feature filtering), `agnostic_primal_config.rs` (env-driven config assembly with ScopedEnv), `capability_endpoints/remote_probes.rs` (Consul/Kubernetes JSON parsing)
  - `songbird-network-federation`: `security/birdsong.rs` (encryption, timestamps, broadcast keys), `security/relay.rs` (access levels, session lifecycle, expiry)
  - `songbird-compute-bridge`: `service/mod.rs` (normalization edges, tower ID resolution)
  - `songbird-http-client`: `connection/https.rs` (chunked body, content-length, strategy ordering)
  - `songbird-discovery`: `anonymous/broadcaster_tests.rs` (session IDs, intervals, message assembly, identity tags)
  - `songbird-process-env`: `ScopedEnv` RAII guard for test env isolation (overlay restore on drop)

### Changed
- **`songbird-process-env`**: Added `ScopedEnv` struct — RAII guard that sets an overlay env entry and restores previous state on drop (replaces `set_var`/`reset_overlay` pattern in tests for safe concurrent test isolation)
- **`songbird-orchestrator/server/tarpc_server.rs`**: Extracted `registration_to_service_info()` as pub helper (previously inline in `discover_services` closure)
- **`songbird-config/capability_endpoints/remote_probes.rs`**: Extracted `parse_consul_catalog_service()` and `parse_kubernetes_service_cluster_endpoint()` as pub helpers for testability

---

## [v0.2.1-wave178] - 2026-04-28 - Deep Debt: Result<_, String> → anyhow::Result, hardcoded evolution

### Changed
- **`Result<_, String>` → `anyhow::Result`**: Evolved 20+ non-handler functions across 6 crates from `Result<T, String>` to `anyhow::Result<T>` using `anyhow::ensure!`, `anyhow::Context`, and `anyhow::anyhow!`:
  - `songbird-types`: `SongbirdResult::get_data()`, `into_result()`, `UnifiedSongbirdConfig::validate()`, `CanonicalSongbirdConfig::validate()`, `from_env()`, `CanonicalConfigBuilder::build()`, `ConfigMigrationUtils::migrate_from_json()`
  - `songbird-config`: `CapabilityPortRegistry` (all 7 public methods: `register`, `get_port`, `get_config`, `register_ephemeral`, `has_capability`, `list_capabilities`, `clear`), `RegistryBuilder::build()`, `CanonicalPortConfig::to_capability_registry()`
  - `songbird-http-client`: `PoolConfig::validate()`, `TlsAlert::parse()`
  - `songbird-universal`: `LoadBalancer::get_next_endpoint()`
  - `songbird-discovery`: `DiscoveryMessage::validate()`
- **Infallible functions simplified**: `get_unified_config()` now returns `UnifiedCoreConfig` directly (was `Result<_, String>` but never errored); `CircuitBreakerManagerBuilder::build()` now returns `CircuitBreakerManager` directly
- **`OptimizedHost::from_str`** simplified from `Result<Self, String>` to `Self` (was infallible)
- **Hardcoded `NodeId::from("default-node")`** in `LineageRelayConfig` → reads `SONGBIRD_NODE_ID` / `NODE_ID` env vars with `"songbird-default"` fallback
- **Config loading deduplicated**: removed redundant `if/else` branches in orchestrator server startup where both arms called `from_env()`; callers updated to propagate `anyhow::Error` cleanly (no more `.map_err(|e| anyhow::anyhow!(...))` wrappers)

---

## [v0.2.1-wave177] - 2026-04-28 - Signed IPC registrations (primalSpring Phase 55 audit)

### Added
- **Cryptographic registration signing**: `ipc.register` payloads are now signed via `BearDog` Ed25519 delegation (`crypto.sign.ed25519`) when `FAMILY_ID` is set. A deterministic canonical JSON payload is constructed from `primal_id`, sorted capabilities, endpoint, and timestamp, then base64-encoded and signed. Signatures and signed payloads are stored in the `ServiceRegistry` and surfaced on `ipc.resolve`, `ipc.discover`, and `capability.resolve` responses for consumer verification.
- **Graceful standalone degradation**: when `FAMILY_ID` is absent (standalone mode), registrations proceed unsigned — `signature` and `signed_payload` fields are `None` and omitted from JSON via `skip_serializing_if`.
- **`songbird-crypto-provider` dependency**: added to `songbird-universal-ipc` for direct BearDog crypto delegation.
- **New tests**: 9 new tests covering canonical payload determinism, signature round-trip through registry, standalone mode, and wire-type serialization (7,692 lib tests total).

---

## [v0.2.1-wave176] - 2026-04-27 - Deep Debt: large file refactor, hardcoding, error types, deprecation

### Changed
- **Smart refactor `information_layers.rs`** (1121L → directory module): split into `types.rs` (136L), `builders.rs` (214L), `tests.rs` (767L) — zero files >800L remain
- **Hardcoded fallback elimination**: `RuntimeEndpointResolver` default fallbacks now compose from `songbird_types::constants::{LOCALHOST_HOSTNAME}` and `songbird_types::defaults::ports::{DEFAULT_HTTP_PORT, DEFAULT_METRICS_PORT}` instead of bare `"http://localhost:8080"` / `"http://localhost:8081"`
- **`DEFAULT_BIND_ADDRESS` deprecated**: marked with `#[deprecated]` pointing to `get_bind_address()` for runtime-aware binding; re-export sites annotated with `#[allow(deprecated)]`
- **`Result<_, String>` → `anyhow::Result`**: `validate_btsp_insecure_guard()` and `start_service()` now return `anyhow::Result` with `anyhow::ensure!` / `anyhow::Context`; callers simplified (removed `.map_err(|msg| anyhow::anyhow!("{msg}"))`)
- **Socket path centralization**: added `security_provider_legacy_flat_path()` to `songbird_types::defaults::paths`; `songbird-crypto-provider` discovery now uses it instead of inline `std::env::temp_dir().join("security-provider.sock")`

---

## [v0.2.1-wave175] - 2026-04-27 - PG-51 verified; environment variables documentation

### Added
- **`docs/ENVIRONMENT_VARIABLES.md`**: comprehensive environment variable reference documenting the full security provider socket discovery fallback chain (`security-{fid}.sock` → `beardog-{fid}.sock` → `BEARDOG_SOCKET`), all network/IPC/capability env vars with defaults, CLI flag aliases, and XDG filesystem probing order (requested by primalSpring PG-51 verification audit)
- **README.md**: added reference to `docs/ENVIRONMENT_VARIABLES.md` in Quick Start and Documentation sections

---

## [v0.2.1-wave174] - 2026-04-27 - Deep Debt: hardcoding, stability, dependencies, coverage

### Changed
- **Hardcoded IP/port elimination**: replaced ~12 bare `"0.0.0.0:0"`, `"127.0.0.1"`, `"localhost"` literals across 7 production files with `songbird_types::constants::{EPHEMERAL_BIND_ADDR, LOCALHOST, LOCALHOST_HOSTNAME}` and `songbird_types::defaults::ports::DEFAULT_HTTP_PORT`
- **`CanonicalNetworkConfig`/`CanonicalBindConfig`**: `base_port`/`port` defaults now use `DEFAULT_HTTP_PORT` constant instead of magic `8080`
- **Dependency hygiene**: removed unused `mdns` 3.0 crate dependency (and its `net2`/`async-std` transitive chain) from `songbird-universal`; the `mdns` feature flag remains but now gates only the existing pure-Rust mDNS implementation
- **Dependency hygiene**: removed unused `once_cell` 1.19 from `songbird-test-utils`
- **Dependency hygiene**: wired `tempfile` through `[workspace.dependencies]` — all 10 crates now use `tempfile = { workspace = true }` (unified at 3.8)

### Fixed
- **Flaky test**: `scan_address_simulation_builds_discovered_node` and `scan_subnet_invalid_format_errors_when_not_simulated` in `songbird-cli` now use `ScopedEnv` (from `songbird-test-utils`) for async-safe env isolation instead of bare `set_var`/`reset_overlay`

### Tests
- **+18 unit tests** across 3 modules:
  - `information_layers.rs`: +12 tests covering all `TaskStatus` variants in `build_public`, learning_notes content and capability thresholds in `build_educational`, no-tower/CPU-only/GPU-hours/queue-time branches in `build_administrative`, CPU-only temperature/completed-uptime/no-tower branches in `build_infrastructure`, and `build_operational` for non-failure statuses
  - `security.rs`: +2 tests directly exercising `parse_masking_level` for all 6 known values plus unknown/None/empty fallback to `FullVisibility`
  - `service.rs`: +4 tests for endpoint/metadata overwrite behavior, capability/dependency duplicate accumulation, and `Custom` variant `as_str`

---

## [v0.2.1-wave173] - 2026-04-27 - Fix: PG-51 crypto provider socket discovery (family-scoped)

### Fixed
- **PG-51**: Songbird failed with "No Crypto provider" when BearDog socket lived at `security-{fid}.sock` (family-scoped naming). Both `discover_security_socket` functions (in `songbird-crypto-provider` and `songbird-http-client`) only checked `security.sock` (plain) and `crypto-{fid}.sock`, never `security-{fid}.sock` or `beardog-{fid}.sock` under XDG
- **`songbird-crypto-provider/socket_discovery.rs`**: added `security-{family_id}.sock` and legacy `beardog-{family_id}.sock` to XDG discovery chain. Added `security_socket_path_in_biomeos_runtime_with_family()` and `legacy_beardog_socket_path_in_biomeos_runtime()` helpers
- **`songbird-http-client/crypto/socket_discovery.rs`**: same fix — added `$SECURITY_SOCKET` env check (was missing vs crypto-provider), family-scoped `security-{fid}.sock`, and legacy `beardog-{fid}.sock` to XDG chain
- **`songbird-orchestrator/crypto/discovery.rs`**: `discover_crypto_socket_for_family()` now checks `security-{fid}.sock` before `crypto-{fid}.sock`
- **`songbird-orchestrator/bin_interface/server.rs`**: security socket fallback (when `--security-socket` not provided) now uses full `discover_security_socket()` chain instead of only checking temp-dir path

### Documentation
- **CLI flag naming** (re-confirmed): `--security-socket` is canonical, `--beardog-socket` is alias (Wave 170). No code change needed
- **Songbird own socket**: `songbird-{fid}.sock` is created by the launcher via `--socket` flag. Songbird binds to exactly the path given

---

## [v0.2.1-wave172] - 2026-04-26 - Root doc reconciliation + handoff cleanup

### Documentation
- **README.md**: synced test count (7,658), coverage (73.41%), verification dates (Apr 26)
- **CONTEXT.md**: synced test count (7,658), coverage (73.41%), date (Apr 26)
- **CONTRIBUTING.md**: synced coverage (73.41%, 7,658 tests), date (Apr 26)
- **SECURITY.md**: updated date (Apr 26)
- **REMAINING_WORK.md**: updated deep debt audit to Wave 171, synced verification dates, replaced outdated per-module coverage table with Wave 171 summary and remaining-gap analysis
- **Archived** Wave 171 coverage expansion handoff to `handoffs/archive/`

---

## [v0.2.1-wave171] - 2026-04-26 - Test Coverage Expansion: 71.28% → 73.41% (+271 tests)

### Added
- **271 new unit tests** across 30+ files in 13 crates, raising workspace lib coverage from 71.28% to 73.41%
- **songbird-orchestrator**: tests for `information_layers`, `capability_adapters`, `ai_workload_classification/types`, `storage_ipc/ipc_backend` key helpers + `matches_filter`, `graph_intelligence` handlers, `service_registry` handlers, `storage_memory` in-memory backend, `deployment_api/binary` helpers, `task_api` serde, `compute_handlers` routing helpers, `discovery_startup` family_id extraction, `discovery_bridge` tag matching, `connectivity` socket parsing, `command_handler`, `http_gateway/unix_listener` JsonRpcError
- **songbird-config**: tests for `primal_endpoints`, `connection_and_tuning`, `discover_consul`/`discover_etcd`/`discover_kubernetes` pure helpers, `timeouts_resources`
- **songbird-discovery**: tests for `birdsong/encryption` dispatch, `network` region detection, `resources` parsing, `static_discovery` backend, `abstraction/adapters` factory, `abstraction/delegation` routing
- **songbird-universal**: tests for `types/capability` PrimalType/SecurityLevel/serde, `unified_adapter` error edge cases
- **songbird-network-federation**: tests for `security/mod` noop factory, `security/production` socket lifecycle, `federation` discovery modes, `crypto_helpers` hash/hmac, `network` config serde
- **songbird-http-client**: tests for `crypto_impl` capability/extraction, `key_exchange` parsing helpers
- **songbird-lineage-relay**: tests for `packet_handler` masking + protocol encode/parse
- **songbird-cli**: tests for `templates` rendering, `discovery` version extraction + subnet scanning, `commands/quick/discovery` compatibility scoring
- **songbird-compute-bridge**: tests for `normalize_capabilities_csv`, `resolve_tower_id`
- **songbird-remote-deploy**: tests for SSH command building, deployment config, tower node finding
- **songbird-execution-agent**: tests for health check JSON, AppError responses
- **songbird-sovereign-onion**: tests for storage socket parsing
- **songbird-onion-relay**: tests for NAT classification

### Fixed
- **`birdsong_handler/tests.rs`**: 2 failing beacon tests (`test_generate_beacon_params`, `test_decrypt_beacon_params`) — error messages evolved but assertions didn't. Switched to existing `is_expected_crypto_delegate_connectivity_error()` helper
- **`rpc/tarpc_server/mod.rs`**: flaky `test_tarpc_config_default` — env var pollution from other tests. Added `env_lock()` + `VarGuard::remove("SONGBIRD_TARPC_PORT")`
- **`compute-bridge/service/mod.rs`**: wired extracted `normalize_capabilities_csv` and `resolve_tower_id` into `run()` (was dead code)
- **`deployment_api/binary.rs`**: wired extracted `default_service_name_for_deployment` into `deploy_binary_bytes` (was dead code)
- **`discovery_startup.rs`**: collapsed nested `if` to satisfy `clippy::collapsible_if`

---

## [v0.2.1-wave170] - 2026-04-26 - CLI Flag Alignment: confirm --security-socket as canonical

### Documentation
- **Confirmed**: `--security-socket` is canonical CLI flag, `--beardog-socket` is supported alias. Both resolve to the same `security_socket` field. No code changes needed
- **Corrected** ludoSpring V53 handoff (wateringHole) which incorrectly claimed Songbird expects `--beardog-socket` (not `--security-socket`)
- **Archived** stale Wave 168 handoff to `handoffs/archive/`

---

## [v0.2.1-wave169] - 2026-04-24 - Fix: remaining SecurityRpcClient::new() → new_direct() in bin_interface

### Fixed
- **`bin_interface/server.rs`**: two remaining `SecurityRpcClient::new()` call sites in `start_ipc_server` (line 436) and `start_tcp_ipc_server` (line 468) still used Neural API mode. Changed both to `new_direct()`. Wave 168 only fixed `app/core/mod.rs` — these alternative server paths were missed. Zero `SecurityRpcClient::new()` calls remain in production code.

---

## [v0.2.1-wave168] - 2026-04-24 - Fix: BTSP routing bug + seed encoding (primalSpring Phase 45c)

### Fixed
- **SecurityRpcClient routing** — `SecurityRpcClient::new(crypto_socket)` in `app/core/mod.rs` delegated to `new_neural_api()`, wrapping ALL calls (including BTSP) in Neural API's `capability.call` wrapper. BearDog doesn't understand `capability.call` and returned "Method not found". Changed to `new_direct()` since `crypto_socket` IS the BearDog socket — BTSP relay (and all crypto ops) now talk directly to BearDog using actual method names
- **family_seed encoding** — `resolve_family_seed()` now base64-encodes the raw env string. BearDog's `btsp.session.create` base64-decodes the `family_seed` param internally. Wave 167's raw-string approach (following the SOURDOUGH doc comment) was incorrect — the SOURDOUGH doc's guidance on this point was wrong
- **btsp_session_create docs** — parameter doc updated to reflect correct base64 encoding requirement

---

## [v0.2.1-wave167] - 2026-04-15 - Fix: BTSP relay silent-fail (primalSpring Phase 45c)

### Fixed
- **`resolve_family_seed_b64()` → `resolve_family_seed()`** — was base64-encoding the hex seed string; BearDog expects the raw hex per SOURDOUGH_BTSP_RELAY_PATTERN. Now just trims and passes through. Also added `BEARDOG_FAMILY_SEED`/`BIOMEOS_FAMILY_SEED` env var fallbacks (matching ecosystem standard)
- **Silent connection drops** — when `resolve_family_seed()` or `btsp.session.create` failed, the error propagated via `?` without writing an error frame. primalSpring saw "server closed connection (no ServerHello)". Now both `perform_server_handshake_ndjson` and `perform_server_handshake` send `{"error":"handshake_failed","reason":"..."}` error frames for ALL failure modes
- **`handle_connection` / `handle_connection_with_peek`** — added belt-and-suspenders error frame write in caller's Err branch, matching SOURDOUGH pattern "never return nothing, never close silently"
- **`btsp_session_create()` docs** — parameter renamed from `family_seed_b64` to `family_seed` with correct SOURDOUGH guidance

---

## [v0.2.1-wave166] - 2026-04-15 - Root Doc Cleanup: Test Count Fix, Dep Status Reconciliation

### Fixed
- **REMAINING_WORK.md**: corrected "(497)" to "(7,387 lib)" — 497 was last crate subtotal, not workspace total
- **REMAINING_WORK.md**: marked `serde_yaml` → `serde_yaml_ng` migration as completed (Wave 165)
- **REMAINING_WORK.md**: updated `hostname` and `futures` entries to reflect Wave 165 expansion scope
- **REMAINING_WORK.md**: noted `futures 0.3` only transitive via `tarpc` — zero direct deps remain
- **README.md**: removed stale "sovereign onion architecture" reference from `docs/architecture/` table (file moved to fossilRecord)

---

## [v0.2.1-wave165] - 2026-04-15 - Deep Debt: Dependency Cleanup, Hardcoded Elimination, Dead Code Removal

### Changed
- **`serde_yaml` → `serde_yaml_ng`** — migrated from deprecated `serde_yaml 0.9` to maintained fork `serde_yaml_ng 0.10` in `songbird-config` and `songbird-discovery` (API-compatible via `package` rename, zero code changes needed)
- **`hostname` → `gethostname`** — consolidated duplicate hostname crates across 5 crates (`songbird-discovery`, `songbird-orchestrator`, `songbird-cli`, `songbird-types`, `songbird-compute-bridge`). `gethostname` is infallible (no error handling needed) and was already used in `songbird-config`
- **`futures` 0.3 → `futures-util`** in `songbird-universal` — only `StreamExt` was used; 13 `futures::executor::block_on` tests converted to `#[tokio::test]` + `.await`
- **`url` 2.0 → 2.5** in `songbird-universal` — aligned with rest of workspace to avoid duplicate semver resolution
- **Hardcoded `"0.0.0.0"` → constants** — `udp_discovery.rs` now uses `EPHEMERAL_BIND_ADDR`, `stun_handler/server.rs` uses `PRODUCTION_BIND_ADDRESS`
- **`#[allow()]` without `reason =`** — added reasons to `songbird-discovery/src/lib.rs` test cfg block, `integration_task_lifecycle.rs`, and 2 example files

### Removed (zero-caller deprecated items)
- **`MockSquirrel`** type alias from `songbird-test-utils/mocks/ai_provider.rs`
- **`MockToadStool`** type alias from `songbird-test-utils/mocks/compute_provider.rs`
- **`mocks::squirrel`**, **`mocks::toadstool`**, **`mocks::nestgate`** deprecated module aliases from `songbird-test-utils/mocks/mod.rs`
- **`discover_beardog_binary()`** from `songbird-test-utils/fixtures/security_provider.rs`
- **`discover_security_provider_socket_with()`** from `songbird-crypto-provider/socket_discovery.rs`

---

## [v0.2.1-wave164] - 2026-04-15 - Fix: BTSP handshake relay silent-fail (read_to_end hangs)

### Fixed
- **`SecurityRpcClient::call_direct()`** — replaced `read_to_end()` with JSON-aware chunked reads via `io_util::read_json_response()`. After Wave 162 removed `stream.shutdown()`, `read_to_end()` would hang forever when BearDog keeps the socket open (no EOF). This was the root cause of the BTSP handshake relay silent-fail reported by primalSpring: Songbird accepted the ClientHello, called BearDog's `btsp.session.create`, then blocked indefinitely waiting for EOF that never came. The client saw zero bytes (EOF) when Songbird never sent ServerHello.
- **`SecurityCryptoProvider::call()`** — same `stream.shutdown()` + `read_to_end()` bug in `crypto/security_provider/rpc.rs`. Removed `shutdown()` and replaced `read_to_end()` with JSON-aware chunked reads. Also added missing newline terminator and flush to match BearDog's line-based protocol.
- **`IpcHttpClient::request()`** — replaced `read_to_end()` with JSON-aware chunked reads. IPC servers (Songbird's own) may keep sockets open for multiple requests.

### Changed
- **Extracted `io_util::read_json_response()`** — shared helper for all JSON-RPC socket reads. Reads in 4KB chunks with per-chunk timeout, breaks when a complete JSON value is detected. Replaces 4 duplicated read loops across `call_direct()`, `call_neural_api()`, `SecurityCryptoProvider::call()`, and `IpcHttpClient::request()`.

### Ref
- `infra/wateringHole/handoffs/BTSP_WIRE_CONVERGENCE_APR24_2026.md` (primalSpring Phase 45c — Songbird BTSP 9/13→10/13)

---

## [v0.2.1-wave163] - 2026-04-15 - Deep Debt: Dead Code Removal, Docker Config Bug Fix

### Fixed
- **`docker.rs` literal path bug** — `"tcp://songbird_config::canonical::constants::network::DEFAULT_HOST:2376"` was a **string literal** containing Rust path syntax instead of resolving the constant. Now uses `format!("tcp://{}:2376", songbird_types::constants::LOCALHOST)`.

### Removed (zero-caller deprecated items)
- **`beardog_socket_legacy_path()`** from `songbird-types::defaults::paths` — zero callers, superseded by `security_socket_default_path()`
- **`neural_api_socket_fallback_paths()`** from `songbird-types::defaults::paths` — zero callers, superseded by `coordination_socket_candidates()`
- **`storage_nestgate`** re-export modules from `songbird-sovereign-onion` and `songbird-orchestrator` — zero callers, superseded by `storage_ipc`
- **`security_provider_legacy`** re-export module from `songbird-execution-agent` — zero callers, superseded by `security_provider`
- **`LegacySecurityProviderValidator`** type alias from `songbird-execution-agent` — zero callers
- **`tls_derive_secrets()`** from `SecurityRpcClient` in `songbird-http-client` — zero callers, non-RFC-8446-compliant legacy shim superseded by `tls_derive_application_secrets()`
- **`SongbirdHttpClient::with_config()`** from `songbird-http-client` — zero callers, superseded by `with_tls_config()`
- **`SecurityCapabilityClient::new()`** from `songbird-orchestrator` — zero callers, superseded by `from_endpoint()`

---

## [v0.2.1-wave162] - 2026-04-15 - Fix: Remove stream.shutdown() that kills BearDog BTSP roundtrip

### Fixed
- **`SecurityRpcClient::call_direct()`** — removed `stream.shutdown().await` that sent TCP/UDS FIN before BearDog could respond, causing `btsp.session.create` response loss and empty ServerHello (guidestone: "server closed connection, no ServerHello"). Connection is per-request; BearDog closes after responding, providing natural EOF for `read_to_end`.
- **`SecurityRpcClient::call_neural_api()`** — removed same `stream.shutdown().await` anti-pattern. Neural API path already uses timeout-based chunked reads; write-half FIN was unnecessary and risked the same race.

### Ref
- `infra/wateringHole/handoffs/BTSP_WIRE_CONVERGENCE_APR24_2026.md` (primalSpring Phase 45c validation)

---

## [v0.2.1-wave161] - 2026-04-15 - Deep Debt: Port Centralization, Dependency Cleanup, Error Typing

### Removed
- **`hostname` crate** from `songbird-config` — consolidated to `gethostname` (both did the same thing; only `gethostname` is needed)
- **Unused `futures` dep** from `songbird-bluetooth` and `songbird-lineage-relay` — neither crate imported from it
- **`futures` facade dep** from `songbird-orchestrator`, `songbird-stun`, `songbird-universal-ipc` — replaced with `futures-util` (only `join_all`, `try_join_all`, `select_all`, `StreamExt`, `ready` were used)

### Changed
- **`Box<dyn std::error::Error>`** in `songbird-execution-agent/src/bin/agent.rs` → `anyhow::Result<()>`
- **15+ scattered `.unwrap_or(8080)` port fallbacks** across 8 crates replaced with canonical constants from `songbird_types::defaults::ports` (`DEFAULT_HTTP_PORT`, `DEFAULT_ORCHESTRATOR_PORT`, `DEFAULT_HEALTH_PORT`, etc.)
- **`songbird-config/src/defaults/ports.rs`**: all port functions now fall back to `songbird_types::defaults::ports` constants instead of magic numbers
- **`songbird-config::config::constants::network::DEFAULT_BIND_ADDRESS`**: replaced duplicate definition with re-export from `bind_and_ports` module
- **Hardcoded `"0.0.0.0"` in `server.rs`**: replaced with `songbird_types::constants::PRODUCTION_BIND_ADDRESS`

---

## [v0.2.1-wave160] - 2026-04-15 - BTSP NDJSON Auto-Detect in Server Accept Loop

### Added
- **BTSP auto-detection** in `bin_interface/server.rs`: both Unix socket (`start_ipc_server`) and TCP (`start_tcp_ipc_server`) accept loops now read the first line from each connection; if it contains `"protocol":"btsp"`, the connection is routed through `perform_server_handshake_ndjson()` before falling through to JSON-RPC. This resolves primalSpring Phase 45c audit finding.
- **`btsp.session.*` semantic mappings** in `security_rpc_client/rpc.rs`: `btsp.session.create`, `btsp.session.verify`, `btsp.session.negotiate`, and `btsp.server.export_keys` added to `semantic_to_actual()` for Direct-mode BTSP session RPC calls.

### Changed
- `handle_json_rpc_connection` refactored into `handle_connection` (BTSP-aware entry), `handle_json_rpc_lines` (NDJSON loop), and `dispatch_json_rpc_line` (single-request dispatch) for clear separation of concerns.
- `start_ipc_server` and `start_tcp_ipc_server` now construct a shared `SecurityRpcClient` from the security socket path and pass it to each connection handler.

### Ref
- `infra/wateringHole/handoffs/PRIMALSPRING_PHASE45C_BTSP_DEFAULT_UPSTREAM_HANDOFF_APR2026.md`

---

## [v0.2.1-wave159] - 2026-04-15 - Deprecated Constants Removal, Port Centralization, Feature Cleanup

### Removed
- **12 deprecated port constants** from `songbird-types::constants` — all had zero external consumers (migrated to `defaults::ports` in prior waves): `DEFAULT_HTTP_PORT`, `DEFAULT_HTTPS_PORT`, `DEFAULT_DISCOVERY_PORT`, `DEFAULT_FEDERATION_PORT`, `DEFAULT_HEALTH_PORT`, `DEFAULT_DASHBOARD_PORT`, `DEFAULT_METRICS_PORT`, `DEFAULT_ORCHESTRATOR_PORT`, `DEFAULT_CRYPTO_TRANSPORT_PORT`, `DEFAULT_SECURITY_VAULT_PORT`, `DEFAULT_FEDERATION_BIND_PORT`
- **`NESTGATE_AUTHENTICATION_PURPOSE`** from `songbird-orchestrator::auth::security_jwt_client` — zero callers (capability-based `STORAGE_PROVIDER_AUTHENTICATION_PURPOSE` is the active constant)
- **`gaming` and `federation` stale feature flags** from `songbird-network-federation` — empty features with no `cfg()` gates in source
- **`test-mocks` stale feature** from `songbird-bluetooth` — declared but never referenced via `cfg(feature = "test-mocks")`
- Stale sovereignty-violation comment block in `songbird-config::config::constants::network`

### Changed
- **`DEFAULT_ORCHESTRATOR_PORT`** in `defaults::ports`: 8000 → 8080 (aligned with actual orchestrator HTTP API bind port; was inconsistent with `DEFAULT_HTTP_PORT`)
- **`songbird-config::config::constants::network`**: local `DEFAULT_HOST`, `DEFAULT_HOST_V4`, `DEFAULT_ORCHESTRATOR_PORT`, `DEFAULT_DEV_PORT`, `DEFAULT_DASHBOARD_PORT`, `PRODUCTION_BIND_ADDRESS` replaced with re-exports from `songbird-types` canonical source
- **`DEFAULT_PORT`** in `songbird-types::constants`: now aliases `defaults::ports::DEFAULT_HTTP_PORT` (was computed from removed `DEFAULT_HTTP_PORT`)

### Added
- **`DEFAULT_BIRDSONG_PORT`** (42424) to `defaults::ports` — centralized from `songbird-lineage-relay`
- **`DEFAULT_QUIC_PORT`** (4433) to `defaults::ports` — centralized from `songbird-quic`
- `songbird-types` dependency to `songbird-onion-relay` for centralized port access

### Fixed
- Duplicate `DEFAULT_STUN_PORT` in `songbird-universal-ipc::stun_handler::server` → centralized import from `songbird_types::defaults::ports`
- Duplicate `STUN_DEFAULT_PORT` in `songbird-onion-relay::coordinator::config` → centralized import from `songbird_types::defaults::ports`
- Duplicate `DEFAULT_BIRDSONG_PORT` in `songbird-lineage-relay::coordinator` → centralized import
- `DEFAULT_QUIC_PORT` in `songbird-quic` → re-export from `songbird_types::defaults::ports`
- Test `test_proxy_config_default` updated to use centralized `DEFAULT_ORCHESTRATOR_PORT` instead of magic number

---

## [v0.2.1-wave158] - 2026-04-22 - BTSP Step 3→4 Verification Relay (primalSpring Phase 45 Audit)

### Fixed — BTSP wire-protocol alignment with BearDog
- **songbird-http-client/security_rpc_client/btsp.rs**: `btsp_session_create` now sends `family_seed` (base64, resolved from env) instead of `family_seed_ref: "env:FAMILY_SEED"` which BearDog doesn't understand
- **songbird-http-client/security_rpc_client/btsp.rs**: `btsp_session_create` response parsing now reads `session_token` + `challenge` (matching BearDog's `SessionCreateResponse`) instead of `session_id` + `handshake_key` (which BearDog never sent)
- **songbird-http-client/security_rpc_client/btsp.rs**: `btsp_session_verify` now sends `session_token`, `response`, `client_ephemeral_pub`, `preferred_cipher` (matching BearDog's `SessionVerifyParams`) instead of wrong field names (`session_id`, `client_response`, plus extra `server_ephemeral_pub`/`challenge`)
- **songbird-http-client/security_rpc_client/btsp.rs**: `btsp_session_verify` response parsing now reads `session_id` + `cipher` (matching BearDog's `SessionVerifyResponse`) instead of `session_key` (which BearDog never sent)
- **songbird-http-client/security_rpc_client/btsp.rs**: `btsp_negotiate` now calls `btsp.session.negotiate` (registered alias) instead of `btsp.negotiate` (unknown method), with `session_token`+`cipher` params and `accepted` response field
- **songbird-orchestrator/ipc/btsp.rs**: `ServerHello` now includes `session_id` field (primalSpring requires it for handshake state)
- **songbird-orchestrator/ipc/btsp.rs**: Both `perform_server_handshake` and `perform_server_handshake_ndjson` now use BearDog's challenge (from `btsp.session.create` response) instead of generating a local random challenge that BearDog doesn't know about
- **songbird-orchestrator/ipc/btsp.rs**: Added `resolve_family_seed_b64()` to read `FAMILY_SEED` from env and encode as base64 for BearDog

### Changed — Simplified post-verify flow
- **songbird-orchestrator/ipc/btsp.rs**: Removed separate `btsp_negotiate` call from handshake — BearDog's `btsp.session.verify` already includes cipher negotiation in its response
- **songbird-orchestrator/ipc/btsp.rs**: `BtspSession` no longer stores `session_key` (unused; keys obtained via `btsp.server.export_keys` when needed)
- **songbird-orchestrator/ipc/btsp.rs**: `parse_cipher` moved to `#[cfg(test)]` (no longer used in production after negotiate removal)

---

## [v0.2.1-wave157] - 2026-04-22 - Deep Debt: Hardcoded Literals, Dead Deps, Example Hygiene

### Changed — Hardcoded literals → constants
- **songbird-types/constants.rs**: Added `LOCALHOST_IPV6`, `LOCALHOST_IPV6_BRACKETED`, `is_loopback_host()` utility function
- **songbird-types/defaults/ports.rs**: Added `DEFAULT_RELAY_PORT` (3479), `HTTPS_STANDARD_PORT` (443), `DYNAMIC_PORT_RANGE_MIN` (1024), `DYNAMIC_PORT_RANGE_SIZE` (60000)
- **songbird-universal/adapters/compute/adapter.rs**: `"http://localhost"` → `format!("http://{}", LOCALHOST_HOSTNAME)`
- **songbird-universal-ipc/service/util.rs**: inline localhost string matching → `is_loopback_host()` call
- **songbird-types/config/network.rs**: `"127.0.0.1"` / `"::1"` → `LOCALHOST` / `LOCALHOST_IPV6` constants
- **songbird-discovery/anonymous/messages.rs**: bare `8080` → `DEFAULT_HTTP_PORT`
- **songbird-discovery/anonymous/listener.rs**: bare `8080` → `DEFAULT_HTTP_PORT`
- **songbird-lineage-relay/relay_handler.rs**: inline `DEFAULT_RELAY_PORT = 3479` → central `defaults::ports::DEFAULT_RELAY_PORT`
- **songbird-onion-relay/coordinator/config.rs**: inline `3478` → local `STUN_DEFAULT_PORT` constant (crate has no songbird-types dep)
- **songbird-http-client/connection/https.rs**: bare `443` → `HTTPS_STANDARD_PORT`
- **songbird-config/canonical/network/core.rs**: 6 bare port numbers (8001, 8002, 3000, 8004, 8005, 8080) → `defaults::ports::*` constants
- **songbird-universal-ipc/platform/ios.rs**: magic `60000` / `1024` → `DYNAMIC_PORT_RANGE_SIZE` / `DYNAMIC_PORT_RANGE_MIN`

### Removed — Unused workspace dependencies
- **Root Cargo.toml**: removed `urlencoding = "2.1"` (zero crate consumers)
- **Root Cargo.toml**: removed `if-addrs = "0.13"` (zero direct consumers; only transitive via mdns-sd)

### Fixed — Comment drift
- **songbird-genesis/physical_channels/mod.rs**: `--features testing` → `--features test-mocks`

### Changed — Example hygiene (6 files)
- **songbird-http-client examples**: `Box<dyn Error>` → `anyhow::Result`; `/tmp/beardog-*.sock` → XDG-based `family_scoped_crypto_socket_path()`; added `CRYPTO_PROVIDER_SOCKET` env var in discovery chain
- **songbird-universal-ipc examples**: `Box<dyn Error>` → `anyhow::Result`; `/tmp/example-crypto.sock` → `std::env::temp_dir()` based path
- **songbird-http-client/examples/https_test.rs**: removed duplicate SPDX header

---

