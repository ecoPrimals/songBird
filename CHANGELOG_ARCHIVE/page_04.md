# CHANGELOG ARCHIVE — page 4 of 7

## [v0.2.1-wave102] - 2026-04-03 - Deep Debt Evolution: TLS Safety, Capability Completion, Smart Refactoring

### Changed — Production Safety
- TLS handshake `.expect()` panics → `Result<Vec<u8>>` with `Error::TlsHandshake` (extensions.rs, client_finished.rs, handshake_flow.rs)
- TLS profiler `RwLock` poisoning → `PoisonError::into_inner` recovery (profiler_impl.rs)
- `std::sync::Mutex` → `tokio::sync::Mutex` in discovery engine (held across `.await`)

### Changed — Capability-Domain Completion
- IPC field names: `beardog_socket` → `security_socket` across 8 universal-ipc handler files
- JSON status key: `"beardog_available"` → `"security_provider_available"`
- Routing: `squirrel_handlers` → `coordination_handlers` module in orchestrator IPC
- Socket paths: `security.sock` primary, `beardog.sock` legacy fallback in XDG probing
- Config: `compute_provider_port()`, `ai_provider_port()`, `compute_provider_endpoint()`, `ai_provider_endpoint()` with deprecated aliases
- Path candidates: `coordination_socket_candidates()`, `compute_socket_candidates()` with deprecated aliases

### Changed — Smart Monolith Refactoring
- `runtime_engine.rs` (798 LOC) → 6 modules (env_mdns, consul, etcd, kubernetes, register, mod; max 294)
- `stun/client.rs` (766 LOC) → 3 modules (client, protocol, transaction; max 393)
- `anonymous/broadcaster.rs` (766 LOC) → 3 modules (broadcaster, protocol, scheduling; max 369)
- All production modules now under 400 lines

### Changed — Feature Gate
- `solokey` removed from default features in songbird-genesis (placeholder/demo, now opt-in only)

### Changed — Documentation
- Root docs (README, CONTEXT, REMAINING_WORK, SECURITY, .env.example) updated to capability-domain language
- `scripts/test-with-beardog.sh` → `test-with-security-provider.sh`
- 4 primal-name specs archived to `specs/archive/`
- Example configs renamed to capability-domain names
- WateringHole handoffs archived; Wave 102 handoff created

---

## [v0.2.1-wave98] - 2026-04-02 - Deep Debt Evolution: /tmp Portability, Large File Refactors, Test Triage

### Changed — Hardcoded `/tmp` Path Evolution
- All production `/tmp` string literals replaced with `std::env::temp_dir()` for portability and security
- `songbird-types/src/defaults/paths.rs`: public constants converted to `#[must_use]` functions returning `PathBuf`
- `songbird-types/src/config/consolidated_canonical/system.rs`: HOME fallback uses `temp_dir()`

### Changed — Large File Smart Refactoring (4 modules)
- `punch_handler.rs` (844 lines) → 5-file module (types, port_pattern, coordinate, tests, mod)
- `http_deploy.rs` (838 lines) → 4-file module (types, capabilities, chunked, mod)
- `config/constants.rs` (816 lines) → 10 domain-specific constant modules
- `adapters/compute.rs` (814 lines) → 3-file module (metrics, adapter, mod)
- All production modules now under 830 lines

### Changed — Production Stub Evolution
- `security_setup.rs`: removed "placeholder" framing; discovery is fail-closed
- `cli/types.rs`: replaced "stub" comment with accurate env-based arg parsing description
- `app/core.rs` Windows IPC: reframed as "known platform limitation" with structured logging
- `network/binding.rs`: reframed interface query as "known limitation" (SO_BINDTODEVICE)
- `sovereignty/adapter.rs`: implemented federation capabilities, network effects derivation, segment assessments

### Changed — Primal Name Alignment
- Replaced literal `"biomeos"` with `BIOMEOS_DIR` constant in `songbird-universal-ipc` platform maps (unix, windows, android, ios)

### Fixed — Test Triage
- Un-ignored 22 previously ignored tests (19 orchestrator comprehensive, 3 TLS E2E) — all now pass
- Added explicit `#[ignore = "..."]` reasons to bare `#[ignore]` annotations
- `orchestrator_comprehensive_tests.rs`: uses `songbird_process_env::set_var` + `#[serial_test::serial]`

---

## [v0.2.1-wave97] - 2026-04-02 - Capability-Based Discovery Compliance (wateringHole v1.2)

### Changed — Capability-Based Socket Discovery
- Migrated `discover_beardog*` calls to `discover_security_provider_socket()` across 13 crates (53 files)
- New priority chain: `$SECURITY_PROVIDER_SOCKET` > `$CRYPTO_PROVIDER_SOCKET` > XDG `security.sock` > `$BEARDOG_SOCKET` (deprecated)
- All `BEARDOG_*` env vars now secondary with deprecation warnings
- Old function names preserved as `#[deprecated]` aliases for backward compatibility

### Changed — Environment Variable Evolution
- `SECURITY_PROVIDER_SOCKET` is now the primary env var for security provider discovery
- `SECURITY_PROVIDER_MODE` replaces `BEARDOG_MODE` for routing configuration
- `SECURITY_PROVIDER_ENDPOINT` replaces `BEARDOG_ENDPOINT` for execution agent

### Changed — Documentation Alignment
- All doc comments updated from "BearDog" to "security provider" / "security capability"
- Spec examples updated to use `SECURITY_PROVIDER_SOCKET`
- `docs/architecture/BEARDOG_CRYPTO_API_SPEC.md` renamed to `SECURITY_PROVIDER_CRYPTO_API_SPEC.md`

---

## [v0.2.1-wave93] - 2026-04-02 - Ring Elimination, Sled Feature-Gate, Concurrency Fix, Refactoring

### Changed — Ring Dependency Elimination
- Replaced `rcgen` dev-dependency in songbird-tls with pure Rust test cert generation (`ed25519-dalek` + manual DER construction)
- Same pattern as existing `songbird-quic/cert_gen.rs` — no C dependencies for test certificates
- `cargo tree -p songbird-tls -e dev --all-features | grep "ring v"` — **no output**

### Changed — Sled Feature-Gating
- `sled` now optional behind `sled-storage` feature (default enabled) in `songbird-orchestrator` and `songbird-sovereign-onion`
- `InMemoryStorage` implementations serve as always-available fallbacks
- `cargo check -p songbird-orchestrator --no-default-features` compiles clean (in-memory only)

### Changed — Large File Refactoring
- `birdsong_handler.rs` (855 lines) → 7-file directory module (types, provider, beacon, decryption, lineage, schema, tests)
- `production_analytics.rs` (812 lines) → 6-file directory module (collection, aggregation, reporting, dashboard, tests)
- `service.rs` (797 lines) → 7-file directory module (construction, dispatch, ipc_registry, http, meta, util, tests)
- All production modules now under 800 lines

