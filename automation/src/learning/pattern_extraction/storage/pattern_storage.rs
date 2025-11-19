//! In-memory pattern storage implementation

use crate::learning::pattern_extraction::models::*;
use crate::learning::pattern_extraction::traits::PatternStorage;
use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// In-memory pattern storage implementation
pub struct InMemoryPatternStorage {
    patterns: Arc<RwLock<HashMap<String, ExtractedPattern>>>,
    pattern_history: Arc<RwLock<HashMap<String, Vec<ExtractedPattern>>>>,
}

impl InMemoryPatternStorage {
    /// Create a new in-memory pattern storage
    pub fn new() -> Self {
        Self {
            patterns: Arc::new(RwLock::new(HashMap::new())),
            pattern_history: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryPatternStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl PatternStorage for InMemoryPatternStorage {
    async fn store(&self, pattern: &ExtractedPattern) -> Result<String> {
        let mut patterns = self.patterns.write().await;
        let mut history = self.pattern_history.write().await;

        // Generate ID if not present
        let pattern_id = if pattern.id.is_empty() {
            Uuid::new_v4().to_string()
        } else {
            pattern.id.clone()
        };

        // Create pattern with ID
        let mut stored_pattern = pattern.clone();
        stored_pattern.id = pattern_id.clone();

        // Store in main patterns map
        patterns.insert(pattern_id.clone(), stored_pattern.clone());

        // Add to history
        history
            .entry(pattern_id.clone())
            .or_insert_with(Vec::new)
            .push(stored_pattern);

        Ok(pattern_id)
    }

    async fn query_by_type(&self, pattern_type: PatternType) -> Result<Vec<ExtractedPattern>> {
        let patterns = self.patterns.read().await;
        let results: Vec<ExtractedPattern> = patterns
            .values()
            .filter(|p| p.pattern_type == pattern_type)
            .cloned()
            .collect();
        Ok(results)
    }

    async fn query_by_confidence(&self, min_confidence: f64) -> Result<Vec<ExtractedPattern>> {
        let patterns = self.patterns.read().await;
        let results: Vec<ExtractedPattern> = patterns
            .values()
            .filter(|p| p.confidence >= min_confidence)
            .cloned()
            .collect();
        Ok(results)
    }

    async fn query_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<ExtractedPattern>> {
        let patterns = self.patterns.read().await;
        let results: Vec<ExtractedPattern> = patterns
            .values()
            .filter(|p| p.extracted_at >= start && p.extracted_at <= end)
            .cloned()
            .collect();
        Ok(results)
    }

    async fn get_pattern_history(&self, pattern_id: &str) -> Result<Vec<ExtractedPattern>> {
        let history = self.pattern_history.read().await;
        match history.get(pattern_id) {
            Some(h) => Ok(h.clone()),
            None => Ok(Vec::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_store_pattern() {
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
            frequency: 1,
            confidence: 0.8,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: "rust".to_string(),
        };

        let id = storage.store(&pattern).await.unwrap();
        assert!(!id.is_empty());
    }

    #[tokio::test]
    async fn test_query_by_type() {
        let storage = InMemoryPatternStorage::new();

        let pattern1 = ExtractedPattern {
            id: String::new(),
            pattern_type: PatternType::Naming,
            description: "Naming pattern".to_string(),
            source_file: "test.rs".to_string(),
            source_location: CodeLocation {
                line: 1,
                column: 1,
                end_line: 1,
                end_column: 10,
            },
            frequency: 1,
            confidence: 0.8,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: "rust".to_string(),
        };

        let pattern2 = ExtractedPattern {
            id: String::new(),
            pattern_type: PatternType::Architectural,
            description: "Architectural pattern".to_string(),
            source_file: "test.rs".to_string(),
            source_location: CodeLocation {
                line: 2,
                column: 1,
                end_line: 2,
                end_column: 10,
            },
            frequency: 1,
            confidence: 0.7,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: "rust".to_string(),
        };

        storage.store(&pattern1).await.unwrap();
        storage.store(&pattern2).await.unwrap();

        let naming_patterns = storage.query_by_type(PatternType::Naming).await.unwrap();
        assert_eq!(naming_patterns.len(), 1);
        assert_eq!(naming_patterns[0].pattern_type, PatternType::Naming);

        let arch_patterns = storage
            .query_by_type(PatternType::Architectural)
            .await
            .unwrap();
        assert_eq!(arch_patterns.len(), 1);
        assert_eq!(arch_patterns[0].pattern_type, PatternType::Architectural);
    }

    #[tokio::test]
    async fn test_query_by_confidence() {
        let storage = InMemoryPatternStorage::new();

        let pattern1 = ExtractedPattern {
            id: String::new(),
            pattern_type: PatternType::Naming,
            description: "High confidence".to_string(),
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

        let pattern2 = ExtractedPattern {
            id: String::new(),
            pattern_type: PatternType::Naming,
            description: "Low confidence".to_string(),
            source_file: "test.rs".to_string(),
            source_location: CodeLocation {
                line: 2,
                column: 1,
                end_line: 2,
                end_column: 10,
            },
            frequency: 1,
            confidence: 0.5,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: "rust".to_string(),
        };

        storage.store(&pattern1).await.unwrap();
        storage.store(&pattern2).await.unwrap();

        let high_confidence = storage.query_by_confidence(0.8).await.unwrap();
        assert_eq!(high_confidence.len(), 1);
        assert!(high_confidence[0].confidence >= 0.8);

        let all_patterns = storage.query_by_confidence(0.0).await.unwrap();
        assert_eq!(all_patterns.len(), 2);
    }

    #[tokio::test]
    async fn test_query_by_date_range() {
        let storage = InMemoryPatternStorage::new();
        let now = Utc::now();
        let earlier = now - chrono::Duration::hours(1);
        let later = now + chrono::Duration::hours(1);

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
            frequency: 1,
            confidence: 0.8,
            metadata: serde_json::json!({}),
            extracted_at: now,
            language: "rust".to_string(),
        };

        storage.store(&pattern).await.unwrap();

        let in_range = storage.query_by_date_range(earlier, later).await.unwrap();
        assert_eq!(in_range.len(), 1);

        let out_of_range = storage
            .query_by_date_range(later, later + chrono::Duration::hours(1))
            .await
            .unwrap();
        assert_eq!(out_of_range.len(), 0);
    }

    #[tokio::test]
    async fn test_get_pattern_history() {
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
            frequency: 1,
            confidence: 0.8,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: "rust".to_string(),
        };

        let id = storage.store(&pattern).await.unwrap();

        let history = storage.get_pattern_history(&id).await.unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].id, id);
    }
}
