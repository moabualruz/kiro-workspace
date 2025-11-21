//! Architectural pattern enforcement for enterprise boilerplates
//!
//! This module provides layer definitions, dependency validation between layers,
//! pattern application to project structure, and pattern documentation generation.

use crate::boilerplate_management::{BoilerplateError, BoilerplateResult, GeneratedProject};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Layer definition for architectural patterns
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDefinition {
    /// Layer name (e.g., "presentation", "business", "persistence")
    pub name: String,
    /// Directory path for this layer
    pub path: String,
    /// Responsibilities of this layer
    pub responsibilities: Vec<String>,
    /// Layers this layer can depend on
    pub allowed_dependencies: Vec<String>,
    /// Whether this layer is required
    pub required: bool,
}

/// Dependency constraint between layers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyConstraint {
    /// Source layer
    pub from_layer: String,
    /// Target layer
    pub to_layer: String,
    /// Whether this dependency is allowed
    pub allowed: bool,
    /// Reason for the constraint
    pub reason: String,
}

/// Architectural pattern with layer definitions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitecturalPatternDefinition {
    /// Pattern identifier
    pub id: String,
    /// Pattern name
    pub name: String,
    /// Pattern description
    pub description: String,
    /// Layer definitions
    pub layers: Vec<LayerDefinition>,
    /// Dependency constraints
    pub constraints: Vec<DependencyConstraint>,
    /// Best practices
    pub best_practices: Vec<String>,
    /// Anti-patterns to avoid
    pub anti_patterns: Vec<String>,
}

/// Detected dependency violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyViolation {
    /// Violation identifier
    pub id: String,
    /// Source layer
    pub from_layer: String,
    /// Target layer
    pub to_layer: String,
    /// File where violation was detected
    pub file_path: String,
    /// Description of the violation
    pub description: String,
    /// Remediation guidance
    pub remediation: String,
}

/// Architectural pattern enforcer
pub struct ArchitecturalPatternEnforcer {
    patterns: HashMap<String, ArchitecturalPatternDefinition>,
}

