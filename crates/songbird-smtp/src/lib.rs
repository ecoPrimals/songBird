// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tower Atomic SMTP — sovereign mail through the NUCLEUS.
//!
//! Mail is electron transfer. SMTP is the oxidation-reduction shuttle.
//! Oxidation (lose electron) = SEND mail. Reduction (gain electron) = RECEIVE mail.
//!
//! ```text
//! INBOUND:   :2525 ← songbird accepts → beardog verifies → skunkbat filters → nestgate stores
//! OUTBOUND:  neutron_write → beardog signs DKIM → songbird relays → :587 → remote MX
//! ```
//!
//! The Tower Atomic IS the mail server:
//! - beardog: DKIM signing (Ed25519), TLS (STARTTLS), sender verification
//! - songbird: TCP listener, SMTP state machine, relay
//! - skunkbat: spam filtering, antibody matching, rate limiting
//! - nestgate: Maildir storage (inbox/sent/drafts)
//! - swarmVine: gossip notification across gates
//! - neutron: channel notification (membrane-pulse)

pub mod error;
pub mod session;
pub mod maildir;
pub mod envelope;

use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::{info, warn, error};

/// Default SMTP listen port (internal — Tor/router maps :25 → :2525).
pub const DEFAULT_SMTP_PORT: u16 = 2525;

/// Default submission port (internal — Tor/router maps :587 → :5870).
pub const DEFAULT_SUBMISSION_PORT: u16 = 5870;

/// Sovereign SMTP server configuration.
#[derive(Debug, Clone)]
pub struct SmtpConfig {
    /// Listen address for SMTP inbound.
    pub listen_addr: SocketAddr,
    /// Hostname announced in EHLO/HELO banner.
    pub hostname: String,
    /// Domains we accept mail for.
    pub local_domains: Vec<String>,
    /// Maildir root for storing received messages.
    pub maildir_root: String,
    /// Maximum message size in bytes (default 25MB).
    pub max_message_size: usize,
}

impl Default for SmtpConfig {
    fn default() -> Self {
        Self {
            listen_addr: SocketAddr::from(([127, 0, 0, 1], DEFAULT_SMTP_PORT)),
            hostname: "mail.primals.eco".to_string(),
            local_domains: vec![
                "primals.eco".to_string(),
                "gaia.primals.eco".to_string(),
                "nestgate.io".to_string(),
            ],
            maildir_root: if cfg!(windows) {
                r"C:\Users\mokke\Desktop\Gaia\mail".to_string()
            } else {
                "/opt/ecoPrimals/mail".to_string()
            },
            max_message_size: 25 * 1024 * 1024,
        }
    }
}

/// Start the sovereign SMTP listener.
///
/// Accepts TCP connections and spawns a session handler for each.
/// Each session runs the SMTP state machine (EHLO → MAIL FROM → RCPT TO → DATA → .).
pub async fn serve(config: SmtpConfig) -> Result<(), error::SmtpError> {
    let listener = TcpListener::bind(config.listen_addr).await?;
    info!(
        addr = %config.listen_addr,
        hostname = %config.hostname,
        domains = ?config.local_domains,
        "Tower Atomic SMTP listening — mail is electron transfer"
    );

    loop {
        match listener.accept().await {
            Ok((stream, peer)) => {
                let cfg = config.clone();
                tokio::spawn(async move {
                    info!(peer = %peer, "SMTP connection accepted");
                    if let Err(e) = session::handle_session(stream, peer, &cfg).await {
                        warn!(peer = %peer, error = %e, "SMTP session error");
                    }
                });
            }
            Err(e) => {
                error!(error = %e, "SMTP accept error");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_sovereign_domains() {
        let cfg = SmtpConfig::default();
        assert!(cfg.local_domains.contains(&"primals.eco".to_string()));
        assert!(cfg.local_domains.contains(&"nestgate.io".to_string()));
        assert_eq!(cfg.hostname, "mail.primals.eco");
    }

    #[test]
    fn default_port_is_2525() {
        let cfg = SmtpConfig::default();
        assert_eq!(cfg.listen_addr.port(), 2525);
    }

    #[test]
    fn max_message_size_is_25mb() {
        let cfg = SmtpConfig::default();
        assert_eq!(cfg.max_message_size, 25 * 1024 * 1024);
    }
}
