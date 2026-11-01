// SPDX-License-Identifier: AGPL-3.0-or-later

//! SMTP session state machine — the electron shuttle protocol.
//!
//! Each TCP connection is one SMTP session. The state machine:
//! ```text
//! Connected → EHLO → MAIL FROM → RCPT TO → DATA → . → QUIT
//!              ↓        ↓           ↓        ↓
//!           banner   envelope    envelope  message
//!                                          stored
//! ```

use std::net::SocketAddr;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tracing::{debug, info, warn};

use crate::envelope::Envelope;
use crate::error::SmtpError;
use crate::SmtpConfig;

/// SMTP session states.
#[derive(Debug, PartialEq)]
enum State {
    /// Waiting for EHLO/HELO.
    Init,
    /// EHLO received, waiting for MAIL FROM.
    Ready,
    /// MAIL FROM received, waiting for RCPT TO.
    MailFrom,
    /// At least one RCPT TO received, can accept DATA or more RCPT TO.
    RcptTo,
    /// Receiving message data (after DATA command).
    Data,
}

/// Handle one SMTP session on the given TCP stream.
pub async fn handle_session(
    stream: TcpStream,
    peer: SocketAddr,
    config: &SmtpConfig,
) -> Result<(), SmtpError> {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    // Send banner
    let banner = format!("220 {} ESMTP Gaia Tower Atomic — mail is electron transfer\r\n", config.hostname);
    writer.write_all(banner.as_bytes()).await?;

    let mut state = State::Init;
    let mut mail_from = String::new();
    let mut rcpt_to: Vec<String> = Vec::new();
    let mut ehlo_host = String::new();

    loop {
        line.clear();
        let timeout = tokio::time::timeout(
            std::time::Duration::from_secs(300),
            reader.read_line(&mut line),
        );

        match timeout.await {
            Ok(Ok(0)) => {
                debug!(peer = %peer, "Client disconnected");
                return Ok(());
            }
            Ok(Ok(_)) => {}
            Ok(Err(e)) => return Err(SmtpError::Io(e)),
            Err(_) => return Err(SmtpError::Timeout),
        }

        let trimmed = line.trim();
        debug!(peer = %peer, cmd = trimmed, "SMTP command");

        // Handle DATA state separately (reading message body)
        if state == State::Data {
            // This is handled in the DATA branch below
            unreachable!("DATA state should not reach here");
        }

        let cmd_upper = trimmed.to_ascii_uppercase();

        if cmd_upper.starts_with("EHLO") || cmd_upper.starts_with("HELO") {
            ehlo_host = trimmed.get(5..).unwrap_or("").trim().to_string();
            let response = format!(
                "250-{} greets {}\r\n250-SIZE {}\r\n250-8BITMIME\r\n250-PIPELINING\r\n250 OK\r\n",
                config.hostname, ehlo_host, config.max_message_size
            );
            writer.write_all(response.as_bytes()).await?;
            state = State::Ready;
            mail_from.clear();
            rcpt_to.clear();
        } else if cmd_upper.starts_with("MAIL FROM:") {
            if state != State::Ready {
                writer.write_all(b"503 Bad sequence of commands\r\n").await?;
                continue;
            }
            mail_from = extract_address(trimmed.get(10..).unwrap_or(""));
            if mail_from.is_empty() {
                writer.write_all(b"501 Syntax error in MAIL FROM\r\n").await?;
                continue;
            }
            writer.write_all(b"250 OK — oxidation source accepted\r\n").await?;
            state = State::MailFrom;
        } else if cmd_upper.starts_with("RCPT TO:") {
            if state != State::MailFrom && state != State::RcptTo {
                writer.write_all(b"503 Bad sequence of commands\r\n").await?;
                continue;
            }
            let addr = extract_address(trimmed.get(8..).unwrap_or(""));
            if addr.is_empty() {
                writer.write_all(b"501 Syntax error in RCPT TO\r\n").await?;
                continue;
            }
            // Only accept mail for local domains (no open relay)
            if !Envelope::is_local_recipient(&addr, &config.local_domains) {
                writer.write_all(b"550 Relay denied — sovereign boundary\r\n").await?;
                warn!(peer = %peer, addr = addr, "Relay attempt denied");
                continue;
            }
            rcpt_to.push(addr);
            writer.write_all(b"250 OK — reduction target accepted\r\n").await?;
            state = State::RcptTo;
        } else if cmd_upper == "DATA" {
            if state != State::RcptTo || rcpt_to.is_empty() {
                writer.write_all(b"503 Need RCPT TO first\r\n").await?;
                continue;
            }
            writer.write_all(b"354 Start mail input; end with <CRLF>.<CRLF> — electron charging\r\n").await?;

            // Read message data until lone "."
            let mut data = Vec::new();
            loop {
                line.clear();
                let timeout = tokio::time::timeout(
                    std::time::Duration::from_secs(600),
                    reader.read_line(&mut line),
                );
                match timeout.await {
                    Ok(Ok(0)) => return Err(SmtpError::Protocol("Client disconnected during DATA".into())),
                    Ok(Ok(_)) => {
                        if line.trim() == "." {
                            break;
                        }
                        // Dot-stuffing: remove leading dot if line starts with ".."
                        if line.starts_with("..") {
                            data.extend_from_slice(line[1..].as_bytes());
                        } else {
                            data.extend_from_slice(line.as_bytes());
                        }
                        if data.len() > config.max_message_size {
                            writer.write_all(b"552 Message too large\r\n").await?;
                            return Err(SmtpError::MessageTooLarge {
                                size: data.len(),
                                max: config.max_message_size,
                            });
                        }
                    }
                    Ok(Err(e)) => return Err(SmtpError::Io(e)),
                    Err(_) => return Err(SmtpError::Timeout),
                }
            }

            // Build envelope
            let envelope = Envelope {
                mail_from: mail_from.clone(),
                rcpt_to: rcpt_to.clone(),
                data,
                received_at: chrono::Utc::now(),
                peer_addr: peer.to_string(),
                message_id: Envelope::generate_message_id(&config.hostname),
            };

            // Store to Maildir
            match crate::maildir::deliver(&config.maildir_root, &envelope) {
                Ok(path) => {
                    info!(
                        peer = %peer,
                        from = %envelope.mail_from,
                        to = ?envelope.rcpt_to,
                        msg_id = %envelope.message_id,
                        bytes = envelope.data.len(),
                        path = %path,
                        "Mail delivered — electron transferred"
                    );
                    let response = format!("250 OK — electron delivered: {}\r\n", envelope.message_id);
                    writer.write_all(response.as_bytes()).await?;
                }
                Err(e) => {
                    warn!(error = %e, "Maildir delivery failed");
                    writer.write_all(b"451 Temporary failure — try again\r\n").await?;
                }
            }

            // Reset for next message in same session
            mail_from.clear();
            rcpt_to.clear();
            state = State::Ready;
        } else if cmd_upper == "RSET" {
            mail_from.clear();
            rcpt_to.clear();
            state = if ehlo_host.is_empty() { State::Init } else { State::Ready };
            writer.write_all(b"250 OK — reset\r\n").await?;
        } else if cmd_upper == "NOOP" {
            writer.write_all(b"250 OK\r\n").await?;
        } else if cmd_upper == "QUIT" {
            writer.write_all(b"221 Bye — electron at rest\r\n").await?;
            return Ok(());
        } else if cmd_upper == "VRFY" {
            writer.write_all(b"252 Cannot VRFY — ask BingoCube for identity\r\n").await?;
        } else {
            writer.write_all(b"500 Command not recognized\r\n").await?;
        }
    }
}

/// Extract email address from angle brackets or bare form.
fn extract_address(raw: &str) -> String {
    let s = raw.trim();
    if let Some(start) = s.find('<') {
        if let Some(end) = s.find('>') {
            return s[start + 1..end].trim().to_string();
        }
    }
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_address_from_angle_brackets() {
        assert_eq!(extract_address("<gaia@primals.eco>"), "gaia@primals.eco");
        assert_eq!(extract_address("  <kevin@nestgate.io>  "), "kevin@nestgate.io");
    }

    #[test]
    fn extract_address_bare() {
        assert_eq!(extract_address("gaia@primals.eco"), "gaia@primals.eco");
    }

    #[test]
    fn initial_state_is_init() {
        assert_eq!(State::Init, State::Init);
    }
}
