//! Query Interface for Pattern Extraction
//!
//! This module provides a convenient query interface for accessing
//! extracted patterns with various filtering and analysis capabilities.

use crate::learning::pattern_extraction::models::*;
use crate::learning::pattern_extraction::traits::PatternStorage;
use anyhow::Result;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;

/// Query interface for pattern operations
pub struct PatternQueryInterface {
    storage: Arc<dyn PatternStorage>,
}

impl PatternQueryInterface {
    /// Create a new query interface
    pub fn new(storage: Arc<dyn PatternStorage>) -> Self {
        PatternQueryInterface { storage }
    }

    /// Query patterns by type
    ///
    /// # Arguments
    ///
    /// * `pattern_type` - The type of pattern to query
    ///
    /// # Returns
    ///
    /// A vector of patterns matching the specified type
    pub async fn query_patterns_by_type(
        &self,
        pattern_type: PatternType,
    ) -> Result<Vec<ExtractedPattern>> {
        self.storage.query_by_type(pattern_type).await
    }

    /// Query patterns by confidence threshold
    ///
    /// # Arguments
    ///
    /// * `min_confidence` - The minimum confidence score (0.0 to 1.0)
    ///
    /// # Returns
    ///
    /// A vector of patterns with confidence >= min_confidence
    pub async fn query_patterns_by_confidence(
        &self,
        min_confidence: f64,
    ) -> Result<Vec<ExtractedPattern>> {
        self.storage.query_by_confidence(min_confidence).await
    }

    /// Query patterns by date range
    ///
    /// # Arguments
    ///
    /// * `start` - The start date (inclusive)
    /// * `end` - The end date (inclusive)
    ///
    /// # Returns
    ///
    /// A vector of patterns extracted within the specified date range
    pub async fn query_patterns_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<ExtractedPattern>> {
        self.storage.query_by_date_range(start, end).await
    }

    /// Get pattern history by ID
    ///
    /// # Arguments
    ///
    /// * `pattern_id` - The ID of the pattern
    ///
    /// # Returns
    ///
    /// A vector of all versions of the pattern in chronological order
    pub async fn get_pattern_history(
        &self,
        pattern_id: &str,
    ) -> Result<Vec<ExtractedPattern>> {
        self.storage.get_pattern_history(pattern_id).await
    }

    /// Get high-confidence patterns (confidence >= 0.8)
    ///
    /// # Returns
    ///
    /// A vector of high-confidence patterns
    pub async fn get_high_confidence_patterns(&self) -> Result<Vec<ExtractedPattern>> {
        self.storage.query_by_confidence(0.8).await
    }

    /// Get recent patterns extracted within the last N hours
    ///
    /// # Arguments
    ///
    /// * `hours` - The number of hours to look back
    ///
    /// # Returns
    ///
    /// A vector of patterns extracted in the last N hours
    pub async fn get_recent_patterns(&self, hours: i64) -> Result<Vec<ExtractedPattern>> {
        let now = Utc::now();
        let start = now - chrono::Duration::hours(hours);
        self.storage.query_by_date_range(start, now).await
    }

    /// Get patterns by language
    ///
    /// # Arguments
    ///
    /// * `language` - The programming language
    ///
    /// # Returns
    ///
    /// A vector of patterns for the specified language
    pub async fn get_patterns_by_language(
        &self,
        language: &str,
    ) -> Result<Vec<ExtractedPattern>> {
        // Get all patterns and filter by language
        // In production, this would be optimized with database queries
        let all_patterns = self.storage.query_by_type(PatternType::Naming).await?;
        Ok(all_patterns
            .into_iter()
            .filter(|p| p.language == language)
            .collect())
    }

    /// Get patterns by source file
    ///
    /// # Arguments
    ///
    /// * `source_file` - The source file path
    ///
    /// # Returns
    ///
    /// A vector of patterns from the specified source file
    pub async fn get_patterns_by_source_file(
        &self,
        source_file: &str,
    ) -> Result<Vec<ExtractedPattern>> {
        // Get all patterns and filter by source file
        let all_patterns = self.storage.query_by_type(PatternType::Naming).await?;
        Ok(all_patterns
            .into_iter()
            .filter(|p| p.source_file == source_file)
            .collect())
    }

    /// Get pattern statistics
    ///
    /// # Returns
    ///
    /// Statistics about all patterns in storage
    pub async fn get_pattern_statistics(&self) -> Result<PatternStatistics> {
        let naming_patterns = self.storage.query_by_type(PatternType::Naming).await?;
        let architectural_patterns = self.storage.query_by_type(PatternType::Architectural).await?;
        let domain_patterns = self.storage.query_by_type(PatternType::Domain).await?;
        let style_patterns = self.storage.query_by_type(PatternType::CodeStyle).await?;

        let all_patterns = [
            naming_patterns.clone(),
            architectural_patterns.clone(),
            domain_patterns.clone(),
            style_patterns.clone(),
        ]
        .concat();

        let total_patterns = all_patterns.len();
        let avg_confidence = if total_patterns > 0 {
            all_patterns.iter().map(|p| p.confidence).sum::<f64>() / total_patterns as f64
        } else {
            0.0
        };

        let high_confidence_count = all_patterns
            .iter()
            .filter(|p| p.confidence >= 0.8)
            .count();

        let languages: std::collections::HashSet<_> =
            all_patterns.iter().map(|p| p.language.clone()).collect();

        Ok(PatternStatistics {
            total_patterns,
            naming_patterns: naming_patterns.len(),
            architectural_patterns: architectural_patterns.len(),
            domain_patterns: domain_patterns.len(),
            style_patterns: style_patterns.len(),
            avg_confidence,
            high_confidence_count,
            languages: languages.into_iter().collect(),
        })
    }

