//! Error Recovery Integration for Generation Context
//!
//! Integrates error recovery, logging, and user notifications for graceful
//! degradation when documents are unavailable or retrieval fails.

use crate::infrastructure::document_management::{
    DocumentError, DocumentResult, ErrorDetails, FallbackContext, FallbackReason, LogLevel,
    StructuredLogEntry, StructuredLogger,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Error recovery notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorRecoveryNotification {
    /// Notification ID
    pub id: String,

    /// Error type
    pub error_type: String,

    /// User-friendly error message
    pub user_message: String,

    /// Technical error details
    pub technical_details: String,

    /// Recovery suggestions
    pub suggestions: Vec<String>,

    /// Whether to proceed with fallback
    pub proceed_with_fallback: bool,

    /// Timestamp
    pub timestamp: String,
}

impl ErrorRecoveryNotification {
    /// Create new error recovery notification
    pub fn new(
        error_type: impl Into<String>,
        user_message: impl Into<String>,
        technical_details: impl Into<String>,
    ) -> Self {
        ErrorRecoveryNotification {
            id: uuid::Uuid::new_v4().to_string(),
            error_type: error_type.into(),
            user_message: user_message.into(),
            technical_details: technical_details.into(),
            suggestions: Vec::new(),
            proceed_with_fallback: true,
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Add recovery suggestion
    pub fn add_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestions.push(suggestion.into());
        self
    }

    /// Get formatted notification message
    pub fn format_message(&self) -> String {
        let mut message = format!("Error: {}\n\n{}\n\n", self.error_type, self.user_message);

        if !self.suggestions.is_empty() {
            message.push_str("Suggestions:\n");
            for (i, suggestion) in self.suggestions.iter().enumerate() {
                message.push_str(&format!("{}. {}\n", i + 1, suggestion));
            }
        }

        if self.proceed_with_fallback {
            message.push_str("\nProceeding with fallback context for generation.\n");
        }

        message
    }
}

/// Error recovery handler for generation context
pub struct GenerationErrorRecoveryHandler {
    logger: Option<Arc<dyn StructuredLogger>>,
}

impl GenerationErrorRecoveryHandler {
    /// Create new error recovery handler
    pub fn new() -> Self {
        GenerationErrorRecoveryHandler { logger: None }
    }

    /// Set structured logger
    pub fn with_logger(mut self, logger: Arc<dyn StructuredLogger>) -> Self {
        self.logger = Some(logger);
        self
    }

    /// Handle document retrieval error
    pub async fn handle_retrieval_error(
        &self,
        project_id: &str,
        document_id: &str,
        error: &DocumentError,
    ) -> ErrorRecoveryNotification {
        let notification = ErrorRecoveryNotification::new(
            "Document Retrieval Error",
            "Failed to retrieve document for generation context",
            format!("{}", error),
        )
        .add_suggestion("Check document storage connectivity")
        .add_suggestion("Verify document exists and is accessible")
        .add_suggestion("Try uploading the document again");

        // Log the error
        if let Some(logger) = &self.logger {
            let mut entry = StructuredLogEntry::new(
                "document_retrieval_error",
                "Failed to retrieve document for generation context",
            );
            entry.document_id = Some(document_id.to_string());
            entry.project_id = Some(project_id.to_string());
            entry.level = LogLevel::Warn;
            entry.error = Some(ErrorDetails {
                error_type: "DocumentRetrievalError".to_string(),
                error_message: format!("{}", error),
                error_code: None,
            });

            logger.log(entry);
        }

        notification
    }

    /// Handle document processing error
    pub async fn handle_processing_error(
        &self,
        project_id: &str,
        document_id: &str,
        error: &str,
    ) -> ErrorRecoveryNotification {
        let notification = ErrorRecoveryNotification::new(
            "Document Processing Error",
            "Failed to process document for generation context",
            error,
        )
        .add_suggestion("Document may be corrupted or in unsupported format")
        .add_suggestion("Try uploading a different version of the document")
        .add_suggestion("Check document format is supported (PDF, MD, JSON, YAML, PNG, SVG)");

        // Log the error
        if let Some(logger) = &self.logger {
            let mut entry = StructuredLogEntry::new(
                "document_processing_error",
                "Failed to process document for generation context",
            );
            entry.document_id = Some(document_id.to_string());
            entry.project_id = Some(project_id.to_string());
            entry.level = LogLevel::Warn;
            entry.error = Some(ErrorDetails {
                error_type: "DocumentProcessingError".to_string(),
                error_message: error.to_string(),
                error_code: None,
            });

            logger.log(entry);
        }

        notification
    }

    /// Handle timeout error
    pub async fn handle_timeout_error(&self, project_id: &str) -> ErrorRecoveryNotification {
        let notification = ErrorRecoveryNotification::new(
            "Document Retrieval Timeout",
            "Timeout retrieving documents for generation context",
            "Document retrieval exceeded maximum wait time",
        )
        .add_suggestion("System may be under heavy load")
        .add_suggestion("Try generation again in a few moments")
        .add_suggestion("Check system performance and resource availability");

        // Log the error
        if let Some(logger) = &self.logger {
            let mut entry = StructuredLogEntry::new(
                "document_retrieval_timeout",
                "Timeout retrieving documents for generation context",
            );
            entry.project_id = Some(project_id.to_string());
            entry.level = LogLevel::Warn;
            entry.error = Some(ErrorDetails {
                error_type: "TimeoutError".to_string(),
                error_message: "Document retrieval timeout".to_string(),
                error_code: Some("TIMEOUT".to_string()),
            });

            logger.log(entry);
        }

        notification
    }

    /// Handle partial context (some documents failed)
    pub async fn handle_partial_context(
        &self,
        project_id: &str,
        total_documents: usize,
        failed_documents: usize,
    ) -> ErrorRecoveryNotification {
        let notification = ErrorRecoveryNotification::new(
            "Partial Document Context",
            format!(
                "Only {}/{} documents available for generation context",
                total_documents - failed_documents,
                total_documents
            ),
            format!(
                "{} documents failed to retrieve or process",
                failed_documents
            ),
        )
        .add_suggestion("Review failed documents in project metadata")
        .add_suggestion("Fix or re-upload failed documents")
        .add_suggestion("Re-run generation after fixing documents");

        // Log the warning
        if let Some(logger) = &self.logger {
            let mut entry = StructuredLogEntry::new(
                "partial_document_context",
                "Some documents failed to retrieve for generation context",
            );
            entry.project_id = Some(project_id.to_string());
            entry.level = LogLevel::Warn;
            entry.context.insert(
                "total_documents".to_string(),
                serde_json::json!(total_documents),
            );
            entry.context.insert(
                "failed_documents".to_string(),
                serde_json::json!(failed_documents),
            );
            entry.context.insert(
                "available_documents".to_string(),
                serde_json::json!(total_documents - failed_documents),
            );

            logger.log(entry);
        }

        notification
    }

    /// Log successful fallback usage
    pub fn log_fallback_usage(&self, project_id: &str, reason: FallbackReason) {
        if let Some(logger) = &self.logger {
            let mut entry = StructuredLogEntry::new(
                "fallback_context_used",
                format!(
                    "Using fallback generation context: {}",
                    reason.description()
                ),
            );
            entry.project_id = Some(project_id.to_string());
            entry.level = LogLevel::Info;
            entry.context.insert(
                "fallback_reason".to_string(),
                serde_json::json!(reason.description()),
            );

            logger.log(entry);
        }
    }

    /// Log generation context summary
    pub fn log_context_summary(
        &self,
        project_id: &str,
        total_documents: usize,
        available_documents: usize,
        failed_documents: usize,
        total_size: usize,
    ) {
        if let Some(logger) = &self.logger {
            let mut entry = StructuredLogEntry::new(
                "generation_context_summary",
                "Generation context prepared",
            );
            entry.project_id = Some(project_id.to_string());
            entry.level = LogLevel::Info;
            entry.context.insert(
                "total_documents".to_string(),
                serde_json::json!(total_documents),
            );
            entry.context.insert(
                "available_documents".to_string(),
                serde_json::json!(available_documents),
            );
            entry.context.insert(
                "failed_documents".to_string(),
                serde_json::json!(failed_documents),
            );
            entry.context.insert(
                "total_size_bytes".to_string(),
                serde_json::json!(total_size),
            );

            logger.log(entry);
        }
    }
}

impl Default for GenerationErrorRecoveryHandler {
    fn default() -> Self {
        Self::new()
    }
}
