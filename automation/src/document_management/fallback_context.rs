//! Fallback Generation Context Handler
//!
//! Implements fallback behavior when documents are unavailable or retrieval fails.
//! Provides graceful degradation and user notifications.

use crate::document_management::{DocumentResult, DocumentError};
use serde::{Deserialize, Serialize};

/// Fallback context reason
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FallbackReason {
    /// No documents available for project
    NoDocuments,
    /// Document retrieval failed
    RetrievalFailed,
    /// Document processing error
    ProcessingError,
    /// Timeout retrieving documents
    Timeout,
    /// User explicitly requested fallback
    UserRequested,
}

impl FallbackReason {
    /// Get human-readable description
    pub fn description(&self) -> &'static str {
        match self {
            FallbackReason::NoDocuments => "No documents available for project",
            FallbackReason::RetrievalFailed => "Failed to retrieve documents",
            FallbackReason::ProcessingError => "Error processing documents",
            FallbackReason::Timeout => "Timeout retrieving documents",
            FallbackReason::UserRequested => "User requested fallback context",
        }
    }
}

/// Fallback context information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FallbackContext {
    /// Reason for fallback
    pub reason: FallbackReason,

    /// Default context content
    pub content: String,

    /// Whether to notify user
    pub notify_user: bool,

    /// Notification message
    pub notification: String,

    /// Timestamp when fallback was triggered
    pub triggered_at: String,
}

