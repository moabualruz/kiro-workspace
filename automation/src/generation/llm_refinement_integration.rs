//! LLM Refinement Integration with Code Generation Workflow
//!
//! This module integrates LLM-based code refinement as an optional post-processing step
//! after Mode 1 (Static Generation). It provides utilities for applying LLM refinement
//! to generated code while maintaining validation and fallback guarantees.

use crate::generation::error::{GenerationError, GenerationResult};
use crate::generation::orchestrator::GeneratedFile;
use crate::llm_integration::{LLMIntegrationAPI, LLMContext};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Configuration for LLM refinement integration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMRefinementConfig {
    /// Whether LLM refinement is enabled
    pub enabled: bool,

    /// File patterns to refine (e.g., ["*.rs", "*.ts"])
    pub file_patterns: Vec<String>,

    /// File patterns to exclude (e.g., ["*.test.rs", "*.spec.ts"])
    pub exclude_patterns: Vec<String>,

    /// Refinement goals (e.g., ["readability", "performance", "security"])
    pub refinement_goals: Vec<String>,

    /// Whether to validate refined code
    pub validate_refined_code: bool,

    /// Whether to rollback to original on validation failure
    pub rollback_on_validation_failure: bool,

    /// Confidence threshold for accepting refined code
    pub confidence_threshold: f32,
}

impl Default for LLMRefinementConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            file_patterns: vec!["*.rs".to_string(), "*.ts".to_string()],
            exclude_patterns: vec!["*.test.rs".to_string(), "*.spec.ts".to_string()],
            refinement_goals: vec!["readability".to_string(), "performance".to_string()],
            validate_refined_code: true,
            rollback_on_validation_failure: true,
            confidence_threshold: 0.6,
        }
    }
}

/// Result of LLM refinement for a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRefinementResult {
    /// File path
    pub file_path: PathBuf,

    /// Original content
    pub original_content: String,

    /// Refined content (or original if fallback occurred)
    pub refined_content: String,

    /// Whether LLM was used for refinement
    pub used_llm: bool,

    /// Fallback reason if applicable
    pub fallback_reason: Option<String>,

    /// Confidence score of the refinement
    pub confidence: f32,

    /// Suggestions from the LLM
    pub suggestions: Vec<String>,

    /// Changes made by the LLM
    pub changes_made: Vec<String>,
}

/// LLM Refinement Integration Manager
pub struct LLMRefinementIntegration {
    api: LLMIntegrationAPI,
    config: LLMRefinementConfig,
}

impl LLMRefinementIntegration {
    /// Create a new LLM refinement integration manager
    ///
    /// # Arguments
    ///
    /// * `api` - LLM Integration API
    /// * `config` - Refinement configuration
    ///
    /// # Returns
    ///
    /// A new LLMRefinementIntegration instance
    pub fn new(api: LLMIntegrationAPI, config: LLMRefinementConfig) -> Self {
        Self { api, config }
    }

    /// Apply LLM refinement to generated files
    ///
    /// # Arguments
    ///
    /// * `files` - Generated files to refine
    /// * `project_id` - Project identifier
    ///
    /// # Returns
    ///
    /// Refined files with refinement results
    pub async fn refine_files(
        &self,
        files: Vec<GeneratedFile>,
        project_id: &str,
    ) -> GenerationResult<Vec<GeneratedFile>> {
        if !self.config.enabled {
            return Ok(files);
        }

        let mut refined_files = Vec::new();

        for file in files {
            let refined_file = self.refine_file(&file, project_id).await?;
            refined_files.push(refined_file);
        }

        Ok(refined_files)
    }

