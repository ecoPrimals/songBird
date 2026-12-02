# SOVEREIGN MULTIPATH PROTOCOL — page 2 of 2

## 📊 Performance Characteristics

### Connection Establishment Time

| Tier | Target | Measured | Notes |
|------|--------|----------|-------|
| IPv6 Direct | <50ms | TBD | No NAT traversal |
| Onion Direct | <100ms | TBD | Direct TCP + handshake |
| IPv4 Direct | <50ms | TBD | After IGD mapping |
| LAN Direct | <10ms | TBD | Same subnet |
| STUN Punch | <2s | TBD | Discovery + coordination |
| Family Relay | <500ms | TBD | Via 1-hop relay |
| Beacon Discovery | <5s | TBD | DNS + decryption |

### Bandwidth & Latency

| Connection Type | Bandwidth | Latency | Overhead |
|----------------|-----------|---------|----------|
| IPv6 Direct | Full line rate | ~1ms | None |
| Onion Direct | Full line rate | ~2ms | ChaCha20Poly1305 |
| IPv4 Direct | Full line rate | ~1ms | None |
| LAN Direct | Gigabit+ | <1ms | None |
| STUN Punch | Full line rate | Variable | NAT dependent |
| Family Relay | Relay capacity | +relay latency | 2x bandwidth |

### Resource Usage

| Component | Memory | CPU | Disk | Network |
|-----------|--------|-----|------|---------|
| IPv6 Dual-Stack | Minimal | <1% | 0 | N/A |
| Onion Service | ~10MB | <5% | <1MB (keys) | N/A |
| STUN Client | <5MB | <1% | 0 | UDP bursts |
| Mesh Coordinator | ~20MB | <5% | 0 | Background |
| IGD Client | <5MB | <1% | 0 | HTTP requests |

---

## 🌍 Deployment Scenarios

### Scenario 1: Home Tower with IPv6

**Network**: Residential ISP with native IPv6

**Optimal Path**: Tier 1 (IPv6 Direct)

**Configuration**:
```bash
# Tower (gate) - No special config needed
# IPv6 works automatically
tower.storage-provider.example AAAA 2600:1700:b0b0:5b90::27
```

**Peer Connection**:
```
Peer → DNS lookup tower.storage-provider.example AAAA
     → Connect to [2600:1700:b0b0:5b90::27]:3492
     → Direct connection, no NAT
     → Latency: ~1ms (regional), ~50ms (cross-country)
```

**Pros**: Zero configuration, globally reachable, no port forwarding

### Scenario 2: Home Tower with IPv4 + IGD

**Network**: Residential ISP with UPnP-enabled router

**Optimal Path**: Tier 3 (IPv4 Direct via IGD)

**Configuration**:
```bash
# Tower (gate) - Enable IGD
SONGBIRD_IGD_ENABLED=true songbird server

# Songbird automatically:
# 1. Discovers router via SSDP
# 2. Requests port forward: 198.51.100.1:3492 → 192.0.2.10:3492
# 3. Renews lease periodically
```

**Peer Connection**:
```
Peer → DNS lookup tower.storage-provider.example A
     → Connect to 198.51.100.1:3492
     → Router forwards to 192.0.2.10:3492
     → Latency: ~1ms (regional), ~50ms (cross-country)
```

**Pros**: Automatic port forwarding, no manual router config

### Scenario 3: Restrictive NAT (Symmetric)

**Network**: Mobile carrier, symmetric NAT, UPnP disabled

**Optimal Path**: Tier 2 (Sovereign Onion) or Tier 6 (Family Relay)

**Configuration**:
```bash
# Tower (gate) - Onion always enabled
# Peer behind symmetric NAT connects via onion
```

**Peer Connection (Onion)**:
```
Peer → Decrypt beacon, extract .onion address
     → Connect to p6m5exqn44xpjtvpal6juhdzh3s7zvlpysrjcknzrxada6mny54ltiyd.onion:3492
     → Direct TCP, no Tor relays
     → Latency: ~2ms (encryption overhead only)
```

