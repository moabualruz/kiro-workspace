//! VCS module - Version control system integration
//!
//! Translated from: packages/opencode/src/project/vcs.ts

use serde::{Deserialize, Serialize};
use std::process::Command;
use std::sync::Arc;
use tokio::sync::Mutex;

// use crate::bus::bus_event::BusEvent;
// use crate::bus::Bus;
// use crate::util::log::Log;
// use crate::project::instance::Instance;
// use crate::file::watcher::FileWatcher;

/// VCS information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VcsInfo {
    pub branch: String,
}

/// VCS state
struct VcsState {
    branch: Box<dyn Fn() -> Option<String> + Send + Sync>,
    unsubscribe: Option<Box<dyn Fn() + Send + Sync>>,
}

/// VCS namespace - handles version control system operations
pub mod vcs {
    use super::*;

    // const LOG: Log = Log::create("vcs");

    /// VCS events
    pub mod event {
        pub const BRANCH_UPDATED: &str = "vcs.branch.updated";
    }

    /// Get current Git branch
    async fn current_branch(worktree: &str) -> Option<String> {
        let output = Command::new("git")
            .args(&["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(worktree)
            .output()
            .ok()?;

        if output.status.success() {
            Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            None
        }
    }

    /// VCS state holder
    static VCS_STATE: Mutex<Option<VcsState>> = Mutex::new(None);

    /// Initialize VCS state
    pub async fn init() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut state_guard = VCS_STATE.lock().await;
        if state_guard.is_some() {
            return Ok(());
        }

        // Simplified - would check if project uses git
        // if Instance::project().await?.vcs != Some("git".to_string()) {
        //     *state_guard = Some(VcsState {
        //         branch: Box::new(|| None),
        //         unsubscribe: None,
        //     });
        //     return Ok(());
        // }

        // let worktree = Instance::worktree().await?;
        let worktree = ".".to_string(); // Placeholder
        let current = current_branch(&worktree).await;

        // log.info("initialized", { branch: current });

        // File watcher subscription would go here
        // let unsubscribe = Bus::subscribe(FileWatcher::event_updated(), |evt| {
        //     // Handle branch changes
        // });

        *state_guard = Some(VcsState {
            branch: Box::new(move || current.clone()),
            unsubscribe: None, // unsubscribe,
        });

        Ok(())
    }

    /// Get current branch
    pub async fn branch() -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        let state_guard = VCS_STATE.lock().await;
        if let Some(state) = state_guard.as_ref() {
            Ok((state.branch)())
        } else {
            Ok(None)
        }
    }
}

// Re-export main types and functions
pub use vcs::*;