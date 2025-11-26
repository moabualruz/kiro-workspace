//! Domain event trait and types.
//!
//! Defines the DomainEvent trait that all domain events should implement.

use chrono::{DateTime, Utc};

/// Trait for all domain events.
///
/// Domain events represent significant business occurrences that have happened
/// in the past. They are immutable and include metadata about when and where
/// they occurred.
pub trait DomainEvent: Send + Sync {
    /// Get the event type name
    fn event_type(&self) -> &'static str;

    /// Get the timestamp when the event occurred
    fn timestamp(&self) -> DateTime<Utc>;

    /// Get the aggregate ID that this event is associated with
    fn aggregate_id(&self) -> &str;

    /// Get a human-readable description of the event
    fn description(&self) -> String {
        format!("{} at {}", self.event_type(), self.timestamp())
    }
}
