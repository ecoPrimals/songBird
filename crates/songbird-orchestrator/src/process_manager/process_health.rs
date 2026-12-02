// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2024-2026 ecoPrimals

//! Process health checks including zombie detection via `/proc`.

use songbird_types::process_ops;

use super::ProcessManager;

impl ProcessManager {
    /// Check if a process is running and healthy (v3.17.0)
    #[cfg_attr(not(test), expect(dead_code, reason = "used by process_manager unit tests"))]
    pub(crate) fn is_process_running(&self, pid: u32) -> bool {
        process_ops::is_process_running(pid)
    }

    /// Whether `pid` is a live instance of this program — what a pid file has to prove.
    /// A number that some other program (or one of its threads) now carries does not count.
    pub(crate) fn is_instance_running(&self, pid: u32) -> bool {
        process_ops::is_same_program_running(pid)
    }
}
