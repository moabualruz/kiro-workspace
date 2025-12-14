//! Metadata Consistency Monitor
//!
//! Continuously monitors workspace metadata for consistency issues including:
//! - Orphaned references
//! - Circular dependencies
//! - Schema violations
//! - Missing required fields
//! - Reference integrity

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Metadata consistency issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsistencyIssue {
    /// Issue type
    pub issue_type: ConsistencyIssueType,
    /// Severity level
    pub severity: IssueSeverity,
    /// Description of the issue
    pub description: String,
    /// Affected resources
    pub affected_resources: Vec<String>,
    /// Suggested remediation
    pub remediation: String,
    /// Timestamp when issue was detected
    pub detected_at: String,
}

/// Types of consistency issues
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsistencyIssueType {
    /// Reference points to non-existent resource
    OrphanedReference,
    /// Circular dependency detected
    CircularDependency,
    /// Schema validation failed
    SchemaViolation,
    /// Required field is missing
    MissingRequiredField,
    /// Reference integrity check failed
    ReferenceIntegrityViolation,
    /// Duplicate resource detected
    DuplicateResource,
    /// Inconsistent naming convention
    NamingInconsistency,
    /// Version mismatch
    VersionMismatch,
}

impl std::fmt::Display for ConsistencyIssueType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConsistencyIssueType::OrphanedReference => write!(f, "Orphaned Reference"),
            ConsistencyIssueType::CircularDependency => write!(f, "Circular Dependency"),
            ConsistencyIssueType::SchemaViolation => write!(f, "Schema Violation"),
            ConsistencyIssueType::MissingRequiredField => write!(f, "Missing Required Field"),
            ConsistencyIssueType::ReferenceIntegrityViolation => {
                write!(f, "Reference Integrity Violation")
            },
            ConsistencyIssueType::DuplicateResource => write!(f, "Duplicate Resource"),
            ConsistencyIssueType::NamingInconsistency => write!(f, "Naming Inconsistency"),
            ConsistencyIssueType::VersionMismatch => write!(f, "Version Mismatch"),
        }
    }
}

/// Issue severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum IssueSeverity {
    /// Low priority issue
    Low,
    /// Medium priority issue
    Medium,
    /// High priority issue
    High,
    /// Critical issue
    Critical,
}

impl std::fmt::Display for IssueSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssueSeverity::Low => write!(f, "Low"),
            IssueSeverity::Medium => write!(f, "Medium"),
            IssueSeverity::High => write!(f, "High"),
            IssueSeverity::Critical => write!(f, "Critical"),
        }
    }
}

/// Metadata consistency check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsistencyCheckResult {
    /// Timestamp of check
    pub timestamp: String,
    /// Issues found
    pub issues: Vec<ConsistencyIssue>,
    /// Total issues count
    pub total_issues: usize,
    /// Critical issues count
    pub critical_count: usize,
    /// High priority issues count
    pub high_count: usize,
    /// Check passed (no critical/high issues)
    pub passed: bool,
    /// Execution time in milliseconds
    pub execution_time_ms: u64,
}

impl ConsistencyCheckResult {
    /// Create a new consistency check result
    pub fn new() -> Self {
        ConsistencyCheckResult {
            timestamp: Local::now().to_rfc3339(),
            issues: Vec::new(),
            total_issues: 0,
            critical_count: 0,
            high_count: 0,
            passed: true,
            execution_time_ms: 0,
        }
    }

    /// Add an issue to the result
    pub fn add_issue(&mut self, issue: ConsistencyIssue) {
        match issue.severity {
            IssueSeverity::Critical => {
                self.critical_count += 1;
                self.passed = false;
            },
            IssueSeverity::High => {
                self.high_count += 1;
                self.passed = false;
            },
            _ => {},
        }
        self.total_issues += 1;
        self.issues.push(issue);
    }
}

impl Default for ConsistencyCheckResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Orphaned reference detector
pub struct OrphanedReferenceDetector;

