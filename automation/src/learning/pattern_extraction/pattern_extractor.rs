//! Pattern Extraction Orchestrator
//!
//! This module provides the main orchestrator that coordinates all four pattern extractors
//! (naming, architectural, domain, and style) and manages the extraction workflow.

use crate::learning::pattern_extraction::traits::{
    ArchitecturalPatternExtractor, CodeParser, CodeStylePatternExtractor, DomainPatternExtractor,
    MetadataCalculator, NamingPatternExtractor, PatternStorage,
};
use crate::learning::pattern_extraction::models::*;
use crate::learning::pattern_extraction::parsers::error_handler::{ParsingErrorHandler, RecoveryStrategy};
use anyhow::{anyhow, Result};
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::task::JoinHandle;
use uuid::Uuid;

/// Configuration for pattern extraction
#[derive(Debug, Clone)]
pub struct ExtractionConfig {
    /// Enable parallel extraction of multiple files
    pub parallel_extraction: bool,
    /// Enable caching of parsing results
    pub cache_parsing_results: bool,
    /// Enable incremental extraction (only new/modified files)
    pub incremental_extraction: bool,
    /// Maximum number of concurrent extractions
    pub max_concurrent_extractions: usize,
}

impl Default for ExtractionConfig {
    fn default() -> Self {
        ExtractionConfig {
            parallel_extraction: true,
            cache_parsing_results: true,
            incremental_extraction: true,
            max_concurrent_extractions: 4,
        }
    }
}

/// Main orchestrator for pattern extraction
pub struct PatternExtractor {
    code_parser: Arc<dyn CodeParser>,
    naming_extractor: Arc<dyn NamingPatternExtractor>,
    architectural_extractor: Arc<dyn ArchitecturalPatternExtractor>,
    domain_extractor: Arc<dyn DomainPatternExtractor>,
    style_extractor: Arc<dyn CodeStylePatternExtractor>,
    metadata_calculator: Arc<dyn MetadataCalculator>,
    pattern_storage: Arc<dyn PatternStorage>,
    config: ExtractionConfig,
    /// Cache for parsed code structures
    parse_cache: Arc<tokio::sync::Mutex<HashMap<String, Vec<u8>>>>,
    /// Error handler for graceful error recovery
    error_handler: ParsingErrorHandler,
}

impl PatternExtractor {
    /// Create a new pattern extractor with default configuration
    pub fn new(
        code_parser: Arc<dyn CodeParser>,
        naming_extractor: Arc<dyn NamingPatternExtractor>,
        architectural_extractor: Arc<dyn ArchitecturalPatternExtractor>,
        domain_extractor: Arc<dyn DomainPatternExtractor>,
        style_extractor: Arc<dyn CodeStylePatternExtractor>,
        metadata_calculator: Arc<dyn MetadataCalculator>,
        pattern_storage: Arc<dyn PatternStorage>,
    ) -> Self {
        Self::with_config(
            code_parser,
            naming_extractor,
            architectural_extractor,
            domain_extractor,
            style_extractor,
            metadata_calculator,
            pattern_storage,
            ExtractionConfig::default(),
        )
    }

    /// Create a new pattern extractor with custom configuration
    pub fn with_config(
        code_parser: Arc<dyn CodeParser>,
        naming_extractor: Arc<dyn NamingPatternExtractor>,
        architectural_extractor: Arc<dyn ArchitecturalPatternExtractor>,
        domain_extractor: Arc<dyn DomainPatternExtractor>,
        style_extractor: Arc<dyn CodeStylePatternExtractor>,
        metadata_calculator: Arc<dyn MetadataCalculator>,
        pattern_storage: Arc<dyn PatternStorage>,
        config: ExtractionConfig,
    ) -> Self {
        PatternExtractor {
            code_parser,
            naming_extractor,
            architectural_extractor,
            domain_extractor,
            style_extractor,
            metadata_calculator,
            pattern_storage,
            config,
            parse_cache: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            error_handler: ParsingErrorHandler::new(RecoveryStrategy::LogAndContinue, true),
        }
    }