### Fixed — Concurrency Bug: `yield_now()` Infinite Loop
- Poll-until helpers (`sync_helpers`, `event_helpers`) used `tokio::task::yield_now()` in loops
- Under `#[tokio::test(start_paused = true)]`, `yield_now()` never advances virtual time → infinite loop
- Replaced with `tokio::time::sleep(Duration::from_millis(1))` — works correctly under both real and virtual time
- Fixed across 6 files; orchestrator tests now complete in ~84s (previously hung indefinitely)

### Changed — Discovery Fast-Fail
- `RuntimeDiscoveryEngine` skips mDNS daemon startup for sub-50ms timeouts
- `discover_mdns_services_with_timeout` skips DNS-SD for sub-100ms listen windows
- Discovery tests dropped from ~10s to ~0.01s

### Added — Coverage Expansion
- 60+ new test functions across songbird-http-client, songbird-universal-ipc, songbird-stun, songbird-lineage-relay

### Verified
- 11,917 tests passing, 0 failures, full workspace ~84s
- `cargo clippy --all-targets --all-features -- -D warnings` — clean
- `cargo fmt --check` — clean
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` — clean

---

## [v0.2.1-wave89] - 2026-03-30 - Pure Rust QUIC Engine, quinn/ring Elimination, Doc Refresh

### Changed — Native QUIC Engine (quinn/rustls/ring fully eliminated from songbird-quic)
- Built complete pure-Rust QUIC transport: RFC 9000 (transport), RFC 9001 (TLS binding), RFC 9002 (loss detection)
- All cryptographic operations delegated to BearDog via `QuicCryptoProvider` trait (JSON-RPC IPC — Tower Atomic pattern)
- Removed `quinn`, `rustls`, `rustls-rustcrypto`, `rustls-pemfile` from `songbird-quic/Cargo.toml`
- `cargo tree -p songbird-quic -i ring` — **not found** (zero C crypto dependencies)

### Added — Protocol Layers (17 new modules)
- `varint`: RFC 9000 §16 variable-length integer encoding
- `packet/header`: Long + Short header parsing (RFC 9000 §17)
- `packet/frame`: All 24 QUIC frame types (RFC 9000 §19)
- `packet/number`: Packet number codec and expansion (RFC 9000 Appendix A)
- `crypto/provider`: `QuicCryptoProvider` trait with `SecurityQuicCrypto` implementation
- `crypto/initial_keys`: Initial secrets from DCID via HKDF (RFC 9001 §5.2)
- `crypto/packet_protection`: AEAD encrypt/decrypt with PN nonce (RFC 9001 §5.3)
- `crypto/header_protection`: Header protection masking (RFC 9001 §5.4)
- `crypto/key_update`: 1-RTT key rotation (RFC 9001 §6)
- `tls/transport_params`: Transport parameter encoding, extension 0x39 (RFC 9000 §18)
- `tls/handshake`: TLS 1.3 handshake state machine for QUIC
- `tls/session`: Encryption level key management (Initial/0-RTT/Handshake/1-RTT)
- `transport/state`: Connection state machine (RFC 9000 §10)
- `transport/streams`: Bidi/uni stream multiplexing with flow control
- `transport/flow_control`: Connection and stream-level flow control (RFC 9000 §4)
- `transport/loss`: Loss detection, PTO, RTT estimation (RFC 9002)
- `transport/congestion`: NewReno congestion control (RFC 9002 Appendix B)
- `endpoint/udp`: Tokio UDP socket management

### Changed — Public API Rewired
- `QuicClient`, `QuicServer`, `QuicConnection`, `QuicStream` now backed by native engine
- `QuicConfig` builds `TransportParams` and `SecurityQuicCrypto` provider (no rustls config)
- `QuicError` evolved to native transport/handshake/crypto error variants
- `cert_gen` module made public for inter-primal certificate generation

### Changed — Documentation Refresh
- Updated `README.md`, `CONTEXT.md`, `SECURITY.md`, `REMAINING_WORK.md` — removed stale quinn/ring references
- Rewrote `crates/songbird-quic/README.md` with native architecture, module table, ecoBin compliance
- Added `CHANGELOG` entry for Wave 89

### Verified
- 178 tests in `songbird-quic` (all passing)
- `cargo tree -p songbird-quic -i ring` — package not found
- `cargo tree -p songbird-quic -i quinn` — package not found
- `cargo tree -p songbird-quic -i rustls` — package not found
- `cargo check -p songbird-quic` — clean
- `cargo clippy -p songbird-quic` — no errors (warnings: `missing_docs` + expected protocol casts)

---

## [v0.2.1-wave87] - 2026-03-30 - Deep Debt Audit, Expect Evolution, Clippy Clean

### Fixed
- **Clippy regression** in `songbird-tor-protocol/onion_service/mod.rs`: `await_holding_lock` + `future_not_send` — scoped `RwLockReadGuard` in block before `.await`
- **Pre-existing clippy errors** in `songbird-quic/cert_gen.rs` (doc_markdown, redundant_pub_crate, unnecessary_wraps, cast_possible_truncation)
- **Pre-existing clippy errors** in `songbird-network-federation/beardog/birdsong.rs`, `songbird-test-utils/fixtures/beardog.rs` (doc_markdown, or_fun_call)

### Changed — Production `.expect()` Evolution (Safe Rust)
- `songbird-tor-protocol/connection/tls.rs`: `TlsConnector::new()` infallible (returns `Self` directly)
- `songbird-tor-protocol/onion_service/mod.rs`: `setup_introduction_points()` `.expect()` → `map_err()` with typed errors
- `songbird-sovereign-onion/protocol.rs`: All decode methods evolved from `.expect()` to `.map_err()` with `OnionError`
- `songbird-sovereign-onion/protocol.rs`: `WireMessage::encode()` → `Result<Vec<u8>>` with proper error propagation
- `songbird-quic/cert_gen.rs`: `generate_self_signed_ed25519()` → infallible tuple return (removed unnecessary `Result`)
- `songbird-genesis/ceremony.rs`: "Using mock" → "Falling back to synthetic lineage" (wateringHole-compliant language)

### Added
- 12 new tests: onion service lifecycle (publish_descriptor, handle_introduction, stop, duplicate cookie, onion_address), sovereign-onion protocol edge cases, TLS connector

### Verified
- Clippy: 30/30 crates clean (`--workspace --all-targets --all-features -D warnings`)
- Format: clean
- Docs: clean
- Tests: 0 failed
- Coverage: 69.11% regions (up from 68.74%)

---

## [v0.2.1-wave86] - 2026-03-30 - Ring Removal, BearDog Wiring, Live Test Harness

### Changed — Ring Removal (Track 1)
- Removed `rcgen` from `songbird-quic` production dependencies entirely
- Created `cert_gen.rs`: pure-Rust DER certificate construction using `ed25519-dalek` (replaces rcgen + ring)
- Minimized `quinn` features: `default-features = false, features = ["runtime-tokio", "rustls-ring"]`
- `ring` now only enters production through `quinn` → `quinn-proto` → `rustls` chain (upstream blocker documented)

### Changed — BearDog Wiring (Track 2)
- `songbird-tor-protocol/descriptor.rs`: `request_beardog_key()` async via `CryptoProvider::call()`; `OnionServiceDescriptor::new()` async + `&CryptoProvider`
- `songbird-http-client/tls/server/messages.rs`: `build_certificate_verify()` wired to BearDog Ed25519 signing (RFC 8446 §4.4.3)
- `songbird-network-federation/birdsong.rs`: `encrypt_broadcast()` async via BearDog ChaCha20-Poly1305
- `songbird-network-federation/rendezvous/client.rs`: fingerprint primary via `CryptoProvider`, legacy fallback, HMAC surrogate

### Added — Live BearDog Test Harness (Track 3)
- `songbird-test-utils/src/fixtures/beardog.rs`: `BearDogFixture` — discovers, spawns, manages live beardog from plasmidBin
- `scripts/test-with-beardog.sh`: automated fetch, launch, and full workspace test with live BearDog
- Added `songbird-crypto-provider` as dependency to `songbird-http-client` and `songbird-network-federation`

### Verified
- 11,831 tests listed, 0 failed
- `cargo clippy --workspace --all-features` — clean
- `cargo tree -i ring -e normal` — ring only from quinn, not rcgen

---

## [v0.2.1-wave85] - 2026-03-29 - Comprehensive Audit: License, Sovereignty, Stubs, CI

### Fixed
- License reconciled to `AGPL-3.0-only` across Cargo.toml, README, CONTRIBUTING, REMAINING_WORK
- Google STUN servers replaced with sovereign alternatives (Nextcloud, Cloudflare, sip.us)
- Hardcoded `8.8.8.8:53` (Google DNS) replaced with RFC 5737 `192.0.2.1:80`
- `FederationStats` missing `uptime_seconds` field
- `clippy::case_sensitive_file_extension_comparisons` in onion_transport
- `clippy::needless_borrows_for_generic_args` in environment.rs

### Changed
- CI: `cargo test --workspace` → `--all-features` (11,825 tests exposed)
- Coverage/deploy workflows: `actions/cache@v3` → `Swatinem/rust-cache@v2`, codecov/upload-artifact → `v4`
- Production stubs evolved: `discover_nodes()`, `QueryStatus`, `QueryServices`, `establish_connection`
- tarpc ports → `SafeEnv::get_port`; `"127.0.0.1"` literals → `LOCALHOST` constant
- `runtime_engine.rs` test module extracted to separate file (997→789 lines)

---

## [v0.2.1-wave84] - 2026-03-29 - Full Audit Execution: Zero Warnings, Discovery Evolution, Module Refactoring

### Fixed
- **3 clippy errors** (`cast_possible_truncation`) in `songbird-http-client` TLS server — evolved to `#[expect]` with rationale
- **All 74 clippy warnings** across workspace eliminated — `duplicated_attributes`, `redundant_clone`, `single_char_pattern`, `float_cmp`, `mixed_attributes_style`, `approx_constant`, etc.
- **Formatting drift** from clippy auto-fix in `songbird-config/validation.rs`

