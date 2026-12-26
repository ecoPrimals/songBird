// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2024-2026 ecoPrimals

#![forbid(unsafe_code)]

mod capability;
mod content;
mod gossip;
mod introspection;
mod mesh;
mod network;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

use super::IpcServiceHandler;
use crate::tower_atomic::JsonRpcHandler;
use capability::dispatch_capability;
use content::dispatch_content;
use gossip::dispatch_gossip;
use introspection::dispatch_introspection;
use mesh::dispatch_mesh;
use network::dispatch_network;
use serde_json::Value;
use songbird_types::json_rpc_method::{
    AcmeMethod, CapabilitiesMethod, GraphMethod, HttpMethod, JsonRpcMethod, RouteMethod,
    TowerMethod,
};

/// Domain-routed JSON-RPC dispatch for [`IpcServiceHandler`].
pub trait IpcServiceDispatch: Send + Sync {
    /// Route a parsed JSON-RPC method to the appropriate domain handler.
    fn handle(
        &self,
        method: JsonRpcMethod,
        params: Value,
    ) -> impl std::future::Future<Output = Result<Value, String>> + Send;
}

impl IpcServiceDispatch for IpcServiceHandler {
    async fn handle(&self, method: JsonRpcMethod, params: Value) -> Result<Value, String> {
        match method {
            JsonRpcMethod::Primal(_)
            | JsonRpcMethod::Rpc(_)
            | JsonRpcMethod::Capabilities(
                CapabilitiesMethod::Discover
                | CapabilitiesMethod::List
                | CapabilitiesMethod::Methods,
            )
            | JsonRpcMethod::Health(_)
            | JsonRpcMethod::Identity
            | JsonRpcMethod::IdentityGet(_)
            | JsonRpcMethod::Btsp(_)
            | JsonRpcMethod::Lifecycle(_) => dispatch_introspection(self, method, params).await,

            JsonRpcMethod::Http(HttpMethod::Request) => self.handle_http_request(params).await,
            JsonRpcMethod::Http(HttpMethod::Get) => self.handle_http_get(params).await,
            JsonRpcMethod::Http(HttpMethod::Post) => self.handle_http_post(params).await,
            JsonRpcMethod::Http(HttpMethod::Put) => self.handle_http_put(params).await,
            JsonRpcMethod::Http(HttpMethod::Delete) => self.handle_http_delete(params).await,
            JsonRpcMethod::Http(HttpMethod::Proxy) => self.handle_http_proxy(params).await,

            JsonRpcMethod::Route(RouteMethod::Add) => self.handle_route_add(params).await,
            JsonRpcMethod::Route(RouteMethod::Remove) => self.handle_route_remove(params).await,
            JsonRpcMethod::Route(RouteMethod::List) => self.handle_route_list().await,

            JsonRpcMethod::Tower(TowerMethod::Health) => self.handle_tower_health().await,
            JsonRpcMethod::Tower(TowerMethod::MeshStatus) => self.handle_tower_mesh_status().await,

            JsonRpcMethod::Acme(AcmeMethod::ChallengeReady) => {
                self.handle_acme_challenge_ready(params).await
            }
            JsonRpcMethod::Acme(AcmeMethod::ChallengeCleanup) => {
                self.handle_acme_challenge_cleanup(params).await
            }

            JsonRpcMethod::Ipc(_)
            | JsonRpcMethod::Capabilities(CapabilitiesMethod::Resolve | CapabilitiesMethod::Call)
            | JsonRpcMethod::Discovery(_)
            | JsonRpcMethod::Rendezvous(_)
            | JsonRpcMethod::Peer(_) => dispatch_capability(self, method, params).await,

            JsonRpcMethod::Mesh(_) => dispatch_mesh(self, method, params).await,
            JsonRpcMethod::Gossip(_) => dispatch_gossip(self, method, params).await,
            JsonRpcMethod::Content(_) => dispatch_content(self, method, params).await,

            JsonRpcMethod::Graph(GraphMethod::Validate) => {
                self.handle_graph_validate(params).await
            }
            JsonRpcMethod::Graph(_) => Err(String::from(
                "graph intelligence beyond validate is not wired on this transport",
            )),

            JsonRpcMethod::Stun(_)
            | JsonRpcMethod::Igd(_)
            | JsonRpcMethod::Relay(_)
            | JsonRpcMethod::Birdsong(_)
            | JsonRpcMethod::Punch(_)
            | JsonRpcMethod::Onion(_)
            | JsonRpcMethod::Federation(_)
            | JsonRpcMethod::Tor(_) => dispatch_network(self, method, params).await,

            other => Err(format!("Unknown method: {other}")),
        }
    }
}

impl JsonRpcHandler for IpcServiceHandler {
    async fn handle(&self, method: &str, params: Value) -> Result<Value, String> {
        let method = match JsonRpcMethod::parse_ipc(method) {
            Ok(m) => m,
            Err(e) => return Err(e.into_message()),
        };
        <Self as IpcServiceDispatch>::handle(self, method, params).await
    }
}

impl IpcServiceHandler {
    /// Route `graph.validate` to the injected graph intelligence delegate.
    pub(super) async fn handle_graph_validate(&self, params: Value) -> Result<Value, String> {
        match &self.graph_delegate {
            Some(delegate) => delegate.validate_graph(&params),
            None => Err(String::from(
                "graph.validate unavailable: no graph intelligence delegate attached",
            )),
        }
    }
}
