// SPDX-License-Identifier: AGPL-3.0-or-later

//! SMTP error types — redox reaction failures.

#[derive(Debug, thiserror::Error)]
pub enum SmtpError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Protocol error: {0}")]
    Protocol(String),

    #[error("Message too large: {size} bytes (max {max})")]
    MessageTooLarge { size: usize, max: usize },

    #[error("Unknown recipient: {0}")]
    UnknownRecipient(String),

    #[error("Relay denied: {0}")]
    RelayDenied(String),

    #[error("Authentication failed")]
    AuthFailed,

    #[error("TLS required")]
    TlsRequired,

    #[error("Timeout")]
    Timeout,
}
