//! Core trait interfaces for pattern extraction

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use crate::infrastructure::learning::pattern_extraction::models::*;
use crate::infrastructure::learning::pattern_extraction::parsers::{CodeStructure, AstNode};
use anyhow::Result;

/// Trait for parsing code in different languages
#[async_trait]
pub trait CodeParser: Send + Sync {
    /// Parse code and extract structure
    async fn parse(&self, code: &str, language: &str) -> Result<CodeStructure>;

    /// Validate code syntax
    async fn validate_syntax(&self, code: &str, language: &str) -> Result<()>;

    /// Extract abstract syntax tree
    async fn extract_ast(&self, code: &str, language: &str) -> Result<AstNode>;
}

/// Trait for extracting naming patterns
#[async_trait]
pub trait NamingPatternExtractor: Send + Sync {
    /// Extract naming patterns from code
    async fn extract(&self, code: &str, language: &str) -> Result<Vec<NamingPattern>>;

    /// Classify an identifier by type
    fn classify_identifier(&self, name: &str, context: &str) -> IdentifierType;

    /// Detect naming convention from a list of names
    fn detect_convention(&self, names: &[String]) -> NamingConvention;
}

/// Trait for extracting architectural patterns
#[async_trait]
pub trait ArchitecturalPatternExtractor: Send + Sync {
    /// Extract architectural patterns from code
    async fn extract(&self, code: &str, language: &str) -> Result<Vec<ArchitecturalPattern>>;

    /// Detect architectural pattern type from code structure
    fn detect_pattern(&self, code: &str) -> Option<ArchitecturalPatternType>;

    /// Map modules involved in a pattern
    fn map_modules(&self, pattern: &ArchitecturalPattern) -> Vec<String>;
}

/// Trait for extracting domain patterns
#[async_trait]
pub trait DomainPatternExtractor: Send + Sync {
    /// Extract domain patterns from code
    async fn extract(&self, code: &str, language: &str) -> Result<Vec<DomainPattern>>;

    /// Identify entities in code
    fn identify_entities(&self, code: &str) -> Result<Vec<String>>;

    /// Detect relationships between entities
    fn detect_relationships(&self, entities: &[String]) -> Vec<EntityRelationship>;
}

/// Trait for extracting code style patterns
#[async_trait]
pub trait CodeStylePatternExtractor: Send + Sync {
    /// Extract code style patterns from code
    async fn extract(&self, code: &str, language: &str) -> Result<Vec<CodeStylePattern>>;

    /// Analyze formatting metrics
    fn analyze_formatting(&self, code: &str) -> Result<FormattingMetrics>;

    /// Detect style conventions from formatting metrics
    fn detect_conventions(&self, metrics: &FormattingMetrics) -> Vec<StylePatternType>;
}

/// Formatting metrics for style analysis
#[derive(Debug, Clone)]
pub struct FormattingMetrics {
    pub indentation_width: usize,
    pub uses_tabs: bool,
    pub average_line_length: usize,
    pub max_line_length: usize,
    pub comment_style: String,
}

/// Trait for calculating pattern metadata
#[async_trait]
pub trait MetadataCalculator: Send + Sync {
    /// Calculate frequency of a pattern
    async fn calculate_frequency(
        &self,
        pattern: &ExtractedPattern,
        history: &[ExtractedPattern],
    ) -> Result<usize>;

    /// Calculate confidence score for a pattern
    async fn calculate_confidence(
        &self,
        pattern: &ExtractedPattern,
        history: &[ExtractedPattern],
    ) -> Result<f64>;

    /// Calculate consistency of a pattern
    async fn calculate_consistency(&self, patterns: &[ExtractedPattern]) -> Result<f64>;
}

/// Trait for storing and querying patterns
#[async_trait]
pub trait PatternStorage: Send + Sync {
    /// Store a pattern in the database
    async fn store(&self, pattern: &ExtractedPattern) -> Result<String>;

    /// Query patterns by type
    async fn query_by_type(&self, pattern_type: PatternType) -> Result<Vec<ExtractedPattern>>;

    /// Query patterns by minimum confidence
    async fn query_by_confidence(&self, min_confidence: f64) -> Result<Vec<ExtractedPattern>>;

    /// Query patterns by date range
    async fn query_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<ExtractedPattern>>;

    /// Get pattern history by ID
    async fn get_pattern_history(&self, pattern_id: &str) -> Result<Vec<ExtractedPattern>>;
}

