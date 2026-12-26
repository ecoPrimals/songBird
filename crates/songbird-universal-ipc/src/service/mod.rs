// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2024-2026 ecoPrimals

//! IPC Service - Songbird's JSON-RPC IPC Broker
//!
//! This module provides Songbird's IPC brokering service. Instead of other
//! primals importing `songbird-universal-ipc` as a library (which would violate
//! primal autonomy), they connect to Songbird's IPC service via JSON-RPC.
//!
//! ## TRUE PRIMAL Architecture
//!
//! **Problem**: Library embedding violates primal autonomy
//! **Solution**: Service-based architecture via JSON-RPC
//!
//! ```text
//! Other primals (security provider, AI capability provider, etc.):
//!   - Use tokio::net::UnixStream (standard library!)
//!   - Connect to /primal/songbird
//!   - Call JSON-RPC methods for discovery
//!   - Connect directly to discovered services
//!   - ZERO Songbird code embedded!
//!
//! Songbird IPC Service (this module):
//!   - Maintains service registry
//!   - Provides discovery via JSON-RPC
//!   - Manages platform abstraction internally
//!   - Pure service - no code embedding!
//! ```

use crate::handlers::birdsong_handler::BirdSongHandler;
use crate::handlers::discovery_handler::DiscoveryHandler;
use crate::handlers::http_handler::HttpHandler;
use crate::handlers::igd_handler::IgdHandler;
use crate::handlers::mesh_handler::MeshHandler;
use crate::handlers::onion_handler::OnionHandler;
use crate::handlers::peer_handler::PeerHandler;
use crate::handlers::punch_handler::PunchHandler;
use crate::handlers::rendezvous_handler::RendezvousHandler;
use crate::handlers::stun_handler::StunHandler;
use crate::handlers::tor_handler::TorHandler;
use crate::registry::ServiceRegistry;
use songbird_lineage_relay::relay_handler::RelayHandler;
use songbird_network_federation::state::FederationState;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[cfg(any(unix, test))]
mod btsp_validation;
mod capability_dispatch;
mod construction;
mod dispatch;
pub mod drawbridge;
pub mod drawbridge_auth;
mod drawbridge_proxy;
mod graph_delegate;
mod gossip_relay;
mod http;
mod http_proxy;
pub mod ipc_pool;
mod ipc_registry;
mod meta;
pub mod relay_security;
mod remote_dispatch;
mod route;
mod swarmvine_gossip;
mod tower;
mod util;
pub mod virtual_relay;

pub use crate::service_types::{
    CapabilityCallParams, CapabilityCallResult, CapabilityResolveParams, CapabilityResolveResult,
    CompositionPrimalInfo, CompositionState, DiscoverParams, DiscoverResult,
    FederationPeersResponse, FederationStatusResponse, ListResult, ProviderInfo, RegisterParams,
    RegisterResult, ResolveParams, ResolveResult, ServiceInfo, TransportEndpoint,
    ValidateConsumedResult,
};
pub use drawbridge::{DrawbridgeConfig, serve_drawbridge};
pub use drawbridge_auth::DrawbridgeRoute;
pub use graph_delegate::GraphIntelligenceDelegate;
pub use http_proxy::{CapabilityProxyRouter, ProxyRoute};

/// A single gossip topic subscription — a local primal registered interest in a topic.
#[derive(Debug, Clone)]
pub struct GossipSubscription {
    /// Unique subscription ID (for unsubscribe).
    pub id: String,
    /// Subscriber's primal identifier.
    pub primal_id: Arc<str>,
    /// UDS endpoint to deliver gossip payloads to.
    pub endpoint: std::path::PathBuf,
    /// Created timestamp for staleness detection.
    pub created: std::time::Instant,
}

/// Registry of topic-based gossip subscriptions.
#[derive(Debug, Default)]
pub struct GossipSubscriptionRegistry {
    /// topic → list of subscriptions
    pub subscriptions: std::collections::HashMap<Arc<str>, Vec<GossipSubscription>>,
}

impl GossipSubscriptionRegistry {
    /// Register a subscription for a topic.
    pub fn subscribe(&mut self, topic: Arc<str>, sub: GossipSubscription) {
        self.subscriptions.entry(topic).or_default().push(sub);
    }

    /// Remove a subscription by ID.
    pub fn unsubscribe(&mut self, subscription_id: &str) -> bool {
        for subs in self.subscriptions.values_mut() {
            if let Some(pos) = subs.iter().position(|s| s.id == subscription_id) {
                subs.remove(pos);
                return true;
            }
        }
        false
    }

    /// Get all subscribers for a given topic.
    #[must_use]
    pub fn subscribers_for(&self, topic: &str) -> Vec<GossipSubscription> {
        self.subscriptions.get(topic).cloned().unwrap_or_default()
    }
}

