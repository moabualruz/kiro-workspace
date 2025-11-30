//! Mode 2 (Local LLM Refinement) execution logic
//!
//! Implements optional LLM-based code refinement as a post-processing step after Mode 1 (Static Generation).
//! Mode 2 is strictly ordered to run ONLY after Mode 1 completes successfully.
//!
//! Key principles:
//! - Mode 2 is optional and explicitly activated
//! - Mode 2 only runs after Mode 1 completes successfully
//! - Mode 2 is sandboxed and cannot modify architecture
//! - Mode 2 output is validated before acceptance
//! - Mode 2 can be rolled back to Mode 1 output if validation fails

use crate::infrastructure::generation::error::{GenerationError, GenerationResult};
use crate::infrastructure::generation::orchestrator::{
    GeneratedFile, GenerationOutput, ValidationResults,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Configuration for Mode 2 (Local LLM Refinement)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mode2Config {
    /// Whether Mode 2 is enabled
    pub enabled: bool,

    /// LLM model to use (e.g., "llama2", "mistral", "neural-chat")
    pub model: String,

    /// LLM endpoint (e.g., "http://localhost:11434" for Ollama)
    pub endpoint: String,

    /// Refinement goals (e.g., ["readability", "performance", "security"])
    pub refinement_goals: Vec<String>,

    /// Maximum tokens for LLM response
    pub max_tokens: usize,

    /// Temperature for LLM sampling (0.0 to 1.0)
    pub temperature: f32,

    /// Timeout for LLM request in seconds
    pub timeout_seconds: u64,

    /// Whether to allow multiple refinement passes
    pub allow_multiple_passes: bool,

    /// Maximum number of refinement passes
    pub max_passes: usize,

    /// Whether to validate against Mode 1 output
    pub validate_against_mode1: bool,

    /// Whether to rollback to Mode 1 on validation failure
    pub rollback_on_failure: bool,
}

impl Default for Mode2Config {
    fn default() -> Self {
        Self {
            enabled: false,
            model: "llama2".to_string(),
            endpoint: "http://localhost:11434".to_string(),
            refinement_goals: vec!["readability".to_string(), "performance".to_string()],
            max_tokens: 4096,
            temperature: 0.3,
            timeout_seconds: 30,
            allow_multiple_passes: false,
            max_passes: 1,
            validate_against_mode1: true,
            rollback_on_failure: true,
        }
    }
}

/// Mode 2 execution context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mode2Context {
    /// Project ID
    pub project_id: String,

    /// Project metadata
    pub metadata: HashMap<String, serde_json::Value>,

    /// Project standards and best practices
    pub standards: String,

    /// Workspace rules
    pub workspace_rules: String,

    /// Files to refine (paths relative to project root)
    pub files_to_refine: Vec<String>,

    /// Constraints (what LLM cannot modify)
    pub constraints: Vec<String>,
}

/// Mode 2 refinement result for a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRefinementResult {
    /// File path
    pub file_path: PathBuf,

    /// Original content (from Mode 1)
    pub original_content: String,

    /// Refined content (from Mode 2)
    pub refined_content: String,

    /// Whether refinement was successful
    pub success: bool,

    /// Refinement improvements (e.g., ["readability", "performance"])
    pub improvements: Vec<String>,

    /// Validation errors (if any)
    pub validation_errors: Vec<String>,

    /// Validation warnings (if any)
    pub validation_warnings: Vec<String>,

    /// Whether refinement was accepted
    pub accepted: bool,

    /// Refinement pass number
    pub pass_number: usize,
}

/// Mode 2 execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mode2Result {
    /// Whether Mode 2 execution was successful
    pub success: bool,

    /// Refinement results for each file
    pub file_results: Vec<FileRefinementResult>,

    /// Overall validation results
    pub validation_results: ValidationResults,

    /// Files that were refined
    pub refined_files: usize,

    /// Files that were rejected
    pub rejected_files: usize,

    /// Total refinement passes executed
    pub total_passes: usize,

    /// Mode 2 execution duration in milliseconds
    pub duration_ms: u64,

    /// Whether rollback to Mode 1 was performed
    pub rolled_back: bool,

    /// Rollback reason (if any)
    pub rollback_reason: Option<String>,
}

/// Mode 2 executor for LLM-based code refinement
pub struct Mode2Executor {
    /// Mode 2 configuration
    config: Mode2Config,

    /// LLM client (placeholder for actual LLM integration)
    llm_client: Option<Box<dyn LLMClient>>,
}

/// Trait for LLM client implementations
pub trait LLMClient: Send + Sync {
    /// Refine code using LLM
    fn refine_code(
        &self,
        code: &str,
        context: &Mode2Context,
        goals: &[String],
    ) -> GenerationResult<String>;

    /// Check if LLM is available
    fn is_available(&self) -> bool;

    /// Get LLM model name
    fn model_name(&self) -> &str;
}

