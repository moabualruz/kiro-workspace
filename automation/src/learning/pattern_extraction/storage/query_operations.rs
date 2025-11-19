//! Query operations for pattern storage
//!
//! This module provides query functionality for retrieving patterns
//! from storage with various filters and criteria.

use crate::learning::pattern_extraction::models::*;
use chrono::{DateTime, Utc};

/// Query builder for pattern searches
pub struct PatternQuery {
    pattern_type: Option<PatternType>,
    min_confidence: Option<f64>,
    max_confidence: Option<f64>,
    start_date: Option<DateTime<Utc>>,
    end_date: Option<DateTime<Utc>>,
    language: Option<String>,
    source_file: Option<String>,
    min_frequency: Option<usize>,
}

impl PatternQuery {
    /// Create a new pattern query
    pub fn new() -> Self {
        Self {
            pattern_type: None,
            min_confidence: None,
            max_confidence: None,
            start_date: None,
            end_date: None,
            language: None,
            source_file: None,
            min_frequency: None,
        }
    }

    /// Filter by pattern type
    pub fn with_pattern_type(mut self, pattern_type: PatternType) -> Self {
        self.pattern_type = Some(pattern_type);
        self
    }

    /// Filter by minimum confidence
    pub fn with_min_confidence(mut self, confidence: f64) -> Self {
        self.min_confidence = Some(confidence);
        self
    }

    /// Filter by maximum confidence
    pub fn with_max_confidence(mut self, confidence: f64) -> Self {
        self.max_confidence = Some(confidence);
        self
    }

    /// Filter by confidence range
    pub fn with_confidence_range(mut self, min: f64, max: f64) -> Self {
        self.min_confidence = Some(min);
        self.max_confidence = Some(max);
        self
    }

    /// Filter by start date
    pub fn with_start_date(mut self, date: DateTime<Utc>) -> Self {
        self.start_date = Some(date);
        self
    }

    /// Filter by end date
    pub fn with_end_date(mut self, date: DateTime<Utc>) -> Self {
        self.end_date = Some(date);
        self
    }

    /// Filter by date range
    pub fn with_date_range(mut self, start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        self.start_date = Some(start);
        self.end_date = Some(end);
        self
    }

    /// Filter by language
    pub fn with_language(mut self, language: String) -> Self {
        self.language = Some(language);
        self
    }

    /// Filter by source file
    pub fn with_source_file(mut self, source_file: String) -> Self {
        self.source_file = Some(source_file);
        self
    }

    /// Filter by minimum frequency
    pub fn with_min_frequency(mut self, frequency: usize) -> Self {
        self.min_frequency = Some(frequency);
        self
    }

    /// Execute the query on a list of patterns
    pub fn execute(&self, patterns: &[ExtractedPattern]) -> Vec<ExtractedPattern> {
        patterns
            .iter()
            .filter(|p| self.matches(p))
            .cloned()
            .collect()
    }

    /// Check if a pattern matches all query criteria
    fn matches(&self, pattern: &ExtractedPattern) -> bool {
        // Check pattern type
        if let Some(pt) = self.pattern_type {
            if pattern.pattern_type != pt {
                return false;
            }
        }

        // Check confidence range
        if let Some(min) = self.min_confidence {
            if pattern.confidence < min {
                return false;
            }
        }
        if let Some(max) = self.max_confidence {
            if pattern.confidence > max {
                return false;
            }
        }

        // Check date range
        if let Some(start) = self.start_date {
            if pattern.extracted_at < start {
                return false;
            }
        }
        if let Some(end) = self.end_date {
            if pattern.extracted_at > end {
                return false;
            }
        }

        // Check language
        if let Some(ref lang) = self.language {
            if pattern.language != *lang {
                return false;
            }
        }

        // Check source file
        if let Some(ref source) = self.source_file {
            if pattern.source_file != *source {
                return false;
            }
        }

        // Check frequency
        if let Some(min_freq) = self.min_frequency {
            if pattern.frequency < min_freq {
                return false;
            }
        }

        true
    }
}

impl Default for PatternQuery {
    fn default() -> Self {
        Self::new()
    }
}

/// Query executor for pattern operations
pub struct QueryExecutor;

impl QueryExecutor {
    /// Query patterns by type
    pub fn query_by_type(
        patterns: &[ExtractedPattern],
        pattern_type: PatternType,
    ) -> Vec<ExtractedPattern> {
        PatternQuery::new()
            .with_pattern_type(pattern_type)
            .execute(patterns)
    }

    /// Query patterns by confidence threshold
    pub fn query_by_confidence(
        patterns: &[ExtractedPattern],
        min_confidence: f64,
    ) -> Vec<ExtractedPattern> {
        PatternQuery::new()
            .with_min_confidence(min_confidence)
            .execute(patterns)
    }

