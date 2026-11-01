// SPDX-License-Identifier: AGPL-3.0-or-later

//! Mail envelope — the electron orbital that carries the charge.
//!
//! In SMTP redox:
//! - The ENVELOPE is the orbital (transport wrapper)
//! - The MESSAGE is the charge (actual content)
//! - MAIL FROM is the oxidation source (who loses the electron)
//! - RCPT TO is the reduction target (who gains the electron)

use serde::{Deserialize, Serialize};

/// A mail envelope — parsed from SMTP MAIL FROM / RCPT TO / DATA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope {
    /// Sender address (MAIL FROM).
    pub mail_from: String,
    /// Recipient addresses (RCPT TO — can be multiple).
    pub rcpt_to: Vec<String>,
    /// Raw message data (headers + body, after DATA command).
    pub data: Vec<u8>,
    /// Timestamp of receipt.
    pub received_at: chrono::DateTime<chrono::Utc>,
    /// Peer address that connected.
    pub peer_addr: String,
    /// Unique message ID (generated on receipt).
    pub message_id: String,
}

impl Envelope {
    /// Generate a unique message ID for this envelope.
    pub fn generate_message_id(hostname: &str) -> String {
        let ts = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
        let rand: u32 = (ts as u32).wrapping_mul(2654435761);
        format!("<{ts:x}.{rand:x}@{hostname}>")
    }

    /// Check if a recipient is local to one of our domains.
    pub fn is_local_recipient(addr: &str, local_domains: &[String]) -> bool {
        if let Some(domain) = addr.rsplit('@').next() {
            local_domains.iter().any(|d| d.eq_ignore_ascii_case(domain))
        } else {
            false
        }
    }

    /// Extract the domain part of an email address.
    pub fn domain_of(addr: &str) -> Option<&str> {
        addr.rsplit('@').next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_recipient_matches_domain() {
        let domains = vec!["primals.eco".to_string(), "nestgate.io".to_string()];
        assert!(Envelope::is_local_recipient("gaia@primals.eco", &domains));
        assert!(Envelope::is_local_recipient("kevin@nestgate.io", &domains));
        assert!(!Envelope::is_local_recipient("someone@gmail.com", &domains));
    }

    #[test]
    fn message_id_contains_hostname() {
        let id = Envelope::generate_message_id("mail.primals.eco");
        assert!(id.contains("@mail.primals.eco>"));
        assert!(id.starts_with('<'));
    }

    #[test]
    fn domain_of_extracts_correctly() {
        assert_eq!(Envelope::domain_of("gaia@primals.eco"), Some("primals.eco"));
        assert_eq!(Envelope::domain_of("user"), Some("user"));
    }
}