    /// Get patterns by confidence range
    ///
    /// # Arguments
    ///
    /// * `min_confidence` - The minimum confidence score
    /// * `max_confidence` - The maximum confidence score
    ///
    /// # Returns
    ///
    /// A vector of patterns within the specified confidence range
    pub async fn get_patterns_by_confidence_range(
        &self,
        min_confidence: f64,
        max_confidence: f64,
    ) -> Result<Vec<ExtractedPattern>> {
        let patterns = self.storage.query_by_confidence(min_confidence).await?;
        Ok(patterns
            .into_iter()
            .filter(|p| p.confidence <= max_confidence)
            .collect())
    }

    /// Get patterns grouped by type
    ///
    /// # Returns
    ///
    /// A map of pattern types to vectors of patterns
    pub async fn get_patterns_grouped_by_type(
        &self,
    ) -> Result<HashMap<String, Vec<ExtractedPattern>>> {
        let mut grouped = HashMap::new();

        let naming = self.storage.query_by_type(PatternType::Naming).await?;
        grouped.insert("Naming".to_string(), naming);

        let architectural = self.storage.query_by_type(PatternType::Architectural).await?;
        grouped.insert("Architectural".to_string(), architectural);

        let domain = self.storage.query_by_type(PatternType::Domain).await?;
        grouped.insert("Domain".to_string(), domain);

        let style = self.storage.query_by_type(PatternType::CodeStyle).await?;
        grouped.insert("CodeStyle".to_string(), style);

        Ok(grouped)
    }

    /// Get patterns grouped by language
    ///
    /// # Returns
    ///
    /// A map of languages to vectors of patterns
    pub async fn get_patterns_grouped_by_language(
        &self,
    ) -> Result<HashMap<String, Vec<ExtractedPattern>>> {
        let mut grouped = HashMap::new();

        let all_patterns = self.storage.query_by_type(PatternType::Naming).await?;

        for pattern in all_patterns {
            grouped
                .entry(pattern.language.clone())
                .or_insert_with(Vec::new)
                .push(pattern);
        }

        Ok(grouped)
    }

    /// Get trending patterns (most frequently observed)
    ///
    /// # Arguments
    ///
    /// * `limit` - The maximum number of patterns to return
    ///
    /// # Returns
    ///
    /// A vector of the most frequently observed patterns
    pub async fn get_trending_patterns(&self, limit: usize) -> Result<Vec<ExtractedPattern>> {
        let all_patterns = self.storage.query_by_type(PatternType::Naming).await?;
        let mut sorted = all_patterns;
        sorted.sort_by(|a, b| b.frequency.cmp(&a.frequency));
        Ok(sorted.into_iter().take(limit).collect())
    }

    /// Get patterns by minimum frequency
    ///
    /// # Arguments
    ///
    /// * `min_frequency` - The minimum frequency count
    ///
    /// # Returns
    ///
    /// A vector of patterns with frequency >= min_frequency
    pub async fn get_patterns_by_frequency(
        &self,
        min_frequency: usize,
    ) -> Result<Vec<ExtractedPattern>> {
        let all_patterns = self.storage.query_by_type(PatternType::Naming).await?;
        Ok(all_patterns
            .into_iter()
            .filter(|p| p.frequency >= min_frequency)
            .collect())
    }
}

/// Statistics about extracted patterns
#[derive(Debug, Clone)]
pub struct PatternStatistics {
    /// Total number of patterns
    pub total_patterns: usize,
    /// Number of naming patterns
    pub naming_patterns: usize,
    /// Number of architectural patterns
    pub architectural_patterns: usize,
    /// Number of domain patterns
    pub domain_patterns: usize,
    /// Number of style patterns
    pub style_patterns: usize,
    /// Average confidence score
    pub avg_confidence: f64,
    /// Number of high-confidence patterns (>= 0.8)
    pub high_confidence_count: usize,
    /// Languages represented in patterns
    pub languages: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_extraction::fixtures::*;

    #[tokio::test]
    async fn test_query_interface_creation() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        // Verify interface is created successfully
        let stats = interface.get_pattern_statistics().await;
        assert!(stats.is_ok());
    }

    #[tokio::test]
    async fn test_query_by_type() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface
            .query_patterns_by_type(PatternType::Naming)
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_query_by_confidence() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.query_patterns_by_confidence(0.8).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_high_confidence_patterns() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_high_confidence_patterns().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_recent_patterns() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_recent_patterns(24).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_pattern_statistics() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_pattern_statistics().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_patterns_grouped_by_type() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_patterns_grouped_by_type().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_get_trending_patterns() {
        let storage = Arc::new(create_test_pattern_storage());
        let interface = PatternQueryInterface::new(storage);

        let result = interface.get_trending_patterns(10).await;
        assert!(result.is_ok());
    }
}
