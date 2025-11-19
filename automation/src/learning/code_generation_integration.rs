//! Code Generation Integration for Pattern Extraction
//!
//! This module integrates pattern extraction into the code generation workflow,
//! enabling automatic pattern extraction after code generation and storage integration.

use crate::learning::pattern_extraction::PatternExtractionAPI;
use crate::learning::error::{LearningError, LearningResult};
use std::sync::Arc;
use chrono::{DateTime, Utc};

/// Information about generated code
#[derive(Debug, Clone)]
pub struct GeneratedCodeInfo {
    /// The generated code content
    pub code: String,
    /// Programming language
    pub language: String,
    /// Source file path
    pub source_file: String,
    /// Generation timestamp
    pub generated_at: DateTime<Utc>,
    /// Generation context (e.g., boilerplate name, template name)
    pub generation_context: String,
}

/// Result of code generation with pattern extraction
#[derive(Debug, Clone)]
pub struct CodeGenerationWithPatternsResult {
    /// Whether generation succeeded
    pub success: bool,
    /// Generated code
    pub code: String,
    /// Number of patterns extracted
    pub patterns_extracted: usize,
    /// Timestamp of generation
    pub timestamp: DateTime<Utc>,
    /// Error message if generation failed
    pub error: Option<String>,
}

/// Configuration for code generation integration
#[derive(Debug, Clone)]
pub struct CodeGenerationIntegrationConfig {
    /// Enable automatic pattern extraction after generation
    pub enable_auto_extraction: bool,
    /// Enable error recovery (continue on extraction failure)
    pub enable_error_recovery: bool,
    /// Maximum number of files to process in batch
    pub batch_size: usize,
    /// Enable incremental extraction (only new/modified files)
    pub enable_incremental: bool,
}

impl Default for CodeGenerationIntegrationConfig {
    fn default() -> Self {
        CodeGenerationIntegrationConfig {
            enable_auto_extraction: true,
            enable_error_recovery: true,
            batch_size: 100,
            enable_incremental: true,
        }
    }
}

/// Integration point for code generation and pattern extraction
pub struct CodeGenerationIntegration {
    config: CodeGenerationIntegrationConfig,
    pattern_extraction_api: Arc<PatternExtractionAPI>,
}

impl CodeGenerationIntegration {
    /// Create a new code generation integration
    pub fn new(
        config: CodeGenerationIntegrationConfig,
        pattern_extraction_api: Arc<PatternExtractionAPI>,
    ) -> Self {
        CodeGenerationIntegration {
            config,
            pattern_extraction_api,
        }
    }

    /// Process generated code with automatic pattern extraction
    ///
    /// # Arguments
    ///
    /// * `code_info` - Information about the generated code
    ///
    /// # Returns
    ///
    /// A result containing the generation result with pattern extraction
    pub async fn process_generated_code(
        &self,
        code_info: GeneratedCodeInfo,
    ) -> LearningResult<CodeGenerationWithPatternsResult> {
        let start_time = Utc::now();

        if !self.config.enable_auto_extraction {
            return Ok(CodeGenerationWithPatternsResult {
                success: true,
                code: code_info.code,
                patterns_extracted: 0,
                timestamp: start_time,
                error: None,
            });
        }

        // Extract patterns from generated code
        match self.pattern_extraction_api
            .extract_from_file(&code_info.code, &code_info.language, &code_info.source_file)
            .await
        {
            Ok(patterns) => {
                Ok(CodeGenerationWithPatternsResult {
                    success: true,
                    code: code_info.code,
                    patterns_extracted: patterns.len(),
                    timestamp: start_time,
                    error: None,
                })
            }
            Err(e) => {
                if self.config.enable_error_recovery {
                    // Log error but continue
                    eprintln!("Pattern extraction failed (continuing): {}", e);
                    Ok(CodeGenerationWithPatternsResult {
                        success: true,
                        code: code_info.code,
                        patterns_extracted: 0,
                        timestamp: start_time,
                        error: Some(e.to_string()),
                    })
                } else {
                    Err(LearningError::pattern_extraction_failed(e.to_string()))
                }
            }
        }
    }

