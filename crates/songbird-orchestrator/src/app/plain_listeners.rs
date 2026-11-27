// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright 2025-2026 ecoPrimals Project

//! Where the plain TCP JSON-RPC listeners bind.
//!
//! These listeners serve the primals on this machine when there is no Unix socket
//! (Windows, Android). A call on them cannot carry a lineage proof, and they answer
//! every method. Bound to every address they are a second way in beside the door:
//! on Windows the one derived from the mesh port even takes that port's IPv4 side, so
//! family peers reach it instead of the door and cannot be challenged.
//!
//! So while the lineage gate is enforcing they stay on this host, as the tarpc port
//! does, and the network comes in through the door. `SONGBIRD_IPC_BIND` names another
//! address for an operator who wants one.

/// The operator's override for the plain listeners' address.
pub(crate) const ENV_IPC_BIND: &str = "SONGBIRD_IPC_BIND";

const THIS_HOST: &str = "127.0.0.1";

/// The address a plain TCP JSON-RPC listener binds: what the operator named, else this
/// host while the lineage gate is enforcing, else the configured address.
pub(crate) fn host(configured: &str) -> String {
    let named = songbird_process_env::var(ENV_IPC_BIND).ok();
    choose(named.as_deref(), super::http_server::lineage_door::is_enforcing(), configured)
}

fn choose(named: Option<&str>, enforcing: bool, configured: &str) -> String {
    match named.map(str::trim).filter(|n| !n.is_empty()) {
        Some(named) => named.to_string(),
        None if enforcing => THIS_HOST.to_string(),
        None => configured.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_the_gate_off_the_configured_address_stands() {
        assert_eq!(choose(None, false, "0.0.0.0"), "0.0.0.0");
        assert_eq!(choose(None, false, "192.0.2.7"), "192.0.2.7");
    }

    #[test]
    fn with_the_gate_enforcing_the_listener_stays_on_this_host() {
        assert_eq!(choose(None, true, "0.0.0.0"), "127.0.0.1");
        assert_eq!(choose(None, true, "192.0.2.7"), "127.0.0.1");
    }

    #[test]
    fn the_operator_can_name_another_address_either_way() {
        assert_eq!(choose(Some("192.0.2.7"), true, "0.0.0.0"), "192.0.2.7");
        assert_eq!(choose(Some("192.0.2.7"), false, "0.0.0.0"), "192.0.2.7");
    }

    #[test]
    fn an_empty_override_is_no_override() {
        assert_eq!(choose(Some("  "), true, "0.0.0.0"), "127.0.0.1");
        assert_eq!(choose(Some(""), false, "0.0.0.0"), "0.0.0.0");
    }
}
