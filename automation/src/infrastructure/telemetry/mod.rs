// Telemetry and analytics system for workspace operations
// Provides metrics collection, aggregation, and reporting

pub mod aggregator;
pub mod collector;
pub mod error;
pub mod metrics;
pub mod privacy;
pub mod reporter;

// Re-export error types

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::telemetry::prelude::*;
/// ```
pub mod prelude {
    // Empty prelude - types are accessed directly from submodules
}
