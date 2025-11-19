//! Data models for LLM integration
//!
//! This module defines the core data structures used for LLM refinement requests,
//! responses, and context.

use serde::{Deserialize, Serialize};

/// Context information for LLM refinement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMContext {
    /// Name of the project
    pub project_name: String,
    /// Type of file being refined (e.g., "rust", "typescript")
    pub file_type: String,
    /// Programming language of the code
    pub language: String,
    /// Constraints that must be satisfied
    pub constraints: Vec<String>,
    /// Workspace rules that apply to the code
    pub workspace_rules: Vec<String>,
}

/// Request for LLM refinement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefinementRequest {
    /// The code to refine
    pub code: String,
    /// Context for the refinement
    pub context: LLMContext,
    /// Requirements the refined code must meet
    pub requirements: Vec<String>,
    /// Areas to focus on during refinement
    pub focus_areas: Vec<String>,
    /// Whether LLM refinement is enabled
    pub enabled: bool,
}

/// Response from LLM refinement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefinementResponse {
    /// The refined code
    pub refined_code: String,
    /// Whether the LLM was used for refinement
    pub used_llm: bool,
    /// Reason for fallback if it occurred
    pub fallback_reason: Option<String>,
    /// Suggestions from the LLM
    pub suggestions: Vec<String>,
    /// Changes made by the LLM
    pub changes_made: Vec<String>,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
    /// Execution time in milliseconds
    pub execution_time_ms: u64,
}

impl LLMContext {
    /// Create a new LLM context
    pub fn new(
        project_name: String,
        file_type: String,
        language: String,
    ) -> Self {
        Self {
            project_name,
            file_type,
            language,
            constraints: Vec::new(),
            workspace_rules: Vec::new(),
        }
    }

    /// Add a constraint to the context
    pub fn with_constraint(mut self, constraint: String) -> Self {
        self.constraints.push(constraint);
        self
    }

    /// Add multiple constraints to the context
    pub fn with_constraints(mut self, constraints: Vec<String>) -> Self {
        self.constraints.extend(constraints);
        self
    }

    /// Add a workspace rule to the context
    pub fn with_rule(mut self, rule: String) -> Self {
        self.workspace_rules.push(rule);
        self
    }

    /// Add multiple workspace rules to the context
    pub fn with_rules(mut self, rules: Vec<String>) -> Self {
        self.workspace_rules.extend(rules);
        self
    }
}

impl RefinementRequest {
    /// Create a new refinement request
    pub fn new(
        code: String,
        context: LLMContext,
        enabled: bool,
    ) -> Self {
        Self {
            code,
            context,
            requirements: Vec::new(),
            focus_areas: Vec::new(),
            enabled,
        }
    }

    /// Add a requirement to the request
    pub fn with_requirement(mut self, requirement: String) -> Self {
        self.requirements.push(requirement);
        self
    }

    /// Add multiple requirements to the request
    pub fn with_requirements(mut self, requirements: Vec<String>) -> Self {
        self.requirements.extend(requirements);
        self
    }

    /// Add a focus area to the request
    pub fn with_focus_area(mut self, area: String) -> Self {
        self.focus_areas.push(area);
        self
    }

    /// Add multiple focus areas to the request
    pub fn with_focus_areas(mut self, areas: Vec<String>) -> Self {
        self.focus_areas.extend(areas);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_context_creation() {
        let context = LLMContext::new(
            "my-project".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        assert_eq!(context.project_name, "my-project");
        assert_eq!(context.file_type, "rust");
        assert_eq!(context.language, "Rust");
        assert!(context.constraints.is_empty());
        assert!(context.workspace_rules.is_empty());
    }

    #[test]
    fn test_llm_context_with_constraints() {
        let context = LLMContext::new(
            "my-project".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        )
        .with_constraint("no_unsafe".to_string())
        .with_constraint("no_unwrap".to_string());

        assert_eq!(context.constraints.len(), 2);
        assert!(context.constraints.contains(&"no_unsafe".to_string()));
        assert!(context.constraints.contains(&"no_unwrap".to_string()));
    }

    #[test]
    fn test_refinement_request_creation() {
        let context = LLMContext::new(
            "my-project".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let request = RefinementRequest::new(
            "fn main() {}".to_string(),
            context,
            true,
        );
        assert_eq!(request.code, "fn main() {}");
        assert!(request.enabled);
        assert!(request.requirements.is_empty());
    }

    #[test]
    fn test_refinement_request_with_requirements() {
        let context = LLMContext::new(
            "my-project".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let request = RefinementRequest::new(
            "fn main() {}".to_string(),
            context,
            true,
        )
        .with_requirement("must_compile".to_string())
        .with_requirement("must_be_idiomatic".to_string());

        assert_eq!(request.requirements.len(), 2);
        assert!(request.requirements.contains(&"must_compile".to_string()));
    }
}
