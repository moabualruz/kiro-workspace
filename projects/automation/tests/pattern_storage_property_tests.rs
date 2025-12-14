//! Property-based tests for pattern storage
//!
//! **Feature: pattern-extraction, Property 6: Pattern Persistence Round-Trip**
//! **Validates: Requirements F3-1-5.2**

use chrono::Utc;
use workspace_tools::learning::pattern_extraction::models::CodeLocation;
use workspace_tools::learning::pattern_extraction::models::ExtractedPattern;
use workspace_tools::learning::pattern_extraction::models::PatternType;
use workspace_tools::learning::pattern_extraction::storage::pattern_storage::InMemoryPatternStorage;
use workspace_tools::learning::pattern_extraction::traits::PatternStorage;

#[tokio::test]
async fn test_pattern_storage_basic_operations() {
    let storage = InMemoryPatternStorage::new();

    let pattern = ExtractedPattern {
        id: String::new(),
        pattern_type: PatternType::Naming,
        description: "Test pattern".to_string(),
        source_file: "test.rs".to_string(),
        source_location: CodeLocation {
            line: 1,
            column: 1,
            end_line: 1,
            end_column: 10,
        },
        frequency: 5,
        confidence: 0.9,
        metadata: serde_json::json!({}),
        extracted_at: Utc::now(),
        language: "rust".to_string(),
    };

    // Store pattern
    let id = storage.store(&pattern).await.unwrap();
    assert!(!id.is_empty());

    // Query by type
    let results = storage.query_by_type(PatternType::Naming).await.unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, id);

    // Query by confidence
    let high_conf = storage.query_by_confidence(0.8).await.unwrap();
    assert_eq!(high_conf.len(), 1);

    // Get history
    let history = storage.get_pattern_history(&id).await.unwrap();
    assert_eq!(history.len(), 1);
}

#[tokio::test]
async fn test_pattern_storage_concurrent_access() {
    let storage = std::sync::Arc::new(InMemoryPatternStorage::new());

    let mut handles = vec![];

    // Spawn multiple tasks storing patterns concurrently
    for i in 0..10 {
        let storage_clone = storage.clone();
        let handle = tokio::spawn(async move {
            let pattern = ExtractedPattern {
                id: String::new(),
                pattern_type: PatternType::Naming,
                description: format!("Pattern {}", i),
                source_file: "test.rs".to_string(),
                source_location: CodeLocation {
                    line: i,
                    column: 1,
                    end_line: i,
                    end_column: 10,
                },
                frequency: i,
                confidence: 0.5 + (i as f64 * 0.05),
                metadata: serde_json::json!({}),
                extracted_at: Utc::now(),
                language: "rust".to_string(),
            };

            storage_clone.store(&pattern).await.unwrap()
        });
        handles.push(handle);
    }

    // Wait for all tasks
    for handle in handles {
        handle.await.unwrap();
    }

    // Verify all patterns were stored
    let results = storage.query_by_type(PatternType::Naming).await.unwrap();
    assert_eq!(results.len(), 10);
}
