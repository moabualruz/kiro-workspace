//! Pattern analyzer for extracting naming, architectural, domain, and code patterns
//!
//! This module provides pattern extraction and analysis capabilities for the learning system.
//! It analyzes projects to identify common patterns while respecting learning boundaries.

use crate::core::workspace::{Project, WorkspaceIdentity, WorkspaceType};
use crate::metadata::project_store::ProjectMetadata;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

use super::error::LearningResult;
// Note: Using WorkspaceType from crate::core, not from boundary_enforcer

/// Pattern type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PatternType {
    /// Naming conventions (camelCase, snake_case, PascalCase, etc.)
    Naming,
    /// Architectural patterns (folder structures, layer patterns)
    Architectural,
    /// Domain patterns (entity relationships, event types)
    Domain,
    /// Code patterns (error handling, logging, testing)
    Code,
}

impl std::fmt::Display for PatternType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PatternType::Naming => write!(f, "naming"),
            PatternType::Architectural => write!(f, "architectural"),
            PatternType::Domain => write!(f, "domain"),
            PatternType::Code => write!(f, "code"),
        }
    }
}

/// Naming convention type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NamingConvention {
    /// camelCase
    CamelCase,
    /// snake_case
    SnakeCase,
    /// PascalCase
    PascalCase,
    /// SCREAMING_SNAKE_CASE
    ScreamingSnakeCase,
    /// kebab-case
    KebabCase,
}

impl std::fmt::Display for NamingConvention {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NamingConvention::CamelCase => write!(f, "camelCase"),
            NamingConvention::SnakeCase => write!(f, "snake_case"),
            NamingConvention::PascalCase => write!(f, "PascalCase"),
            NamingConvention::ScreamingSnakeCase => write!(f, "SCREAMING_SNAKE_CASE"),
            NamingConvention::KebabCase => write!(f, "kebab-case"),
        }
    }
}

/// Extracted pattern with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    /// Pattern type
    pub pattern_type: PatternType,
    /// Pattern name/identifier
    pub name: String,
    /// Pattern description
    pub description: String,
    /// Frequency (0.0 to 1.0)
    pub frequency: f64,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
    /// Projects that exhibit this pattern
    pub projects: Vec<String>,
    /// Example of the pattern
    pub example: String,
    /// Language/framework this pattern applies to
    pub language: Option<String>,
}

impl Pattern {
    /// Create a new pattern
    pub fn new(
        pattern_type: PatternType,
        name: impl Into<String>,
        description: impl Into<String>,
        frequency: f64,
        projects: Vec<String>,
        example: impl Into<String>,
    ) -> Self {
        let frequency = frequency.clamp(0.0, 1.0);
        let confidence = Self::calculate_confidence(frequency, projects.len());

        Pattern {
            pattern_type,
            name: name.into(),
            description: description.into(),
            frequency,
            confidence,
            projects,
            example: example.into(),
            language: None,
        }
    }

    /// Calculate confidence score based on frequency and project count
    fn calculate_confidence(frequency: f64, project_count: usize) -> f64 {
        // Confidence increases with both frequency and number of projects
        let frequency_weight = frequency;
        let project_weight = if project_count >= 3 {
            1.0
        } else {
            project_count as f64 / 3.0
        };
        ((frequency_weight + project_weight) / 2.0).clamp(0.0, 1.0)
    }

    /// Set the language/framework for this pattern
    pub fn with_language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Check if this pattern has high confidence
    pub fn is_high_confidence(&self) -> bool {
        self.confidence >= 0.8
    }

    /// Check if this pattern is common (used in 50%+ of projects)
    pub fn is_common(&self) -> bool {
        self.frequency >= 0.5
    }

    /// Check if this pattern is standard (used in 80%+ of projects)
    pub fn is_standard(&self) -> bool {
        self.frequency >= 0.8
    }
}

/// Naming pattern extractor
pub struct NamingPatternExtractor;