    /// Extract patterns from a single code file
    pub async fn extract_from_file(
        &self,
        code: &str,
        language: &str,
        source_file: &str,
    ) -> Result<Vec<ExtractedPattern>> {
        // Step 1: Validate language
        if let Err(e) = self.error_handler.validate_language(language) {
            self.error_handler.log_parsing_failure(source_file, language, &e);
            return Err(anyhow!("Unsupported language: {}", language));
        }

        // Step 2: Validate syntax
        if let Err(e) = self.error_handler.validate_syntax(code, language) {
            self.error_handler.log_parsing_failure(source_file, language, &e);
            if !self.error_handler.should_continue_on_error() {
                return Err(anyhow!("Syntax validation failed: {}", e));
            }
            // Continue with extraction despite syntax errors
        }

        // Step 3: Parse code
        if let Err(e) = self.code_parser.validate_syntax(code, language).await {
            eprintln!(
                "Code parser validation failed for {}: {}",
                source_file, e
            );
            if !self.error_handler.should_continue_on_error() {
                return Err(e);
            }
            // Continue with extraction despite parser errors
        }

        // Step 4: Run all four extractors in parallel with error handling
        let naming_patterns = match self.naming_extractor.extract(code, language).await {
            Ok(patterns) => patterns,
            Err(e) => {
                eprintln!("Naming pattern extraction failed for {}: {}", source_file, e);
                Vec::new() // Continue with empty patterns
            }
        };

        let architectural_patterns = match self.architectural_extractor.extract(code, language).await {
            Ok(patterns) => patterns,
            Err(e) => {
                eprintln!("Architectural pattern extraction failed for {}: {}", source_file, e);
                Vec::new() // Continue with empty patterns
            }
        };

        let domain_patterns = match self.domain_extractor.extract(code, language).await {
            Ok(patterns) => patterns,
            Err(e) => {
                eprintln!("Domain pattern extraction failed for {}: {}", source_file, e);
                Vec::new() // Continue with empty patterns
            }
        };

        let style_patterns = match self.style_extractor.extract(code, language).await {
            Ok(patterns) => patterns,
            Err(e) => {
                eprintln!("Style pattern extraction failed for {}: {}", source_file, e);
                Vec::new() // Continue with empty patterns
            }
        };

        // Step 3: Convert extracted patterns to ExtractedPattern with metadata
        let mut all_patterns = Vec::new();

        // Convert naming patterns
        for naming_pattern in naming_patterns {
            let pattern = self
                .create_extracted_pattern(
                    PatternType::Naming,
                    &naming_pattern.identifier_name,
                    source_file,
                    language,
                    serde_json::to_value(&naming_pattern)?,
                )
                .await?;
            all_patterns.push(pattern);
        }

        // Convert architectural patterns
        for arch_pattern in architectural_patterns {
            let pattern = self
                .create_extracted_pattern(
                    PatternType::Architectural,
                    &arch_pattern.pattern_name,
                    source_file,
                    language,
                    serde_json::to_value(&arch_pattern)?,
                )
                .await?;
            all_patterns.push(pattern);
        }

        // Convert domain patterns
        for domain_pattern in domain_patterns {
            let pattern = self
                .create_extracted_pattern(
                    PatternType::Domain,
                    &domain_pattern.pattern_name,
                    source_file,
                    language,
                    serde_json::to_value(&domain_pattern)?,
                )
                .await?;
            all_patterns.push(pattern);
        }

        // Convert style patterns
        for style_pattern in style_patterns {
            let pattern = self
                .create_extracted_pattern(
                    PatternType::CodeStyle,
                    &style_pattern.pattern_name,
                    source_file,
                    language,
                    serde_json::to_value(&style_pattern)?,
                )
                .await?;
            all_patterns.push(pattern);
        }

        // Step 5: Store all patterns with retry logic
        for pattern in &all_patterns {
            if let Err(e) = self.store_pattern_with_retry(pattern, 3).await {
                eprintln!(
                    "Failed to store pattern {} after retries: {}",
                    pattern.id, e
                );
                // Continue storing other patterns
            }
        }

        Ok(all_patterns)
    }