    /// Query patterns by date range
    pub fn query_by_date_range(
        patterns: &[ExtractedPattern],
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<ExtractedPattern> {
        PatternQuery::new()
            .with_date_range(start, end)
            .execute(patterns)
    }

    /// Query patterns by language
    pub fn query_by_language(
        patterns: &[ExtractedPattern],
        language: &str,
    ) -> Vec<ExtractedPattern> {
        PatternQuery::new()
            .with_language(language.to_string())
            .execute(patterns)
    }

    /// Query patterns by source file
    pub fn query_by_source_file(
        patterns: &[ExtractedPattern],
        source_file: &str,
    ) -> Vec<ExtractedPattern> {
        PatternQuery::new()
            .with_source_file(source_file.to_string())
            .execute(patterns)
    }

    /// Query patterns by frequency
    pub fn query_by_frequency(
        patterns: &[ExtractedPattern],
        min_frequency: usize,
    ) -> Vec<ExtractedPattern> {
        PatternQuery::new()
            .with_min_frequency(min_frequency)
            .execute(patterns)
    }

    /// Get high-confidence patterns
    pub fn get_high_confidence_patterns(patterns: &[ExtractedPattern]) -> Vec<ExtractedPattern> {
        PatternQuery::new()
            .with_min_confidence(0.8)
            .execute(patterns)
    }

    /// Get recent patterns
    pub fn get_recent_patterns(
        patterns: &[ExtractedPattern],
        hours: i64,
    ) -> Vec<ExtractedPattern> {
        let now = Utc::now();
        let start = now - chrono::Duration::hours(hours);
        PatternQuery::new()
            .with_date_range(start, now)
            .execute(patterns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_pattern(
        id: &str,
        pattern_type: PatternType,
        confidence: f64,
        language: &str,
    ) -> ExtractedPattern {
        ExtractedPattern {
            id: id.to_string(),
            pattern_type,
            description: "Test pattern".to_string(),
            source_file: "test.rs".to_string(),
            source_location: CodeLocation {
                line: 1,
                column: 1,
                end_line: 1,
                end_column: 10,
            },
            frequency: 1,
            confidence,
            metadata: serde_json::json!({}),
            extracted_at: Utc::now(),
            language: language.to_string(),
        }
    }

    #[test]
    fn test_pattern_query_by_type() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.8, "rust"),
            create_test_pattern("2", PatternType::Architectural, 0.7, "rust"),
            create_test_pattern("3", PatternType::Naming, 0.9, "rust"),
        ];

        let query = PatternQuery::new().with_pattern_type(PatternType::Naming);
        let results = query.execute(&patterns);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.pattern_type == PatternType::Naming));
    }

    #[test]
    fn test_pattern_query_by_confidence() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.9, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.5, "rust"),
            create_test_pattern("3", PatternType::Naming, 0.8, "rust"),
        ];

        let query = PatternQuery::new().with_min_confidence(0.8);
        let results = query.execute(&patterns);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.confidence >= 0.8));
    }

    #[test]
    fn test_pattern_query_by_language() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.8, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.7, "python"),
            create_test_pattern("3", PatternType::Naming, 0.9, "rust"),
        ];

        let query = PatternQuery::new().with_language("rust".to_string());
        let results = query.execute(&patterns);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.language == "rust"));
    }

    #[test]
    fn test_pattern_query_combined() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.9, "rust"),
            create_test_pattern("2", PatternType::Architectural, 0.9, "rust"),
            create_test_pattern("3", PatternType::Naming, 0.5, "python"),
        ];

        let query = PatternQuery::new()
            .with_pattern_type(PatternType::Naming)
            .with_language("rust".to_string())
            .with_min_confidence(0.8);

        let results = query.execute(&patterns);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "1");
    }

    #[test]
    fn test_query_executor_by_type() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.8, "rust"),
            create_test_pattern("2", PatternType::Architectural, 0.7, "rust"),
        ];

        let results = QueryExecutor::query_by_type(&patterns, PatternType::Naming);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_query_executor_by_confidence() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.9, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.5, "rust"),
        ];

        let results = QueryExecutor::query_by_confidence(&patterns, 0.8);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_query_executor_high_confidence() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.9, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.7, "rust"),
            create_test_pattern("3", PatternType::Naming, 0.85, "rust"),
        ];

        let results = QueryExecutor::get_high_confidence_patterns(&patterns);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|p| p.confidence >= 0.8));
    }

    #[test]
    fn test_query_executor_by_language() {
        let patterns = vec![
            create_test_pattern("1", PatternType::Naming, 0.8, "rust"),
            create_test_pattern("2", PatternType::Naming, 0.7, "python"),
        ];

        let results = QueryExecutor::query_by_language(&patterns, "rust");
        assert_eq!(results.len(), 1);
    }
}