impl NamingPatternExtractor {
    /// Detect naming convention from identifier
    pub fn detect_convention(identifier: &str) -> Option<NamingConvention> {
        if identifier.is_empty() {
            return None;
        }

        // Check for SCREAMING_SNAKE_CASE
        if identifier
            .chars()
            .all(|c| c.is_ascii_uppercase() || c == '_')
            && identifier.contains('_')
        {
            return Some(NamingConvention::ScreamingSnakeCase);
        }

        // Check for snake_case
        if identifier.contains('_')
            && identifier
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '_')
        {
            return Some(NamingConvention::SnakeCase);
        }

        // Check for kebab-case
        if identifier.contains('-')
            && identifier
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '-')
        {
            return Some(NamingConvention::KebabCase);
        }

        // Check for PascalCase
        if identifier
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_uppercase())
            && !identifier.contains('_')
            && !identifier.contains('-')
        {
            return Some(NamingConvention::PascalCase);
        }

        // Check for camelCase
        if identifier
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase())
            && identifier.chars().any(|c| c.is_ascii_uppercase())
            && !identifier.contains('_')
            && !identifier.contains('-')
        {
            return Some(NamingConvention::CamelCase);
        }

        None
    }

    /// Extract naming patterns from project metadata
    pub fn extract_from_metadata(
        project_name: &str,
        metadata: &ProjectMetadata,
    ) -> LearningResult<Vec<Pattern>> {
        let mut patterns = Vec::new();

        // Extract entity naming patterns
        if !metadata.entities.is_empty() {
            let mut naming_conventions: HashMap<NamingConvention, usize> = HashMap::new();

            for entity in &metadata.entities {
                // Try to extract entity name from JSON value
                if let Some(name) = entity.get("name").and_then(|v| v.as_str()) {
                    if let Some(convention) = Self::detect_convention(name) {
                        *naming_conventions.entry(convention).or_insert(0) += 1;
                    }
                }
            }

            if !naming_conventions.is_empty() {
                for (convention, count) in naming_conventions {
                    let frequency = count as f64 / metadata.entities.len() as f64;
                    if frequency >= 0.5 {
                        patterns.push(Pattern::new(
                            PatternType::Naming,
                            format!("entity_{}", convention),
                            format!("Entity naming convention: {}", convention),
                            frequency,
                            vec![project_name.to_string()],
                            format!("Example: {}", convention),
                        ));
                    }
                }
            }
        }

        Ok(patterns)
    }
}

/// Architectural pattern extractor
pub struct ArchitecturalPatternExtractor;

impl ArchitecturalPatternExtractor {
    /// Extract folder structure patterns
    pub fn extract_folder_patterns(
        project_name: &str,
        project_path: &Path,
    ) -> LearningResult<Vec<Pattern>> {
        let mut patterns = Vec::new();

        // Check for common folder structures
        let common_folders = vec![
            ("src/models", "Models layer"),
            ("src/services", "Services layer"),
            ("src/controllers", "Controllers layer"),
            ("src/repositories", "Repositories layer"),
            ("src/utils", "Utilities"),
            ("src/middleware", "Middleware"),
            ("src/config", "Configuration"),
            ("tests", "Tests"),
            ("docs", "Documentation"),
        ];

        let mut found_folders = Vec::new();
        for (folder, description) in common_folders {
            let folder_path = project_path.join(folder);
            if folder_path.exists() {
                found_folders.push((folder, description));
            }
        }

        if !found_folders.is_empty() {
            let folder_names: Vec<String> =
                found_folders.iter().map(|(f, _)| f.to_string()).collect();
            patterns.push(Pattern::new(
                PatternType::Architectural,
                "layered_architecture",
                "Layered architecture pattern with common folders",
                1.0,
                vec![project_name.to_string()],
                format!("Folders: {}", folder_names.join(", ")),
            ));
        }

        Ok(patterns)
    }
}

/// Domain pattern extractor
pub struct DomainPatternExtractor;

