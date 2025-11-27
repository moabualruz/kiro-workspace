//! Profiler trait and implementations
//!
//! This module defines the Profiler trait for profiling data collection.
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::profiling::Profiler;
//!
//! let mut profiler = create_profiler()?;
//!
//! // Validate tools are available
//! let validation = profiler.validate_tools()?;
//! assert!(validation.flamegraph_available);
//! assert!(validation.perf_available);
//!
//! // Start profiling
//! let mut session = profiler.start_profiling("workflow-1")?;
//!
//! // ... execute workflow ...
//!
//! // Stop profiling and collect data
//! let data = profiler.stop_profiling(&session.id)?;
//! ```

use crate::infrastructure::profiling::error::Result;
use crate::infrastructure::profiling::models::{
    ProfilingSession, ProfilingData, ToolValidation, OperationMetrics,
};

/// Profiler trait for collecting profiling data
///
/// Implementations of this trait are responsible for:
/// - Validating that profiling tools (flamegraph, perf) are installed
/// - Starting and stopping profiling sessions
/// - Collecting profiling data during workflow execution
/// - Profiling individual operations
pub trait Profiler {
    /// Validate that profiling tools are installed and functional
    ///
    /// # Returns
    ///
    /// Returns a `ToolValidation` struct indicating which tools are available
    /// and whether a sample profile was successful.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::ValidationFailed` if validation cannot be performed.
    fn validate_tools(&self) -> Result<ToolValidation>;

    /// Start profiling a workflow execution
    ///
    /// # Arguments
    ///
    /// * `workflow_id` - Unique identifier for the workflow being profiled
    ///
    /// # Returns
    ///
    /// Returns a `ProfilingSession` containing the session ID and process information.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::CollectionFailed` if profiling cannot be started.
    fn start_profiling(&mut self, workflow_id: &str) -> Result<ProfilingSession>;

    /// Stop profiling and collect data
    ///
    /// # Arguments
    ///
    /// * `session_id` - ID of the profiling session to stop
    ///
    /// # Returns
    ///
    /// Returns `ProfilingData` containing the collected profiling information.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::CollectionFailed` if data collection fails.
    fn stop_profiling(&mut self, session_id: &str) -> Result<ProfilingData>;

    /// Profile a specific operation
    ///
    /// # Arguments
    ///
    /// * `operation` - Closure containing the operation to profile
    ///
    /// # Returns
    ///
    /// Returns `OperationMetrics` containing timing and memory information.
    ///
    /// # Errors
    ///
    /// Returns `ProfilingError::CollectionFailed` if profiling fails.
    fn profile_operation<F, R>(&self, operation: F) -> Result<OperationMetrics>
    where
        F: FnOnce() -> R;
}