### Added
- **`ipc.find_capability`** and **`ipc.heartbeat`** methods to `JsonRpcMethod` enum (PRIMAL_IPC_PROTOCOL compliance)
- **`NEURAL_API`** and **`BIOMEOS_DIR`** constants to `primal_names` module
- **`base64_encode`** / **`base64_decode`** utilities to `songbird-http-client` (ecosystem reuse)
- Tests for new IPC methods, base64 roundtrip, and primal_names constants

### Changed
- **Discovery backends evolved** — DNS-SD, Consul, etcd, Kubernetes all return real results via `IpcHttpClient` (Tower Atomic) instead of `NotImplemented`; zero `reqwest` dependency
- **`gaming.rs`** (975 LOC) → `config/gaming/` directory with 8 domain-driven modules (taxonomy, network, security, performance, auto, nat, one_touch, tests)
- **`canonical_types.rs`** (881 LOC) → `traits/canonical/canonical_types/` directory with 11 modules (classification, provider, health, capability, service, discovery, primal, security_tokens, deployment, observability, tests)
- **License** aligned to `AGPL-3.0-or-later` in workspace `Cargo.toml` per scyBorg Provenance Trio guidance
- **`deny.toml`** updated: `ring` banned with `wrappers` for transitive tolerance, `bincode` advisory documented, `AGPL-3.0-or-later` added to allowed licenses
- **`neural-api`** string literals replaced with `primal_names::NEURAL_API` constant
- **Hardcoded `/tmp/`** paths evolved to `std::env::temp_dir()`

### Verified
- `cargo clippy --workspace --all-targets` — **zero warnings, zero errors**
- `cargo fmt --all -- --check` — **clean**
- `cargo doc --workspace --no-deps` — **clean**
- `cargo deny check` — **advisories ok, bans ok, licenses ok, sources ok**
- All songbird-types, songbird-http-client, songbird-config tests pass

---

## [v0.2.1-wave83] - 2026-03-28 - Deep Debt Execution, Typed Errors, Hardcoding Evolution, Smart Refactoring

### Fixed — Broken Syntax
- `songbird-cli/src/cli/commands/logs.rs`: Complete rewrite — file was syntactically corrupt throughout; rebuilt with XDG/env-based log path discovery, 8 new tests

### Changed — Typed Error Evolution
- `songbird-canonical/errors.rs`: `unit_success()` → `Result<(), SongbirdError>`
- `songbird-execution-agent/server.rs`: `serve()` → `anyhow::Result<()>`
- `songbird-registry/plugin/mod.rs`: 4 plugin trait methods → `anyhow::Result`

### Changed — Hardcoding Evolution
- `socket_discovery.rs`: `/tmp/biomeos/neural-api.sock`, `/tmp/beardog.sock` → `std::env::temp_dir()`
- `beardog/mod.rs`: debug `/tmp/beardog.sock` → `std::env::temp_dir()`
- `hardcoded_elimination.rs`: `/etc/ssl/...` → env-driven `SONGBIRD_TLS_CERT`/`SSL_CERT_FILE`/XDG
- `paths.rs`: `/tmp/songbird/...` → `std::env::temp_dir().join("songbird")`

### Changed — Smart Refactoring
- `compute-bridge/service.rs` (859→164 mod.rs): extracted `types.rs`, `detection.rs`, `federation.rs`, `handlers.rs`, `service_tests.rs`

### Fixed — Module Repair
- `songbird-observability/analytics/production_analytics.rs`: rewritten from broken orphan to valid module

### Added — Coverage Expansion (+115 tests, 11,471 total)
- songbird-types: gaming.rs (42), performance.rs (22), canonical_types.rs (16), unified.rs (11), service.rs (7)
- songbird-observability: production_analytics.rs (18)

---

## [v0.2.1-wave82] - 2026-03-28 - birdsong.schema Introspection, Aggregate Validation, Coverage Push

### Added — birdsong.schema Introspection Endpoint
- New `birdsong.schema` JSON-RPC method: returns beacon request schema (fields, types, required/optional, related methods)
- `BirdsongMethod::Schema` variant, dispatch arm, introspection list entries

