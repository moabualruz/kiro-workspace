//! Integration tests for Pattern Extraction Public API
//!
//! **Feature: pattern-extraction, Property 7: Confidence Calculation Consistency**
//! **Validates: Requirements F3-1-5.3**

use std::sync::Arc;
use workspace_tools::learning::pattern_extraction::models::PatternType;
use workspace_tools::learning::pattern_extraction::error_handling::ErrorHandler;
use workspace_tools::learning::pattern_extraction::error_handling::ErrorRecovery;
use workspace_tools::learning::pattern_extraction::models::ExtractionConfig;
use workspace_tools::learning::pattern_extraction::models::GeneratedFileInfo;
use workspace_tools::learning::pattern_extraction::models::GenerationWithPatternsResult;
use workspace_tools::learning::pattern_extraction::storage::pattern_storage::InMemoryPatternStorage;
use workspace_tools::learning::pattern_extraction::logging::LogEntry;
use workspace_tools::learning::pattern_extraction::logging::LogLevel;
use workspace_tools::learning::pattern_extraction::m2_integration::M2IntegrationConfig;
use workspace_tools::learning::pattern_extraction::m2_integration::M2PatternExtractionIntegration;
use workspace_tools::learning::pattern_extraction::PatternExtractionAPI;
use workspace_tools::learning::pattern_extraction::PatternExtractionError;
use workspace_tools::learning::pattern_extraction::PatternExtractor;
use workspace_tools::learning::pattern_extraction::PatternQueryInterface;
use workspace_tools::learning::pattern_extraction::models::PatternStatistics;
use workspace_tools::learning::pattern_extraction::traits::PatternStorage;
use workspace_tools::learning::pattern_extraction::error_handling::RecoveryStrategy;

// Note: These tests are simplified to focus on the public API integration
// Full end-to-end testing would require more complex setup with actual extractors

// Simplified tests focusing on API structure and error handling
// Full end-to-end tests would require complete extractor implementations

#[tokio::test]
async fn test_query_interface_creation() {
    let storage = Arc::new(InMemoryPatternStorage::new());
    let interface = PatternQueryInterface::new(storage);

    let stats = interface.get_pattern_statistics().await;
    assert!(stats.is_ok());
}

#[tokio::test]
async fn test_query_interface_statistics() {
    let storage = Arc::new(InMemoryPatternStorage::new());
    let interface = PatternQueryInterface::new(storage);

    let result = interface.get_pattern_statistics().await;
    assert!(result.is_ok());

    let stats = result.unwrap();
    assert!(stats.total_patterns >= 0);
    assert!(stats.avg_confidence >= 0.0 && stats.avg_confidence <= 1.0);
}

#[tokio::test]
async fn test_m2_integration_config_default() {
    let config = M2IntegrationConfig::default();
    assert!(config.auto_extract_on_generation);
    assert!(config.enable_improvement_analysis);
    assert_eq!(config.min_confidence_for_proposals, 0.8);
}

#[tokio::test]
async fn test_m2_integration_config_update() {
    let config = M2IntegrationConfig {
        auto_extract_on_generation: false,
        min_confidence_for_proposals: 0.9,
        ..Default::default()
    };

    assert!(!config.auto_extract_on_generation);
    assert_eq!(config.min_confidence_for_proposals, 0.9);
}

#[tokio::test]
async fn test_error_handler_creation() {
    let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
    assert_eq!(handler.get_error_count().await, 0);
}

#[tokio::test]
async fn test_error_handler_logging() {
    let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
    handler
        .error("Test error", Some("test context"), Some("error details"))
        .await;

    let logs = handler.get_logs().await;
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].level, LogLevel::Error);
}

#[tokio::test]
async fn test_error_handler_log_filtering() {
    let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
    handler.info("Info message", None).await;
    handler.warn("Warning message", None).await;
    handler.error("Error message", None, None).await;

    let errors = handler.get_logs_by_level(LogLevel::Error).await;
    assert_eq!(errors.len(), 1);
}

#[tokio::test]
async fn test_error_handler_clear_logs() {
    let handler = ErrorHandler::new(RecoveryStrategy::LogAndContinue, true);
    handler.info("Test message", None).await;
    assert_eq!(handler.get_logs().await.len(), 1);

    handler.clear_logs().await;
    assert_eq!(handler.get_logs().await.len(), 0);
}