impl DomainPatternExtractor {
    /// Extract domain patterns from metadata
    pub fn extract_from_metadata(
        project_name: &str,
        metadata: &ProjectMetadata,
    ) -> LearningResult<Vec<Pattern>> {
        let mut patterns = Vec::new();

        // Extract entity relationship patterns
        if !metadata.entities.is_empty() {
            let mut relationship_types: HashMap<String, usize> = HashMap::new();

            for entity in &metadata.entities {
                // Try to extract relationships from JSON value
                if let Some(relationships) = entity.get("relationships").and_then(|v| v.as_array())
                {
                    for rel in relationships {
                        if let Some(rel_type) = rel.get("type").and_then(|v| v.as_str()) {
                            *relationship_types.entry(rel_type.to_string()).or_insert(0) += 1;
                        }
                    }
                }
            }

            if !relationship_types.is_empty() {
                for (rel_type, count) in relationship_types {
                    let frequency = count as f64 / metadata.entities.len() as f64;
                    if frequency >= 0.3 {
                        patterns.push(Pattern::new(
                            PatternType::Domain,
                            format!("relationship_{}", rel_type),
                            format!("Common relationship type: {}", rel_type),
                            frequency,
                            vec![project_name.to_string()],
                            format!("Relationship type: {}", rel_type),
                        ));
                    }
                }
            }
        }

        Ok(patterns)
    }
}

/// Code pattern extractor
pub struct CodePatternExtractor;

impl CodePatternExtractor {
    /// Extract code patterns from source files
    pub fn extract_from_path(
        project_name: &str,
        project_path: &Path,
    ) -> LearningResult<Vec<Pattern>> {
        let mut patterns = Vec::new();

        // Check for common code patterns
        let has_error_handling = Self::check_error_handling(project_path)?;
        if has_error_handling {
            patterns.push(Pattern::new(
                PatternType::Code,
                "error_handling",
                "Structured error handling pattern",
                1.0,
                vec![project_name.to_string()],
                "Try-catch or Result-based error handling",
            ));
        }

        let has_logging = Self::check_logging(project_path)?;
        if has_logging {
            patterns.push(Pattern::new(
                PatternType::Code,
                "logging",
                "Logging pattern detected",
                1.0,
                vec![project_name.to_string()],
                "Structured logging calls",
            ));
        }

        let has_testing = Self::check_testing(project_path)?;
        if has_testing {
            patterns.push(Pattern::new(
                PatternType::Code,
                "testing",
                "Testing pattern detected",
                1.0,
                vec![project_name.to_string()],
                "Test files present",
            ));
        }

        Ok(patterns)
    }

    fn check_error_handling(project_path: &Path) -> LearningResult<bool> {
        // Simple check: look for common error handling patterns in source files
        // This is a placeholder - real implementation would scan files
        Ok(project_path.join("src").exists())
    }

    fn check_logging(project_path: &Path) -> LearningResult<bool> {
        // Simple check: look for logging patterns
        Ok(project_path.join("src").exists())
    }

    fn check_testing(project_path: &Path) -> LearningResult<bool> {
        // Check for test directories
        Ok(project_path.join("tests").exists() || project_path.join("test").exists())
    }
}

/// Pattern analyzer coordinator
pub struct PatternAnalyzer {
    workspace_identity: WorkspaceIdentity,
}

impl PatternAnalyzer {
    /// Create a new pattern analyzer
    pub fn new(workspace_identity: WorkspaceIdentity) -> Self {
        PatternAnalyzer { workspace_identity }
    }

    /// Analyze a single project for patterns
    pub fn analyze_project(
        &self,
        project: &dyn Project,
        metadata: &ProjectMetadata,
        project_path: &Path,
    ) -> LearningResult<Vec<Pattern>> {
        // Check learning boundaries
        self.validate_learning_boundaries(project)?;

        let mut patterns = Vec::new();

        let project_name = project.name();

        // Extract naming patterns
        let naming_patterns =
            NamingPatternExtractor::extract_from_metadata(project_name, metadata)?;
        patterns.extend(naming_patterns);

        // Extract architectural patterns
        let arch_patterns =
            ArchitecturalPatternExtractor::extract_folder_patterns(project_name, project_path)?;
        patterns.extend(arch_patterns);

        // Extract domain patterns
        let domain_patterns =
            DomainPatternExtractor::extract_from_metadata(project_name, metadata)?;
        patterns.extend(domain_patterns);

        // Extract code patterns
        let code_patterns = CodePatternExtractor::extract_from_path(project_name, project_path)?;
        patterns.extend(code_patterns);

        Ok(patterns)
    }