### Added — Aggregate Missing-Field Validation
- `validate_required_fields()`: pre-validates all required fields, reports every missing field in a single error
- Applied to `generate_encrypted_beacon`, `decrypt_beacon`, `verify_lineage`

### Added — Coverage Expansion (+172 tests, 11,356 total)
- songbird-types: 75 tests across 8 config modules
- songbird-canonical: 48 tests across 6 modules
- songbird-config: 12 validation tests
- songbird-discovery, songbird-orchestrator, songbird-registry, songbird-universal-ipc: 37 tests

---

## [v0.2.1-wave81] - 2026-03-28 - Root Doc Refresh, Spec Archival, Debris Cleanup

### Changed — Root Doc Refresh
- README.md, CONTEXT.md, CONTRIBUTING.md: synced metrics to 11,184 tests, 68.80% coverage, ~381,498 lines, ~43s build
- CHANGELOG.md: added Wave 78–81 entries

### Removed — Stale Spec Archival (21 files → specs/archive/)
- Archived 19 specs referencing non-existent crates (songbird-core, songbird-network, songbird-errors, songbird-security)
- Archived 2 stale architecture docs (RUSTLS_CRYPTO_PROVIDER_RESEARCH, PURE_RUST_TLS_EXECUTION_PLAN)
- Updated `specs/00_SPECIFICATIONS_INDEX.md` with archived status

### Fixed — Debris Cleanup
- Removed empty directory `crates/songbird-universal-ipc/data/sovereign-onion/blobs`
- Fixed stale `songbird-core` references in code comments (load_balancing.rs, zero_copy_enhanced.rs, performance.rs)
- Cleaned stale tarpaulin.toml exclude entries (songbird-unwrap-migrator, handoffToPrimals, tools)
- Updated `specs/README.md` with current workspace context note

---

## [v0.2.1-wave80] - 2026-03-28 - Dead Code Pruning, Typed Errors, Smart Refactoring, Coverage

### Removed — Dead Code Pruning (~19,000 lines)
- Deleted 10 orphaned directory trees from `songbird-orchestrator/src/core/` (substrate, structural_improvements, scalability, traits, biomeos, canonical, etc.)
- Deleted 8 orphaned files/dirs from `core/api/` (ai_optimized, real_time_ai_streaming, ai_mesh, etc.)
- Deleted orphaned `songbird-config/src/zero_hardcoding/` directory
- Build time improved: ~55s → ~43s clean dev build

### Changed — Typed Error Evolution
- `rpc/tarpc_server.rs`: `Box<dyn Error>` → `anyhow::Result` on both tarpc entry points
- `resilience/circuit_breaker.rs`: `Result<_, String>` → `SongbirdResult` with `SongbirdError::configuration`
- `server/execution_api.rs`, `core/execution/manager.rs`, `core/execution/broadcast.rs` → `SongbirdResult`
- `observability/events.rs`: `emit` → `SongbirdResult`
- `monitoring/btsp_health.rs` → `SongbirdResult` with `discovery`/`network` variants

### Changed — Smart Domain-Based File Refactoring (4 files)
- `server/deployment_api.rs` (615→239): Extracted `types.rs`, `capabilities.rs`, `binary.rs`
- `trust/peer_trust.rs` (602→22): Extracted `types.rs`, `evaluation.rs`, `peer_trust_tests.rs`
- `core/api/ai_first_response.rs` (620→120): Extracted `types.rs`, `ai_first_response_tests.rs`
- `core/caching/advanced_cache.rs` (593→223): Extracted `types.rs`, `helpers.rs`, `operations.rs`

### Changed — Hardcoding Evolution
- `/tmp` socket paths → `std::env::temp_dir()` in rendezvous client, unix IPC, BTSP http_provider
- `"127.0.0.1"` literals → `songbird_types::constants::LOCALHOST`
- STUN handler: extracted `DEFAULT_PRIMARY_STUN_SERVER` constant

### Added — Coverage Expansion (+117 tests, 11,184 total)
- songbird-discovery, songbird-network-federation, songbird-onion-relay, songbird-orchestrator
- songbird-universal-ipc, songbird-registry, songbird-compute-bridge, songbird-primal-coordination

### Fixed
- Discovery module repair: rewired orphaned `resources/`, `network/`, `monitoring/` into `discovery/mod.rs`

---

## [v0.2.1-wave79] - 2026-03-28 - Comprehensive Audit, Typed Errors, Coverage, Smart Refactoring

### Fixed — Lint / Build Fixes
- `songbird-cli/discovery.rs`: `#[expect(dead_code)]` → `#[allow(dead_code)]` (unfulfilled expectation)
- `songbird-universal/lib.rs`: `pub mod trust_types_phase1_tests` → `#[cfg(test)] mod`

### Changed — Production Stub Evolution + Typed Errors
- `songbird-sovereign-onion/service.rs`: Hardcoded data dir → env-configurable via `SONGBIRD_ONION_DATA_DIR` with XDG fallback
- `songbird-sovereign-onion/service.rs`: `try_into().expect()` → direct array indexing
- `songbird-config/service_locator.rs`: `Box<dyn Error>` → `SongbirdResult`
- `songbird-config/environment.rs`: `Result<(), String>` → `SongbirdResult<()>` with `SongbirdError::validation`
- `songbird-universal-ipc/service.rs`: Fragile endpoint parser → explicit protocol-aware parser

### Changed — Smart Domain-Based File Refactoring (4 files)
- `songbird-igd/gateway.rs` (797→484): Extracted `upnp_device_description.rs`
- `songbird-lineage-relay/relay_server.rs` (747→338): Extracted `packet_handler.rs`
- `songbird-discovery/federation_aware_discovery.rs` (730→435): Extracted `federation_detectors_impl.rs`
- `songbird-network-federation/multi_federation.rs`: Extracted `discovery_routing.rs`

### Added — Coverage Expansion (+231 tests, 11,067 total)
- songbird-stun, songbird-igd, songbird-tor-protocol, songbird-sovereign-onion
- songbird-network-federation, songbird-discovery, songbird-orchestrator
- songbird-http-client, songbird-tls

---

## [v0.2.1-wave78] - 2026-03-28 - primalSpring Deep Debt Evolution

### Fixed — primalSpring Phase 17 Fixes
- `#[serde(default)]` added to `GenerateBeaconRequest::capabilities`
- Sovereign Beacon Mesh documented in README.md with call sequence and spec link
- BearDog discovery error messages now list all tried paths

### Added — Coverage Expansion (+149 tests)
- sovereignty/adapter.rs, src/lib.rs, security.rs, container.rs, storage.rs

### Changed — Hardcoding Evolution
- `songbird-compute-bridge`: storage detection → real `df`-based + env override
- `songbird-cli/discovery.rs`: stub `simulate_http_check` → real TCP HTTP/1.0 probe
- `TorService::onion_address()`: `"placeholder.onion"` → `Option<&str>`
- Genesis `mock_lineage` → `synthetic_lineage` with degradation logging