impl ArchitecturalPatternEnforcer {
    /// Create a new architectural pattern enforcer
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
        }
    }

    /// Register an architectural pattern
    pub fn register_pattern(&mut self, pattern: ArchitecturalPatternDefinition) {
        self.patterns.insert(pattern.id.clone(), pattern);
    }

    /// Apply a pattern to a project structure
    pub fn apply_pattern(
        &self,
        project: &mut GeneratedProject,
        pattern_id: &str,
    ) -> BoilerplateResult<()> {
        let pattern = self
            .patterns
            .get(pattern_id)
            .ok_or_else(|| BoilerplateError::PatternNotFound(pattern_id.to_string()))?;

        // Create required directories for each layer
        for layer in &pattern.layers {
            if layer.required {
                if !project.structure.directories.contains(&layer.path) {
                    project.structure.directories.push(layer.path.clone());
                }
            }
        }

        // Store applied pattern
        if !project.applied_standards.contains(&pattern_id.to_string()) {
            project.applied_standards.push(pattern_id.to_string());
        }

        Ok(())
    }

    /// Validate dependencies between layers
    pub fn validate_dependencies(
        &self,
        project: &GeneratedProject,
        pattern_id: &str,
    ) -> BoilerplateResult<Vec<DependencyViolation>> {
        let pattern = self
            .patterns
            .get(pattern_id)
            .ok_or_else(|| BoilerplateError::PatternNotFound(pattern_id.to_string()))?;

        let mut violations = Vec::new();

        // Analyze source files for dependencies
        for source_file in &project.source_files {
            let file_violations = self.check_file_dependencies(&source_file.content, pattern);
            violations.extend(file_violations);
        }

        Ok(violations)
    }

    /// Check dependencies in a file
    fn check_file_dependencies(
        &self,
        content: &str,
        pattern: &ArchitecturalPatternDefinition,
    ) -> Vec<DependencyViolation> {
        let mut violations = Vec::new();

        // Check for import statements and validate against constraints
        for line in content.lines() {
            if line.contains("import ") || line.contains("use ") {
                // Extract module path from import
                if let Some(module_path) = self.extract_module_path(line) {
                    // Determine which layer the import is from
                    if let Some(_target_layer) = self.get_layer_from_path(&module_path, pattern) {
                        // Check if this dependency is allowed
                        for constraint in &pattern.constraints {
                            if !constraint.allowed
                                && self.matches_constraint(&module_path, constraint)
                            {
                                violations.push(DependencyViolation {
                                    id: format!("dep-viol-{}", violations.len()),
                                    from_layer: constraint.from_layer.clone(),
                                    to_layer: constraint.to_layer.clone(),
                                    file_path: "unknown".to_string(),
                                    description: format!(
                                        "Disallowed dependency from {} to {}",
                                        constraint.from_layer, constraint.to_layer
                                    ),
                                    remediation: constraint.reason.clone(),
                                });
                            }
                        }
                    }
                }
            }
        }

        violations
    }

    /// Extract module path from import statement
    fn extract_module_path(&self, line: &str) -> Option<String> {
        // Handle Rust use statements
        if line.contains("use ") {
            if let Some(start) = line.find("use ") {
                let rest = &line[start + 4..];
                if let Some(end) = rest.find(|c: char| c == ';' || c == '{') {
                    return Some(rest[..end].trim().to_string());
                }
            }
        }

        // Handle TypeScript/JavaScript imports with 'from'
        if line.contains("from ") {
            if let Some(start) = line.find("from ") {
                let rest = &line[start + 5..];
                // Find the quoted string
                if let Some(quote_start) = rest.find(|c: char| c == '\'' || c == '"') {
                    let quote_char = rest.chars().nth(quote_start).unwrap();
                    let after_quote = &rest[quote_start + 1..];
                    if let Some(quote_end) = after_quote.find(quote_char) {
                        return Some(after_quote[..quote_end].to_string());
                    }
                }
            }
        }

        // Handle Java/TypeScript imports
        if line.contains("import ") {
            if let Some(start) = line.find("import ") {
                let rest = &line[start + 7..];
                if let Some(end) = rest.find(|c: char| c == ';' || c == '\'' || c == '"') {
                    return Some(rest[..end].trim().to_string());
                }
            }
        }

        None
    }

    /// Get layer from path
    fn get_layer_from_path(
        &self,
        path: &str,
        pattern: &ArchitecturalPatternDefinition,
    ) -> Option<String> {
        for layer in &pattern.layers {
            if path.starts_with(&layer.path) || path.contains(&format!("/{}", layer.name)) {
                return Some(layer.name.clone());
            }
        }
        None
    }

    /// Check if a path matches a constraint
    fn matches_constraint(&self, path: &str, constraint: &DependencyConstraint) -> bool {
        path.contains(&constraint.to_layer) || path.contains(&format!("/{}", constraint.to_layer))
    }

    /// Generate pattern documentation
    pub fn generate_pattern_documentation(
        &self,
        pattern_id: &str,
    ) -> BoilerplateResult<String> {
        let pattern = self
            .patterns
            .get(pattern_id)
            .ok_or_else(|| BoilerplateError::PatternNotFound(pattern_id.to_string()))?;

        let mut doc = String::new();

        // Title
        doc.push_str(&format!("# {} Architecture Pattern\n\n", pattern.name));

        // Description
        doc.push_str(&format!("## Description\n\n{}\n\n", pattern.description));

        // Layers
        doc.push_str("## Layers\n\n");
        for layer in &pattern.layers {
            doc.push_str(&format!("### {}\n\n", layer.name));
            doc.push_str(&format!("**Path:** `{}`\n\n", layer.path));
            doc.push_str("**Responsibilities:**\n");
            for responsibility in &layer.responsibilities {
                doc.push_str(&format!("- {}\n", responsibility));
            }
            doc.push_str("\n**Allowed Dependencies:**\n");
            for dep in &layer.allowed_dependencies {
                doc.push_str(&format!("- {}\n", dep));
            }
            doc.push_str("\n");
        }

        // Dependency Constraints
        doc.push_str("## Dependency Constraints\n\n");
        for constraint in &pattern.constraints {
            let allowed_text = if constraint.allowed { "✓" } else { "✗" };
            doc.push_str(&format!(
                "- {} {} → {}: {}\n",
                allowed_text, constraint.from_layer, constraint.to_layer, constraint.reason
            ));
        }
        doc.push_str("\n");

        // Best Practices
        doc.push_str("## Best Practices\n\n");
        for practice in &pattern.best_practices {
            doc.push_str(&format!("- {}\n", practice));
        }
        doc.push_str("\n");

        // Anti-patterns
        doc.push_str("## Anti-patterns to Avoid\n\n");
        for anti_pattern in &pattern.anti_patterns {
            doc.push_str(&format!("- {}\n", anti_pattern));
        }

        Ok(doc)
    }

    /// Get all registered patterns
    pub fn get_patterns(&self) -> Vec<&ArchitecturalPatternDefinition> {
        self.patterns.values().collect()
    }

    /// Get a specific pattern
    pub fn get_pattern(&self, pattern_id: &str) -> Option<&ArchitecturalPatternDefinition> {
        self.patterns.get(pattern_id)
    }
}

