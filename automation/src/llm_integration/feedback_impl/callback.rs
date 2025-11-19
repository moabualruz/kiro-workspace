//! Callback Progress Feedback implementation
//!
//! Provides progress feedback through custom callback handlers.

use crate::llm_integration::executor::RefinementResult;
use crate::llm_integration::feedback::{ProgressFeedback, RefinementStage};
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn test_callback_feedback_creation() {
        let feedback = CallbackProgressFeedback::new();
        assert!(!feedback.has_callbacks());
    }

    #[test]
    fn test_callback_feedback_default() {
        let feedback = CallbackProgressFeedback::default();
        assert!(!feedback.has_callbacks());
    }

    #[test]
    fn test_with_progress_callback() {
        let feedback = CallbackProgressFeedback::new().with_progress_callback(Box::new(|_, _| {}));
        assert!(feedback.has_callbacks());
    }

    #[test]
    fn test_with_completion_callback() {
        let feedback = CallbackProgressFeedback::new().with_completion_callback(Box::new(|_| {}));
        assert!(feedback.has_callbacks());
    }

    #[test]
    fn test_with_error_callback() {
        let feedback = CallbackProgressFeedback::new().with_error_callback(Box::new(|_| {}));
        assert!(feedback.has_callbacks());
    }

    #[test]
    fn test_progress_callback_invoked() {
        let call_count = Arc::new(AtomicUsize::new(0));
        let call_count_clone = call_count.clone();

        let feedback = CallbackProgressFeedback::new().with_progress_callback(Box::new(
            move |_stage, _message| {
                call_count_clone.fetch_add(1, Ordering::SeqCst);
            },
        ));

        feedback.report_progress(RefinementStage::Initializing, "Test");
        assert_eq!(call_count.load(Ordering::SeqCst), 1);

        feedback.report_progress(RefinementStage::PreparingContext, "Test 2");
        assert_eq!(call_count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_completion_callback_invoked() {
        let call_count = Arc::new(AtomicUsize::new(0));
        let call_count_clone = call_count.clone();

        let feedback = CallbackProgressFeedback::new().with_completion_callback(Box::new(
            move |_result| {
                call_count_clone.fetch_add(1, Ordering::SeqCst);
            },
        ));

        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: true,
            fallback_reason: None,
            confidence: 0.95,
            suggestions: vec![],
            changes_made: vec![],
        };

        feedback.report_completion(&result);
        assert_eq!(call_count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_error_callback_invoked() {
        let call_count = Arc::new(AtomicUsize::new(0));
        let call_count_clone = call_count.clone();

        let feedback = CallbackProgressFeedback::new().with_error_callback(Box::new(move |_error| {
            call_count_clone.fetch_add(1, Ordering::SeqCst);
        }));

        feedback.report_error("Test error");
        assert_eq!(call_count.load(Ordering::SeqCst), 1);

        feedback.report_error("Another error");
        assert_eq!(call_count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn test_multiple_callbacks() {
        let progress_count = Arc::new(AtomicUsize::new(0));
        let completion_count = Arc::new(AtomicUsize::new(0));
        let error_count = Arc::new(AtomicUsize::new(0));

        let progress_clone = progress_count.clone();
        let completion_clone = completion_count.clone();
        let error_clone = error_count.clone();

        let feedback = CallbackProgressFeedback::new()
            .with_progress_callback(Box::new(move |_, _| {
                progress_clone.fetch_add(1, Ordering::SeqCst);
            }))
            .with_completion_callback(Box::new(move |_| {
                completion_clone.fetch_add(1, Ordering::SeqCst);
            }))
            .with_error_callback(Box::new(move |_| {
                error_clone.fetch_add(1, Ordering::SeqCst);
            }));

        feedback.report_progress(RefinementStage::Initializing, "Test");
        feedback.report_error("Test error");

        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: true,
            fallback_reason: None,
            confidence: 0.95,
            suggestions: vec![],
            changes_made: vec![],
        };
        feedback.report_completion(&result);

        assert_eq!(progress_count.load(Ordering::SeqCst), 1);
        assert_eq!(error_count.load(Ordering::SeqCst), 1);
        assert_eq!(completion_count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_no_callbacks_registered() {
        let feedback = CallbackProgressFeedback::new();

        // Should not panic when no callbacks are registered
        feedback.report_progress(RefinementStage::Initializing, "Test");
        feedback.report_error("Test error");

        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: true,
            fallback_reason: None,
            confidence: 0.95,
            suggestions: vec![],
            changes_made: vec![],
        };
        feedback.report_completion(&result);
    }

    #[test]
    fn test_callback_with_stage_information() {
        let stages = Arc::new(Mutex::new(Vec::new()));
        let stages_clone = stages.clone();

        let feedback = CallbackProgressFeedback::new().with_progress_callback(Box::new(
            move |stage, _message| {
                if let Ok(mut s) = stages_clone.lock() {
                    s.push(stage);
                }
            },
        ));

        feedback.report_progress(RefinementStage::Initializing, "Test");
        feedback.report_progress(RefinementStage::PreparingContext, "Test");
        feedback.report_progress(RefinementStage::ProcessingByLLM, "Test");

        let s = stages.lock().unwrap();
        assert_eq!(s.len(), 3);
        assert_eq!(s[0], RefinementStage::Initializing);
        assert_eq!(s[1], RefinementStage::PreparingContext);
        assert_eq!(s[2], RefinementStage::ProcessingByLLM);
    }

    #[test]
    fn test_callback_with_result_information() {
        let results = Arc::new(Mutex::new(Vec::new()));
        let results_clone = results.clone();

        let feedback = CallbackProgressFeedback::new().with_completion_callback(Box::new(
            move |result| {
                if let Ok(mut r) = results_clone.lock() {
                    r.push(result.used_llm);
                }
            },
        ));

        let result1 = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: true,
            fallback_reason: None,
            confidence: 0.95,
            suggestions: vec![],
            changes_made: vec![],
        };

        let result2 = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: false,
            fallback_reason: Some("LLM unavailable".to_string()),
            confidence: 0.8,
            suggestions: vec![],
            changes_made: vec![],
        };

        feedback.report_completion(&result1);
        feedback.report_completion(&result2);

        let r = results.lock().unwrap();
        assert_eq!(r.len(), 2);
        assert!(r[0]);
        assert!(!r[1]);
    }
}