**Peer Connection (Family Relay)**:
```
Peer → Check mesh, find Tower connected
     → Request relay via Tower
     → Data: Peer ↔ Tower ↔ Target
     → Latency: ~relay latency + 1-2ms
```

**Pros**: Works in any network condition, no external dependencies

### Scenario 4: Corporate/Restricted Network

**Network**: Corporate firewall, outbound HTTPS only

**Optimal Path**: Tier 2 (Sovereign Onion) via port 443

**Configuration**:
```bash
# Tower (gate) - Bind onion to port 443 (HTTPS)
echo '{"jsonrpc":"2.0","method":"onion.start","params":{"port":443},"id":1}' \
  | nc -U /run/user/1000/biomeos/songbird.sock -w 10
```

**Peer Connection**:
```
Peer → Connect to p6m5exqn...onion:443
     → Appears as HTTPS traffic to firewall
     → Actually: X25519 + ChaCha20Poly1305 encrypted stream
     → Bypasses corporate restrictions
```

**Pros**: Bypasses firewall, looks like HTTPS, fully encrypted

### Scenario 5: LAN-Only Deployment

**Network**: Air-gapped or LAN-only environment

**Optimal Path**: Tier 4 (LAN Direct)

**Configuration**:
```bash
# No DNS, no external connectivity
# Devices discover via mDNS or static config
```

**Peer Connection**:
```
Peer → mDNS discovery: _songbird._tcp.local
     → Connect to 192.0.2.10:3492
     → No internet required
     → Latency: <1ms (gigabit LAN)
```

**Pros**: Works offline, minimal latency, no external dependencies

---

## 📝 Configuration Reference

### Environment Variables

```bash
# Core Songbird
export FAMILY_ID="1894e909e454"
export NODE_ID="gate"
export BIOMEOS_ROOT="/path/to/ecoPrimals/phase2/biomeOS"
export BIOMEOS_BIND_ALL=true

# Sockets
export SECURITY_PROVIDER_SOCKET="/run/user/1000/biomeos/security.sock"
export SONGBIRD_SOCKET="/run/user/1000/biomeos/songbird.sock"

# Networking
export SONGBIRD_PORT=3492                    # Main service port
export SONGBIRD_BIND_ADDRESS="[::]"          # IPv6 dual-stack (default)
export SONGBIRD_IGD_ENABLED=true             # Auto-configure port forwarding

# Onion Service
export ONION_IDENTITY_PATH="./data/sovereign-onion/"  # Key persistence

# STUN
export STUN_SERVERS="stun.l.google.com:19302,stun1.l.google.com:19302"

# Mesh
export MESH_RELAY_ENABLED=true               # Act as relay for family
export MESH_MAX_HOPS=3                       # Max relay hops

# Beacon
export BEACON_UPDATE_INTERVAL=21600          # 6 hours
export BEACON_DNS_DOMAIN="storage-provider.example"
export BEACON_DNS_RECORD="beacon"
```

### Configuration Files

**`.known_beacons.json`** (Tower/Gate):
```json
{
  "family_id": "1894e909e454",
  "beacons": [
    {
      "node_id": "gate",
      "family_id": "1894e909e454",
      "endpoints": [
        {
          "type": "ipv6",
          "address": "[2600:1700:b0b0:5b90::27]:3492",
          "priority": 1
        },
        {
          "type": "onion",
          "address": "p6m5exqn44xpjtvpal6juhdzh3s7zvlpysrjcknzrxada6mny54ltiyd.onion:3492",
          "priority": 2
        },
        {
          "type": "ipv4",
          "address": "198.51.100.1:3492",
          "priority": 3,
          "requires": "port_forward_or_igd"
        },
        {
          "type": "lan",
          "address": "192.0.2.10:3492",
          "priority": 4
        }
      ],
      "updated_at": "2026-02-08T12:00:00Z"
    }
  ]
}
```

---

## 🏆 Success Criteria

### MVP Complete When:

- ✅ IPv6 dual-stack binding working (DONE)
- ✅ Sovereign onion service active (DONE)
- ✅ DNS beacon with .onion address (DONE)
- ⬜ IGD/UPnP auto-port-forwarding working
- ⬜ STUN hole-punch coordinator wired
- ⬜ Family relay mesh operational
- ⬜ Auto-start script for full stack
- ⬜ Beacon auto-update on IP change

### Full Feature Complete When:

- ⬜ All 7 tiers tested and validated
- ⬜ Cross-platform builds (x86_64, aarch64)
- ⬜ Comprehensive documentation
- ⬜ Performance benchmarks met
- ⬜ Security audit passed
- ⬜ Production deployment guide

---

## 📚 References

### RFCs & Standards

- **RFC 6970**: UPnP IGD (Internet Gateway Device)
- **RFC 5389**: STUN (Session Traversal Utilities for NAT)
- **RFC 5766**: TURN (Traversal Using Relays around NAT)
- **RFC 5780**: NAT Behavior Discovery
- **RFC 8445**: ICE (Interactive Connectivity Establishment)
- **RFC 4291**: IPv6 Addressing Architecture
- **RFC 3493**: Basic Socket Interface Extensions for IPv6

### Related Specifications

- `SOVEREIGN_BEACON_MESH_SPECIFICATION.md` - Mesh topology and relay
- `SOVEREIGN_ONION_PROTOCOL.md` - Custom onion service protocol
- `STUN_SERVER_CAPABILITY_SPECIFICATION.md` - STUN server implementation
- `RELAY_SERVER_SPECIFICATION.md` - Lineage relay server
- `SONGBIRD_IPV6_DUAL_STACK_SPECIFICATION.md` - IPv6 dual-stack binding
- `BIRDSONG_PROTOCOL.md` - Family beacon encryption
- `LINEAGE_GATED_RELAY_PROTOCOL.md` - Genetic lineage verification

### Implementation References

- `crates/songbird-orchestrator/src/network/sovereign_socket.rs` - IPv6 binding
- `crates/songbird-sovereign-onion/` - Onion service implementation
- `crates/songbird-stun/` - STUN client and server
- `crates/songbird-lineage-relay/` - Relay server
- `crates/songbird-onion-relay/` - Mesh coordination
- `scripts/beacon_dns_updater.sh` - DNS beacon updater (to be automated)

---

## 🎯 Next Session Goals

1. **IGD/UPnP Implementation** - Priority 1, 3-5 days
2. **Hole-Punch Coordinator** - Priority 2, 2-3 days
3. **Auto-Start Script** - Quick win, 0.5 days
4. **Beacon Auto-Update** - Priority 4, 2 days
5. **ARM Cross-Compile** - Deploy to USB and Pixel, 1 day

---

## 📚 Related Investigations

**Deep Protocol Analysis**: See `../PROTOCOL_SYSTEMS_EVOLUTION_FEB_08_2026.md` for complete inventory:
- **16 working protocols** discovered (far beyond the 7-tier strategy)
- **8 missing opportunities** identified (QUIC, WireGuard, NFC, USB, IPFS, LoRa, Multicast, ZeroMQ)
- **Bluetooth LE** - Pure Rust stack already built in `crates/songbird-bluetooth/`
- **WebSocket** - Production rendezvous server with beacon forwarding
- **QR Code** & **Hardware Key** - Genesis ceremony channels available

This specification focuses on the **core 7-tier internet connectivity strategy**. For the complete protocol ecosystem (including physical channels, modern protocols, and offline methods), see the full investigation document.

---

**Specification Version**: 2.0.0  
**Last Updated**: February 8, 2026  
**Status**: IPv6 + Onion WORKING | Router Evolution + Coordinator Wiring Needed

🦀 **Pure Rust** | 🌐 **Multi-Path Resilience** | 🧬 **Sovereign Architecture** | 🔐 **Security Provider Crypto**

## License

Licensed under AGPL-3.0-or-later as part of the ecoPrimals ecosystem.

Part of the scyBorg provenance trio: AGPL-3.0-or-later + ORC + CC-BY-SA 4.0