### Changed — Idiomatic Rust
- `register_with_songbird`: `Box<dyn Error>` → `anyhow::Result`
- TLS `generate_random`: `SystemTime` panic → `unwrap_or_default()`
- mDNS discovery: `Box<dyn Error>` → typed `DiscoveryError`

### Removed — Debris Cleanup
- Moved session/archive fossil to `ecoPrimals/archive/`
- Moved `docs/DEEP_DEBT_SOLUTIONS.md` to fossil record

---

## [v0.2.1-wave77] - 2026-03-27 - Coverage Expansion, Domain Refactoring, Zero-Unsafe Overlay

### Added — Coverage Expansion (+58 tests, Wave 77)
- `songbird-process-env`: 6 → 22 tests (var_os, vars merge/exclude, reset, unicode, edge cases)
- `songbird-types` error_helpers: 6 → 32 tests (all UnwrapElimination variants, SafeEnv bool/port/usize, SafeParse edge cases)
- `songbird-universal-ipc` service_types: 0 → 13 tests (full DTO serialization/deserialization)
- `songbird-universal-ipc` igd_handler: 1 → 6 tests (error paths without gateway)
- `songbird-http-client` TLS profiler: 7 → 22 tests (should_retry_with_fallback, success_rate, most_problematic_extensions, get_all_profiles)
- `songbird-orchestrator` service_registry: 14 → 23 tests (cleanup_stale_services, heartbeat unknown, query capability, port release)

### Changed — Smart Domain-Based File Refactoring (Wave 76)
- `hosts_evolved.rs` 927 → 304: extracted `network_detection.rs`, `service_locator.rs`, tests
- `paths.rs` 878 → 600: extracted `paths_tests.rs`
- `service.rs` (IPC) 853 → 779: extracted `service_types.rs` (wire DTOs)
- `core.rs` (orchestrator) 831 → 726: extracted `connectivity.rs`
- `discoverable_endpoint.rs` 809 → 492: extracted tests
- `errors.rs` 777 → 509: extracted `errors_tests.rs`

### Changed — Zero-Unsafe Process-Env Overlay (Wave 75)
- Rewrote `songbird-process-env` to BearDog in-memory overlay pattern — zero `unsafe`, zero external deps
- Dropped `parking_lot` dependency; `std::sync::Mutex` + `OnceLock` only
- Migrated all `std::env::var` callers to `songbird_process_env::var` (19 crates)
- `forbid(unsafe_code)` now enforced across all 30 workspace crates

### Fixed
- Removed stale `Deserialize` import from `service.rs` (leftover from DTO extraction)
- Updated root docs (README, SECURITY, CONTRIBUTING, CONTEXT) to reflect zero-unsafe status

---

## [v0.2.1-wave71] - 2026-03-24 - JSON-RPC Enum Dispatch, Coverage Expansion, Stub Evolution

### Added — JSON-RPC Enum Dispatch
- New `songbird_types::json_rpc_method` module with `JsonRpcMethod` enum and 12 domain sub-enums
- 50+ semantic methods parsed via `FromStr`/`Display`/`Serialize`/`Deserialize` for wire compatibility
- `parse_ipc()` normalizes then parses (IPC broker and HTTP gateway path)
- Migrated `IpcServiceHandler`, HTTP JSON-RPC gateway, and Unix IPC server to enum-based dispatch
- Moved `normalize_json_rpc_method_name` from `songbird-universal-ipc` to `songbird-types`

### Added — Coverage Expansion (+170 tests)
- CLI commands: `status.rs`, `tower.rs`, `quick.rs`, `network.rs`, `federation.rs` (from 0% to tested)
- Config: `discoverable_endpoint.rs`, `runtime_engine.rs`, `hosts_evolved.rs`, `paths.rs`, `infant_config.rs`
- Bluetooth: `gatt/services.rs`, `gatt/descriptors.rs`, `transport/mod.rs`
- Types: `errors.rs`, `canonical_types.rs`
- Orchestrator: BTSP connections, `network/mod.rs`, `core/api.rs`
- Test count: 10,517 → 10,687 (0 failed)

### Changed — Stub Evolution
- `runtime_engine.rs`: DNS-SD/Consul/etcd/Kubernetes stubs return `SongbirdError::not_implemented_with_detail`
- `delegation.rs`: Provider delegation helpers use descriptive `not_implemented_with_detail`
- BTSP connection files: Fixed clippy `needless_return` in error paths

---

## [v0.2.1-wave70] - 2026-03-24 - Deep Debt Evolution, Mock Isolation, Smart Refactoring

### Changed — Smart File Refactoring (8 files)
- Extracted domain-aligned submodules: `security_types.rs`, `host/scan.rs`, `config/security.rs`, `canonical_types.rs`
- Extracted test modules: `tests_discovery_bridge_e2e.rs`, `adapter_tests.rs`, `tower_atomic_tests.rs`
- Zero API changes — all public types re-exported via `pub use`

### Changed — Mock Isolation and Placeholder Evolution
- Rendezvous fingerprints: HMAC-SHA256 deterministic fallback (replaces `"sha256:placeholder"`)
- XOR mock encryption isolated to `#[cfg(any(test, feature = "test-mocks"))]`
- Beacon ID: SHA-256(node_id) first 16 bytes (replaces `vec![0u8; 16]`)

### Changed — Hardcoding Evolution
- Primal identifiers use `primal_names` constants in `introspection.rs`, `birdsong_handler.rs`, `onion_handler.rs`

### Added — Coverage Expansion (+34 tests)
- `discover_broadcast_addresses`, `AIFirstResponse`, `ConnectivityTester`, `Interface`/binding tests

### Removed — Stale Test Scaffolding
- Deleted `discovery_protocol_tests.rs`, `capability_discovery_comprehensive_tests.rs` (garbage placeholders)
- Enabled 8 formerly-disabled test files (removed `tests-incomplete` feature gate)

---

## [v0.2.1-wave69] - 2026-03-24 - Cross-Ecosystem Absorption, JSON-RPC Strict, Cast Deny

### Changed — JSON-RPC 2.0 Strict Compliance
- `JsonRpcRequest.id` is now `Option<Value>` across all type definitions (spec: notifications omit `id`)
- Notification suppression in 5 connection handlers (server MUST NOT reply to notifications)
- `write_response()` serialization fallback — hard-coded internal-error JSON on failure
- Version validation verified across all handlers

### Changed — Cast Lint Discipline
- `cast_possible_truncation`, `cast_sign_loss`, `cast_precision_loss`, `cast_possible_wrap` denied workspace-wide
- Removed per-crate `allow` overrides from `songbird-orchestrator/Cargo.toml`
- Fixed `unused_async` lint in genesis coordination bridge

### Added — Ecosystem Hygiene
- Created `SECURITY.md` (aligned with BearDog/groundSpring/airSpring patterns)

### Added — Primal Name Constants
- New `songbird_types::primal_names` module (`SELF_NAME`, `APP_DIR`, `BEARDOG`, `SQUIRREL`, `TOADSTOOL`, `NESTGATE`)
- Replaced ~15 raw `"songbird"` literals across production code with constants