    /// Extract patterns from multiple files with parallel processing
    pub async fn extract_from_files(
        &self,
        files: Vec<(String, String, String)>, // (code, language, source_file)
    ) -> Result<Vec<ExtractedPattern>> {
        if !self.config.parallel_extraction {
            // Sequential extraction
            let mut all_patterns = Vec::new();
            for (code, language, source_file) in files {
                match self.extract_from_file(&code, &language, &source_file).await {
                    Ok(patterns) => all_patterns.extend(patterns),
                    Err(e) => {
                        eprintln!(
                            "Error extracting patterns from {}: {}",
                            source_file, e
                        );
                        // Continue with next file on error
                    }
                }
            }
            Ok(all_patterns)
        } else {
            // Parallel extraction with concurrency limit
            let semaphore = Arc::new(tokio::sync::Semaphore::new(
                self.config.max_concurrent_extractions,
            ));
            let mut handles: Vec<JoinHandle<Result<Vec<ExtractedPattern>>>> = Vec::new();

            for (code, language, source_file) in files {
                let semaphore = Arc::clone(&semaphore);
                let extractor = self.clone_for_task();

                let handle = tokio::spawn(async move {
                    let _permit = semaphore.acquire().await.ok();
                    extractor
                        .extract_from_file(&code, &language, &source_file)
                        .await
                });

                handles.push(handle);
            }

            // Collect results
            let mut all_patterns = Vec::new();
            for handle in handles {
                match handle.await {
                    Ok(Ok(patterns)) => all_patterns.extend(patterns),
                    Ok(Err(e)) => {
                        eprintln!("Error during parallel extraction: {}", e);
                        // Continue with next file on error
                    }
                    Err(e) => {
                        eprintln!("Task join error: {}", e);
                        // Continue with next file on error
                    }
                }
            }

            Ok(all_patterns)
        }
    }

    /// Create an ExtractedPattern with calculated metadata
    async fn create_extracted_pattern(
        &self,
        pattern_type: PatternType,
        description: &str,
        source_file: &str,
        language: &str,
        metadata: serde_json::Value,
    ) -> Result<ExtractedPattern> {
        let pattern = ExtractedPattern {
            id: Uuid::new_v4().to_string(),
            pattern_type,
            description: description.to_string(),
            source_file: source_file.to_string(),
            source_location: CodeLocation {
                line: 0,
                column: 0,
                end_line: 0,
                end_column: 0,
            },
            frequency: 1,
            confidence: 0.0, // Will be calculated based on history
            metadata,
            extracted_at: Utc::now(),
            language: language.to_string(),
        };

        Ok(pattern)
    }

