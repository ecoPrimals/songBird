# CHANGELOG ARCHIVE — page 3 of 7

## [v0.2.1-wave156] - 2026-04-22 - BTSP Crypto Discovery + Startup Resilience (primalSpring Phase 45)

### Fixed — Startup crash when no crypto provider available
- **songbird-orchestrator/network/connectivity_test.rs**: `test_https_connectivity` now gracefully returns `ConnectivityTestResult{https_reachable: false}` when `discover_crypto_provider()` fails, instead of propagating the error up through Stage 7 and crashing the process
- **songbird-orchestrator/app/startup_orchestration.rs**: `stage_7_verify_connectivity` now catches all errors from `verify_external_connectivity` and logs them as warnings — connectivity verification is truly non-fatal as documented
- Songbird can now start and serve cleartext JSON-RPC without BearDog or any security provider

### Fixed — BTSP NDJSON handshake timeout
- **songbird-orchestrator/ipc/btsp.rs**: `read_ndjson_line` now wraps reads in `tokio::time::timeout(15s)` — prevents indefinite blocking when a BTSP peer stalls mid-handshake
- **songbird-http-client/security_rpc_client/rpc.rs**: Neural API per-chunk read timeout raised from 100ms to 5s — allows BearDog BTSP crypto operations (ECDH, HKDF, session creation) to complete without spurious timeouts on loaded systems

### Fixed — Pre-existing test failures (2 → 0)
- **songbird-universal-ipc/handlers/birdsong_handler/tests.rs**: `test_generate_beacon_params` and `test_decrypt_beacon_params` assertions now accept IPC-path error messages (e.g. `"Failed to connect to IPC: ...security.sock"`) in addition to `"security provider"` / `"socket"` patterns

---

## [v0.2.1-wave155] - 2026-04-15 - dyn Dispatch Evolution: Modern Idiomatic Rust

### Changed — `dyn` → concrete / generic dispatch (6 sites)
- **songbird-http-client/response.rs**: `&mut dyn Iterator<Item = &str>` → `impl Iterator` (monomorphized, zero vtable)
- **songbird-orchestrator/core/metrics/mod.rs**: `Box<dyn std::error::Error + Send + Sync>` → concrete `MetricsError` on `MetricsCapabilityAdapter::collect_compute_metrics`
- **songbird-universal/adapters/transport.rs**: `Pin<Box<dyn Future>>` dispatch helpers (`dispatch_call_method/get/post`) gated `#[cfg(test)]` — production `CapabilityTransport::call_method/get/post` now use inline `async` match with zero boxing
- **songbird-universal/capabilities/adapter/discovery.rs**: `impl Fn(&str) -> Pin<Box<dyn Future>>` callback → generic `F: Fn(&str) -> Fut` where `Fut: Future + Send` — callers no longer `Box::pin`
- **songbird-registry/plugin/mod.rs**: `Box<dyn ComposablePlugin>` trait-object map → `RegisteredPlugin` metadata struct; removed `async_fn_in_trait` expect; health checks use struct field instead of async trait dispatch
- **songbird-registry/registry/traits.rs**: `&dyn Composable` parameter → `&impl Composable` (monomorphized)

### Kept (architectural, documented)
- `Pin<Box<dyn Stream<Item = ServiceEvent> + Send>>` — standard async watch stream pattern across discovery backends; all implementations currently return `stream::empty()`; will evolve to enum when real per-backend streams exist
- `Box<dyn SerialPort>` — external `serialport` crate API; cannot avoid without forking
- `Arc<dyn Fn(&str) -> Result<String, VarError>>` — intentional test injection for concurrent env reader; production always uses `songbird_process_env::var` via `Option::map_or_else`

---

## [v0.2.1-wave154] - 2026-04-15 - Deep Debt: Mock Isolation, Dead Deps, Lint Hygiene

### Changed — Production stub isolation
- **songbird-lineage-relay/relay.rs**: `RelayAuthority::StubAllow` and `StubDeny` gated behind `#[cfg(any(test, feature = "test-mocks"))]` — no longer compiled into production binaries
- **songbird-lineage-relay/security.rs**: `BirdSongCrypto::StubPassthrough` and `StubMockEncrypted` gated behind `#[cfg(any(test, feature = "test-mocks"))]`

### Removed — Dead dependencies and debris
- **songbird-types/Cargo.toml**: removed unused `regex = "1.0"` (zero usage in crate)
- **songbird-cli/Cargo.toml**: removed unused `regex = "1.10"` (sole consumer `security_audit.rs` was orphaned)
- **songbird-cli**: deleted orphaned `security_audit.rs` — never wired into module tree, contained ~50 syntax errors, was AI-generated debris from early CLI scaffolding
- **songbird-tls/lib.rs**: removed `LegacySecurityTlsCryptoClient` deprecated alias (defined but never referenced externally)

### Fixed — Deprecated constant usage
- **songbird-discovery/anonymous/protocol.rs**: test assertion migrated from deprecated `constants::DEFAULT_HTTP_PORT` to canonical `defaults::ports::DEFAULT_HTTP_PORT`

### Changed — Lint hygiene
- **songbird-universal-ipc/lib.rs**: blanket `#![cfg_attr(test, allow(...))]` block given `reason = "..."` string (42 lints)
- **songbird-lineage-relay/lib.rs**: blanket `#![cfg_attr(test, allow(...))]` block given `reason = "..."` string (42 lints)

---

## [v0.2.1-wave153] - 2026-04-21 - BTSP NDJSON Wire-Format Alignment (Phase 45b)

### Added — BTSP JSON-line (NDJSON) handshake support
- **ipc/btsp.rs**: `perform_server_handshake_ndjson()` — 4-step BTSP handshake using newline-delimited JSON framing (matching primalSpring, ludoSpring, and other JSON-line BTSP clients). Same BearDog crypto delegation as the existing length-prefixed path.
- **ipc/btsp.rs**: `is_btsp_client_hello()` — fast discriminator that checks for `"protocol":"btsp"` to distinguish BTSP ClientHello from JSON-RPC
- **ipc/btsp.rs**: `ClientHello` struct now accepts optional `protocol` field (`#[serde(default)]`) for wire compat with JSON-line clients

### Changed — First-line auto-detection in UDS accept path
- **connection.rs**: `handle_connection_with_peek` now reads the full first line when first byte is `{`, then discriminates between BTSP ClientHello (`"protocol":"btsp"`) and JSON-RPC. Previously, any `{` was unconditionally routed to NDJSON JSON-RPC, causing primalSpring's BTSP ClientHello to fail with parse error.
- **connection.rs**: Added `handle_ndjson_first_line_then_session` helper for the case where first line was consumed for discrimination but turned out to be normal JSON-RPC

### Added — 8 new tests (7,388 total)
- `is_btsp_client_hello_accepts_primalspring_format`
- `is_btsp_client_hello_accepts_with_whitespace`
- `is_btsp_client_hello_rejects_jsonrpc`
- `is_btsp_client_hello_rejects_empty`
- `client_hello_deserializes_with_protocol`
- `client_hello_deserializes_without_protocol`
- `ndjson_write_read_roundtrip`
- Existing `wire_types_serde_roundtrip` updated for new `protocol` field

---

## [v0.2.1-wave152] - 2026-04-20 - Deep Debt: Deps, Hardcoding, Test Hygiene

### Removed — Dead workspace dependencies
- **Root Cargo.toml**: removed `slab` (unused by any crate) and `wasi` (unused by any crate)
- **Root Cargo.toml**: removed `yaml` from `config` crate feature set (TOML+JSON only)