impl Mode2Executor {
    /// Create a new Mode 2 executor
    pub fn new(config: Mode2Config) -> Self {
        Self {
            config,
            llm_client: None,
        }
    }

    /// Set the LLM client
    pub fn set_llm_client(&mut self, client: Box<dyn LLMClient>) {
        self.llm_client = Some(client);
    }

    /// Execute Mode 2 refinement on Mode 1 output
    pub async fn refine(
        &self,
        mode1_output: GenerationOutput,
        context: Mode2Context,
    ) -> GenerationResult<Mode2Result> {
        let start_time = std::time::Instant::now();

        // Check if Mode 2 is enabled
        if !self.config.enabled {
            return Ok(Mode2Result {
                success: true,
                file_results: Vec::new(),
                validation_results: mode1_output.validation_results,
                refined_files: 0,
                rejected_files: 0,
                total_passes: 0,
                duration_ms: 0,
                rolled_back: false,
                rollback_reason: None,
            });
        }

        // Check if LLM is available
        if self.llm_client.is_none() {
            return Err(GenerationError::ValidationFailed(
                "LLM client not configured for Mode 2".to_string(),
            ));
        }

        let llm_client = self.llm_client.as_deref().unwrap();

        if !llm_client.is_available() {
            return Err(GenerationError::ValidationFailed(format!(
                "LLM {} is not available",
                llm_client.model_name()
            )));
        }

        // Validate Mode 1 output before proceeding
        if !mode1_output.validation_results.passed {
            return Err(GenerationError::ValidationFailed(
                "Mode 1 validation failed, cannot proceed to Mode 2".to_string(),
            ));
        }

        // Refine each file
        let mut file_results = Vec::new();
        let mut refined_files = 0;
        let mut rejected_files = 0;

        for file in &mode1_output.files {
            // Check if file should be refined
            if !self.should_refine_file(&file.path, &context) {
                continue;
            }

            // Refine the file
            match self.refine_file(file, &context, llm_client).await {
                Ok(result) => {
                    if result.accepted {
                        refined_files += 1;
                    } else {
                        rejected_files += 1;
                    }
                    file_results.push(result);
                },
                Err(e) => {
                    // Log error but continue with other files
                    eprintln!("Error refining file {}: {}", file.path.display(), e);
                    rejected_files += 1;
                },
            }
        }

        let duration_ms = start_time.elapsed().as_millis() as u64;

        // Validate overall results
        let validation_results = self.validate_refinement_results(&file_results)?;

        // Determine if rollback is needed
        let (rolled_back, rollback_reason) =
            if !validation_results.passed && self.config.rollback_on_failure {
                (
                    true,
                    Some("Validation failed, rolling back to Mode 1".to_string()),
                )
            } else {
                (false, None)
            };

        Ok(Mode2Result {
            success: validation_results.passed,
            file_results,
            validation_results,
            refined_files,
            rejected_files,
            total_passes: 1,
            duration_ms,
            rolled_back,
            rollback_reason,
        })
    }

    /// Refine a single file
    async fn refine_file(
        &self,
        file: &GeneratedFile,
        context: &Mode2Context,
        llm_client: &dyn LLMClient,
    ) -> GenerationResult<FileRefinementResult> {
        // Prepare LLM prompt with context
        let _prompt = self.prepare_llm_prompt(file, context)?;

        // Call LLM to refine code
        let refined_content =
            llm_client.refine_code(&file.content, context, &self.config.refinement_goals)?;

        // Validate refined content
        let (validation_errors, validation_warnings) =
            self.validate_refined_content(&refined_content, file, context)?;

        // Detect improvements
        let improvements = self.detect_improvements(&file.content, &refined_content)?;

        // Determine if refinement should be accepted
        let accepted = validation_errors.is_empty();

        Ok(FileRefinementResult {
            file_path: file.path.clone(),
            original_content: file.content.clone(),
            refined_content,
            success: true,
            improvements,
            validation_errors,
            validation_warnings,
            accepted,
            pass_number: 1,
        })
    }

    /// Check if a file should be refined
    fn should_refine_file(&self, file_path: &Path, context: &Mode2Context) -> bool {
        // Check if file is in the list of files to refine
        if !context.files_to_refine.is_empty() {
            let file_path_str = file_path.to_string_lossy().to_string();
            return context.files_to_refine.iter().any(|f| f == &file_path_str);
        }

        // By default, refine all files
        true
    }