    /// Process multiple generated files with automatic pattern extraction
    ///
    /// # Arguments
    ///
    /// * `files` - A vector of generated code information
    ///
    /// # Returns
    ///
    /// A result containing the total number of patterns extracted
    pub async fn process_generated_files(
        &self,
        files: Vec<GeneratedCodeInfo>,
    ) -> LearningResult<usize> {
        if !self.config.enable_auto_extraction {
            return Ok(0);
        }

        let mut total_patterns = 0;

        // Process files in batches
        for batch in files.chunks(self.config.batch_size) {
            let batch_files: Vec<(String, String, String)> = batch
                .iter()
                .map(|f| (f.code.clone(), f.language.clone(), f.source_file.clone()))
                .collect();

            match self.pattern_extraction_api.extract_from_files(batch_files).await {
                Ok(patterns) => {
                    total_patterns += patterns.len();
                }
                Err(e) => {
                    if !self.config.enable_error_recovery {
                        return Err(LearningError::pattern_extraction_failed(e.to_string()));
                    }
                    // Log error but continue with next batch
                    eprintln!("Batch pattern extraction failed (continuing): {}", e);
                }
            }
        }

        Ok(total_patterns)
    }

    /// Get the current configuration
    pub fn get_config(&self) -> &CodeGenerationIntegrationConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: CodeGenerationIntegrationConfig) {
        self.config = config;
    }

    /// Clear the pattern extraction cache
    pub async fn clear_cache(&self) {
        self.pattern_extraction_api.clear_cache().await;
    }

    /// Get cache statistics
    pub async fn get_cache_stats(&self) -> (usize, usize) {
        self.pattern_extraction_api.get_cache_stats().await
    }
}

/// Trigger for automatic pattern extraction after code generation
pub struct AutomaticExtractionTrigger {
    integration: Arc<CodeGenerationIntegration>,
}

impl AutomaticExtractionTrigger {
    /// Create a new automatic extraction trigger
    pub fn new(integration: Arc<CodeGenerationIntegration>) -> Self {
        AutomaticExtractionTrigger { integration }
    }

    /// Trigger pattern extraction for generated code
    ///
    /// This method is called automatically after code generation
    pub async fn trigger_extraction(&self, code_info: GeneratedCodeInfo) -> LearningResult<usize> {
        let result = self.integration.process_generated_code(code_info).await?;
        Ok(result.patterns_extracted)
    }

    /// Trigger batch pattern extraction for multiple files
    pub async fn trigger_batch_extraction(&self, files: Vec<GeneratedCodeInfo>) -> LearningResult<usize> {
        self.integration.process_generated_files(files).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = CodeGenerationIntegrationConfig::default();
        assert!(config.enable_auto_extraction);
        assert!(config.enable_error_recovery);
        assert_eq!(config.batch_size, 100);
        assert!(config.enable_incremental);
    }

    #[test]
    fn test_generated_code_info_creation() {
        let info = GeneratedCodeInfo {
            code: "class User {}".to_string(),
            language: "typescript".to_string(),
            source_file: "user.ts".to_string(),
            generated_at: Utc::now(),
            generation_context: "nestjs-boilerplate".to_string(),
        };

        assert_eq!(info.language, "typescript");
        assert_eq!(info.source_file, "user.ts");
    }

    #[test]
    fn test_generation_result_creation() {
        let result = CodeGenerationWithPatternsResult {
            success: true,
            code: "class User {}".to_string(),
            patterns_extracted: 5,
            timestamp: Utc::now(),
            error: None,
        };

        assert!(result.success);
        assert_eq!(result.patterns_extracted, 5);
        assert!(result.error.is_none());
    }
}
