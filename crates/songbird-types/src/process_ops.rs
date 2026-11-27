// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2024-2026 ecoPrimals

//! Cross-platform process lifecycle operations.
//!
//! Consolidates process existence checks and signal delivery used by the
//! orchestrator, execution agent, and deployment API.

use std::time::Duration;

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use tracing::debug;
use tracing::warn;

use crate::{SongbirdError, SongbirdResult};

/// Unix signal used to stop a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSignal {
    /// Graceful termination (`SIGTERM` on Unix).
    Terminate,
    /// Forceful kill (`SIGKILL` on Unix).
    Kill,
}

/// Check if a process is running and healthy.
///
/// On Linux, reads `/proc/{pid}/stat` and treats zombie (`Z`) and dead (`X`)
/// processes as not running. Falls back to `kill -0` when state is ambiguous.
#[must_use]
pub fn is_process_running(pid: u32) -> bool {
    #[cfg(unix)]
    {
        let stat_path = format!("/proc/{pid}/stat");
        if let Ok(contents) = fs::read_to_string(&stat_path) {
            if let Some(state_pos) = contents.rfind(')')
                && let Some(state_char) = contents[state_pos + 2..].chars().next()
            {
                return match state_char {
                    'Z' | 'X' | 'x' => {
                        debug!("PID {pid} is zombie/dead (state: {state_char})");
                        false
                    }
                    'R' | 'S' | 'D' | 'I' => {
                        debug!("PID {pid} is healthy (state: {state_char})");
                        true
                    }
                    'T' | 't' => {
                        warn!("PID {pid} is stopped/traced (state: {state_char})");
                        false
                    }
                    _ => kill_zero_check(pid),
                };
            }
        } else {
            debug!("PID {pid} does not exist (/proc entry missing)");
            return false;
        }

        kill_zero_check(pid)
    }

    #[cfg(windows)]
    {
        tasklist_check(pid)
    }

    #[cfg(not(any(unix, windows)))]
    {
        let _ = pid;
        warn!("Process existence check not implemented on this platform, assuming running");
        true
    }
}

/// Whether `pid` is a live process running this same program.
///
/// Use this, not [`is_process_running`], to decide whether a pid file still names a live
/// instance. A pid file outlives a reboot, and the kernel hands the number in it to whatever
/// starts next. On Linux that can even be a *thread* of another program: a thread has a
/// `/proc/<n>/stat` of its own, so [`is_process_running`] says yes for it, and an instance
/// that is long gone keeps the lock for as long as the other program runs.
#[must_use]
pub fn is_same_program_running(pid: u32) -> bool {
    if !is_process_running(pid) {
        return false;
    }

    #[cfg(target_os = "linux")]
    {
        if pid == std::process::id() {
            return true;
        }
        let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
        let theirs = fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        let ours = fs::read_to_string("/proc/self/comm").unwrap_or_default();
        let same = proc_entry_is_program(pid, &status, theirs.trim(), ours.trim());
        if !same {
            debug!("PID {pid} is alive but is not this program (it is '{}')", theirs.trim());
        }
        same
    }

    // Windows: `is_process_running` already counts only an image of this program.
    // Other platforms: no cheap way to tell, so the number alone decides, as before.
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

/// The decision behind [`is_same_program_running`] on Linux, on text already read from `/proc`.
///
/// `status` is `/proc/<pid>/status`; the names are `/proc/<pid>/comm` and `/proc/self/comm`.
/// The entry counts when it is a process and not a thread (its thread-group ID is its own
/// number) and carries this program's name. A copy started under a longer name
/// (`songbird.before-x`) is still this program; the kernel cuts names at 15 characters, so
/// one name being the start of the other is as close as the comparison can get.
#[cfg(any(target_os = "linux", test))]
fn proc_entry_is_program(pid: u32, status: &str, their_name: &str, our_name: &str) -> bool {
    let leader = status
        .lines()
        .find_map(|line| line.strip_prefix("Tgid:"))
        .and_then(|value| value.trim().parse::<u32>().ok());
    if leader != Some(pid) || their_name.is_empty() || our_name.is_empty() {
        return false;
    }
    their_name.starts_with(our_name) || our_name.starts_with(their_name)
}

#[cfg(windows)]
fn tasklist_check(pid: u32) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    match std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => {
            // Windows reuses pids across reboots; only a songbird image counts.
            let line = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
            line.contains(&format!("\"{pid}\"")) && line.starts_with("\"songbird")
        }
        Err(e) => {
            warn!("tasklist unavailable ({e}), assuming PID {pid} running");
            true
        }
    }
}

#[cfg(unix)]
fn kill_zero_check(pid: u32) -> bool {
    debug!("Using fallback kill -0 check for PID {pid}");
    std::process::Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .output()
        .is_ok_and(|output| output.status.success())
}