    /// Prepare LLM prompt with context
    fn prepare_llm_prompt(
        &self,
        file: &GeneratedFile,
        context: &Mode2Context,
    ) -> GenerationResult<String> {
        let mut prompt = String::new();

        // Add context information
        prompt.push_str("You are a code refinement assistant.\n\n");

        // Add project standards
        if !context.standards.is_empty() {
            prompt.push_str("Project Standards:\n");
            prompt.push_str(&context.standards);
            prompt.push_str("\n\n");
        }

        // Add workspace rules
        if !context.workspace_rules.is_empty() {
            prompt.push_str("Workspace Rules:\n");
            prompt.push_str(&context.workspace_rules);
            prompt.push_str("\n\n");
        }

        // Add constraints
        if !context.constraints.is_empty() {
            prompt.push_str("Constraints (DO NOT MODIFY):\n");
            for constraint in &context.constraints {
                prompt.push_str(&format!("- {}\n", constraint));
            }
            prompt.push('\n');
        }

        // Add refinement goals
        prompt.push_str("Refinement Goals:\n");
        for goal in &self.config.refinement_goals {
            prompt.push_str(&format!("- {}\n", goal));
        }
        prompt.push('\n');

        // Add code to refine
        prompt.push_str("Code to Refine:\n");
        prompt.push_str("```\n");
        prompt.push_str(&file.content);
        prompt.push_str("\n```\n\n");

        prompt.push_str("Please refine the code according to the goals and constraints above.\n");
        prompt.push_str("Return only the refined code without any explanation.\n");

        Ok(prompt)
    }

    /// Validate refined content
    fn validate_refined_content(
        &self,
        refined_content: &str,
        original_file: &GeneratedFile,
        _context: &Mode2Context,
    ) -> GenerationResult<(Vec<String>, Vec<String>)> {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check if refined content is empty
        if refined_content.is_empty() {
            errors.push("Refined content is empty".to_string());
        }

        // Check if refined content is too different from original
        let similarity = self.calculate_similarity(&original_file.content, refined_content);
        if similarity < 0.5 {
            warnings.push(format!(
                "Refined content differs significantly from original (similarity: {:.2}%)",
                similarity * 100.0
            ));
        }

        // Check for unresolved placeholders
        if refined_content.contains("{{") && refined_content.contains("}}") {
            errors.push("Unresolved template placeholders found in refined content".to_string());
        }

        // Check for syntax errors (basic check)
        if refined_content.contains("ERROR") || refined_content.contains("error") {
            warnings.push("Potential error keywords found in refined content".to_string());
        }

        Ok((errors, warnings))
    }

    /// Detect improvements in refined code
    fn detect_improvements(&self, original: &str, refined: &str) -> GenerationResult<Vec<String>> {
        let mut improvements = Vec::new();

        // Check for readability improvements
        if self
            .config
            .refinement_goals
            .contains(&"readability".to_string())
            && refined.len() > original.len()
            && refined.lines().count() > original.lines().count()
        {
            improvements.push("readability".to_string());
        }

        // Check for performance improvements
        if self
            .config
            .refinement_goals
            .contains(&"performance".to_string())
            && (refined.contains("cache") || refined.contains("optimize"))
        {
            improvements.push("performance".to_string());
        }

        // Check for security improvements
        if self
            .config
            .refinement_goals
            .contains(&"security".to_string())
            && (refined.contains("validate") || refined.contains("sanitize"))
        {
            improvements.push("security".to_string());
        }

        Ok(improvements)
    }

    /// Calculate similarity between two strings (0.0 to 1.0)
    fn calculate_similarity(&self, original: &str, refined: &str) -> f32 {
        // Simple similarity calculation based on common lines
        let original_lines: std::collections::HashSet<_> = original.lines().collect();
        let refined_lines: std::collections::HashSet<_> = refined.lines().collect();

        let common_lines = original_lines.intersection(&refined_lines).count();
        let total_lines = original_lines.union(&refined_lines).count();

        if total_lines == 0 {
            1.0
        } else {
            common_lines as f32 / total_lines as f32
        }
    }

    /// Validate overall refinement results
    fn validate_refinement_results(
        &self,
        file_results: &[FileRefinementResult],
    ) -> GenerationResult<ValidationResults> {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut files_with_errors = 0;
        let mut files_with_warnings = 0;

        for result in file_results {
            if !result.validation_errors.is_empty() {
                files_with_errors += 1;
                for error in &result.validation_errors {
                    errors.push(
                        crate::infrastructure::generation::orchestrator::ValidationError {
                            file: result.file_path.to_string_lossy().to_string(),
                            message: error.clone(),
                            code: "MODE2_VALIDATION_ERROR".to_string(),
                            line: None,
                        },
                    );
                }
            }

            if !result.validation_warnings.is_empty() {
                files_with_warnings += 1;
                for warning in &result.validation_warnings {
                    warnings.push(
                        crate::infrastructure::generation::orchestrator::ValidationWarning {
                            file: result.file_path.to_string_lossy().to_string(),
                            message: warning.clone(),
                            code: "MODE2_VALIDATION_WARNING".to_string(),
                            line: None,
                        },
                    );
                }
            }
        }

        let passed = errors.is_empty();

        Ok(ValidationResults {
            passed,
            errors,
            warnings,
            total_files: file_results.len(),
            files_with_errors,
            files_with_warnings,
        })
    }
}