impl FallbackContext {
    /// Create new fallback context
    pub fn new(reason: FallbackReason) -> Self {
        let notification = Self::create_notification(reason);
        let content = Self::create_default_content(reason);

        FallbackContext {
            reason,
            content,
            notify_user: true,
            notification,
            triggered_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Create notification message
    fn create_notification(reason: FallbackReason) -> String {
        match reason {
            FallbackReason::NoDocuments => {
                "No business documents found for this project. Using default generation context. Consider uploading business documents to improve code generation quality.".to_string()
            }
            FallbackReason::RetrievalFailed => {
                "Some documents could not be retrieved. Using partial context for generation. Check document storage and try again.".to_string()
            }
            FallbackReason::ProcessingError => {
                "Error processing documents. Using default context for generation. Some documents may be corrupted or in unsupported format.".to_string()
            }
            FallbackReason::Timeout => {
                "Document retrieval timed out. Using default context for generation. Try again or check system performance.".to_string()
            }
            FallbackReason::UserRequested => {
                "Using default generation context as requested.".to_string()
            }
        }
    }

    /// Create default content
    fn create_default_content(reason: FallbackReason) -> String {
        format!(
            r#"# Generation Context - Fallback

**Reason**: {}

## Default Context

This generation is using default context because business documents are not available.

## Impact on Generated Code

- Generated code will use standard templates and patterns
- Code may not align with specific business requirements
- Manual review and customization may be needed

## Recommendations

1. **Upload Business Documents**
   - Requirements documents
   - Architecture diagrams
   - API specifications
   - Sample implementations
   - Design patterns

2. **Re-run Generation**
   - After uploading documents
   - Generation will include document context
   - Code quality will improve

3. **Review Generated Code**
   - Verify alignment with requirements
   - Customize as needed
   - Update documents for future generations

## Next Steps

- Collect business documents for your project
- Upload documents to project metadata
- Re-run code generation with document context
"#,
            reason.description()
        )
    }

    /// Suppress user notification
    pub fn suppress_notification(mut self) -> Self {
        self.notify_user = false;
        self
    }

    /// Get notification if enabled
    pub fn get_notification(&self) -> Option<String> {
        if self.notify_user {
            Some(self.notification.clone())
        } else {
            None
        }
    }
}

/// Fallback context handler trait
pub trait FallbackContextHandler: Send + Sync {
    /// Handle fallback for no documents
    fn handle_no_documents(&self, project_id: &str) -> FallbackContext;

    /// Handle fallback for retrieval error
    fn handle_retrieval_error(&self, project_id: &str, error: &str) -> FallbackContext;

    /// Handle fallback for processing error
    fn handle_processing_error(&self, project_id: &str, error: &str) -> FallbackContext;

    /// Handle fallback for timeout
    fn handle_timeout(&self, project_id: &str) -> FallbackContext;

    /// Log fallback usage
    fn log_fallback(&self, project_id: &str, context: &FallbackContext);
}

/// Default fallback context handler
pub struct DefaultFallbackContextHandler;

impl DefaultFallbackContextHandler {
    /// Create new handler
    pub fn new() -> Self {
        DefaultFallbackContextHandler
    }
}

impl Default for DefaultFallbackContextHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl FallbackContextHandler for DefaultFallbackContextHandler {
    fn handle_no_documents(&self, project_id: &str) -> FallbackContext {
        let context = FallbackContext::new(FallbackReason::NoDocuments);
        self.log_fallback(project_id, &context);
        context
    }

    fn handle_retrieval_error(&self, project_id: &str, error: &str) -> FallbackContext {
        let context = FallbackContext::new(FallbackReason::RetrievalFailed);
        eprintln!(
            "[WARN] Document retrieval error for project {}: {}, using fallback context",
            project_id, error
        );
        self.log_fallback(project_id, &context);
        context
    }

    fn handle_processing_error(&self, project_id: &str, error: &str) -> FallbackContext {
        let context = FallbackContext::new(FallbackReason::ProcessingError);
        eprintln!(
            "[WARN] Document processing error for project {}: {}, using fallback context",
            project_id, error
        );
        self.log_fallback(project_id, &context);
        context
    }

    fn handle_timeout(&self, project_id: &str) -> FallbackContext {
        let context = FallbackContext::new(FallbackReason::Timeout);
        eprintln!(
            "[WARN] Document retrieval timeout for project {}, using fallback context",
            project_id
        );
        self.log_fallback(project_id, &context);
        context
    }

    fn log_fallback(&self, project_id: &str, context: &FallbackContext) {
        eprintln!(
            "[INFO] Fallback generation context triggered for project {} (reason: {:?})",
            project_id, context.reason
        );

        if let Some(notification) = context.get_notification() {
            eprintln!(
                "[INFO] User notification for fallback context: {}",
                notification
            );
        }
    }
}

/// Graceful error recovery for document operations
pub struct DocumentErrorRecovery;

impl DocumentErrorRecovery {
    /// Determine if error should trigger fallback
    pub fn should_use_fallback(error: &DocumentError) -> bool {
        match error {
            DocumentError::NotFound(_) => true,
            DocumentError::ProjectNotFound(_) => true,
            DocumentError::StorageError(_) => true,
            DocumentError::ValidationError(_) => false,
            DocumentError::CorruptedDocument(_) => true,
            DocumentError::Unauthorized(_) => true,
            DocumentError::InvalidFormat(_) => false,
            DocumentError::FileSizeExceeded { .. } => false,
            DocumentError::EmptyFile => false,
            DocumentError::MetadataError(_) => true,
            DocumentError::AuditError(_) => true,
            DocumentError::IoError(_) => true,
            DocumentError::EncryptionError(_) => true,
            DocumentError::SerializationError(_) => true,
            DocumentError::AuditTamperingDetected(_) => true,
        }
    }

    /// Get fallback reason from error
    pub fn get_fallback_reason(error: &DocumentError) -> FallbackReason {
        match error {
            DocumentError::NotFound(_) => FallbackReason::NoDocuments,
            DocumentError::ProjectNotFound(_) => FallbackReason::NoDocuments,
            DocumentError::StorageError(_) => FallbackReason::RetrievalFailed,
            DocumentError::CorruptedDocument(_) => FallbackReason::ProcessingError,
            DocumentError::Unauthorized(_) => FallbackReason::RetrievalFailed,
            DocumentError::MetadataError(_) => FallbackReason::ProcessingError,
            DocumentError::AuditError(_) => FallbackReason::ProcessingError,
            DocumentError::IoError(_) => FallbackReason::RetrievalFailed,
            _ => FallbackReason::ProcessingError,
        }
    }

    /// Create recovery result
    pub fn create_recovery_context(error: &DocumentError, project_id: &str) -> FallbackContext {
        let reason = Self::get_fallback_reason(error);
        let context = FallbackContext::new(reason);

        eprintln!(
            "[WARN] Recovering from document error for project {} with fallback context (reason: {:?}, error: {})",
            project_id, reason, error
        );

        context
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fallback_reason_description() {
        assert_eq!(
            FallbackReason::NoDocuments.description(),
            "No documents available for project"
        );
        assert_eq!(
            FallbackReason::RetrievalFailed.description(),
            "Failed to retrieve documents"
        );
    }

    #[test]
    fn test_fallback_context_creation() {
        let context = FallbackContext::new(FallbackReason::NoDocuments);

        assert_eq!(context.reason, FallbackReason::NoDocuments);
        assert!(context.notify_user);
        assert!(!context.content.is_empty());
        assert!(!context.notification.is_empty());
    }

    #[test]
    fn test_fallback_context_suppress_notification() {
        let context = FallbackContext::new(FallbackReason::NoDocuments)
            .suppress_notification();

        assert!(!context.notify_user);
        assert!(context.get_notification().is_none());
    }

    #[test]
    fn test_fallback_context_get_notification() {
        let context = FallbackContext::new(FallbackReason::NoDocuments);

        let notification = context.get_notification();
        assert!(notification.is_some());
        assert!(notification.unwrap().contains("No business documents"));
    }

    #[test]
    fn test_default_fallback_handler() {
        let handler = DefaultFallbackContextHandler::new();

        let context = handler.handle_no_documents("proj-1");
        assert_eq!(context.reason, FallbackReason::NoDocuments);
        assert!(context.notify_user);
    }

    #[test]
    fn test_error_recovery_should_use_fallback() {
        assert!(DocumentErrorRecovery::should_use_fallback(
            &DocumentError::not_found("doc-1")
        ));
        assert!(DocumentErrorRecovery::should_use_fallback(
            &DocumentError::storage_error("Storage error")
        ));
        assert!(!DocumentErrorRecovery::should_use_fallback(
            &DocumentError::invalid_format("Invalid input")
        ));
    }

    #[test]
    fn test_error_recovery_get_fallback_reason() {
        let reason = DocumentErrorRecovery::get_fallback_reason(
            &DocumentError::not_found("doc-1")
        );
        assert_eq!(reason, FallbackReason::NoDocuments);

        let reason = DocumentErrorRecovery::get_fallback_reason(
            &DocumentError::storage_error("Storage error")
        );
        assert_eq!(reason, FallbackReason::RetrievalFailed);
    }
}
