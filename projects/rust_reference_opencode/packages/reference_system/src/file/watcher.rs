// FileWatcher - File system watcher for detecting changes
// Translated from: packages/opencode/src/file/watcher.ts

use std::path::PathBuf;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::bus::bus_event::BusEvent;
use crate::bus::Bus;
use crate::config::config::Config;
use crate::flag::flag::Flag;
use crate::project::instance::Instance;
use crate::util::lazy::Lazy;
use crate::util::log::Log;

use super::ignore::file_ignore::FileIgnore;

pub mod file_watcher {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("file.watcher");
    }

    /// File watcher event types
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "lowercase")]
    pub enum WatcherEventType {
        Add,
        Change,
        Unlink,
    }

    /// File watcher updated event payload
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FileWatcherUpdatedPayload {
        pub file: String,
        pub event: WatcherEventType,
    }

    /// Events emitted by the file watcher
    pub struct Event;

    impl Event {
        /// Event emitted when a file is updated (added, changed, or deleted)
        pub fn updated() -> BusEvent<FileWatcherUpdatedPayload> {
            BusEvent::define("file.watcher.updated")
        }
    }

    /// Watcher backend types based on platform
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum WatcherBackend {
        Windows,
        FsEvents,
        Inotify,
    }

    impl WatcherBackend {
        /// Get the appropriate backend for the current platform
        pub fn for_current_platform() -> Option<Self> {
            #[cfg(target_os = "windows")]
            {
                Some(WatcherBackend::Windows)
            }
            #[cfg(target_os = "macos")]
            {
                Some(WatcherBackend::FsEvents)
            }
            #[cfg(target_os = "linux")]
            {
                Some(WatcherBackend::Inotify)
            }
            #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
            {
                None
            }
        }
    }

    /// Watcher subscription handle
    pub struct Subscription {
        // In a real implementation, this would hold the watcher handle
        // For translation purposes, we keep the structure
        _handle: Option<()>,
    }

    impl Subscription {
        pub async fn unsubscribe(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            // Unsubscribe logic would go here
            Ok(())
        }
    }

    /// File watcher state
    pub struct FileWatcherState {
        subs: Option<Vec<Subscription>>,
    }

    /// Lazy-loaded watcher instance
    /// In TypeScript this uses @parcel/watcher with platform-specific bindings
    fn create_watcher() -> impl Fn() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        || {
            // Platform-specific watcher initialization
            // In Rust, this would typically use the `notify` crate
            Ok(())
        }
    }

    /// Subscribe callback function type
    pub type SubscribeCallback = Box<dyn Fn(Option<Box<dyn std::error::Error + Send + Sync>>, Vec<WatchEvent>) + Send + Sync>;

    /// Watch event from the file system
    #[derive(Debug, Clone)]
    pub struct WatchEvent {
        pub path: PathBuf,
        pub event_type: WatchEventType,
    }

    /// Native watch event types
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum WatchEventType {
        Create,
        Update,
        Delete,
    }

    /// Initialize the file watcher state
    async fn init_state() -> Result<FileWatcherState, Box<dyn std::error::Error + Send + Sync>> {
        let project = Instance::project();

        // Only watch for git projects
        if project.vcs != "git" {
            return Ok(FileWatcherState { subs: None });
        }

        LOG.info("init", serde_json::json!({}));

        let backend = WatcherBackend::for_current_platform();
        if backend.is_none() {
            LOG.error("watcher backend not supported", serde_json::json!({
                "platform": std::env::consts::OS
            }));
            return Ok(FileWatcherState { subs: None });
        }

        let backend = backend.unwrap();
        LOG.info("watcher backend", serde_json::json!({
            "platform": std::env::consts::OS,
            "backend": format!("{:?}", backend)
        }));

        let cfg = Config::get().await?;
        let cfg_ignores: Vec<String> = cfg.watcher
            .as_ref()
            .and_then(|w| w.ignore.clone())
            .unwrap_or_default();

        let mut subs = Vec::new();

        // Subscribe callback that publishes events
        let subscribe_callback = |err: Option<Box<dyn std::error::Error + Send + Sync>>, evts: Vec<WatchEvent>| {
            if err.is_some() {
                return;
            }
            for evt in evts {
                let event_type = match evt.event_type {
                    WatchEventType::Create => WatcherEventType::Add,
                    WatchEventType::Update => WatcherEventType::Change,
                    WatchEventType::Delete => WatcherEventType::Unlink,
                };
                let payload = FileWatcherUpdatedPayload {
                    file: evt.path.to_string_lossy().to_string(),
                    event: event_type,
                };
                Bus::publish(Event::updated(), payload);
            }
        };

        // Watch project directory if experimental flag is enabled
        if Flag::opencode_experimental_filewatcher() {
            let ignore_patterns: Vec<String> = FileIgnore::patterns()
                .into_iter()
                .chain(cfg_ignores.clone())
                .collect();

            // In real implementation: subscribe to Instance.directory
            subs.push(Subscription { _handle: None });
        }

        // Get git directory and watch it
        let vcs_dir = get_git_dir(&Instance::worktree()).await;
        if let Some(vcs_dir) = vcs_dir {
            let vcs_dir_str = vcs_dir.to_string_lossy().to_string();
            if !cfg_ignores.contains(&".git".to_string()) && !cfg_ignores.contains(&vcs_dir_str) {
                // Watch git directory with specific ignores
                let _git_ignores = vec![
                    "hooks",
                    "info", 
                    "logs",
                    "objects",
                    "refs",
                    "worktrees",
                    "modules",
                    "lfs",
                ];
                // In real implementation: subscribe to vcs_dir
                subs.push(Subscription { _handle: None });
            }
        }

        Ok(FileWatcherState { subs: Some(subs) })
    }

    /// Cleanup the file watcher state
    async fn cleanup_state(state: &FileWatcherState) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Some(subs) = &state.subs {
            for sub in subs {
                sub.unsubscribe().await?;
            }
        }
        Ok(())
    }

    /// Get the git directory for a worktree
    async fn get_git_dir(worktree: &str) -> Option<PathBuf> {
        // Run: git rev-parse --git-dir
        let output = tokio::process::Command::new("git")
            .arg("rev-parse")
            .arg("--git-dir")
            .current_dir(worktree)
            .output()
            .await
            .ok()?;

        if !output.status.success() {
            return None;
        }

        let git_dir = String::from_utf8_lossy(&output.stdout)
            .trim()
            .to_string();

        let worktree_path = PathBuf::from(worktree);
        Some(worktree_path.join(&git_dir).canonicalize().ok()?)
    }

    lazy_static::lazy_static! {
        static ref STATE: Mutex<Option<FileWatcherState>> = Mutex::new(None);
    }

    /// Initialize the file watcher
    ///
    /// Starts watching the project directory and git directory for changes.
    /// Respects the OPENCODE_EXPERIMENTAL_DISABLE_FILEWATCHER flag.
    pub fn init() {
        if Flag::opencode_experimental_disable_filewatcher() {
            return;
        }

        tokio::spawn(async {
            match init_state().await {
                Ok(state) => {
                    let mut guard = STATE.lock().await;
                    *guard = Some(state);
                }
                Err(e) => {
                    LOG.error("failed to initialize file watcher", serde_json::json!({
                        "error": e.to_string()
                    }));
                }
            }
        });
    }

    /// Shutdown the file watcher
    pub async fn shutdown() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let guard = STATE.lock().await;
        if let Some(state) = &*guard {
            cleanup_state(state).await?;
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_watcher_backend_for_platform() {
            let backend = WatcherBackend::for_current_platform();
            // Should return Some on major platforms
            #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
            assert!(backend.is_some());
        }

        #[test]
        fn test_watcher_event_types() {
            assert_eq!(
                serde_json::to_string(&WatcherEventType::Add).unwrap(),
                "\"add\""
            );
            assert_eq!(
                serde_json::to_string(&WatcherEventType::Change).unwrap(),
                "\"change\""
            );
            assert_eq!(
                serde_json::to_string(&WatcherEventType::Unlink).unwrap(),
                "\"unlink\""
            );
        }
    }
}

// Re-export at module level for convenience
pub use file_watcher::*;