/// Send a signal to a process.
///
/// # Errors
///
/// Returns [`SongbirdError::Runtime`] when the signal cannot be delivered.
pub fn stop_process(pid: u32, signal: ProcessSignal) -> SongbirdResult<()> {
    #[cfg(unix)]
    {
        let sig_flag = match signal {
            ProcessSignal::Terminate => "-TERM",
            ProcessSignal::Kill => "-9",
        };
        let output = std::process::Command::new("kill")
            .arg(sig_flag)
            .arg(pid.to_string())
            .output()
            .map_err(|e| SongbirdError::Runtime {
                message: format!("Failed to run kill for PID {pid}: {e}"),
                component: Some(String::from("process_ops")),
                debug_info: None,
            })?;

        if output.status.success() {
            Ok(())
        } else {
            Err(SongbirdError::Runtime {
                message: format!("kill {sig_flag} failed for PID {pid}"),
                component: Some(String::from("process_ops")),
                debug_info: None,
            })
        }
    }

    #[cfg(windows)]
    {
        let _ = signal;
        let output = std::process::Command::new("taskkill")
            .arg("/PID")
            .arg(pid.to_string())
            .arg("/T")
            .output()
            .map_err(|e| SongbirdError::Runtime {
                message: format!("Failed to run taskkill for PID {pid}: {e}"),
                component: Some(String::from("process_ops")),
                debug_info: None,
            })?;

        if output.status.success() {
            Ok(())
        } else {
            Err(SongbirdError::Runtime {
                message: format!("taskkill failed for PID {pid}"),
                component: Some(String::from("process_ops")),
                debug_info: None,
            })
        }
    }

    #[cfg(not(any(unix, windows)))]
    {
        let _ = (pid, signal);
        Err(SongbirdError::Runtime {
            message: String::from("Process stopping is not supported on this platform"),
            component: Some(String::from("process_ops")),
            debug_info: None,
        })
    }
}

/// Gracefully stop a process: `SIGTERM`, wait, then `SIGKILL` if still running.
///
/// # Errors
///
/// Returns an error only when the initial `SIGTERM` fails to execute.
pub async fn stop_process_gracefully(pid: u32, term_wait: Duration) -> SongbirdResult<()> {
    let _ = stop_process(pid, ProcessSignal::Terminate);
    tokio::time::sleep(term_wait).await;
    if is_process_running(pid) {
        let _ = stop_process(pid, ProcessSignal::Kill);
    }
    Ok(())
}

/// Blocking variant of [`stop_process_gracefully`].
pub fn stop_process_gracefully_blocking(pid: u32, term_wait: Duration) -> SongbirdResult<()> {
    let _ = stop_process(pid, ProcessSignal::Terminate);
    std::thread::sleep(term_wait);
    if is_process_running(pid) {
        let _ = stop_process(pid, ProcessSignal::Kill);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test assertions")]

    use super::*;

    #[test]
    fn current_process_is_running() {
        let pid = std::process::id();
        assert!(is_process_running(pid));
    }

    #[test]
    fn nonexistent_pid_is_not_running() {
        assert!(!is_process_running(999_999));
    }

    #[cfg(unix)]
    #[test]
    fn pid_one_is_running_on_unix_when_proc_visible() {
        if std::path::Path::new("/proc/1/stat").exists() {
            assert!(is_process_running(1), "PID 1 (init/systemd) should be running");
        }
    }

    #[test]
    fn current_process_is_this_program() {
        assert!(is_same_program_running(std::process::id()));
    }

    #[test]
    fn nonexistent_pid_is_not_this_program() {
        assert!(!is_same_program_running(999_999));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn pid_one_is_running_but_is_not_this_program() {
        if std::path::Path::new("/proc/1/stat").exists() {
            assert!(!is_same_program_running(1), "init is alive, and it is not this program");
        }
    }

    /// What eastGate had on 2026-11-27: the lock held 2070 from the boot before, and after the
    /// reboot 2070 was a thread of turnserver (process 1929). 46 starts failed on it.
    #[test]
    fn a_thread_of_another_program_does_not_hold_the_lock() {
        let status = "Name:\tturnserver\nUmask:\t0022\nState:\tS (sleeping)\nTgid:\t1929\nNgid:\t0\nPid:\t2070\nPPid:\t1\n";
        assert!(!proc_entry_is_program(2070, status, "turnserver", "songbird"));
    }

    #[test]
    fn another_program_with_the_reused_number_does_not_hold_the_lock() {
        let status = "Name:\tturnserver\nTgid:\t2070\nPid:\t2070\n";
        assert!(!proc_entry_is_program(2070, status, "turnserver", "songbird"));
    }

    #[test]
    fn a_thread_of_this_program_is_not_an_instance() {
        let status = "Name:\ttokio-runtime-w\nTgid:\t1929\nPid:\t2070\n";
        assert!(!proc_entry_is_program(2070, status, "songbird", "songbird"));
    }

    #[test]
    fn this_program_holds_the_lock_also_under_a_longer_name() {
        let status = "Name:\tsongbird\nTgid:\t2070\nPid:\t2070\n";
        assert!(proc_entry_is_program(2070, status, "songbird", "songbird"));
        assert!(proc_entry_is_program(2070, status, "songbird.before", "songbird"));
        assert!(proc_entry_is_program(2070, status, "songbird", "songbird.before"));
    }

    #[test]
    fn an_entry_that_cannot_be_read_does_not_hold_the_lock() {
        assert!(!proc_entry_is_program(2070, "", "", "songbird"));
        assert!(!proc_entry_is_program(2070, "Name:\tsongbird\n", "songbird", "songbird"));
    }

    #[test]
    fn process_signal_variants_distinct() {
        assert_ne!(ProcessSignal::Terminate, ProcessSignal::Kill);
    }
}
