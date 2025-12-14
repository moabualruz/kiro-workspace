//! Base entity trait and types.
//!
//! Defines the base Entity trait that all domain entities should implement.

/// Base trait for all domain entities.
///
/// Entities are objects with identity that have a lifecycle and can change state.
/// All entities must implement this trait to ensure consistent behavior across
/// the domain layer.
pub trait AggregateRoot: Send + Sync {
    /// Get the unique identifier for this entity
    fn id(&self) -> &str;

    /// Validate that the entity maintains its invariants
    fn validate(&self) -> Result<(), String>;
}