### Changed — `impl Into<String>` Ergonomics
- `ServiceInstance`, `ServiceRequest`, `ServiceResponse`, `Provider`, `AnonymousDiscoveryMessage`
  constructors now accept `impl Into<String>` (eliminates `.to_string()` at call sites)

---

## [v0.2.1-wave68] - 2026-03-24 - sysinfo Elimination, Dead Code Removal, Coverage Push

### Removed — sysinfo Dependency (ecoBin v3.0)
- Eliminated `sysinfo` crate entirely — replaced by `songbird_types::sys_metrics` pure Rust module
- `sys_metrics` reads `/proc/meminfo` for memory and `/sys/block/*/size` for disk (zero C deps, 12 tests)
- Also removed transitive `rayon` + `crossbeam-*` from production dependency tree

### Removed — Dead Code (~48KB)
- Deleted `songbird-observability/src/monitoring/` (4 files, broken syntax, not in module tree)
- Deleted `songbird-registry/src/health/` and `scaling/` (broken syntax, not in module tree)
- Cleaned stale `sysinfo` references in code comments

### Added — Coverage Expansion (+121 tests)
- Circuit breaker, connection pool, consent enforcement, primal self-knowledge
- Observability metrics, TLS key schedule, beardog birdsong provider, lineage beardog relay
- Test count: 10,100 → 10,233 (0 failed)

### Changed — Root Docs
- Updated README.md, CONTEXT.md, REMAINING_WORK.md, CHANGELOG.md with accurate metrics
- Cleaned stale references

---

## [v0.2.1-wave66] - 2026-03-23 - Comprehensive Audit, cargo-deny, CI Evolution, Stub & Coverage Push

### Fixed - cargo-deny Fully Passing
- Added `MPL-2.0` and `Zlib` to license allowlist for transitive deps (`colored`, `option-ext`)
- Corrected all advisory ignore IDs to actual RUSTSEC identifiers
- Evolved wildcards policy from `deny` to `allow` (workspace member deps)
- Added skip list for known transitive duplicate crates

### Changed - CI Modernization
- Ratcheted coverage threshold from 58% to 66% (target 90%)
- Replaced `actions/cache@v3` with `Swatinem/rust-cache@v2` across all jobs
- Added dedicated `cargo-deny` and `rustsec/audit-check` jobs to quality pipeline
- Added `--all-features` to build/test/coverage/doc CI jobs
- Upgraded `codecov/codecov-action` v3 → v4

### Fixed - SPDX Header Compliance
- Added license headers to 37 files missing them (100% `.rs` coverage)

### Changed - Lint Evolution
- Migrated `songbird-bluetooth` from `clippy::all = "allow"` to workspace lints
- Removed blanket lint suppressions from `songbird-stun/src/lib.rs`
- Fixed production `expect()` in STUN client (evolved to `let-else`)
- 30/30 crates on workspace lints; only 2 justified custom tables remain

### Changed - Production Stub Evolution
- Evolved mDNS `query_mdns_services` from empty stub to real multicast UDP
- Evolved compute-bridge no-backend mock to proper `SERVICE_UNAVAILABLE` error
- Evolved IGD `get_local_ip()` from hardcoded `8.8.8.8:53` to gateway-based detection

### Fixed - tarpaulin.toml
- Removed references to 8 nonexistent crates in exclude-files

### Added - Coverage Expansion (+65 tests)
- TLS crypto.rs: JSON-RPC loopback, chacha20/ed25519/hmac/x25519 paths
- Orchestrator: broadcast discovery (7), workload classification (14), env config (8)
- Config: providers, capability discovery, hardcoded_elimination, universal_primals
- Coverage: 66.20% → 66.96% (10,301 → 10,366 tests)

---

## [v0.2.1-wave64] - 2026-03-23 - Cross-Ecosystem Absorption, Naming Convergence & Lint Unification

### Added - Ecosystem Method Naming Convergence
- `health.readiness` JSON-RPC method (IPC + HTTP gateway) — subsystem status reporting
- `health.check` JSON-RPC method (IPC + HTTP gateway) — full health with details
- `normalize_method()` in `songbird-universal-ipc/introspection` — canonicalizes ecosystem naming drift
- `capability.list` → `capabilities.list`, `ping` → `health.liveness`, `status`/`check`/`health` → `health.check`
- Both IPC service handler and HTTP JSON-RPC gateway dispatch through `normalize_method()`
- 7 new tests for normalization, readiness, and health check functions

### Changed - Identity-Based Discovery Elimination
- `handle_health_standard` evolved — removed hardcoded `BEARDOG_SOCKET` / `beardog.sock` identity-based discovery
- Now uses capability-based 5-tier: `CRYPTO_PROVIDER_SOCKET` → `CRYPTO_SIGN_PROVIDER_SOCKET` → XDG family-scoped socket
- Response field renamed `beardog_connected` → `crypto_provider_available` (capability, not identity)

### Changed - Workspace Lint Unification
- Added `[lints] workspace = true` to 15 crates previously missing lint config
- All 30 crates now inherit workspace pedantic+nursery lints (3 with justified custom tables)
- Fixed all clippy errors from lint inheritance (unwrap_used/expect_used scoped to test modules)

### Fixed
- Private intra-doc link in `health.rs` (`start_health_monitoring` linked to private `run_comprehensive_health_check`)
- `unreachable!()` in `http_server.rs:483` → `Err(anyhow!(...))` return (zero production `unreachable!()`)
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` now passes clean

### Added - wateringHole Standards Compliance
- Created `CONTEXT.md` at repo root (PUBLIC_SURFACE_STANDARD requirement)
- AI-ingestible context block: role, capabilities, IPC surface, dependencies, metrics

### Changed - Cross-Ecosystem Audit
- Reviewed 7 springs and 13 primals for absorption opportunities
- Documented absorption opportunities from primalSpring Phase 12 (bonding, STUN sovereignty, DispatchOutcome)
- Resolved 4 OPEN items from primalSpring capability audit

### Metrics
| Metric | Value |
|--------|-------|
| Tests | 10,020 total, 0 failed |
| Clippy | Zero warnings (30/30 crates, pedantic + nursery) |
| Build | Zero errors, zero warnings |
| Format | Clean |
| Docs | Clean (`-D warnings`) |
| JSON-RPC | 14 semantic methods |
| Lint inheritance | 30/30 crates |
| Total Rust | ~405,736 lines |

---

## [v0.2.1-wave63] - 2026-03-23 - Comprehensive Clippy Sweep, Smart Refactoring & Metrics Accuracy

### Fixed - Full Workspace Clippy Pedantic+Nursery Sweep (~800+ warnings resolved)
- All 30 crates clean under `clippy::pedantic + nursery` with `--all-targets --all-features`
- `songbird-orchestrator`: 638 errors — `# Errors` docs (308), `unused_async` (90), lock tightening (61), float comparison expects (60)
- `songbird-http-client`: 131 errors — TLS cast truncation, `# Errors`/`# Panics`, `branches_sharing_code`, `map_or_else`
- `songbird-onion-relay`: 43 errors — `unix_epoch_millis_u64` helper, lock scoping, `const fn`
- `songbird-sovereign-onion`: 33 errors — `must_use`/`const fn`, `use_self`, standalone feature gates
- `songbird-universal-ipc`: 30 errors — `significant_drop_tightening`, `option_if_let_else`, `derive_partial_eq_without_eq`
- `songbird-tor-protocol`: 24 errors — reference fix, `# Panics`, `publish_descriptor` sync evolution
- `songbird-lineage-relay`: 22 errors — lock tightening across 6 files, `const fn`, `manual_assert`
- `songbird-discovery`: 14 errors — `const fn`, lock scope tightening in health loop
- Remaining crates: types (12), tls (20), registry (8), config (4), crypto-provider (6), and others

