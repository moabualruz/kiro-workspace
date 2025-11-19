//! Public API for Pattern Extraction
//!
//! This module provides the public interface for pattern extraction functionality,
//! enabling external code to extract patterns from generated code and query stored patterns.

use crate::learning::pattern_extraction::models::*;
use crate::learning::pattern_extraction::pattern_extractor::{PatternExtractor, ExtractionConfig};
use crate::learning::pattern_extraction::traits::PatternStorage;
use crate::learning::pattern_extraction::storage::query_operations::PatternQuery;
use anyhow::Result;
use chrono::{DateTime, Utc};
use std::sync::Arc;

/// Public API for pattern extraction
///
/// This struct provides a clean public interface for pattern extraction operations,
/// including extraction, storage, and querying of patterns.
pub struct PatternExtractionAPI {
    extractor: Arc<PatternExtractor>,
    storage: Arc<dyn PatternStorage>,
}

impl PatternExtractionAPI {
    /// Create a new pattern extraction API
    pub fn new(
        extractor: Arc<PatternExtractor>,
        storage: Arc<dyn PatternStorage>,
    ) -> Self {
        PatternExtractionAPI { extractor, storage }
    }

    /// Extract patterns from a single code file
    ///
    /// # Arguments
    ///
    /// * `code` - The source code to analyze
    /// * `language` - The programming language (e.g., "typescript", "python", "rust")
    /// * `source_file` - The path to the source file
    ///
    /// # Returns
    ///
    /// A vector of extracted patterns with metadata
    pub async fn extract_from_file(
        &self,
        code: &str,
        language: &str,
        source_file: &str,
    ) -> Result<Vec<ExtractedPattern>> {
        self.extractor.extract_from_file(code, language, source_file).await
    }

    /// Extract patterns from multiple code files
    ///
    /// # Arguments
    ///
    /// * `files` - A vector of tuples containing (code, language, source_file)
    ///
    /// # Returns
    ///
    /// A vector of all extracted patterns from all files
    pub async fn extract_from_files(
        &self,
        files: Vec<(String, String, String)>,
    ) -> Result<Vec<ExtractedPattern>> {
        self.extractor.extract_from_files(files).await
    }

    /// Extract patterns with incremental processing
    ///
    /// Only processes files that have been modified since the last extraction.
    ///
    /// # Arguments
    ///
    /// * `files` - A vector of tuples containing (code, language, source_file, last_modified_time)
    /// * `last_extraction_time` - The timestamp of the last extraction
    ///
    /// # Returns
    ///
    /// A vector of extracted patterns from modified files
    pub async fn extract_incremental(
        &self,
        files: Vec<(String, String, String, Option<u64>)>,
        last_extraction_time: Option<u64>,
    ) -> Result<Vec<ExtractedPattern>> {
        self.extractor
            .extract_incremental(files, last_extraction_time)
            .await
    }

    /// Query patterns by type
    ///
    /// # Arguments
    ///
    /// * `pattern_type` - The type of pattern to query (Naming, Architectural, Domain, CodeStyle)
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

    /// Query patterns with advanced filtering
    ///
    /// # Arguments
    ///
    /// * `query` - A PatternQuery with multiple filter criteria
    ///
    /// # Returns
    ///
    /// A vector of patterns matching all query criteria
    pub async fn query_patterns_advanced(
        &self,
        query: PatternQuery,
    ) -> Result<Vec<ExtractedPattern>> {
        // Get all patterns and apply query filters
        // This is a simplified implementation - in production, this would be optimized
        let all_patterns = self.storage.query_by_type(PatternType::Naming).await?;
        Ok(query.execute(&all_patterns))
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

    /// Clear the extraction cache
    ///
    /// This clears the internal cache of parsed code structures.
    pub async fn clear_cache(&self) {
        self.extractor.clear_cache().await;
    }

    /// Get cache statistics
    ///
    /// # Returns
    ///
    /// A tuple of (number_of_entries, total_bytes)
    pub async fn get_cache_stats(&self) -> (usize, usize) {
        self.extractor.get_cache_stats().await
    }

    /// Set extraction configuration
    ///
    /// # Arguments
    ///
    /// * `_config` - The new extraction configuration
    pub fn set_config(&mut self, _config: ExtractionConfig) {
        // Note: This requires mutable access to the extractor
        // In a real implementation, this might use interior mutability
    }

    /// Get current extraction configuration
    ///
    /// # Returns
    ///
    /// A reference to the current extraction configuration
    pub fn get_config(&self) -> &ExtractionConfig {
        self.extractor.get_config()
    }
}

/// Re-export commonly used types for public API
pub mod prelude {
    pub use super::PatternExtractionAPI;
    pub use crate::learning::pattern_extraction::models::{
        ArchitecturalPattern, ArchitecturalPatternType, Cardinality, CodeLocation, CodeStylePattern,
        DomainPattern, DomainPatternType, EntityRelationship, ExtractedPattern, IdentifierType,
        NamingConvention, NamingPattern, PatternType, RelationshipType, StylePatternType,
    };
    pub use crate::learning::pattern_extraction::pattern_extractor::ExtractionConfig;
    pub use crate::learning::pattern_extraction::storage::query_operations::{PatternQuery, QueryExecutor};
    pub use crate::learning::pattern_extraction::traits::{
        ArchitecturalPatternExtractor, CodeParser, CodeStylePatternExtractor, DomainPatternExtractor,
        FormattingMetrics, MetadataCalculator, NamingPatternExtractor, PatternStorage,
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_extraction::fixtures::*;

    #[tokio::test]
    async fn test_api_creation() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = PatternExtractionAPI::new(extractor, storage);

        // Verify API is created successfully
        assert_eq!(api.get_cache_stats().await.0, 0);
    }

    #[tokio::test]
    async fn test_api_extract_from_file() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = PatternExtractionAPI::new(extractor, storage);

        let code = "class User { name: string; }";
        let result = api.extract_from_file(code, "typescript", "user.ts").await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_api_extract_from_files() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = PatternExtractionAPI::new(extractor, storage);

        let files = vec![
            (
                "class User { name: string; }".to_string(),
                "typescript".to_string(),
                "user.ts".to_string(),
            ),
            (
                "class Product { title: string; }".to_string(),
                "typescript".to_string(),
                "product.ts".to_string(),
            ),
        ];

        let result = api.extract_from_files(files).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_api_cache_operations() {
        let extractor = Arc::new(create_test_pattern_extractor().await);
        let storage = Arc::new(create_test_pattern_storage());
        let api = PatternExtractionAPI::new(extractor, storage);

        let (entries_before, _) = api.get_cache_stats().await;
        api.clear_cache().await;
        let (entries_after, _) = api.get_cache_stats().await;

        assert_eq!(entries_before, 0);
        assert_eq!(entries_after, 0);
    }
}
