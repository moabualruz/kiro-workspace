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

