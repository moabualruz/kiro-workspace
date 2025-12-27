//! Global Bus module - Application-wide event broadcasting
//!
//! Translated from: packages/opencode/src/bus/global.ts

use tokio::sync::broadcast;
use serde::{Deserialize, Serialize};

/// Global event structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalEvent {
    #[serde(default)]
    pub directory: Option<String>,
    pub payload: serde_json::Value,
}

/// Global bus for cross-instance communication
pub struct GlobalBus;

impl GlobalBus {
    /// Global broadcast channel
    fn channel() -> &'static broadcast::Sender<GlobalEvent> {
        static CHANNEL: std::sync::OnceLock<broadcast::Sender<GlobalEvent>> = std::sync::OnceLock::new();
        CHANNEL.get_or_init(|| broadcast::channel(100).0)
    }

    /// Emit an event to all subscribers
    pub fn emit(event: GlobalEvent) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Self::channel().send(event)?;
        Ok(())
    }

    /// Subscribe to global events
    pub fn subscribe() -> broadcast::Receiver<GlobalEvent> {
        Self::channel().subscribe()
    }

    /// Get the number of active subscribers
    pub fn subscriber_count() -> usize {
        Self::channel().receiver_count()
    }
}

// Re-export main types and functions
pub use GlobalBus;