/// Songbird IPC Service Handler
///
/// This handler provides IPC brokering as a JSON-RPC service,
/// allowing other primals to discover and connect to services
/// without embedding Songbird code.
///
/// **TRUE PRIMAL**: Zero code embedding, pure service protocol!
pub struct IpcServiceHandler {
    registry: Arc<RwLock<ServiceRegistry>>,
    /// When set, used instead of [`songbird_process_env::var`] for identity `family_id` resolution (tests).
    family_id_overrides: Option<Arc<HashMap<String, String>>>,
    /// Crypto provider for signing IPC registrations via `BearDog` Ed25519 delegation.
    /// `None` in standalone mode (no `FAMILY_ID`) — registrations proceed unsigned.
    crypto_provider: Option<Arc<songbird_crypto_provider::CryptoProvider>>,
    http_handler: Arc<HttpHandler>,
    stun_handler: Arc<StunHandler>,
    discovery_handler: Arc<DiscoveryHandler>,
    rendezvous_handler: Arc<RendezvousHandler>,
    peer_handler: Arc<PeerHandler>,
    birdsong_handler: Arc<BirdSongHandler>,
    relay_handler: Arc<RelayHandler>,
    mesh_handler: Arc<MeshHandler>,
    onion_handler: Arc<OnionHandler>,
    punch_handler: Arc<PunchHandler>,
    tor_handler: Arc<TorHandler>,
    igd_handler: Arc<IgdHandler>,
    start_time: Arc<RwLock<std::time::Instant>>,
    /// When set, `federation.*` methods reflect live [`FederationState`].
    federation_state: Option<Arc<FederationState>>,
    /// Virtual endpoint relay manager (Phase 1: shadow mode).
    virtual_relay: Arc<virtual_relay::VirtualRelayManager>,
    /// Capability-based HTTP proxy router for `http.proxy`.
    capability_router: Arc<CapabilityProxyRouter>,
    /// UDS connection pool for `capability.call` dispatch (avoids per-request connect/disconnect).
    ipc_pool: Arc<ipc_pool::IpcConnectionPool>,
    /// Topic-based gossip subscriptions — local primals register interest and receive proactive delivery.
    gossip_subscriptions: Arc<std::sync::RwLock<GossipSubscriptionRegistry>>,
    /// Graph intelligence delegate for `graph.validate` (orchestrator-injected;
    /// `None` on standalone handlers leaves the method honestly unavailable).
    graph_delegate: Option<Arc<dyn GraphIntelligenceDelegate>>,
}

impl IpcServiceHandler {
    /// Access the mesh handler (for startup auto-seeding from `SONGBIRD_PEERS`).
    #[must_use]
    pub const fn mesh_handler(&self) -> &Arc<MeshHandler> {
        &self.mesh_handler
    }

    /// Access the capability proxy router (for post-construction route registration).
    #[must_use]
    pub const fn capability_router(&self) -> &Arc<CapabilityProxyRouter> {
        &self.capability_router
    }

    /// Return drawbridge and proxy-router capabilities advertised at runtime.
    ///
    /// These are capabilities registered via `SONGBIRD_PROXY_ROUTES` and
    /// `SONGBIRD_DRAWBRIDGE_ROUTES` that should be included in `capabilities.list`
    /// alongside the static native capabilities.
    #[must_use]
    pub fn runtime_capabilities(&self) -> Vec<String> {
        let mut caps = self.capability_router.list_capabilities();

        let drawbridge_config = DrawbridgeConfig::from_env();
        for route in &drawbridge_config.routes {
            let cap = &route.capability;
            if !cap.starts_with('_') && !caps.contains(cap) {
                caps.push(cap.clone());
            }
        }

        caps
    }

    /// Attach the graph intelligence delegate so `graph.validate` routes on
    /// every door (UDS, Windows TCP fallback, HTTP).
    #[must_use]
    pub fn with_graph_intelligence(
        mut self,
        delegate: Arc<dyn GraphIntelligenceDelegate>,
    ) -> Self {
        self.graph_delegate = Some(delegate);
        self
    }
}

/// All handler instances built by `build_handlers()`.
pub(super) type HandlerBundle = (
    Arc<StunHandler>,
    Arc<RendezvousHandler>,
    Arc<PeerHandler>,
    Arc<BirdSongHandler>,
    Arc<RelayHandler>,
    Arc<MeshHandler>,
    Arc<OnionHandler>,
    Arc<PunchHandler>,
    Arc<TorHandler>,
    Arc<IgdHandler>,
);

#[cfg(test)]
mod capability_call_remote_tests;
#[cfg(test)]
mod service_tests;