impl Default for ArchitecturalPatternEnforcer {
    fn default() -> Self {
        Self::new()
    }
}

/// Create standard layered architecture pattern
pub fn create_layered_pattern() -> ArchitecturalPatternDefinition {
    ArchitecturalPatternDefinition {
        id: "layered".to_string(),
        name: "Layered Architecture".to_string(),
        description: "A traditional layered architecture with clear separation of concerns".to_string(),
        layers: vec![
            LayerDefinition {
                name: "presentation".to_string(),
                path: "src/presentation".to_string(),
                responsibilities: vec![
                    "Handle user interactions".to_string(),
                    "Format responses".to_string(),
                    "Validate input".to_string(),
                ],
                allowed_dependencies: vec!["application".to_string()],
                required: true,
            },
            LayerDefinition {
                name: "application".to_string(),
                path: "src/application".to_string(),
                responsibilities: vec![
                    "Orchestrate business logic".to_string(),
                    "Coordinate between layers".to_string(),
                    "Handle transactions".to_string(),
                ],
                allowed_dependencies: vec!["domain".to_string(), "infrastructure".to_string()],
                required: true,
            },
            LayerDefinition {
                name: "domain".to_string(),
                path: "src/domain".to_string(),
                responsibilities: vec![
                    "Define business rules".to_string(),
                    "Implement core logic".to_string(),
                    "Define entities and value objects".to_string(),
                ],
                allowed_dependencies: vec![],
                required: true,
            },
            LayerDefinition {
                name: "infrastructure".to_string(),
                path: "src/infrastructure".to_string(),
                responsibilities: vec![
                    "Implement persistence".to_string(),
                    "Handle external services".to_string(),
                    "Manage resources".to_string(),
                ],
                allowed_dependencies: vec!["domain".to_string()],
                required: true,
            },
        ],
        constraints: vec![
            DependencyConstraint {
                from_layer: "presentation".to_string(),
                to_layer: "infrastructure".to_string(),
                allowed: false,
                reason: "Presentation should not directly depend on infrastructure".to_string(),
            },
            DependencyConstraint {
                from_layer: "presentation".to_string(),
                to_layer: "domain".to_string(),
                allowed: false,
                reason: "Presentation should depend on application layer".to_string(),
            },
            DependencyConstraint {
                from_layer: "domain".to_string(),
                to_layer: "application".to_string(),
                allowed: false,
                reason: "Domain should not depend on application layer".to_string(),
            },
            DependencyConstraint {
                from_layer: "domain".to_string(),
                to_layer: "infrastructure".to_string(),
                allowed: false,
                reason: "Domain should not depend on infrastructure".to_string(),
            },
        ],
        best_practices: vec![
            "Keep domain layer independent of frameworks".to_string(),
            "Use dependency injection for loose coupling".to_string(),
            "Define clear interfaces between layers".to_string(),
            "Avoid circular dependencies".to_string(),
        ],
        anti_patterns: vec![
            "Mixing concerns across layers".to_string(),
            "Direct database access from presentation layer".to_string(),
            "Business logic in controllers".to_string(),
            "Circular dependencies between layers".to_string(),
        ],
    }
}

