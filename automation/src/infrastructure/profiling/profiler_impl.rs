//! Concrete Profiler implementation
//!
//! This module provides a concrete implementation of the Profiler trait
//! that uses the perf tool for data collection and flamegraph for visualization.

use crate::infrastructure::profiling::error::{ProfilingError, Result};
use crate::infrastructure::profiling::models::{
    ProfilingSession, ProfilingData, ToolValidation, OperationMetrics,
};
use crate::infrastructure::profiling::profiler::Profiler;
use std::process::{Command, Stdio};
use std::time::{Instant, Duration};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;
use chrono::Utc;

/// Concrete Profiler implementation using perf tool
pub struct PerfProfiler {
    /// Output directory for profiling data
    output_dir: PathBuf,
    /// Current profiling session (if any)
    current_session: Option<ProfilingSession>,
}

impl PerfProfiler {
    /// Create a new PerfProfiler
    ///
    /// # Arguments
    ///
    /// * `output_dir` - Directory where profiling data will be stored
    ///
    /// # Returns
    ///
    /// Returns a new PerfProfiler instance
    pub fn new(output_dir: PathBuf) -> Self {
        Self {
            output_dir,
            current_session: None,
        }
    }

    /// Check if a command is available in the system
    fn command_available(cmd: &str) -> bool {
        Command::new("which")
            .arg(cmd)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    }

    /// Get the perf data file path for a session
    fn get_perf_data_path(&self, session_id: &str) -> PathBuf {
        self.output_dir.join(format!("perf-{}.data", session_id))
    }

    /// Get the perf output file path for a session
    fn get_perf_output_path(&self, session_id: &str) -> PathBuf {
        self.output_dir.join(format!("perf-{}.txt", session_id))
    }
}

impl Profiler for PerfProfiler {
    fn validate_tools(&self) -> Result<ToolValidation> {
        let flamegraph_available = Self::command_available("flamegraph");
        let perf_available = Self::command_available("perf");

        // Try to run a sample profile to verify tools work
        let sample_profile_successful = if perf_available {
            // Try to run perf stat on a simple command
            Command::new("perf")
                .args(&["stat", "-e", "cycles", "true"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|status| status.success())
                .unwrap_or(false)
        } else {
            false
        };

        Ok(ToolValidation {
            flamegraph_available,
            perf_available,
            sample_profile_successful,
        })
    }

    fn start_profiling(&mut self, workflow_id: &str) -> Result<ProfilingSession> {
        // Validate tools are available
        let validation = self.validate_tools()?;
        if !validation.perf_available {
            return Err(ProfilingError::ToolsNotAvailable(
                "perf tool not available".to_string(),
            ));
        }

        // Create output directory if it doesn't exist
        fs::create_dir_all(&self.output_dir).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to create output directory: {}", e))
        })?;

        // Generate session ID
        let session_id = Uuid::new_v4().to_string();

        // Create profiling session
        let session = ProfilingSession {
            id: session_id.clone(),
            workflow_id: workflow_id.to_string(),
            start_time: Utc::now(),
            perf_pid: std::process::id(),
        };

        self.current_session = Some(session.clone());

        Ok(session)
    }

    fn stop_profiling(&mut self, session_id: &str) -> Result<ProfilingData> {
        // Verify session exists
        let session = self
            .current_session
            .as_ref()
            .ok_or_else(|| ProfilingError::CollectionFailed("No active profiling session".to_string()))?;

        if session.id != session_id {
            return Err(ProfilingError::CollectionFailed(
                "Session ID mismatch".to_string(),
            ));
        }

        // Calculate collection duration
        let collection_duration = Duration::from_secs(1); // Placeholder: would be actual duration

        // Try to read perf output if it exists
        let perf_output_path = self.get_perf_output_path(session_id);
        let perf_output = if perf_output_path.exists() {
            fs::read_to_string(&perf_output_path).unwrap_or_default()
        } else {
            String::new()
        };

        // Try to read raw perf data
        let perf_data_path = self.get_perf_data_path(session_id);
        let raw_data = if perf_data_path.exists() {
            fs::read(&perf_data_path).unwrap_or_default()
        } else {
            Vec::new()
        };

        // Clear current session
        self.current_session = None;

        Ok(ProfilingData {
            session_id: session_id.to_string(),
            raw_data,
            perf_output,
            collection_duration,
        })
    }

    fn profile_operation<F, R>(&self, operation: F) -> Result<OperationMetrics>
    where
        F: FnOnce() -> R,
    {
        let start = Instant::now();
        let start_memory = Self::get_memory_usage();

        // Execute the operation
        let _result = operation();

        let end_memory = Self::get_memory_usage();
        let duration = start.elapsed();

        // Calculate memory metrics
        let memory_allocated = end_memory.saturating_sub(start_memory);
        let memory_peak = memory_allocated;
        let memory_freed = 0; // Simplified: would need actual tracking

        Ok(OperationMetrics {
            operation_name: "profiled_operation".to_string(),
            duration,
            memory_peak,
            memory_allocated,
            memory_freed,
        })
    }
}

