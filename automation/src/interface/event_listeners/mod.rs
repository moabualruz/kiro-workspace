//! Event listeners for domain events.
//!
//! This module contains listeners that react to domain events and trigger
//! side effects such as logging, notifications, or user feedback.
//!
//! # Event Handling
//!
//! Event listeners are responsible for:
//!
//! - Listening for domain events published by the application layer
//! - Triggering side effects (logging, notifications, etc.)
//! - Handling errors gracefully without affecting other listeners
//! - Providing feedback to users about significant events
//!
//! # Listener Organization
//!
//! - `logging_listener`: Logs all domain events for debugging and auditing
//! - `notification_listener`: Sends notifications for important events
//!
//! # Design Principles
//!
//! - Listeners are independent and don't affect each other
//! - Listeners handle errors gracefully
//! - Listeners provide user feedback for significant events
//! - Listeners are stateless and reusable

pub mod logging_listener;
pub mod notification_listener;

// Re-export listener types
pub use logging_listener::LoggingEventListener;
pub use notification_listener::NotificationEventListener;

/// Event listener trait
pub trait EventListener: Send + Sync {
    /// Handle a domain event
    fn on_event(&self, event_type: &str, event_data: &str) -> Result<(), String>;
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::EventListener;
    pub use super::LoggingEventListener;
    pub use super::NotificationEventListener;
}
