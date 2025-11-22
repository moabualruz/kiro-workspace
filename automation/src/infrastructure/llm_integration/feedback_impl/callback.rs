//! Callback Progress Feedback implementation
//!
//! Provides progress feedback through custom callback handlers.

use crate::infrastructure::llm_integration::executor::RefinementResult;
use crate::infrastructure::llm_integration::feedback::{ProgressFeedback, RefinementStage};
use std::sync::{Arc, Mutex};

/// Type alias for progress callback function
pub type ProgressCallback = Box<dyn Fn(RefinementStage, &str) + Send + Sync>;

/// Type alias for completion callback function
pub type CompletionCallback = Box<dyn Fn(&RefinementResult) + Send + Sync>;

/// Type alias for error callback function
pub type ErrorCallback = Box<dyn Fn(&str) + Send + Sync>;

/// Callback-based progress feedback implementation
///
/// Allows custom handlers to be registered for progress, completion, and error events.
pub struct CallbackProgressFeedback {
    /// Optional callback for progress updates
    progress_callback: Option<Arc<Mutex<ProgressCallback>>>,
    /// Optional callback for completion
    completion_callback: Option<Arc<Mutex<CompletionCallback>>>,
    /// Optional callback for errors
    error_callback: Option<Arc<Mutex<ErrorCallback>>>,
}

impl CallbackProgressFeedback {
    /// Create a new callback progress feedback handler
    pub fn new() -> Self {
        Self {
            progress_callback: None,
            completion_callback: None,
            error_callback: None,
        }
    }

    /// Register a progress callback
    ///
    /// # Arguments
    ///
    /// * `callback` - Function to call on progress updates
    pub fn with_progress_callback(mut self, callback: ProgressCallback) -> Self {
        self.progress_callback = Some(Arc::new(Mutex::new(callback)));
        self
    }

    /// Register a completion callback
    ///
    /// # Arguments
    ///
    /// * `callback` - Function to call on completion
    pub fn with_completion_callback(mut self, callback: CompletionCallback) -> Self {
        self.completion_callback = Some(Arc::new(Mutex::new(callback)));
        self
    }

    /// Register an error callback
    ///
    /// # Arguments
    ///
    /// * `callback` - Function to call on error
    pub fn with_error_callback(mut self, callback: ErrorCallback) -> Self {
        self.error_callback = Some(Arc::new(Mutex::new(callback)));
        self
    }

    /// Check if any callbacks are registered
    pub fn has_callbacks(&self) -> bool {
        self.progress_callback.is_some()
            || self.completion_callback.is_some()
            || self.error_callback.is_some()
    }
}

impl Default for CallbackProgressFeedback {
    fn default() -> Self {
        Self::new()
    }
}

impl ProgressFeedback for CallbackProgressFeedback {
    fn report_progress(&self, stage: RefinementStage, message: &str) {
        if let Some(callback) = &self.progress_callback {
            if let Ok(cb) = callback.lock() {
                cb(stage, message);
            }
        }
    }

    fn report_completion(&self, result: &RefinementResult) {
        if let Some(callback) = &self.completion_callback {
            if let Ok(cb) = callback.lock() {
                cb(result);
            }
        }
    }

    fn report_error(&self, error: &str) {
        if let Some(callback) = &self.error_callback {
            if let Ok(cb) = callback.lock() {
                cb(error);
            }
        }
    }
}