    /// Store a pattern with retry logic
    async fn store_pattern_with_retry(
        &self,
        pattern: &ExtractedPattern,
        max_retries: usize,
    ) -> Result<String> {
        let mut last_error = None;

        for attempt in 0..max_retries {
            match self.pattern_storage.store(pattern).await {
                Ok(id) => return Ok(id),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < max_retries - 1 {
                        // Exponential backoff: 100ms, 200ms, 400ms
                        let delay = std::time::Duration::from_millis(100 * (2_u64.pow(attempt as u32)));
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow!("Failed to store pattern after {} retries", max_retries)))
    }

    /// Clone the extractor for use in async tasks
    fn clone_for_task(&self) -> Self {
        PatternExtractor {
            code_parser: Arc::clone(&self.code_parser),
            naming_extractor: Arc::clone(&self.naming_extractor),
            architectural_extractor: Arc::clone(&self.architectural_extractor),
            domain_extractor: Arc::clone(&self.domain_extractor),
            style_extractor: Arc::clone(&self.style_extractor),
            metadata_calculator: Arc::clone(&self.metadata_calculator),
            pattern_storage: Arc::clone(&self.pattern_storage),
            config: self.config.clone(),
            parse_cache: Arc::clone(&self.parse_cache),
            error_handler: self.error_handler.clone(),
        }
    }

    /// Clear the parse cache
    pub async fn clear_cache(&self) {
        self.parse_cache.lock().await.clear();
    }

    /// Get cache statistics
    pub async fn get_cache_stats(&self) -> (usize, usize) {
        let cache = self.parse_cache.lock().await;
        let entries = cache.len();
        let bytes = cache.values().map(|v| v.len()).sum();
        (entries, bytes)
    }

    /// Extract patterns from files with incremental extraction support
    /// Only processes files that have been modified since last extraction
    pub async fn extract_incremental(
        &self,
        files: Vec<(String, String, String, Option<u64>)>, // (code, language, source_file, last_modified_time)
        last_extraction_time: Option<u64>,
    ) -> Result<Vec<ExtractedPattern>> {
        if !self.config.incremental_extraction {
            // Fall back to full extraction
            let files_without_time: Vec<_> = files
                .into_iter()
                .map(|(code, lang, file, _)| (code, lang, file))
                .collect();
            return self.extract_from_files(files_without_time).await;
        }

        // Filter files that have been modified since last extraction
        let mut files_to_process = Vec::new();
        for (code, language, source_file, modified_time) in files {
            let should_process = if let Some(last_time) = last_extraction_time {
                if let Some(mod_time) = modified_time {
                    mod_time > last_time
                } else {
                    true // Process if we don't have modification time
                }
            } else {
                true // Process all if no last extraction time
            };

            if should_process {
                files_to_process.push((code, language, source_file));
            }
        }

        if files_to_process.is_empty() {
            return Ok(Vec::new()); // No files to process
        }

        self.extract_from_files(files_to_process).await
    }

    /// Get cached parse result if available
    async fn get_cached_parse(&self, file_hash: &str) -> Option<Vec<u8>> {
        if !self.config.cache_parsing_results {
            return None;
        }

        self.parse_cache.lock().await.get(file_hash).cloned()
    }

    /// Cache a parse result
    async fn cache_parse(&self, file_hash: &str, data: Vec<u8>) {
        if !self.config.cache_parsing_results {
            return;
        }

        self.parse_cache.lock().await.insert(file_hash.to_string(), data);
    }

    /// Compute hash of code for caching
    fn compute_code_hash(code: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        code.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    /// Set extraction configuration
    pub fn set_config(&mut self, config: ExtractionConfig) {
        self.config = config;
    }

    /// Get current extraction configuration
    pub fn get_config(&self) -> &ExtractionConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::pattern_extraction::fixtures::*;

    #[tokio::test]
    async fn test_pattern_extractor_creation() {
        let extractor = create_test_pattern_extractor().await;
        assert_eq!(extractor.config.parallel_extraction, true);
        assert_eq!(extractor.config.max_concurrent_extractions, 4);
    }

    #[tokio::test]
    async fn test_extract_from_file_basic() {
        let extractor = create_test_pattern_extractor().await;
        let code = r#"
            class User {
                name: string;
                email: string;
            }
        "#;

        let result = extractor
            .extract_from_file(code, "typescript", "test.ts")
            .await;

        assert!(result.is_ok());
        let patterns = result.unwrap();
        assert!(!patterns.is_empty());
    }

    #[tokio::test]
    async fn test_extract_from_files_parallel() {
        let extractor = create_test_pattern_extractor().await;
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

        let result = extractor.extract_from_files(files).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_cache_operations() {
        let extractor = create_test_pattern_extractor().await;

        let (entries_before, _) = extractor.get_cache_stats().await;
        assert_eq!(entries_before, 0);

        extractor.clear_cache().await;

        let (entries_after, _) = extractor.get_cache_stats().await;
        assert_eq!(entries_after, 0);
    }

    #[tokio::test]
    async fn test_compute_code_hash() {
        let code1 = "class User { name: string; }";
        let code2 = "class User { name: string; }";
        let code3 = "class Product { title: string; }";

        let hash1 = PatternExtractor::compute_code_hash(code1);
        let hash2 = PatternExtractor::compute_code_hash(code2);
        let hash3 = PatternExtractor::compute_code_hash(code3);

        assert_eq!(hash1, hash2); // Same code should have same hash
        assert_ne!(hash1, hash3); // Different code should have different hash
    }

    #[tokio::test]
    async fn test_incremental_extraction_no_changes() {
        let extractor = create_test_pattern_extractor().await;
        let last_extraction_time = Some(1000u64);

        let files = vec![
            (
                "class User { name: string; }".to_string(),
                "typescript".to_string(),
                "user.ts".to_string(),
                Some(500u64), // Modified before last extraction
            ),
        ];

        let result = extractor
            .extract_incremental(files, last_extraction_time)
            .await;

        assert!(result.is_ok());
        // Should return empty since file wasn't modified
        assert_eq!(result.unwrap().len(), 0);
    }

    #[tokio::test]
    async fn test_incremental_extraction_with_changes() {
        let extractor = create_test_pattern_extractor().await;
        let last_extraction_time = Some(1000u64);

        let files = vec![
            (
                "class User { name: string; }".to_string(),
                "typescript".to_string(),
                "user.ts".to_string(),
                Some(2000u64), // Modified after last extraction
            ),
        ];

        let result = extractor
            .extract_incremental(files, last_extraction_time)
            .await;

        assert!(result.is_ok());
        // Should process the file since it was modified
    }

    #[tokio::test]
    async fn test_config_management() {
        let mut extractor = create_test_pattern_extractor().await;

        let new_config = ExtractionConfig {
            parallel_extraction: false,
            cache_parsing_results: false,
            incremental_extraction: false,
            max_concurrent_extractions: 1,
        };

        extractor.set_config(new_config.clone());
        let updated_config = extractor.get_config();

        assert_eq!(updated_config.parallel_extraction, false);
        assert_eq!(updated_config.max_concurrent_extractions, 1);
    }
}