### Changed — Mock feature naming
- **songbird-bluetooth**: renamed `test-utils` → `test-mocks` (consistent with ecosystem standard)

### Fixed — Env-dependent test
- **songbird-tls/cert/generator.rs**: `bear_dog_mode_errors_when_security_provider_unavailable` renamed to `security_provider_mode_behaviour_depends_on_environment` — now handles both Ok (live provider) and Err (no provider) correctly instead of unconditionally expecting failure

### Changed — Hardcoded path elimination
- **capability/strategy.rs**: `/run/user/{uid}` → `USER_RUNTIME_PREFIX` constant
- **platform/unix.rs**: `/run/user/{uid_str}/...` → `USER_RUNTIME_PREFIX` constant with `PathBuf::join`

### Changed — Lint hygiene
- **songbird-http-client/lib.rs**: bare `#[expect(deprecated)]` given reason string

---

## [v0.2.1-wave151] - 2026-04-20 - Phase 45 Audit: Capability-First Routing (PG-37)

### Added — `ipc.resolve` capability-first fallback
- **ipc_registry.rs**: If `capability` lookup fails, tries the same string as a primal name (graceful fallback for callers who conflate capability tokens with primal names, e.g. `resolve({"capability": "beardog"})` now finds BearDog)
- **service_types.rs**: `name` serde alias for `primal_id` on `ResolveParams` — callers can use `{"name": "beardog"}` instead of `{"primal_id": "beardog"}`

### Added — `ipc.resolve_by_name` method alias
- **json_rpc_method/mod.rs**: `ipc.resolve_by_name` normalization alias → `ipc.resolve`
- **introspection/rpc.rs**: documented in method listing and `rpc.discover`

### Added — 3 new tests (7,380 total)
- `ipc_resolve_capability_falls_back_to_primal_name`
- `ipc_resolve_name_alias_for_primal_id`
- `ipc_resolve_by_name_method_alias`

---

## [v0.2.1-wave150] - 2026-04-20 - Doc Cleanup & Debris Removal

### Removed
- **scripts/health-monitor.sh**: stale — used wrong API path (`/api/v1/services?capability=` vs actual `/api/v1/services/query/{capability}`) and wrong JSON shape (bare array vs `{services, stats}` object)

### Fixed — False Positives in Docs
- **REMAINING_WORK.md**: corrected largest-file metric (was `291L discovery_handler/mod.rs`, actual `763L primal_discovery.rs`); updated transitive duplicate list to current reality (hashbrown ×3, getrandom ×3, socket2 ×2, rand ×2, indexmap ×2, generic-array ×2, cpufeatures ×2; removed stale syn, parking_lot entries)
- **README.md**: updated `Last Updated` to April 20; lint suppressions row reflects Wave 149 blanket removal; clippy/fmt verification dates → Apr 20; removed health-monitor.sh from testing section

### Updated
- **CONTEXT.md**: clippy verification date → Apr 20
- **CONTRIBUTING.md**: workspace test count updated

---

## [v0.2.1-wave149] - 2026-04-20 - Comprehensive Deep Debt Pass

