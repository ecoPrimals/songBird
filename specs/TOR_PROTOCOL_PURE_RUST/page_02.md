# TOR PROTOCOL PURE RUST — page 2 of 2

## Storage Strategy

### Deployment-Specific Storage

| Deployment | Consensus | Circuit State | Descriptors | Strategy |
|------------|-----------|---------------|-------------|----------|
| **Minimal** (Cold Spore) | In-memory | In-memory | None | Fetch on demand |
| **Standard** (Live Spore) | Sled (1h TTL) | In-memory | Sled (24h TTL) | Cache hot data |
| **Robust** (Nest Atomic) | Storage provider | In-memory | Storage provider | Persistent cache |

### Storage Interface

```rust
// src/storage/mod.rs

pub trait Storage: Send + Sync {
    async fn store_consensus(&self, consensus: &Consensus) -> Result<()>;
    async fn load_consensus(&self) -> Result<Option<Consensus>>;
    
    async fn store_descriptor(&self, addr: &str, desc: &OnionDescriptor) -> Result<()>;
    async fn load_descriptor(&self, addr: &str) -> Result<Option<OnionDescriptor>>;
}

// In-memory implementation (default)
pub struct MemoryStorage {
    consensus: RwLock<Option<Consensus>>,
    descriptors: RwLock<HashMap<String, OnionDescriptor>>,
}

// Sled implementation (optional)
#[cfg(feature = "persistent-cache")]
pub struct SledStorage {
    db: sled::Db,
}
```

---

## Implementation Plan

### Phase 2A: Foundation (Days 1-2)

**Goal**: Directory protocol + relay selection

**Tasks**:
1. Set up `songbird-tor-protocol` crate structure
2. Implement directory authorities (hardcoded list)
3. Implement consensus fetching (HTTP GET)
4. Implement consensus parsing (nom)
5. Implement relay selection (guard/middle/hsdir)

**Deliverable**: Can fetch Tor consensus and select circuit paths

### Phase 2B: Circuit Building (Days 3-5)

**Goal**: Build 3-hop circuits

**Tasks**:
1. Implement cell encoding/decoding
2. Implement ntor handshake (CREATE2/CREATED2)
3. Implement circuit extension (EXTEND2/EXTENDED2)
4. Implement onion encryption (multi-hop)
5. Add Security Provider AES-128-CTR delegation

**Deliverable**: Can build circuits through Tor network

### Phase 2C: Onion Client (Days 6-7)

**Goal**: Connect to .onion addresses

**Tasks**:
1. Implement stream protocol (RELAY_BEGIN/DATA/END)
2. Implement flow control (SENDME cells)
3. Implement onion address parsing
4. Integration with OnionConnector

**Deliverable**: Can connect to existing .onion services

### Phase 2D: Onion Service (Days 8-11)

**Goal**: Host .onion services

**Tasks**:
1. Implement descriptor generation
2. Implement descriptor upload to HSDir
3. Implement introduction protocol (INTRODUCE1/2)
4. Implement rendezvous protocol (RENDEZVOUS1/2)
5. Integration with OnionService

**Deliverable**: Can host .onion services

### Testing Strategy

**Unit Tests**:
- Cell encoding/decoding
- ntor handshake calculations
- Relay selection logic
- Descriptor generation

**Integration Tests**:
- Connect to real Tor directory authorities
- Build circuits through live Tor network
- Connect to existing .onion services (e.g., DuckDuckGo)

**E2E Tests**:
- Host .onion service
- Connect from Tor Browser
- Validate end-to-end encryption

---

## Performance Targets

| Operation | Target | Notes |
|-----------|--------|-------|
| **Consensus fetch** | <10s | Including parse |
| **Circuit build** | <5s | 3-hop circuit |
| **Stream begin** | <1s | After circuit exists |
| **Throughput** | >1 MB/s | Per circuit |
| **Descriptor upload** | <2s | To HSDir |

---

## Security Considerations

1. **TRUE PRIMAL Compliance**
   - ✅ All crypto via Security Provider (no direct crypto)
   - ✅ Zero external dependencies
   - ✅ Memory safe (no unsafe blocks)

2. **Tor Protocol Security**
   - ✅ ntor handshake (forward secrecy)
   - ✅ Onion encryption (layered)
   - ✅ Stream isolation (per-stream keys)

3. **Network Security**
   - ⚠️ Guard fingerprinting (use consistent guards)
   - ⚠️ Traffic analysis (inherent Tor limitation)
   - ✅ Dark Forest compatible (family-only beacons)

---

## References

1. **Tor Specifications**
   - https://spec.torproject.org/tor-spec (Main protocol)
   - https://spec.torproject.org/rend-spec-v3 (Onion services v3)
   - https://spec.torproject.org/dir-spec (Directory protocol)

2. **Implementations**
   - https://github.com/torproject/tor (Reference C implementation)
   - https://gitlab.torproject.org/tpo/core/arti (Rust, but has C deps)

3. **Research Papers**
   - "Tor: The Second-Generation Onion Router" (Dingledine et al., 2004)
   - "Vanguards: Improving Security for Onion Services" (2019)

---

**Status**: Phase 2 Design Complete - Ready for Implementation

**Next**: Begin Phase 2A implementation (directory protocol)