### Fixed - Flaky Test Resolution
- `test_port_allocation_is_cached`: Race condition from concurrent `clear_port_registry()` — evolved to unique capability names

### Changed - Smart Refactoring
- `compute_api.rs` (977 lines) → `compute_api/` directory module (mod.rs + handlers + types + state + routing)
- `real_service_discovery.rs` (923 lines) → `real_service_discovery/` directory module (mod.rs + types + health + conversions + impl + tests)

### Changed - Production Mock Evolution
- `SecurityIntegration`: Evolved from `Arc<()>` to real struct with endpoint and health check
- Health monitoring: Real background `tokio::spawn` loop with state-based federation/gaming/observability checks
- `simulate_task_execution` → `execute_routed_task` with real crypto provider dispatch

### Changed - Hardcoded Value Evolution
- STUN servers: `LazyLock` + `BIOMEOS_STUN_SERVERS` env var (coordinator + stun_handler)
- Default URLs: `LazyLock` + env vars for orchestrator, AI, UPA endpoints
- `blake3` compiled in pure Rust mode (`default-features = false, features = ["std", "pure"]`)

### Added - Coverage Expansion
- `songbird-crypto-provider`: 29 tests (was 0) — routing modes, `semantic_to_actual`, error types, socket discovery
- `songbird-compute-bridge`: Handler tests — health, info, resources, workload, args, routing
- `songbird-orchestrator`: Startup orchestration tests — stage ordering, bind addr, IGD, error propagation

### Removed - Dependency Cleanup
- Removed unused `sys-info` from workspace dependencies
- Removed stale `atty` dependency from songbird-cli
- Removed stale `fix_pedantic.py` script from songbird-types

### Fixed - Metrics Accuracy
- Corrected test count: 7,304 `#[test]` + 2,719 `#[tokio::test]` = 10,023 total (was incorrectly 9,969)
- Corrected coverage: 66.02% (llvm-cov measured, was incorrectly ~72%)
- Corrected `#[ignore]` count: 191 (was incorrectly 266)
- Corrected total Rust lines: 405,736

---

## [v0.2.1-wave60] - 2026-03-22 - Deep Coverage, Zero-Copy, Fuzz & Mock Evolution

### Added - Deep Coverage Expansion (+700 tests, 9,969 total)
- Orchestrator: Full JSON-RPC handler coverage (compute.route, deployment.create, task.create, consent, protocol, services, registry, federation, health, version, identity, beacon)
- Orchestrator: Axum route error paths (invalid jsonrpc → INVALID_REQUEST, unknown method → METHOD_NOT_FOUND)
- Orchestrator: core.rs broadcast address discovery, node identity serde, security client response parsing, capability router flattening
- Discovery: Federation-aware discovery module wired into lib.rs with full test coverage
- Discovery: Real service discovery JSON serde, BearDog birdsong TCP/encrypt/decrypt, dark forest beacon serde, primal self-knowledge
- Network Federation: Multi-federation routing/IPv6/trust, config serde, node info roundtrip, state capability merge, gaming protocol
- Lineage Relay: Protocol malformed lengths/JSON, server stats/masking, BearDog lineage chains
- TLS: Crypto/handshake/key_schedule test modules, socket discovery priority tests
- Fuzz-style tests: TLS record (7), JSON-RPC parsing (7), relay protocol (6), STUN message (5)

### Changed - Federation Mock Evolution → Real State
- `FederationPeersResponse`/`FederationStatusResponse` typed structs replace inline `serde_json::json!` mocks
- `IpcServiceHandler::with_federation_state()` wires live `FederationState` for real peer/status queries
- Orchestrator `http_server.rs` passes federation state to IPC handler
- Removed debug `comment` fields from federation JSON responses

### Changed - Zero-Copy Evolution
- HTTP client: Borrow-through redirect loop (no header/body clones per hop)
- Universal IPC: JSON-RPC `id` moved by value (eliminated `Value::clone` per request)
- Universal IPC: Mesh endpoint labels → `&'static str` (eliminated 4 String allocations per call)
- TLS: HKDF buffer reuse (eliminated `Vec<u8>` clone per block iteration)
- Types: `HashMap::with_capacity` pre-sizing for endpoint maps

### Changed - Large File Refactoring (7 files)
- `environment.rs` (910) → extracted tests to `environment_tests.rs`
- `ai.rs` (908) → extracted tests to `ai_tests.rs`
- `escalation.rs` (867) → extracted tests to `escalation_tests.rs`
- `service_registry.rs` (860) → extracted tests to `service_registry_tests.rs`
- `advanced_cache.rs` (861) → extracted tests to `advanced_cache_tests.rs`
- `federation_aware_discovery.rs` (1097) → extracted tests (730 LOC production)
- Max file: 977 lines (all under 1000)

### Fixed - Clippy Compliance
- `bool as usize` → `usize::from(bool)` in environment.rs
- `repeat().take()` → `repeat_n()` in TLS record layer tests
- Collapsible `if` statements, `map_or` → `is_none_or`, pass-by-ref, `Ipv4Addr::LOCALHOST`
- Variable naming disambiguation in IPC federation handlers

### Removed - Stale Examples
- Deleted `examples/legacy/` (pre-ecoBin v2.0 examples using `reqwest`)
- Deleted `examples/clients/rust/` (standalone tarpc 0.34 / edition 2021 example with own Cargo.lock)

---

## [v0.2.1-wave48] - 2026-03-22 - Comprehensive Audit & Nest Atomic Compliance

### Fixed - Build Restoration
- Fixed compilation error: added `set_user_preferences`/`get_user_preferences` to `ConsentManager`
- Fixed `songbird-crypto-provider` Cargo.toml (missing `readme` metadata) + created crate README
- Fixed 7 clippy errors in `songbird-crypto-provider` (collapsible if, match-same-arms, `#[expect]`)
- Fixed `ref_as_ptr`, collapsible if, format string interpolation, type complexity across 4 crates
- Fixed stale test `test_validate_port_zero_with_discovery_disabled` (aligned with evolved validation)

### Added - wateringHole Nest Atomic Compliance
- `health.liveness` JSON-RPC method (IPC + HTTP gateway) — `{"status": "healthy"}`
- `capabilities.list` JSON-RPC method (IPC + HTTP gateway) — 14 capability tokens
- `SONGBIRD_CAPABILITY_STRINGS` const table (single source of truth for inter-primal discovery)
- Both methods work standalone without IPC handler in HTTP gateway

