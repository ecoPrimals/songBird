// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2024-2026 ecoPrimals

//! Graph intelligence delegate seam.
//!
//! The shared IPC door (every transport, including the Windows TCP fallback)
//! routes through [`super::IpcServiceHandler`], but the graph validator lives
//! in the orchestrator crate. This trait inverts the dependency: the handler
//! dispatches `graph.validate` to whichever implementation the embedder
//! injects via [`super::IpcServiceHandler::with_graph_intelligence`].

use serde_json::Value;

/// Orchestrator-provided graph intelligence for the shared IPC door.
pub trait GraphIntelligenceDelegate: Send + Sync {
    /// Validate a graph: JSON params in, validation result JSON out.
    ///
    /// Implementations deserialize `params` into their own graph dialect and
    /// return the validator's serialized result, or an error string suitable
    /// for a JSON-RPC error reply.
    fn validate_graph(&self, params: &Value) -> Result<Value, String>;
}