//! In-memory pattern storage implementation

use crate::infrastructure::learning::pattern_extraction::models::*;
use crate::infrastructure::learning::pattern_extraction::traits::PatternStorage;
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