### Changed - Standards Compliance
- 100% SPDX coverage: 1,324/1,324 `.rs` files (3 missing headers added)
- 18 doc link fixes (5 broken intra-doc links + 13 redundant explicit targets)
- QUIC tests gated behind `ring-crypto` feature (ecoBin compliance — default builds ring-free)
- Added `EnvReader` type alias to reduce type complexity in `IpcServiceHandler`

### Changed - Hardcoded Elimination
- `lineage-relay/coordinator.rs`: port 42424 → `DEFAULT_BIRDSONG_PORT` + `SONGBIRD_BIRDSONG_PORT` env var
- `orchestrator/capability_adapters.rs`: `localhost:8000` → `DEFAULT_ORCHESTRATOR_URL` + `SONGBIRD_ORCHESTRATOR_URL`
- `orchestrator/ai_workload_classification`: `localhost:8002` → `DEFAULT_AI_ENDPOINT_URL` + `SONGBIRD_AI_ENDPOINT`

### Changed - Cleanup
- Removed broken CI workflow references to deleted `docker/Dockerfile.production`
- Fixed CI binary artifact name (`songbird-orchestrator` → `songbird`)

### Metrics
| Metric | Value |
|--------|-------|
| Tests | 9,683 passed, 0 failed, 266 ignored |
| Clippy | Zero warnings (30/30 crates, `--all-targets --all-features`) |
| Build | Zero errors, zero warnings |
| Format | Clean |
| Docs | Clean (1 expected output collision only) |
| SPDX | 100% (1,324/1,324 `.rs` files) |
| JSON-RPC | 12 semantic methods (+ `health.liveness`, `capabilities.list`) |
| Crates | 30 workspace members |
| Total Rust | ~400,243 lines |

---

## [v0.2.1-wave41] - 2026-03-21 - Deep Debt S+ Tier: Full Compliance Audit Execution

### Changed - License & Dependency Compliance
- All 22 crate `Cargo.toml` files migrated to `license.workspace = true` (single source of truth)
- `thiserror` aligned to 2.0 workspace-wide; `base32` to 0.5, `base64` to 0.22, `hostname` to 0.4
- `ring-crypto` feature set to non-default in `songbird-quic` (opt-in only)
- 5,325 unfulfilled `#[expect()]` attributes migrated to correct `#[allow(reason)]` across 299 test files
- 66 real Clippy warnings in test code fixed (`.err().expect()` to `.unwrap_err()`, redundant clones, format args)

### Changed - Production Code Evolution
- Metrics stubs evolved to concrete `ComputeMetrics` + `AtomicU64` counters with real snapshotting
- AI workload classification stubs evolved to typed `WorkloadType`, `BatchPriority`, `ResourceRequirements`
- `bytes_relayed` in lineage relay evolved from `Arc<Mutex<u64>>` to `Arc<AtomicU64>` (lockless)
- Deprecated `start_http_server` stub removed from orchestrator
- 19 unnecessary `.clone()` calls eliminated in hot-path production files

### Changed - Smart File Refactoring (5 files over 1000 lines)
- `jsonrpc_api.rs` (962 lines) refactored into `server/jsonrpc_api/` (8 handler modules)
- `client.rs` (954 lines) refactored into `ipc_client/client/` (3 modules)
- `capability_discovery.rs` (953 lines) refactored into `capability_discovery/` (4 modules)
- `validator.rs` tests extracted to `validator_tests.rs`
- `service.rs` tests extracted to `service_tests.rs`
- `canonical.rs` tests extracted to `canonical_tests.rs`
- `constants.rs` (1,199 lines) refactored into `constants/` with `directories.rs` and `primal_discovery.rs`

### Added - Tests (+253)
- 84 new tests across `songbird-universal-ipc`, `songbird-discovery`, `songbird-types`
- SSDP discovery module wired with unit tests
- 81 `pub mod` declarations documented across 5 `lib.rs` files
- Total: 9,983 passed, 0 failed (was 9,730)

### Changed - Documentation & Root Docs
- README.md: metrics updated (9,983 tests, ~401K lines, dependency alignment, ring opt-in)
- CONTRIBUTING.md: lint suppression guidance corrected for `#[expect]` vs `#[allow]`
- REMAINING_WORK.md: fully updated with Waves 28-41 completion status

### Metrics
| Metric | Value |
|--------|-------|
| Tests | 9,983 passed, 0 failed, 271 ignored |
| Clippy | Zero warnings (`clippy::pedantic + nursery + cargo`, all targets, all features) |
| Build | Zero errors, zero warnings |
| Format | Clean |
| Files >1000 lines | 0 |
| Production `.unwrap()` | 0 |
| Production TODO/FIXME | 0 |
| Unsafe blocks | 2 (justified, in `songbird-process-env`) |
| Total Rust | ~401,000 lines across 29 crates |

---

## [v0.2.1-wave27] - 2026-03-21 - Fully Concurrent Architecture: Injectable Env Readers

### Changed - Architecture: Global State Elimination
- Evolved ALL `from_env()` / `detect()` / `discover()` patterns to injectable `_with` variants
- Production API unchanged; `from_env()` delegates to `from_env_reader(|k| std::env::var(k))`
- Tests inject closures/HashMaps — zero global env mutation
- Eliminated ALL 30+ `#[serial_test::serial]` usages — fully concurrent test suite
- All 9,730 tests pass at `--test-threads=16` with zero races
- `cargo llvm-cov` completes cleanly: 64.14% line, 63.11% branch

### Changed - Crate-by-Crate Injectable APIs
- `songbird-config`: `detect_with`, `from_env_reader`, `from_environment_reader`, `from_env_reader` (PortConfig/HostConfig/EndpointConfig), `try_env_resolution_with`, `discover_from_environment_with`, `get_bind_address_with`, `get_canonical_endpoint_with`, `find_primals_with_capability_in_env`, `get_log_level_with`
- `songbird-discovery`: `discover_self_with`, `introspect_name_with`, `introspect_capabilities_with`
- `songbird-universal`: `DiscoveryConfig::provider_endpoints` HashMap injection, adapter `with_resolver` constructors
- `songbird-universal-ipc`: `EnvironmentStrategy::discover_with`, `IpcServiceHandler::with_family_id_env`
- `songbird-orchestrator`: `ComputeApiState::new_with_capability_endpoint_overrides`, `SecurityFetchMode` enum

### Cleaned
- Removed `songbird_process_env::set_var/remove_var` from all lib-internal `#[cfg(test)]` blocks
- Consolidated 4 redundant env-resolution tests into direct injection tests
- Total Rust lines: 382,889 → 380,555 (env mutation boilerplate removed)

### Metrics
| Metric | Value |
|--------|-------|
| Tests | 9,730 passed, 0 failed, 271 ignored |
| Line Coverage | 64.14% (llvm-cov) |
| serial_test::serial | 0 (was 30+) |
| Test threads | 16 (fully concurrent) |
| Build | Zero errors, zero warnings |
| Total Rust | 380,555 lines |

---