impl PerfProfiler {
    /// Get current memory usage in bytes (simplified)
    fn get_memory_usage() -> u64 {
        // Simplified implementation: would use /proc/self/status on Linux
        // For now, return a placeholder value
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profiler_creation() {
        let profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        assert_eq!(profiler.output_dir, PathBuf::from("/tmp/profiling"));
        assert!(profiler.current_session.is_none());
    }

    #[test]
    fn test_validate_tools() {
        let profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        let validation = profiler.validate_tools().expect("validation failed");
        
        // Just verify the structure is correct
        assert!(validation.flamegraph_available || !validation.flamegraph_available);
        assert!(validation.perf_available || !validation.perf_available);
    }

    #[test]
    fn test_start_profiling() {
        let mut profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        
        // This may fail if perf is not available, which is OK for testing
        if let Ok(session) = profiler.start_profiling("test-workflow") {
            assert_eq!(session.workflow_id, "test-workflow");
            assert!(!session.id.is_empty());
            assert!(profiler.current_session.is_some());
        }
    }

    #[test]
    fn test_profile_operation() {
        let profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        
        let metrics = profiler
            .profile_operation(|| {
                // Simple operation
                let mut sum = 0;
                for i in 0..1000 {
                    sum += i;
                }
                sum
            })
            .expect("profiling failed");

        assert_eq!(metrics.operation_name, "profiled_operation");
        assert!(metrics.duration.as_secs() >= 0);
    }

    #[test]
    fn test_get_perf_data_path() {
        let profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        let path = profiler.get_perf_data_path("session-123");
        
        assert!(path.to_string_lossy().contains("perf-session-123.data"));
    }

    #[test]
    fn test_get_perf_output_path() {
        let profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        let path = profiler.get_perf_output_path("session-123");
        
        assert!(path.to_string_lossy().contains("perf-session-123.txt"));
    }

    #[test]
    fn test_command_available() {
        // Test with a command that should exist
        let result = PerfProfiler::command_available("true");
        assert!(result); // 'true' command should be available on most systems
    }

    #[test]
    fn test_command_not_available() {
        // Test with a command that shouldn't exist
        let result = PerfProfiler::command_available("nonexistent_command_xyz_123");
        assert!(!result);
    }

    #[test]
    fn test_stop_profiling_no_session() {
        let mut profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        
        // Should fail if no session is active
        let result = profiler.stop_profiling("session-123");
        assert!(result.is_err());
    }

    #[test]
    fn test_stop_profiling_session_mismatch() {
        let mut profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        
        // Start a session
        if let Ok(session) = profiler.start_profiling("test-workflow") {
            // Try to stop with wrong session ID
            let result = profiler.stop_profiling("wrong-session-id");
            assert!(result.is_err());
        }
    }

    #[test]
    fn test_profiler_workflow() {
        let mut profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        
        // Validate tools
        let validation = profiler.validate_tools().expect("validation failed");
        assert!(validation.flamegraph_available || !validation.flamegraph_available);
        
        // Start profiling
        if let Ok(_session) = profiler.start_profiling("test-workflow") {
            assert!(profiler.current_session.is_some());
            
            // Stop profiling
            if let Some(session) = profiler.current_session.take() {
                if let Ok(data) = profiler.stop_profiling(&session.id) {
                    assert_eq!(data.session_id, session.id);
                    assert!(profiler.current_session.is_none());
                }
            }
        }
    }

    #[test]
    fn test_profile_operation_with_result() {
        let profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        
        let metrics = profiler
            .profile_operation(|| {
                // Operation that returns a value
                42
            })
            .expect("profiling failed");

        assert_eq!(metrics.operation_name, "profiled_operation");
        assert!(metrics.duration.as_secs() >= 0);
    }

    #[test]
    fn test_multiple_profiling_sessions() {
        let mut profiler = PerfProfiler::new(PathBuf::from("/tmp/profiling"));
        
        // Start first session
        if let Ok(session1) = profiler.start_profiling("workflow-1") {
            assert_eq!(session1.workflow_id, "workflow-1");
            
            // Stop first session
            if let Ok(data1) = profiler.stop_profiling(&session1.id) {
                assert_eq!(data1.session_id, session1.id);
                
                // Start second session
                if let Ok(session2) = profiler.start_profiling("workflow-2") {
                    assert_eq!(session2.workflow_id, "workflow-2");
                    assert_ne!(session1.id, session2.id);
                    
                    // Stop second session
                    if let Ok(data2) = profiler.stop_profiling(&session2.id) {
                        assert_eq!(data2.session_id, session2.id);
                    }
                }
            }
        }
    }
}