/// Create hexagonal architecture pattern
pub fn create_hexagonal_pattern() -> ArchitecturalPatternDefinition {
    ArchitecturalPatternDefinition {
        id: "hexagonal".to_string(),
        name: "Hexagonal Architecture".to_string(),
        description: "Ports and adapters pattern for technology independence".to_string(),
        layers: vec![
            LayerDefinition {
                name: "core".to_string(),
                path: "src/core".to_string(),
                responsibilities: vec![
                    "Define business logic".to_string(),
                    "Define ports (interfaces)".to_string(),
                ],
                allowed_dependencies: vec![],
                required: true,
            },
            LayerDefinition {
                name: "adapters".to_string(),
                path: "src/adapters".to_string(),
                responsibilities: vec![
                    "Implement ports".to_string(),
                    "Handle external integrations".to_string(),
                ],
                allowed_dependencies: vec!["core".to_string()],
                required: true,
            },
        ],
        constraints: vec![
            DependencyConstraint {
                from_layer: "core".to_string(),
                to_layer: "adapters".to_string(),
                allowed: false,
                reason: "Core should not depend on adapters".to_string(),
            },
        ],
        best_practices: vec![
            "Define clear ports for external dependencies".to_string(),
            "Implement multiple adapters for flexibility".to_string(),
            "Keep core independent of frameworks".to_string(),
        ],
        anti_patterns: vec![
            "Mixing core logic with adapter logic".to_string(),
            "Creating adapters that leak core logic".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boilerplate_management::{ConfigurationFile, ProjectStructure, SourceFile};

    fn create_test_project() -> GeneratedProject {
        GeneratedProject {
            root_path: "./test-project".to_string(),
            structure: ProjectStructure {
                root: "test-project".to_string(),
                directories: vec!["src".to_string()],
            },
            configuration_files: vec![],
            source_files: vec![],
            documentation_files: vec![],
            cicd_files: vec![],
            applied_standards: vec![],
            compliance_status: crate::boilerplate_management::ComplianceStatus::Compliant,
        }
    }

    #[test]
    fn test_create_enforcer() {
        let enforcer = ArchitecturalPatternEnforcer::new();
        assert_eq!(enforcer.get_patterns().len(), 0);
    }

    #[test]
    fn test_register_pattern() {
        let mut enforcer = ArchitecturalPatternEnforcer::new();
        let pattern = create_layered_pattern();

        enforcer.register_pattern(pattern);
        assert_eq!(enforcer.get_patterns().len(), 1);
    }

    #[test]
    fn test_apply_pattern() {
        let mut enforcer = ArchitecturalPatternEnforcer::new();
        let pattern = create_layered_pattern();
        enforcer.register_pattern(pattern);

        let mut project = create_test_project();
        enforcer.apply_pattern(&mut project, "layered").unwrap();

        assert!(project.structure.directories.contains(&"src/presentation".to_string()));
        assert!(project.structure.directories.contains(&"src/application".to_string()));
        assert!(project.structure.directories.contains(&"src/domain".to_string()));
        assert!(project.structure.directories.contains(&"src/infrastructure".to_string()));
    }

    #[test]
    fn test_apply_nonexistent_pattern() {
        let enforcer = ArchitecturalPatternEnforcer::new();
        let mut project = create_test_project();

        let result = enforcer.apply_pattern(&mut project, "nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_generate_pattern_documentation() {
        let mut enforcer = ArchitecturalPatternEnforcer::new();
        let pattern = create_layered_pattern();
        enforcer.register_pattern(pattern);

        let doc = enforcer
            .generate_pattern_documentation("layered")
            .unwrap();

        assert!(doc.contains("Layered Architecture"));
        assert!(doc.contains("presentation"));
        assert!(doc.contains("application"));
        assert!(doc.contains("domain"));
        assert!(doc.contains("infrastructure"));
        assert!(doc.contains("Best Practices"));
        assert!(doc.contains("Anti-patterns"));
    }

    #[test]
    fn test_validate_dependencies() {
        let mut enforcer = ArchitecturalPatternEnforcer::new();
        let pattern = create_layered_pattern();
        enforcer.register_pattern(pattern);

        let mut project = create_test_project();
        project.source_files.push(SourceFile {
            path: "src/presentation/controller.rs".to_string(),
            content: "use crate::application::service;".to_string(),
        });

        let violations = enforcer.validate_dependencies(&project, "layered").unwrap();
        // Should not have violations for valid dependency
        assert!(violations.is_empty());
    }

    #[test]
    fn test_extract_module_path() {
        let enforcer = ArchitecturalPatternEnforcer::new();

        let path = enforcer.extract_module_path("use crate::application::service;");
        assert_eq!(path, Some("crate::application::service".to_string()));

        let path = enforcer.extract_module_path("import { Service } from './application';");
        assert_eq!(path, Some("./application".to_string()));
    }

    #[test]
    fn test_hexagonal_pattern() {
        let pattern = create_hexagonal_pattern();
        assert_eq!(pattern.id, "hexagonal");
        assert_eq!(pattern.layers.len(), 2);
        assert_eq!(pattern.constraints.len(), 1);
    }
}
