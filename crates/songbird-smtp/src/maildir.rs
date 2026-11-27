// SPDX-License-Identifier: AGPL-3.0-or-later

//! Maildir storage — nestgate stores the electron in its orbital.
//!
//! Standard Maildir format:
//! ```text
//! mail/
//!   gaia@primals.eco/
//!     new/        ← unread messages land here
//!     cur/        ← read messages move here
//!     tmp/        ← atomic write staging
//!   kevin@gaia.primals.eco/
//!     new/
//!     cur/
//!     tmp/
//! ```

use crate::envelope::Envelope;
use std::fs;
use std::path::{Path, PathBuf};
use tracing::debug;

/// Deliver an envelope to Maildir format on disk.
///
/// Creates the maildir structure if it doesn't exist.
/// Returns the path where the message was stored.
pub fn deliver(maildir_root: &str, envelope: &Envelope) -> Result<String, std::io::Error> {
    for recipient in &envelope.rcpt_to {
        let maildir = maildir_for(maildir_root, recipient);
        ensure_maildir(&maildir)?;

        let filename = format!(
            "{}.{}.{}",
            envelope.received_at.timestamp(),
            envelope.message_id.trim_matches(|c| c == '<' || c == '>'),
            sanitize_for_filename(recipient)
        );

        // Write to tmp/ first (atomic)
        let tmp_path = maildir.join("tmp").join(&filename);
        let new_path = maildir.join("new").join(&filename);

        // Build the full message with Received header prepended
        let received_header = format!(
            "Received: from {} by {} with SMTP; {}\r\n",
            envelope.peer_addr,
            "mail.primals.eco",
            envelope.received_at.to_rfc2822()
        );

        let mut full_message = received_header.into_bytes();
        full_message.extend_from_slice(&envelope.data);

        fs::write(&tmp_path, &full_message)?;

        // Move tmp/ → new/ (atomic on same filesystem)
        fs::rename(&tmp_path, &new_path)?;

        debug!(
            recipient = recipient,
            path = %new_path.display(),
            bytes = full_message.len(),
            "Maildir: electron stored in new/"
        );
    }

    Ok(format!("{}/new/", maildir_root))
}

/// Resolve the maildir path for a recipient address.
fn maildir_for(root: &str, address: &str) -> PathBuf {
    let sanitized = sanitize_for_filename(address);
    Path::new(root).join(sanitized)
}

/// Ensure the Maildir directory structure exists.
fn ensure_maildir(maildir: &Path) -> Result<(), std::io::Error> {
    for subdir in &["new", "cur", "tmp"] {
        fs::create_dir_all(maildir.join(subdir))?;
    }
    Ok(())
}

/// Sanitize an email address for use as a directory name.
fn sanitize_for_filename(addr: &str) -> String {
    addr.chars()
        .map(|c| if c.is_alphanumeric() || c == '@' || c == '.' || c == '-' || c == '_' {
            c
        } else {
            '_'
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maildir_path_includes_address() {
        let path = maildir_for("/mail", "gaia@primals.eco");
        assert!(path.to_string_lossy().contains("gaia@primals.eco"));
    }

    #[test]
    fn sanitize_preserves_email() {
        assert_eq!(sanitize_for_filename("gaia@primals.eco"), "gaia@primals.eco");
        assert_eq!(sanitize_for_filename("kevin+tag@nestgate.io"), "kevin_tag@nestgate.io");
    }

    #[test]
    fn ensure_maildir_creates_structure() {
        let tmp = std::env::temp_dir().join("gaia_smtp_test_maildir");
        let _ = fs::remove_dir_all(&tmp);
        ensure_maildir(&tmp).unwrap();
        assert!(tmp.join("new").exists());
        assert!(tmp.join("cur").exists());
        assert!(tmp.join("tmp").exists());
        let _ = fs::remove_dir_all(&tmp);
    }
}