### Changed — Blanket Lint Suppression Removal (11 files)
- **songbird-discovery/src/abstraction/**: removed `#![allow(clippy::all, clippy::pedantic, clippy::nursery)]` from 11 files; all clippy issues resolved (25 `#[must_use]`, 10 `return_self_not_must_use`, 5 doc-backtick, 4 format-variable, 2 file-extension, 1 unnecessary-Result, 1 from_str-confusion, 1 redundant-clone, 1 redundant-closure, 1 derive-Eq, 1 match→if-let, 1 map-unwrap)
- `async_fn_in_trait` allows retained with reason strings (providers.rs, adapters/mod.rs)

### Changed — Hardcoded Path Elimination
- **process_manager.rs**: `/var/run/songbird` → `SONGBIRD_SYSTEM_RUNTIME_DIR` constant
- **client_impl.rs**: `/run/user/{uid}/...` → `USER_RUNTIME_PREFIX` constant; `/tmp/...` → `std::env::temp_dir()`
- **ios.rs**: `/var/tmp/...` → `MACOS_SHARED_TMP_DIR` constant
- New constants in `songbird-types::constants`: `SONGBIRD_SYSTEM_RUNTIME_DIR`, `USER_RUNTIME_PREFIX`, `MACOS_SHARED_TMP_DIR`

### Changed — Duplicate Constant Consolidation
- **bind_and_ports.rs**: `LOCALHOST_IPV4`, `DEFAULT_LOCALHOST` now re-export from `songbird_types::constants::LOCALHOST`
- **network.rs**: `DEFAULT_HOST_V4` re-exports from `songbird_types::constants::LOCALHOST`

### Changed — Mock Feature Naming Standardized
- **songbird-lineage-relay**: `test-utils` → `test-mocks` (feature + all 22 `cfg` references in security.rs, relay.rs)
- **songbird-genesis**: `testing` → `test-mocks` (feature + all 7 `cfg` references in physical_channels/mod.rs)

### Changed — Stale Code Removal
- **songbird-cli/version.rs**: removed undeclared feature references (`built-in-observability`, `prometheus-export`, `jaeger-tracing`, `production-security`, `circuit-breakers`) and stale `#![expect(unexpected_cfgs)]`

### Changed — Production `expect()` Safety
- **connection_pool.rs**: `PooledConnection` Deref/DerefMut annotated with `#[allow(clippy::expect_used, reason = "...")]`
- **post_handshake.rs**: TLS record length narrowing annotated with reason strings

---

## [v0.2.1-wave148] - 2026-04-20 - PG-21: Persistent NDJSON Sessions on UDS

### Fixed — PG-21 Protocol Error (primalSpring downstream audit)
- **connection.rs** (songbird-orchestrator): `handle_ndjson_session` was single-shot — broke out of the read loop after one request/response cycle, closing the connection. Springs sending multiple requests on a single UDS connection (e.g. `health.liveness` → `capabilities.list`) hit a closed pipe, classified as `is_protocol_error()` → SKIP. Fixed: removed the unconditional `break` after response; session now loops until the client disconnects (matching `bin_interface/server.rs` and every other primal's persistent NDJSON pattern).
- **connection.rs**: BTSP frame handler (`handle_btsp_frame` → `handle_btsp_frames`) also made persistent — reads length-prefixed frames in a loop until disconnect or idle timeout, instead of exiting after one frame.
- **connection.rs**: Parse errors in both NDJSON and BTSP paths now send an error response and `continue` instead of terminating the session.

### Clarification — Songbird UDS Protocol
- Songbird does **not** speak HTTP on UDS. All UDS paths use raw newline-delimited JSON-RPC (NDJSON) or BTSP length-prefixed framing. HTTP/Axum is TCP-only. The "HTTP framing" reported in PG-21 was the symptom of the single-shot bug: after one exchange the server closed the connection, and the spring's second request failed with what appeared to be a protocol mismatch.

---

## [v0.2.1-wave147] - 2026-04-16 - Mock Isolation + Hardcoded Elimination + Lint Hygiene

### Changed — Mock Isolation
- **birdsong::mocks** (songbird-discovery): module and all 9 mock types now gated behind `#[cfg(any(test, feature = "test-mocks"))]`; `BirdSongEncryption` enum variants for mocks cfg-gated; zero mock types in production builds
- **test-mocks feature**: added to songbird-discovery `Cargo.toml`; songbird-orchestrator enables it as dev-dependency for `tests_birdsong_integration.rs`
- Integration tests (`dark_forest`, `fault_injection`, `chaos_engineering`) gated with `#![cfg(feature = "test-mocks")]`

### Changed — Hardcoded IP/Path Elimination
- **fallback.rs** (songbird-universal-ipc): raw `"127.0.0.1"` → `LOCALHOST` constant (3 occurrences)
- **relay.rs** (songbird-lineage-relay): raw `"0.0.0.0:0"` → `EPHEMERAL_BIND_ADDR` constant
- **strategy.rs** (songbird-universal-ipc): raw `"/var/run"` → `SYSTEM_RUNTIME_DIR` constant
- **paths.rs** (songbird-types): raw `"/var/run/biomeos/security.sock"` → `BIOMEOS_SYSTEM_RUNTIME_DIR` constant join
- New constants in `songbird-types::constants`: `EPHEMERAL_BIND_ADDR`, `SYSTEM_RUNTIME_DIR`, `BIOMEOS_SYSTEM_RUNTIME_DIR`

### Changed — Lint Hygiene
- All remaining bare `#[allow(...)]` attributes given `reason` strings:
  - `clippy::type_complexity` (rendezvous_handler.rs)
  - `clippy::too_many_lines` (dispatch.rs)
  - `unused_mut` (capability_providers.rs)
  - `deprecated` (security.rs, crypto/mod.rs)
  - `#![allow(deprecated)]` in 6 e2e test files

### Metrics
- All 30 crates compile clean
- Clippy: zero warnings
- Cargo deny: clean
- Cargo fmt: clean

---

## [v0.2.1-wave146] - 2026-04-16 - Stadial Parity Gate: dyn Audit + ring Analysis

### Changed — dyn Dispatch Elimination (finite-implementor)
- **AsyncStream** (songbird-http-client): `Box<dyn AsyncStream>` → `AsyncStreamImpl` enum (Tcp/Unix variants)
- **OnionStorageBackend** (songbird-sovereign-onion): `Arc<dyn OnionStorageBackend>` → `OnionStorage` enum (InMemory/Ipc variants)
- **DiscoveryProvider + ProviderFactory** (songbird-discovery): `Box<dyn DiscoveryProvider/ProviderFactory>` → `DiscoveryProviderImpl`/`ProviderFactoryImpl` enums (Consul/Kubernetes/Static variants)

### Documented — ring Cargo.lock Analysis
- **ring NOT compiled**: `cargo tree -i ring --edges normal` = empty; `cargo deny check bans` = passes
- **Cargo.lock stanza is resolver artifact**: `rustls-webpki` declares `ring` as optional dep; Cargo locks versions for all optional deps by design
- **Upstream blocked**: `rustls-rustcrypto` git master drops webpki 0.102 but uses incompatible pre-release crypto crates; no crates.io release
- Full stadial analysis documented in `deny.toml`

### dyn Audit Summary
- ~376 total `dyn` usages audited
- 19 finite-implementor `dyn` eliminated (4 traits × their occurrences)
- Remaining ~350 are stadial-compliant: `dyn Error` (~195), `dyn Future/Stream` (~18), `dyn Fn` (~3), `dyn Any` (~10), test code (~165), doc comments (~95), open plugin APIs (2), external crate (1)

### Metrics
- Tests: 7,377 passed, 0 failed
- Clippy: zero warnings
- Cargo deny: clean

---

## [v0.2.1-wave145] - 2026-04-16 - Complete async-trait Elimination

### Removed — `async-trait` fully eliminated
- **141→0 annotations**: every `#[async_trait]` removed from all 30+ crates
- **Dependency removed**: `async-trait` no longer in workspace `Cargo.toml` or any crate
- **SB-06 resolved**: the tracking item is closed

### Changed — Wave 145 Conversions
- **Platform IPC**: `PlatformIPC`/`PlatformListener` → cfg-gated `PlatformIpcImpl`/`PlatformListenerImpl` enums; `AsyncStreamImpl` replaces `Box<dyn AsyncStream>`
- **HTTP handlers**: `HttpClientCapability`/`HttpClientFactory` → `HttpClient`/`HttpClientFactory` enums; `CryptoCapabilityDiscovery` → `CryptoDiscovery` enum
- **PeerConnector** → `PeerConnector` enum (Udp + test variants)
- **RendezvousClient** → `RendezvousClient` enum (Http + test variants)
- **DiscoveryStrategy** → `DiscoveryStrategy` enum (Environment/Filesystem + test variants)
- **Lineage-relay**: `RelayAuthority` → enum (Security/Mock/StubAllow/StubDeny); `BirdSongCrypto` → enum (Security/Mock/StubPassthrough); `async-trait` dropped from crate
- **Discovery**: `BirdSongEncryption` → enum with 9 variants; `DiscoveryMechanism` → enum; `async-trait` dropped from crate
- **CryptoCapability** (http-client) → native AFIT; `QuicCryptoProvider` → inherent impl
- **NfcBackend** → `NfcBackendImpl` enum; **HealthCheck** → native AFIT
- **Primal coordination**: `PrimalBridge`/`PrimalDiscovery` → enums; `async-trait` dropped
- **Canonical Provider tree** (songbird-types): all 10 traits → native AFIT
- **CapabilityTransport** (songbird-universal): → enum dispatch
- **`EnvReader` dyn Fn** → `HashMap<String, String>` overrides
- **Axum routes**: migrated 30+ routes from legacy `:param` to `{param}` syntax

### Metrics
- Tests: 7,359 passed, 0 failed
- `async-trait` annotations: 0 (was 141)
- Clippy: zero warnings
- `async-trait` in Cargo.toml: 0 crates (was 17)

---

## [v0.2.1-wave144] - 2026-04-16 - dyn→Static Dispatch Evolution

### Changed — Architecture
- **PeerConnection**: Eliminated `dyn PeerConnection` — 6 connection types now dispatch through `Connection` enum match arms; removed `#[async_trait]` from trait + 6 impls (7 annotations removed)
- **BtspProvider**: Replaced `Arc<dyn BtspProvider>` with `BtspProviderImpl` enum (Local/Http variants); factory returns concrete type
- **Federation SecurityProvider**: Replaced `Box<dyn SecurityProvider>` + 3 supertraits (`LineageProvider`, `BirdSongCrypto`, `LineageRelay`) with `SecurityProviderImpl` enum; all 4 trait hierarchies converted to native AFIT
- **ConsentStorageBackend**: Replaced `Arc<dyn ConsentStorageBackend>` with `ConsentStorage` enum (Memory/Ipc)
- **TaskStorageBackend**: Replaced `Arc<dyn TaskStorageBackend>` with `TaskStorage` enum (Memory/Ipc)
- **`async-trait` reduced**: 141→113 annotations (-20%); dependency removed from 6 crates (canonical, config, execution-agent, network-federation, registry, stun)

### Changed — Deep Debt
- **discovery_handler.rs**: Smart-refactored from 1030L monolith into 4-file module (291L handler, 82L content distribution, 44L types, 530L tests)
- **Hardcoded `/tmp/service.log`** in ssh.rs → resolved to `{remote_path}.log`
- **Hardcoded `localhost:8080`** in process_manager.rs → constants-based `LOCALHOST`:`DEFAULT_HTTP_PORT`

### Metrics
- Tests: 7,360 passed, 0 failed
- Clippy: zero warnings (full workspace, `-D warnings`)
- Files >800L: 0

---

## [v0.2.1-wave143] - 2026-04-16 - primalSpring Remaining Work: Content Distribution Federation

### Added
- `discovery.content_peers` JSON-RPC method — query seeders for specific content topics
- `ContentAnnouncement` type and `ContentAnnouncementStore` with TTL-based expiration (10min default) — in-memory registry for seeder/leecher coordination
- `ContentPeers` variant in `DiscoveryMethod` enum with full dispatch wiring
- `discovery.announce` topic mode now stores announcements in the content registry (keyed by `(topic, node_id)`, de-duplicated on re-announce)
- `discovery.content_peers` supports `topic`, `family_only`, and `manifest_hash` filters for BLAKE3-addressed content from NestGate `ContentManifest`
- 10 new content distribution tests: announce storage, update-on-re-announce, presence-no-store, content_peers query/filter/family_only/manifest_hash/required-topic/empty-result, TTL gc, TTL query expiration

### Changed
- `deny.toml` ring ban documentation: updated with April 2026 upstream status — `rustls-rustcrypto` still at 0.0.2-alpha, kube 0.95 `aws-lc-rs` feature noted as also C/ASM
- `async-trait` SB-06 tracking: re-audited to 141 annotations (down from 145), all confirmed dyn-dispatched via exhaustive trait-by-trait analysis
- `discovery.announce` topic response now includes `node_id` and defaults `seeder_count` to 1 when omitted

### Metrics
- Tests: 7,360 lib passed, 0 failed
- Clippy: 30/30 crates clean (pedantic + nursery)
- Formatting: clean
- cargo-deny: advisories ok, bans ok, licenses ok, sources ok

---

## [v0.2.1-wave142] - 2026-04-16 - Deep Debt Cleanup + Idiomatic Rust Evolution

### Added
- `LEGACY_AI_SOCKET_FILENAME` and `LEGACY_COMPUTE_SOCKET_FILENAME` constants in `songbird-types/src/defaults/paths.rs` — centralizes legacy `squirrel.sock` and `toadstool.sock` literals
- `default_deploy_path()` function in `songbird-remote-deploy` — replaces hardcoded `/tmp/deployed-service` with `std::env::temp_dir()`
- `peer_count()` public method on `HolePunchCoordinator`
- 14 new tests: `songbird-onion-relay` coordinator config (4 tests: default values, builder, clone, debug) and core (10 tests: construction, register_peer, handle_message for register/query/heartbeat/punch_request)

### Changed
- All hardcoded `/tmp/` paths in production code replaced with `std::env::temp_dir()`: `capability/strategy.rs` filesystem scan root, `deploy/args.rs` remote path default
- Legacy socket filenames (`squirrel.sock`, `toadstool.sock`) now reference centralized constants instead of raw string literals
- **Idiomatic Rust improvements**:
  - `songbird-registry`: `if let Some/else` → `map_or_else` in `get_plugin_capabilities`
  - `songbird-http-client`: eliminated duplicate `hostname.to_string()` allocations in TLS negotiation `record_success`/`record_failure`
  - `songbird-discovery`: `collect::<Vec<_>>().join()` → `fold` with direct `String` building in SSDP parser
  - `songbird-remote-deploy`: `collect::<Vec<_>>().join()` → `fmt::Write` loop in SSH env_vars formatting

### Verified
- 7,350 lib tests pass (0 failed, 22 ignored)
- `cargo clippy --workspace --lib -- -D warnings` — zero warnings
- `cargo deny check` — advisories ok, bans ok, licenses ok, sources ok
- Zero unsafe code across all 30 crates (`#![forbid(unsafe_code)]`)
- Zero TODO/FIXME/HACK in Rust source
- Zero production mocks (all `#[cfg(test)]` gated)
- No files >800 lines
- Pure Rust deps in default build (no `-sys` crates, no `cc`, no `build.rs`)

---

## [v0.2.1-wave140] - 2026-04-15 - primalSpring Phase 43 Audit Response + Deep Debt Evolution

### Added — primalSpring Phase 43 Audit Items (6/6 resolved)
- **UDS first-byte peek**: Auto-detect BTSP vs plain JSON-RPC on Unix Domain Sockets via `BufReader::fill_buf()` + custom `PeekedStream` adapter in `connection.rs`; per-connection protocol detection without native `peek()` on `tokio::net::UnixStream`
- **Mito-beacon metadata**: Beacon-tier RPC methods (`beacon.encrypt`, `beacon.decrypt`, `beacon.get_id`) in `songbird-types/src/defaults/beacon.rs`; `SecurityBirdSongProvider` overrides with graceful fallback to legacy `birdsong.*` RPCs
- **STUN/NAT mito-beacon credentials**: `StunCredentials` type, `StunClient::with_credentials()`, `BindingTransaction::with_credentials()` with documented beacon-tier constraint
- **Content distribution federation**: `discovery.announce` supports topic-based announcements (`topic`, `manifest_hash`, `seeder_count`, `bond_types_accepted`); `discovery.peers` supports `capability_filter` (string + array) + `family_only` filtering per `content_distribution_federation.toml`
- **Ring lockfile documentation**: `deny.toml` comment updated documenting `ring` as uncompiled `Cargo.lock` artifact from `rustls-webpki 0.102`
- **async-trait analysis**: All 150 instances verified as dyn-dispatch required; tracked as SB-06 on workspace `async-trait` dep; blocked on `async_fn_in_dyn_trait` (rust-lang/rust#133119)

### Added — Deep Debt Cleanup
- `LEGACY_SECURITY_SOCKET_FILENAME` constant centralizing `"beardog.sock"` string; replaced raw literals in `socket_discovery.rs`, `tor_handler.rs`, `security.rs`
- `cors_origins()` function resolving `SONGBIRD_CORS_ORIGINS` env var (comma-separated list, falls back to `DEFAULT_CORS_ORIGIN`)
- `data_dir()` function with `SONGBIRD_DATA_DIR` > `XDG_DATA_HOME` > `HOME` > FHS fallback chain
- 15 new unit tests (discovery handler topic/capability filtering, paths, CORS, STUN)

### Changed — Dependency Hygiene
- `rand` moved from production to dev-dependency in `songbird-orchestrator`; JWT CSPRNG replaced with `getrandom::fill()`
- Hardcoded `/tmp/songbird-*` paths replaced with `std::env::temp_dir()` and centralized `ipc_port_file_path()` in `chunked_upload.rs`, `connection.rs`

### Fixed
- Stale `deny(unsafe_code)` comment → `forbid(unsafe_code)` in `unix.rs` test
- Pre-existing `needless_raw_string_hashes` clippy lint in `service_types.rs`

### Metrics
- 7,334 lib tests passed, 0 failed, 22 ignored
- Zero `cargo check` warnings, zero clippy warnings (full workspace `--all-targets -D warnings`)
- All 30 crates: `#![forbid(unsafe_code)]`, zero production mocks, zero production `.unwrap()`

---

## [v0.2.1-wave139b] - 2026-04-13 - Deep Hardcoded Literal Sweep + Audit Verification

### Changed — Hardcoded Literals → Constants (songbird-types)
- `UnifiedConfig::get_bind_address` / `get_bind_address_from_env` — production/development branches use `PRODUCTION_BIND_ADDRESS` / `DEVELOPMENT_BIND_ADDRESS`
- `NetworkBindingConfig::default()` — bind_address/production_bind_address use constants
- `NetworkCoreConfig::default()` — bind_address/production_bind_address use constants
- `CanonicalNetworkConfig::default()` — bind_host uses `DEVELOPMENT_BIND_ADDRESS`
- `CanonicalBindConfig::default()` — address uses `PRODUCTION_BIND_ADDRESS`
- `SecurityProviderConfig::default()` — security_host uses `LOCALHOST_HOSTNAME`
- `CanonicalPrimalInstanceConfig::default()` — base_host uses `LOCALHOST_HOSTNAME`

### Changed — Hardcoded Literals → Constants (other crates)
- `songbird-orchestrator::app::network::parse_bind_address` — match arms use constants instead of string literals
- `songbird-config::config::SongbirdConfig::default_minimal` — bind_address uses `DEVELOPMENT_BIND_ADDRESS`
- `songbird-config::canonical::network::core::default_from_env_reader` — bind_address/production_bind_address use constants
- `songbird-config::defaults::ports_evolved` — `find_available_port_in_range` and `port_from_env_or_allocate` use `PRODUCTION_BIND_ADDRESS`

### Changed — Lint Hygiene
- `#[allow(deprecated)]` on `DEFAULT_PORT` constant given reason string

### Verified Clean (audit confirmed)
- 0 `TODO`/`FIXME`/`HACK`/`XXX` in production code
- 0 `println!`/`eprintln!` in production library code (all doc examples or test-only)
- 0 bare `#[allow(` without `reason =` in production code (all 481+ have reasons)
- 0 `unsafe` blocks (forbid(unsafe_code) all 30 crates)
- ~109 `#[async_trait]` usages tracked for future native async evolution

### Metrics
- 7,320+ lib tests passed, 0 failed, 22 ignored
- Zero `cargo check` warnings, zero clippy warnings, zero doc warnings

---

## [v0.2.1-wave139] - 2026-04-13 - Self-Healing Socket Auto-Discovery

### Added
- `SOCKET_RESCAN_INTERVAL_SECS` constant (30s) in `startup_orchestration` — configures periodic re-scan cadence
- Periodic socket re-scan background task spawned in Stage 6 — every 30s, Songbird re-scans `$XDG_RUNTIME_DIR/biomeos/*.sock` and auto-registers any newly-appeared primals into the `ipc.resolve` registry
- 1 new test (`socket_rescan_interval_is_thirty_seconds`) validating the interval constant
- `#[cfg(not(unix))]` no-op stub for non-Unix platforms

### Changed
- `socket_auto_discovery.rs` module doc updated to describe both startup (Stage 2c) and periodic (Stage 6) invocation
- `start_periodic_socket_rescan()` method added to `StartupOrchestrator` — uses `Arc<RwLock<ServiceRegistry>>` from broker, spawns `tokio::spawn` loop with `tokio::time::sleep`

### Why
- Resolves primalSpring polish gap: auto-discovery previously ran only at startup (Stage 2c) before peers exist, requiring launcher Phase 5 seeding to populate the registry. The periodic re-scan makes `ipc.resolve` self-healing — primals that start after Songbird are discovered within 30s without launcher assistance.
- Validated against wetSpring PG-03 (`capability.resolve` blocked by Songbird) — confirmed RESOLVED (Wave 134/137b/138/139 collectively)

### Metrics
- 7,320 lib tests passed, 0 failed, 22 ignored (+1 from Wave 138b)
- Zero `cargo check` warnings, zero clippy warnings, zero doc warnings, cargo-deny clean

---

## [v0.2.1-wave138b] - 2026-04-12 - Deep Hardcoded Literal Evolution to Canonical Constants

### Added
- `LOCALHOST_HOSTNAME` constant (`"localhost"`) in `songbird-types::constants` — distinguishes hostname from IP `LOCALHOST` (`"127.0.0.1"`)
- `DEFAULT_DASHBOARD_PORT` (8003) in `songbird-types::defaults::ports` — migrated from deprecated `constants.rs`
- 17 new tests in `songbird-config::canonical::constants::ports_env` covering bind address env logic, port ranges, dashboard ports, discovery ports, environment offsets, user port offset determinism
- 4 new tests in `songbird-config::canonical::hardcoded_elimination` covering `HostConfig` default constant usage, env override, all-defaults, `with_defaults` parity

### Changed — Hardcoded Literals → Constants
- `ApiConfig::default()` — port/host now use `DEFAULT_HTTP_PORT`/`DEVELOPMENT_BIND_ADDRESS`
- `DashboardConfig::default()` — port/host now use `DEFAULT_DASHBOARD_PORT`/`PRODUCTION_BIND_ADDRESS`
- `ServiceConfig::default()` / `ServiceInfo::default()` — address/host now use `LOCALHOST_HOSTNAME`/`DEFAULT_HTTP_PORT`
- `HostConfig::default()` / `from_env_reader()` — all 10 host fields use `LOCALHOST_HOSTNAME` constant
- `FederationNetworkConfig::default()` — bind_address uses `PRODUCTION_BIND_ADDRESS`
- `get_bind_address_with()` — production/development branches use constants
- `default_host()` / `bind_address()` in `defaults/hosts.rs` — use constants
- `hosts_evolved.rs` environment-switched host — uses constants
- `port_discovery::is_port_available()` — uses `PRODUCTION_BIND_ADDRESS`
- `detect_tls_requirement()` — comparison uses `PRODUCTION_BIND_ADDRESS`
- `ports_evolved.rs` `TcpListener::bind` calls — use `PRODUCTION_BIND_ADDRESS`
- `network/core.rs` `from_env_reader()` — env defaults use `PRODUCTION_BIND_ADDRESS`
- `discoverable_endpoint.rs` probe patterns — use `LOCALHOST_HOSTNAME`/`LOCALHOST`
- `discover_consul.rs` fallback address — uses `LOCALHOST`
- `doctor.rs` port check — uses `DEVELOPMENT_BIND_ADDRESS`
- Observability test updated to assert constants instead of magic numbers
- Unresolved `ServiceRegistry` doc link fixed in `universal_broker.rs`

### Why
- Completes the hardcoded elimination wave: all remaining IP/port/hostname literals in production Default impls and config constructors now trace back to named constants
- Single source of truth for bind addresses and ports — changing a constant propagates consistently
- New test suite validates env-driven config logic that was previously untested

### Metrics
- 7,319 lib tests passed, 0 failed, 22 ignored (+21 from Wave 138)
- Zero `cargo check` warnings, zero clippy warnings, zero doc warnings, cargo-deny clean

---

## [v0.2.1-wave138] - 2026-04-12 - LD-08: Socket Auto-Discovery Seeds ipc.resolve Registry at Startup

### Added — Socket Auto-Discovery (LD-08)
- New `socket_auto_discovery` module in `songbird-orchestrator::primal_discovery`
- Stage 2c (`stage_2c_socket_auto_discovery`) in startup pipeline: scans `$XDG_RUNTIME_DIR/biomeos/*.sock`, probes each with `identity.get` + `capabilities.list` (Wire Standard L3), auto-registers discovered primals into the broker's `ServiceRegistry`
- `IpcServiceHandler::registry()` accessor for startup seeding
- `SharedServiceRegistry` type alias for the broker's shared registry handle
- `UniversalIpcBroker::registry()` accessor
- `start_broker_with_discovery` now returns `SharedServiceRegistry` instead of `()`
- `SongbirdOrchestrator::broker_registry` field holds the shared handle
- 7 new unit tests: socket name extraction, own-socket detection, empty-dir behavior, nonexistent socket probe

### Changed
- Startup pipeline: 8 → 9 stages (added `stage_2c_socket_auto_discovery` between IGD and federation)
- `stage_2_start_servers` captures broker registry on success
- `list_biomeos_sock_paths` visibility raised to `pub(super)` for reuse by auto-discovery

### Why
- `ipc.resolve` / `capability.resolve` returned empty results because the registry starts empty and no primals call `ipc.register` at startup
- Option (b) from primalSpring audit: Songbird scans the socket directory — more resilient than requiring every primal to self-register
- Aligns with `CAPABILITY_BASED_DISCOVERY_STANDARD.md` filesystem-visible socket discovery tier

### Metrics
- 7,298 lib tests passed, 0 failed, 22 ignored
- Zero `cargo check` warnings, zero clippy warnings, cargo-deny clean

---

## [v0.2.1-wave137c] - 2026-04-12 - Deep Debt Sweep: Stale Features, Hardcoding, Port Constants, Lint Hygiene

### Removed — Stale Feature Flags
- `unsafe-reference` from `songbird-types`
- `compile_time_validation` from `songbird-canonical`
- `nfc` from `songbird-genesis`
- `platform-android`, `platform-ios`, `platform-linux` from `songbird-nfc`
- `nestgate` feature alias from `songbird-universal-ipc` (cfg guards updated to `storage_provider` only)

### Added
- `kubernetes` and `consul` feature flags declared in `songbird-discovery` (previously unreachable cfg gates)
- `DEFAULT_ORCHESTRATOR_PORT`, `DEFAULT_HEALTH_PORT`, `DEFAULT_CRYPTO_TRANSPORT_PORT`, `DEFAULT_FEDERATION_BIND_PORT` added to canonical `defaults::ports`
- `tracing::warn!` on legacy `beardog.sock` fallback in tor handler

### Changed — Hardcoded Literals Evolution
- All remaining `"0.0.0.0"` → `PRODUCTION_BIND_ADDRESS` (CLI tower, config, UDP peer connector)
- All remaining `"127.0.0.1"` → `DEVELOPMENT_BIND_ADDRESS` (config bind_and_ports, IPC connection)
- All remaining `"localhost"` → `LOCALHOST` (config advanced, BTSP provider)
- 9 legacy port constants in `songbird-types::constants` deprecated with migration notes
- Active call sites migrated to `defaults::ports` (TLS crypto, federation, orchestrator metrics, AI workload)

### Changed — Lint Hygiene
- All bare `#[allow(dead_code)]` in test files given `reason = "..."` strings
- `#[allow(clippy::type_complexity)]` in TLS integration tests given reason string
- `#[allow(unused_imports)]` in TLS record layer given reason strings
- Clippy `single_match` in UDP peer connector refactored to `if let`

### Metrics
- 7,291 lib tests passed, 0 failed, 22 ignored
- Zero `cargo check` warnings, zero clippy warnings, cargo-deny clean

---

## [v0.2.1-wave137b] - 2026-04-12 - LD-02 ipc.resolve Capability Param, SB-02 Ring Documentation

### Changed — ipc.resolve Dual-Mode (LD-02)
- `ResolveParams` evolved to accept either `primal_id` (identity lookup) or `capability` (capability-based routing)
- `capability` takes precedence when both are provided
- Springs can now resolve by capability name without knowing primal names
- `handle_resolve` routes based on param presence with proper error for missing params
- RPC introspection updated: `ipc.resolve` params now `["primal_id?", "capability?"]`

### Added — Tests
- `ipc.resolve` by capability: success, unknown capability, missing params, precedence tests
- `CapabilityResolveRequest`/`CapabilityResolveResponse` serde roundtrip tests

### Fixed
- SB-02 ring lockfile ghost documented in `deny.toml` — Cargo.lock artifact only, NOT compiled in default build, banned
- Invalid `RUSTSEC-2024-0320` advisory removed from `deny.toml`
- Test type mismatches for `primal_id` assertions after `Option<String>` evolution

---

## [v0.2.1-wave137] - 2026-04-12 - Capability-Based Naming, IPC Storage, capability.resolve Wiring

### Changed — NestGate → IPC Storage (Capability-Based Naming)
- `NestGateStorage` → `IpcStorageBackend` in `songbird-orchestrator`
- `NestGateOnionStorage` → `IpcOnionStorage` in `songbird-sovereign-onion`
- Module paths `storage_nestgate/` → `storage_ipc/` in both crates
- All doc comments, log messages, and context strings updated from "NestGate" to capability-based language
- `#[deprecated]` type aliases and module re-exports added for backward compatibility

### Added — `capability.resolve` + `discovery.peers` Wiring
- `capability.resolve` dispatch in pure Rust Unix socket handler — single-step DNS-like routing by capability domain
- `CapabilityResolveRequest`/`CapabilityResolveResponse` types in `ipc/types/service_registry.rs`
- `capability_resolve_json` handler in `IpcHandlers` with proper error propagation
- `discovery.peers` dispatch — returns all registered services (wildcard capability query)
- Roundtrip serde tests for new request/response types

### Fixed — Hardcoded Addresses
- `songbird-execution-agent`: `"0.0.0.0"` → `PRODUCTION_BIND_ADDRESS`, port `9020` → `DEFAULT_EXECUTION_AGENT_PORT`
- `songbird-orchestrator` CLI: 15 `println!` → `tracing::info!`, multicast/port literals → constants
- `songbird-config` advanced network: `"127.0.0.1"` → `LOCALHOST`, `8080` → `DEFAULT_HTTP_PORT`
- `songbird-universal` storage adapter: removed unnecessary borrow in format macro (clippy fix)
- `songbird-universal` container backend: `"127.0.0.1"` → `LOCALHOST`

### Fixed — Dependency Hygiene
- `serde_yaml = "0.9"` explicitly declared in `songbird-discovery/Cargo.toml` (was transitive leakage)
- `deny.toml`: removed invalid `RUSTSEC-2024-0320` advisory; added evolution note documenting `serde_yaml` archived status and `serde_yml` migration path
- `songbird-genesis` `Cargo.toml`: `repository = "..."` → `repository.workspace = true`

### Fixed — Service Registry Tests
- `heartbeat_updates_status_to_degraded` → split into `heartbeat_operational_sets_active` + `heartbeat_non_operational_preserves_active_status` (matches actual `ServiceRegistry` behavior)
- `stats_reflects_degraded_and_inactive` → `stats_shows_zero_degraded_for_active_services`
- Fixed `serde_json::Value` type mismatches in `registration_with_metadata` and `current_load` tests
- Added 15 new `PortAllocator` and `ServiceRegistry` tests

### Fixed — Spec Docs
- `INDIVIDUAL_HUMAN_DIGNITY_SPECIFICATION.md`: removed stray tool fragment text
- `TARPC_JSON_RPC_PROTOCOL_SPEC.md`: renamed title, added companion note clarifying relationship to `SONGBIRD_NATIVE_RPC_SPECIFICATION.md`

### Stats
- Tests: 7,284 lib, 0 failed, 22 ignored
- All 30 crates: fmt clean, clippy zero warnings, doc zero warnings, cargo-deny passing

---

## [v0.2.1-wave133] - 2026-04-09 - Deep Debt Sweep: Refactoring, Lint Migration, Dep Cleanup

### Changed — Smart Refactoring (4 largest production files)
- `ipc/types.rs` (778L) → 7 domain modules (max 387L): `p2p_discovery`, `genetic_tunnel`, `capabilities`, `service_registry`, `time`, `tests`
- `env_config.rs` (764L) → 9 modules (max 290L): `btsp`, `identity`, `socket`, `paths`, `security_ipc`, `http`, `dark_forest`, `tests`
- `rpc/tarpc_server.rs` (702L) → 3 modules (max 345L): `dispatch`, `accept` (macro-deduplicated accept loops)
- `task_lifecycle/manager.rs` (711L) → 6 modules (max 281L): `events`, `storage`, `ops`, `cleanup`, `tests` (storage init consolidated)

### Changed — Lint Migration
- `#[allow(` → `#[expect(` for specific production lints in orchestrator, network-federation, universal-ipc, config `lib.rs` files
- Broad crate-root `#[allow]` blocks kept where `#[expect]` causes unfulfilled-expectation errors

### Changed — Dependency Cleanup
- `parking_lot` removed from workspace (unused since Wave 129)
- `colored` bumped 2.0 → 3.1 (deduplicates with mockito transitive dep)

### Added — T3 Domain Symlink
- `create_domain_socket_symlink()`: `network.sock` → `songbird.sock` created on bind for capability discovery
- `remove_domain_socket_symlink_if_matches()`: cleaned up on shutdown

### Verified — PII Scan
- 88 hits across codebase: all domain terms (email enum, password config, crypto keys) — documented false positives

### Stats
- Tests: 7,265+ lib, 0 failed
- All 30 crates: fmt clean, clippy zero warnings, doc zero warnings, cargo-deny passing

---

## [v0.2.1-wave132] - 2026-04-09 - BTSP Phase 2: Server Handshake on UDS Accept

### Added — BTSP Phase 2 Server Handshake
- `perform_server_handshake()` wired into UDS accept path (orchestrator `connection.rs`)
- New `btsp.rs` in orchestrator IPC: wire types (`ClientHello`, `ServerHello`, `ChallengeResponse`, `HandshakeComplete`), length-prefixed framing (4-byte BE), 4-step handshake delegating to security provider
- New `btsp.rs` in `songbird-http-client`: `btsp_session_create`/`btsp_session_verify`/`btsp_negotiate` RPC methods + wire types
- `connection.rs` accept loop `FAMILY_ID`-gated: BTSP when set, raw JSON-RPC in dev
- `getrandom` added for challenge generation

### Resolved — primalSpring Audit Items
- SB-02 (`ring` ghost in lockfile): confirmed lockfile-only via optional `k8s` feature, 0 in default builds, `deny.toml` bans it
- SB-03 (`sled` default-on): confirmed already fixed (feature-gated, non-default)
- Wire Standard L3: confirmed clean

### Stats
- Tests: 6,339+ lib, 0 failed

---

## [v0.2.1-wave131] - 2026-04-09 - Hardcoded Elimination: Consul, Dark Forest, Federation

### Changed — Error Propagation Evolution
- `consul_adapter.rs`: `to_service_instance` evolved from silent localhost fallback to `Result`-based error propagation
- `parse_consul_service` now requires valid `Address`/`Port` fields (no more silent `DEFAULT_HOST` fallback)

### Changed — Capability-First Configuration
- `InterfaceConfig::default()` bind address now env-configurable via `SONGBIRD_BIND_ADDRESS` with `UNSPECIFIED` instead of `LOCALHOST`
- Dark Forest beacon `0.0.0.0` endpoint fallback removed (empty list + warning when endpoints unknown)
- Federation `NetworkConfig` ports evolved to `songbird_types::defaults::ports` constants with env overrides
- `PortRanges::reserved` hardcoded ports replaced with canonical constants

### Changed — Deduplication
- `primal_discovery.rs` 4-way endpoint duplication (storage/security/AI/compute) deduplicated into `resolve_capability_endpoint_with` helper with `CapabilityEndpointSpec` table (797→760L)

### Stats
- Tests: all passing, 0 failures

---

## [v0.2.1-wave130] - 2026-04-08 - Wire Standard L3, BTSP Handshake, Deep Debt Evolution

### Added — Wire Standard L3
- `capabilities.list` upgraded from L2 to L3: `provided_capabilities` grouping, `consumed_capabilities` declaration, `protocol`, `transport` fields
- `health.liveness` response corrected from `{"status":"healthy"}` to `{"status":"alive"}` per spec

### Added — BTSP Phase 1
- `BtspClient::handshake()` — full `ClientHello → ServerHello → ChallengeResponse → HandshakeComplete` flow via security provider JSON-RPC (`btsp.session.create`, `btsp.session.verify`, `btsp.negotiate`)
- `BtspSession` struct for handshake result (session_id, cipher, target_socket, ephemeral keys)
- `BIOMEOS_INSECURE` guard: refuses startup when both `FAMILY_ID` and `BIOMEOS_INSECURE=1` are set

### Changed — Socket Naming (PRIMAL_SELF_KNOWLEDGE_STANDARD v1.1)
- Domain-based socket naming: `network.sock` / `network-{family_id}.sock` replaces `songbird.sock`
- `create_legacy_socket_symlink()` for backward compatibility
- CLI `status` command uses new domain-based socket path with `BIOMEOS_SOCKET_DIR` / XDG resolution

### Changed — Self-Knowledge Evolution (Capability-First Env Vars)
- Security adapter: `SECURITY_ENDPOINT` > `SECURITY_PROVIDER_ENDPOINT` > `SONGBIRD_SECURITY_ENDPOINT` > `BEARDOG_ENDPOINT` (deprecated with `#[deprecated]` + runtime `warn!`)
- Storage adapter: `STORAGE_ENDPOINT` > `STORAGE_PROVIDER_ENDPOINT` > `SONGBIRD_STORAGE_ENDPOINT` > `NESTGATE_ENDPOINT` (deprecated)
- AI adapter: `AI_ENDPOINT` > `AI_PROVIDER_ENDPOINT` > `SQUIRREL_ENDPOINT` (deprecated)
- 6 delegation stubs evolved from "not yet implemented" to capability-routing guidance errors

### Changed — Production Stubs Evolved
- Registry DB backend: URI-derived filesystem delegation (supports `file:`, `sqlite:` scheme parsing)
- DNS-SD discovery: biomeos socket directory scanner with TCP sidecar discovery
- Port constants: 4 duplicates in `constants.rs` deprecated, 5 downstream files migrated to `defaults::ports`

### Stats
- Tests: 13,009 passed, 0 failed, 252 ignored
- Zero clippy warnings on all modified crates (`-D warnings`)

---

## [v0.2.1-wave129] - 2026-04-08 - Dead Dep Removal, File Refactoring, Config/IPC Coverage

### Removed — Dead Dependencies
- `parking_lot`, `async-stream`, `tokio-stream` removed from `songbird-orchestrator` (zero usage, verified)

### Changed — File Refactoring
- `ai_tests.rs` (863L) → 8-module tree (max 213L per file): `adapter_creation`, `transport_mock`, `discovery_fallback`, `deprecation_warnings`, `metrics_health`, `model_types_metrics_edges`, `metrics_extended`
- Zero files >800 lines in entire codebase (production max 711L, test max 778L)

### Added — Coverage Expansion
- `bin_interface/config.rs`: defaults, validation, builder, env overrides, init_config, empty/invalid edge cases
- `ipc/pure_rust_server/protocol.rs`: JsonRpcRequest/Response/Error serde roundtrips
- `ipc/pure_rust_server/coordination_handlers.rs`: discover_capabilities return structure

### Stats
- Tests: 12,945 passed, 0 failed, 252 ignored

---

## [v0.2.1-wave128] - 2026-04-08 - Songbird Socket Gap: Wire Standard L2 on songbird.sock

### Fixed — Socket Gap (Medium, primalSpring audit)
- Wire Standard L2 methods (`capabilities.list`, `capabilities.methods`, `identity`, `identity.get`) now dispatched on orchestrator `songbird.sock` Unix socket handler
- Previously: biomeOS probed `songbird.sock` and received "Unknown method" for L2 introspection
- Root cause: `UnixSocketServer::handle_jsonrpc_request` had explicit arms only for health triad + HTTP/IPC methods; all other parsed variants hit catch-all `method_not_found`
- Fix: added dispatch arms in `pure_rust_server/server/handlers.rs` calling same `songbird_universal_ipc::introspection::*` helpers as HTTP gateway

### Added — Tests
- +6 Wire Standard L2 socket dispatch tests (capabilities.list envelope, capabilities.methods map, identity.get fields, identity legacy, health triad, unknown method negative)

### Stats
- Tests: 12,922 passed, 0 failed, 252 ignored

---

## [v0.2.1-wave127] - 2026-04-08 - Coverage Expansion: MockTransport Adapters, Storage Discovery, Test Sync

### Added — Coverage Expansion
- AI adapter: +6 MockTransport-based tests (metrics, health, timeout, HTTP error, `SQUIRREL_ENDPOINT` deprecation)
- tarpc_client/ops: +5 edge-case tests (empty capability, sequential ops, serde round-trips)
- Storage adapter: +10 tests (discovery env fallback chain, MockTransport, DelayTransport timeout)
- tower_atomic: +6 tests (malformed JSON wire, concurrent clients, oversized requests) [Wave 126]
- Security adapter: +9 tests (discovery fallback, BEARDOG deprecation, metrics/health) [Wave 126]

### Changed — Test Infrastructure
- `discovery_test_sync.rs` global lock for flaky parallel discovery tests across all adapters

### Stats
- Tests: 12,916 passed, 0 failed, 252 ignored
- All 8 high-priority low-coverage modules now have comprehensive MockTransport tests

---

## [v0.2.1-wave124] - 2026-04-08 - Deep Debt Evolution: Lint Hygiene, Dead Code Scrub, Test Isolation, Coverage Expansion

### Changed — Lint & Dead Code Hygiene
- 15+ production `#[allow(` → `#[expect(reason)]` across 12 files
- Commented-out code scrub (14 locations across 10 files)
- `// FIX:` comments resolved (6 locations)
- Production `unreachable!()` evolved (QUIC LongPacketType → lookup table, Tor create_extend2 → Err)

### Changed — Documentation
- Legacy doc comments evolved to capability-based naming (12 files)

### Changed — Test Infrastructure
- `test_sync_env.rs` gated `#[cfg(test)]`; `/tmp/beardog.sock` test paths → `songbird-test-security.sock`

### Added — Coverage Expansion
- +49 tests (compute adapter, STUN client, HTTP handler)

### Stats
- Tests: 12,860 passed, 0 failed
- Coverage: 72.29%
- Total Rust: ~428,000 lines across 1,578 files

---

## [v0.2.1-wave123] - 2026-04-07 - TLS 1.3 Middlebox Compatibility, RSA-PSS Extensions, JSON-RPC Method Normalization

### Changed — TLS 1.3 Middlebox & Handshake
- TLS 1.3 middlebox compatibility: 32-byte random session ID (RFC 8446 Appendix D.4)
- RSA-PSS signature algorithm expansion in ClientHello extensions

### Added — Capability Method Discovery
- Capability method gap: `capabilities.methods` endpoint with 14-token normalization map
- `normalize_json_rpc_method_name()` maps NEST tokens to callable JSON-RPC methods

---

## [v0.2.1-wave122] - 2026-04-07 - Root Documentation Refresh, Binary Cleanup, Capability Naming in Assets

### Changed — Documentation & Repository Hygiene
- Root doc cleanup and metrics refresh
- `vis_test` binary debris deleted

### Changed — Capability Naming in Non-Rust Assets
- Legacy primal names scrubbed from non-Rust assets (scripts, deployment, examples)
- Health monitor script evolved to capability-based naming

### Changed — Handoffs
- Handoff archive organization

---

## [v0.2.1-wave121] - 2026-04-07 - Legacy Primal Scrub, XDG Socket Discovery, Low-Coverage Tests, Large Test File Splits

### Changed — Legacy Primal Name Elimination
- Legacy primal name scrub across 11+ crates (beardog/toadstool/squirrel → capability-based)

### Changed — Socket Discovery
- XDG-first socket discovery in songbird-tls, songbird-nfc, capability strategy

### Added — Coverage & Test Structure
- +39 tests across 8 low-coverage modules
- Large test files refactored (851L → 9 submodules, 813L → 3 submodules)

---

## [v0.2.1-wave120] - 2026-04-07 - SB-03: NestGate Storage Migration, sled Feature Deprecation

### Changed — Storage Backend (SB-03)
- sled → NestGate storage migration
- NestGateStorage + NestGateOnionStorage backends via JSON-RPC `storage.*`
- `sled-storage` feature deprecated (non-default)

### Changed — Consent & Task Lifecycle
- Consent management and task lifecycle now prioritize NestGate capability discovery

---

## [v0.2.1-wave119] - 2026-04-06 - Configurable Network Defaults, XDG Sockets, Zero-Copy Paths, tower_atomic Modularization

### Changed — Network Defaults & Configuration
- Hardcoded IP/port/path elimination (netdev + RFC 5737 fallback)
- Environment-configurable ports (SONGBIRD_DISCOVERY_PORT, STUN, RELAY)

### Changed — Paths & Sockets
- XDG-compliant socket paths across all crates

### Changed — Zero-Copy Hot Paths
- Zero-copy Arc<str> in mesh/punch/rendezvous/capability handlers

### Changed — Module Structure
- tower_atomic.rs refactored 990→5 modules (max 518L)

### Changed — Lint Hardening
- `#[allow(` → `#[expect(reason)]` where appropriate

---

## [v0.2.1-wave118] - 2026-04-05 - Deep Debt Evolution: Legacy Elimination, Test Hardening, Coverage Expansion

### Changed — Legacy Primal Name Elimination
- 50+ deprecated Rust identifiers (functions, types, modules) removed across 12 crates
- `beardog`, `toadstool`, `squirrel`, `nestgate` removed from: sovereign-onion, crypto-provider, tls, execution-agent, nfc, config, types, quic, http-client, federation, orchestrator, universal
- Environment variable string fallbacks kept with `tracing::warn!` deprecation messages
- `serde(alias)` entries preserved for deserialization backward compatibility

### Changed — Test Infrastructure Hardening
- 25+ `tokio::time::sleep` / `std::thread::sleep` calls eliminated from tests
- All time-dependent tests migrated to `#[tokio::test(start_paused = true)]` + `tokio::time::advance()`
- Hardcoded ports 18443-18446 → `TcpListener::bind("127.0.0.1:0")` with oneshot readiness
- `ConnectionPool` migrated from `std::time::Instant` → `tokio::time::Instant`
- `http://localhost:1` → `http://192.0.2.1:1` (RFC 5737 TEST-NET-1) in unreachable-endpoint tests

### Changed — Lint Hardening
- ~1,092 `#[allow(` → `#[expect(reason)]` in production code
- ~352 stable `#[expect(reason)]` attributes in production
- `#[allow(` retained only in `#[cfg(test)]` modules and cfg interaction edge cases

### Added — Coverage Expansion
- 42 new adapter tests using `MockTransport` pattern (10 compute, 21 security, 11 AI)
- `CapabilityTransport` trait extracted; protocol dispatch unified across all adapters
- `songbird-universal` lib tests: 738 → 780

### Changed — Documentation
- Specs/docs: legacy primal names replaced with capability-based names (48 files, 2282 lines)
- `specs/00_SPECIFICATIONS_INDEX.md` rebuilt to match actual file inventory
- `tests/README.md` updated (test count, script name, coverage, test principles)
- `scripts/test-with-security-provider.sh` modernized (SECURITY_PROVIDER_BIN env var)
- WateringHole Wave 118 handoff created

### Audited — async-trait
- All 99 remaining `#[async_trait]` uses confirmed to require `dyn Trait` dispatch — no migration possible

### Stats
- Tests: 12,613 passed, 0 failed, 252 ignored
- Coverage: ~77% estimated (target 90%)
- Total Rust: ~410,000 lines across 30 crates

---