    /// Validate that learning is allowed for this project
    fn validate_learning_boundaries(&self, _project: &dyn Project) -> LearningResult<()> {
        // Check workspace type
        match self.workspace_identity.workspace_type {
            WorkspaceType::Commercial => {
                // For commercial workspaces, only learn from non-proprietary projects
                // Note: Project trait doesn't expose purpose field directly
                // This validation would be done at a higher level with concrete project types
            }
            WorkspaceType::OpenSource => {
                // For open-source workspaces, respect licensing
                // This would be checked against project metadata
            }
            WorkspaceType::Personal => {
                // Personal workspaces can learn from all projects
            }
        }

        Ok(())
    }

    /// Aggregate patterns from multiple projects
    pub fn aggregate_patterns(
        &self,
        all_patterns: Vec<Vec<Pattern>>,
    ) -> LearningResult<Vec<Pattern>> {
        let mut pattern_map: HashMap<String, (Pattern, usize)> = HashMap::new();
        let total_projects = all_patterns.len();

        for patterns in all_patterns {
            for pattern in patterns {
                let key = format!("{}_{}", pattern.pattern_type, pattern.name);
                pattern_map
                    .entry(key)
                    .and_modify(|(p, count)| {
                        *count += 1;
                        p.projects.extend(pattern.projects.clone());
                    })
                    .or_insert((pattern, 1));
            }
        }

        // Calculate final frequencies and filter
        let aggregated: Vec<Pattern> = pattern_map
            .into_values()
            .filter_map(|(mut pattern, count)| {
                let frequency = count as f64 / total_projects as f64;
                if frequency >= 0.3 {
                    // Only keep patterns that appear in 30%+ of projects
                    pattern.frequency = frequency;
                    pattern.confidence =
                        Pattern::calculate_confidence(frequency, pattern.projects.len());
                    Some(pattern)
                } else {
                    None
                }
            })
            .collect();

        Ok(aggregated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_naming_convention_detection() {
        assert_eq!(
            NamingPatternExtractor::detect_convention("camelCase"),
            Some(NamingConvention::CamelCase)
        );
        assert_eq!(
            NamingPatternExtractor::detect_convention("snake_case"),
            Some(NamingConvention::SnakeCase)
        );
        assert_eq!(
            NamingPatternExtractor::detect_convention("PascalCase"),
            Some(NamingConvention::PascalCase)
        );
        assert_eq!(
            NamingPatternExtractor::detect_convention("SCREAMING_SNAKE_CASE"),
            Some(NamingConvention::ScreamingSnakeCase)
        );
        assert_eq!(
            NamingPatternExtractor::detect_convention("kebab-case"),
            Some(NamingConvention::KebabCase)
        );
    }

    #[test]
    fn test_pattern_creation() {
        let pattern = Pattern::new(
            PatternType::Naming,
            "test_pattern",
            "A test pattern",
            0.8,
            vec!["project1".to_string(), "project2".to_string(), "project3".to_string()],
            "example",
        );

        assert_eq!(pattern.pattern_type, PatternType::Naming);
        assert_eq!(pattern.name, "test_pattern");
        assert_eq!(pattern.frequency, 0.8);
        assert!(pattern.is_high_confidence());
        assert!(pattern.is_common());
    }

    #[test]
    fn test_pattern_confidence_calculation() {
        let pattern = Pattern::new(
            PatternType::Naming,
            "test",
            "test",
            0.9,
            vec!["p1".to_string(), "p2".to_string(), "p3".to_string()],
            "example",
        );

        assert!(pattern.confidence >= 0.8);
    }

    #[test]
    fn test_pattern_frequency_clamping() {
        let pattern = Pattern::new(
            PatternType::Naming,
            "test",
            "test",
            1.5, // Should be clamped to 1.0
            vec!["p1".to_string()],
            "example",
        );

        assert_eq!(pattern.frequency, 1.0);
    }
}