impl OrphanedReferenceDetector {
    /// Detect orphaned references in metadata
    pub fn detect_orphaned_references(
        metadata: &HashMap<String, serde_json::Value>,
    ) -> Vec<ConsistencyIssue> {
        let mut issues = Vec::new();

        // Check for project references
        if let Some(projects_value) = metadata.get("projects") {
            if let Some(projects) = projects_value.as_array() {
                for project in projects {
                    if let Some(project_obj) = project.as_object() {
                        // Check if project path exists
                        if let Some(path_value) = project_obj.get("path") {
                            if let Some(path_str) = path_value.as_str() {
                                if !Path::new(path_str).exists() {
                                    if let Some(name_value) = project_obj.get("name") {
                                        if let Some(name) = name_value.as_str() {
                                            issues.push(ConsistencyIssue {
                                                issue_type: ConsistencyIssueType::OrphanedReference,
                                                severity: IssueSeverity::High,
                                                description: format!(
                                                    "Project '{}' references non-existent path: {}",
                                                    name, path_str
                                                ),
                                                affected_resources: vec![name.to_string()],
                                                remediation: format!(
                                                    "Create the project directory at {} or update the reference",
                                                    path_str
                                                ),
                                                detected_at: Local::now().to_rfc3339(),
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Check for template references
        if let Some(templates_value) = metadata.get("templates") {
            if let Some(templates) = templates_value.as_array() {
                for template in templates {
                    if let Some(template_obj) = template.as_object() {
                        if let Some(path_value) = template_obj.get("path") {
                            if let Some(path_str) = path_value.as_str() {
                                if !Path::new(path_str).exists() {
                                    if let Some(name_value) = template_obj.get("name") {
                                        if let Some(name) = name_value.as_str() {
                                            issues.push(ConsistencyIssue {
                                                issue_type: ConsistencyIssueType::OrphanedReference,
                                                severity: IssueSeverity::High,
                                                description: format!(
                                                    "Template '{}' references non-existent path: {}",
                                                    name, path_str
                                                ),
                                                affected_resources: vec![name.to_string()],
                                                remediation: format!(
                                                    "Create the template file at {} or update the reference",
                                                    path_str
                                                ),
                                                detected_at: Local::now().to_rfc3339(),
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        issues
    }
}

/// Circular dependency detector
pub struct CircularDependencyDetector;

impl CircularDependencyDetector {
    /// Detect circular dependencies in metadata
    pub fn detect_circular_dependencies(
        metadata: &HashMap<String, serde_json::Value>,
    ) -> Vec<ConsistencyIssue> {
        let mut issues = Vec::new();

        // Build dependency graph
        let mut dependencies: HashMap<String, Vec<String>> = HashMap::new();

        if let Some(projects_value) = metadata.get("projects") {
            if let Some(projects) = projects_value.as_array() {
                for project in projects {
                    if let Some(project_obj) = project.as_object() {
                        if let Some(name_value) = project_obj.get("name") {
                            if let Some(name) = name_value.as_str() {
                                let mut deps = Vec::new();

                                // Extract dependencies
                                if let Some(deps_value) = project_obj.get("dependencies") {
                                    if let Some(deps_array) = deps_value.as_array() {
                                        for dep in deps_array {
                                            if let Some(dep_str) = dep.as_str() {
                                                deps.push(dep_str.to_string());
                                            }
                                        }
                                    }
                                }

                                dependencies.insert(name.to_string(), deps);
                            }
                        }
                    }
                }
            }
        }

        // Detect cycles using DFS
        for project in dependencies.keys() {
            if Self::has_cycle(
                project,
                &dependencies,
                &mut HashSet::new(),
                &mut HashSet::new(),
            ) {
                issues.push(ConsistencyIssue {
                    issue_type: ConsistencyIssueType::CircularDependency,
                    severity: IssueSeverity::Critical,
                    description: format!(
                        "Circular dependency detected involving project '{}'",
                        project
                    ),
                    affected_resources: vec![project.clone()],
                    remediation: "Review and remove circular dependencies between projects"
                        .to_string(),
                    detected_at: Local::now().to_rfc3339(),
                });
            }
        }

        issues
    }

    /// Check if a project has circular dependencies using DFS
    fn has_cycle(
        project: &str,
        dependencies: &HashMap<String, Vec<String>>,
        visited: &mut HashSet<String>,
        rec_stack: &mut HashSet<String>,
    ) -> bool {
        visited.insert(project.to_string());
        rec_stack.insert(project.to_string());

        if let Some(deps) = dependencies.get(project) {
            for dep in deps {
                if !visited.contains(dep) {
                    if Self::has_cycle(dep, dependencies, visited, rec_stack) {
                        return true;
                    }
                } else if rec_stack.contains(dep) {
                    return true;
                }
            }
        }

        rec_stack.remove(project);
        false
    }
}

/// Schema violation detector
pub struct SchemaViolationDetector;

impl SchemaViolationDetector {
    /// Detect schema violations in metadata
    pub fn detect_schema_violations(
        metadata: &HashMap<String, serde_json::Value>,
    ) -> Vec<ConsistencyIssue> {
        let mut issues = Vec::new();

        // Check workspace-level schema
        let required_workspace_fields = vec!["workspace_id", "workspace_type", "version"];
        for field in required_workspace_fields {
            if !metadata.contains_key(field) {
                issues.push(ConsistencyIssue {
                    issue_type: ConsistencyIssueType::SchemaViolation,
                    severity: IssueSeverity::High,
                    description: format!("Workspace metadata missing required field: {}", field),
                    affected_resources: vec!["workspace".to_string()],
                    remediation: format!("Add required field '{}' to workspace metadata", field),
                    detected_at: Local::now().to_rfc3339(),
                });
            }
        }

        // Check project schema
        if let Some(projects_value) = metadata.get("projects") {
            if let Some(projects) = projects_value.as_array() {
                for (idx, project) in projects.iter().enumerate() {
                    if let Some(project_obj) = project.as_object() {
                        let required_project_fields = vec!["name", "path", "version"];
                        for field in required_project_fields {
                            if !project_obj.contains_key(field) {
                                issues.push(ConsistencyIssue {
                                    issue_type: ConsistencyIssueType::SchemaViolation,
                                    severity: IssueSeverity::Medium,
                                    description: format!(
                                        "Project at index {} missing required field: {}",
                                        idx, field
                                    ),
                                    affected_resources: vec![format!("projects[{}]", idx)],
                                    remediation: format!(
                                        "Add required field '{}' to project metadata",
                                        field
                                    ),
                                    detected_at: Local::now().to_rfc3339(),
                                });
                            }
                        }
                    }
                }
            }
        }

        issues
    }
}

/// Reference integrity validator
pub struct ReferenceIntegrityValidator;

impl ReferenceIntegrityValidator {
    /// Validate reference integrity in metadata
    pub fn validate_reference_integrity(
        metadata: &HashMap<String, serde_json::Value>,
    ) -> Vec<ConsistencyIssue> {
        let mut issues = Vec::new();

        // Build set of valid project names
        let mut valid_projects = HashSet::new();
        if let Some(projects_value) = metadata.get("projects") {
            if let Some(projects) = projects_value.as_array() {
                for project in projects {
                    if let Some(project_obj) = project.as_object() {
                        if let Some(name_value) = project_obj.get("name") {
                            if let Some(name) = name_value.as_str() {
                                valid_projects.insert(name.to_string());
                            }
                        }
                    }
                }
            }
        }

        // Check project dependencies reference valid projects
        if let Some(projects_value) = metadata.get("projects") {
            if let Some(projects) = projects_value.as_array() {
                for project in projects {
                    if let Some(project_obj) = project.as_object() {
                        if let Some(name_value) = project_obj.get("name") {
                            if let Some(name) = name_value.as_str() {
                                if let Some(deps_value) = project_obj.get("dependencies") {
                                    if let Some(deps_array) = deps_value.as_array() {
                                        for dep in deps_array {
                                            if let Some(dep_str) = dep.as_str() {
                                                if !valid_projects.contains(dep_str) {
                                                    issues.push(ConsistencyIssue {
                                                        issue_type: ConsistencyIssueType::ReferenceIntegrityViolation,
                                                        severity: IssueSeverity::High,
                                                        description: format!(
                                                            "Project '{}' references non-existent project '{}'",
                                                            name, dep_str
                                                        ),
                                                        affected_resources: vec![name.to_string()],
                                                        remediation: format!(
                                                            "Remove dependency on '{}' or create the project",
                                                            dep_str
                                                        ),
                                                        detected_at: Local::now().to_rfc3339(),
                                                    });
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        issues
    }
}

/// Metadata consistency monitor
pub struct MetadataConsistencyMonitor;

impl MetadataConsistencyMonitor {
    /// Run comprehensive metadata consistency check
    pub fn check_consistency(
        metadata: &HashMap<String, serde_json::Value>,
    ) -> ConsistencyCheckResult {
        let start = std::time::Instant::now();
        let mut result = ConsistencyCheckResult::new();

        // Run all consistency checks
        let orphaned_issues = OrphanedReferenceDetector::detect_orphaned_references(metadata);
        for issue in orphaned_issues {
            result.add_issue(issue);
        }

        let circular_issues = CircularDependencyDetector::detect_circular_dependencies(metadata);
        for issue in circular_issues {
            result.add_issue(issue);
        }

        let schema_issues = SchemaViolationDetector::detect_schema_violations(metadata);
        for issue in schema_issues {
            result.add_issue(issue);
        }

        let integrity_issues = ReferenceIntegrityValidator::validate_reference_integrity(metadata);
        for issue in integrity_issues {
            result.add_issue(issue);
        }

        result.execution_time_ms = start.elapsed().as_millis() as u64;
        result
    }

    /// Check specific consistency categories
    pub fn check_consistency_for_categories(
        metadata: &HashMap<String, serde_json::Value>,
        categories: &[&str],
    ) -> ConsistencyCheckResult {
        let start = std::time::Instant::now();
        let mut result = ConsistencyCheckResult::new();

        for category in categories {
            match *category {
                "orphaned" => {
                    let issues = OrphanedReferenceDetector::detect_orphaned_references(metadata);
                    for issue in issues {
                        result.add_issue(issue);
                    }
                },
                "circular" => {
                    let issues = CircularDependencyDetector::detect_circular_dependencies(metadata);
                    for issue in issues {
                        result.add_issue(issue);
                    }
                },
                "schema" => {
                    let issues = SchemaViolationDetector::detect_schema_violations(metadata);
                    for issue in issues {
                        result.add_issue(issue);
                    }
                },
                "integrity" => {
                    let issues =
                        ReferenceIntegrityValidator::validate_reference_integrity(metadata);
                    for issue in issues {
                        result.add_issue(issue);
                    }
                },
                _ => {},
            }
        }

        result.execution_time_ms = start.elapsed().as_millis() as u64;
        result
    }
}