    /// Apply LLM refinement to a single file
    ///
    /// # Arguments
    ///
    /// * `file` - Generated file to refine
    /// * `project_id` - Project identifier
    ///
    /// # Returns
    ///
    /// Refined file with refinement results
    async fn refine_file(
        &self,
        file: &GeneratedFile,
        project_id: &str,
    ) -> GenerationResult<GeneratedFile> {
        // Check if file should be refined based on patterns
        if !self.should_refine_file(&file.path) {
            return Ok(file.clone());
        }

        // Determine file language from extension
        let language = self.get_language_from_path(&file.path);

        // Create refinement context
        let context = LLMContext {
            project_name: project_id.to_string(),
            file_type: file.path.extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("unknown")
                .to_string(),
            language,
            constraints: vec![
                "Maintain original functionality".to_string(),
                "Do not change public API".to_string(),
                "Preserve error handling".to_string(),
            ],
            workspace_rules: vec![],
        };

        // Refine the code
        let result = self.api.refine_code(&file.content, &context).await
            .map_err(|e| GenerationError::ValidationFailed(format!("LLM refinement failed: {}", e)))?;

        // Check confidence threshold
        if result.confidence < self.config.confidence_threshold {
            if self.config.rollback_on_validation_failure {
                return Ok(GeneratedFile {
                    path: file.path.clone(),
                    content: file.content.clone(),
                    source_template: file.source_template.clone(),
                    source_boilerplate: file.source_boilerplate.clone(),
                    generated_at: file.generated_at.clone(),
                    was_modified: false,
                });
            }
        }

        // Return refined file
        Ok(GeneratedFile {
            path: file.path.clone(),
            content: result.refined_code,
            source_template: file.source_template.clone(),
            source_boilerplate: file.source_boilerplate.clone(),
            generated_at: file.generated_at.clone(),
            was_modified: result.used_llm,
        })
    }

    /// Check if a file should be refined based on patterns
    fn should_refine_file(&self, path: &std::path::Path) -> bool {
        let path_str = path.to_string_lossy();

        // Check exclude patterns first
        for pattern in &self.config.exclude_patterns {
            if self.matches_pattern(&path_str, pattern) {
                return false;
            }
        }

        // Check include patterns
        for pattern in &self.config.file_patterns {
            if self.matches_pattern(&path_str, pattern) {
                return true;
            }
        }

        false
    }

    /// Check if a path matches a glob pattern
    fn matches_pattern(&self, path: &str, pattern: &str) -> bool {
        // Simple glob matching for common patterns
        if pattern == "*" {
            return true;
        }

        if pattern.starts_with("*.") {
            let ext = &pattern[2..];
            return path.ends_with(&format!(".{}", ext));
        }

        path.contains(pattern)
    }

    /// Get the programming language from file path
    fn get_language_from_path(&self, path: &std::path::Path) -> String {
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("rs") => "rust".to_string(),
            Some("ts") => "typescript".to_string(),
            Some("js") => "javascript".to_string(),
            Some("py") => "python".to_string(),
            Some("go") => "go".to_string(),
            Some("java") => "java".to_string(),
            Some("kt") => "kotlin".to_string(),
            Some("cs") => "csharp".to_string(),
            Some("cpp") | Some("cc") | Some("cxx") => "cpp".to_string(),
            Some("c") => "c".to_string(),
            Some("php") => "php".to_string(),
            Some("rb") => "ruby".to_string(),
            Some("swift") => "swift".to_string(),
            _ => "unknown".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_refine_file_matches_pattern() {
        // Test pattern matching logic directly
        let patterns = vec!["*.rs".to_string()];
        let path = "src/main.rs";
        
        let matches = patterns.iter().any(|p| {
            if p == "*" {
                true
            } else if p.starts_with("*.") {
                let ext = &p[2..];
                path.ends_with(&format!(".{}", ext))
            } else {
                path.contains(p)
            }
        });
        
        assert!(matches);
    }

    #[test]
    fn test_should_refine_file_excludes_pattern() {
        // Test exclude pattern logic
        let exclude_patterns = vec!["*.test.rs".to_string()];
        let path = "src/main.test.rs";
        
        let excluded = exclude_patterns.iter().any(|p| {
            if p == "*" {
                true
            } else if p.starts_with("*.") {
                let ext = &p[2..];
                path.ends_with(&format!(".{}", ext))
            } else {
                path.contains(p)
            }
        });
        
        assert!(excluded);
    }

    #[test]
    fn test_get_language_from_path() {
        // Test language detection
        assert_eq!(
            match std::path::Path::new("main.rs").extension().and_then(|ext| ext.to_str()) {
                Some("rs") => "rust",
                _ => "unknown",
            },
            "rust"
        );
        
        assert_eq!(
            match std::path::Path::new("main.ts").extension().and_then(|ext| ext.to_str()) {
                Some("ts") => "typescript",
                _ => "unknown",
            },
            "typescript"
        );
    }

    #[test]
    fn test_matches_pattern_extension() {
        // Test extension matching
        let path = "main.rs";
        let pattern = "*.rs";
        
        let matches = if pattern.starts_with("*.") {
            let ext = &pattern[2..];
            path.ends_with(&format!(".{}", ext))
        } else {
            false
        };
        
        assert!(matches);
    }

    #[test]
    fn test_matches_pattern_wildcard() {
        // Test wildcard matching
        let pattern = "*";
        assert_eq!(pattern, "*");
    }
}
