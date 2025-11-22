//! Standards Applier for Enterprise Boilerplates
//!
//! This module provides the StandardsApplier component that applies organizational
//! governance rules and standards to generated enterprise projects.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Governance rule for standards enforcement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernanceRule {
    /// Unique identifier for the rule
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Detailed description
    pub description: String,

    /// Which technology stacks this rule applies to
    pub applies_to: Vec<String>,

    /// Enforcement level (Required, Recommended, Optional)
    pub enforcement_level: EnforcementLevel,

    /// Validation logic description
    pub validation_logic: String,

    /// Remediation guidance
    pub remediation_guidance: String,

    /// Whether this rule is enabled
    pub enabled: bool,

    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

impl GovernanceRule {
    /// Create a new governance rule
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
        enforcement_level: EnforcementLevel,
    ) -> Self {
        GovernanceRule {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            applies_to: Vec::new(),
            enforcement_level,
            validation_logic: String::new(),
            remediation_guidance: String::new(),
            enabled: true,
            metadata: HashMap::new(),
        }
    }

    /// Add a technology stack this rule applies to
    pub fn with_applies_to(mut self, tech_stack: impl Into<String>) -> Self {
        self.applies_to.push(tech_stack.into());
        self
    }

    /// Set validation logic
    pub fn with_validation_logic(mut self, logic: impl Into<String>) -> Self {
        self.validation_logic = logic.into();
        self
    }

    /// Set remediation guidance
    pub fn with_remediation_guidance(mut self, guidance: impl Into<String>) -> Self {
        self.remediation_guidance = guidance.into();
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Validate the governance rule
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Rule ID cannot be empty".to_string());
        }

        if self.name.is_empty() {
            return Err("Rule name cannot be empty".to_string());
        }

        if self.validation_logic.is_empty() {
            return Err("Validation logic cannot be empty".to_string());
        }

        Ok(())
    }

    /// Check if this rule applies to a given technology stack
    pub fn applies_to_stack(&self, stack: &str) -> bool {
        self.applies_to.is_empty() || self.applies_to.contains(&stack.to_string())
    }
}

/// Enforcement level for governance rules
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EnforcementLevel {
    /// Rule must be followed
    Required,

    /// Rule should be followed
    Recommended,

    /// Rule is optional
    Optional,
}

impl EnforcementLevel {
    /// Get enforcement level as string
    pub fn as_str(&self) -> &'static str {
        match self {
            EnforcementLevel::Required => "required",
            EnforcementLevel::Recommended => "recommended",
            EnforcementLevel::Optional => "optional",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "required" => Some(EnforcementLevel::Required),
            "recommended" => Some(EnforcementLevel::Recommended),
            "optional" => Some(EnforcementLevel::Optional),
            _ => None,
        }
    }
}

impl std::fmt::Display for EnforcementLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Architectural pattern definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitecturalPattern {
    /// Unique identifier
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// Detailed description
    pub description: String,

    /// Directory structure template
    pub directory_structure: String,

    /// Layer definitions
    pub layer_definitions: Vec<LayerDefinition>,

    /// Whether this pattern is enabled
    pub enabled: bool,

    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

impl ArchitecturalPattern {
    /// Create a new architectural pattern
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        ArchitecturalPattern {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            directory_structure: String::new(),
            layer_definitions: Vec::new(),
            enabled: true,
            metadata: HashMap::new(),
        }
    }

    /// Set directory structure
    pub fn with_directory_structure(mut self, structure: impl Into<String>) -> Self {
        self.directory_structure = structure.into();
        self
    }

    /// Add a layer definition
    pub fn with_layer(mut self, layer: LayerDefinition) -> Self {
        self.layer_definitions.push(layer);
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Validate the architectural pattern
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Pattern ID cannot be empty".to_string());
        }

        if self.name.is_empty() {
            return Err("Pattern name cannot be empty".to_string());
        }

        if self.layer_definitions.is_empty() {
            return Err("Pattern must have at least one layer definition".to_string());
        }

        // Validate all layer definitions
        for layer in &self.layer_definitions {
            layer.validate()?;
        }

        Ok(())
    }

    /// Get layer by name
    pub fn get_layer(&self, name: &str) -> Option<&LayerDefinition> {
        self.layer_definitions.iter().find(|l| l.name == name)
    }
}

/// Layer definition within an architectural pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDefinition {
    /// Layer name (e.g., "Domain", "Application", "Infrastructure")
    pub name: String,

    /// Path within project structure
    pub path: String,

    /// Responsibilities of this layer
    pub responsibilities: Vec<String>,

    /// Layers this layer can depend on
    pub allowed_dependencies: Vec<String>,

    /// Whether this layer is required
    pub required: bool,
}

impl LayerDefinition {
    /// Create a new layer definition
    pub fn new(name: impl Into<String>, path: impl Into<String>) -> Self {
        LayerDefinition {
            name: name.into(),
            path: path.into(),
            responsibilities: Vec::new(),
            allowed_dependencies: Vec::new(),
            required: true,
        }
    }

    /// Add a responsibility
    pub fn with_responsibility(mut self, responsibility: impl Into<String>) -> Self {
        self.responsibilities.push(responsibility.into());
        self
    }

    /// Add an allowed dependency
    pub fn with_allowed_dependency(mut self, dependency: impl Into<String>) -> Self {
        self.allowed_dependencies.push(dependency.into());
        self
    }

    /// Set whether this layer is required
    pub fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Validate the layer definition
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Layer name cannot be empty".to_string());
        }

        if self.path.is_empty() {
            return Err("Layer path cannot be empty".to_string());
        }

        Ok(())
    }

    /// Check if this layer can depend on another layer
    pub fn can_depend_on(&self, layer_name: &str) -> bool {
        self.allowed_dependencies.is_empty()
            || self.allowed_dependencies.contains(&layer_name.to_string())
    }
}

/// Violation detector for standards violations
pub struct ViolationDetector {
    /// Governance rules to check
    pub rules: Vec<GovernanceRule>,

    /// Architectural patterns to validate
    pub patterns: Vec<ArchitecturalPattern>,
}

impl ViolationDetector {
    /// Create a new violation detector
    pub fn new() -> Self {
        ViolationDetector {
            rules: Vec::new(),
            patterns: Vec::new(),
        }
    }

    /// Add a rule to check
    pub fn add_rule(mut self, rule: GovernanceRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Add a pattern to validate
    pub fn add_pattern(mut self, pattern: ArchitecturalPattern) -> Self {
        self.patterns.push(pattern);
        self
    }

    /// Detect violations in a project
    pub fn detect_violations(&self, project: &ProjectInfo) -> ViolationReport {
        let mut violations = Vec::new();

        // Check governance rules
        for rule in &self.rules {
            if !rule.enabled || !rule.applies_to_stack(&project.technology_stack) {
                continue;
            }

            // Simulate rule checking - in real implementation, this would parse and evaluate validation_logic
            if self.should_report_violation(rule, project) {
                let violation = EnhancedComplianceViolation::new(
                    &rule.id,
                    &rule.name,
                    match rule.enforcement_level {
                        EnforcementLevel::Required => ViolationSeverity::Error,
                        EnforcementLevel::Recommended => ViolationSeverity::Warning,
                        EnforcementLevel::Optional => ViolationSeverity::Info,
                    },
                    &rule.description,
                    &rule.remediation_guidance,
                )
                .with_category(self.categorize_rule(rule));

                violations.push(violation);
            }
        }

        // Check architectural patterns
        for pattern in &self.patterns {
            if !pattern.enabled {
                continue;
            }

            if !self.validate_pattern_compliance(pattern, project) {
                let violation = EnhancedComplianceViolation::new(
                    &pattern.id,
                    &pattern.name,
                    ViolationSeverity::Warning,
                    &format!(
                        "Project structure does not match pattern: {}",
                        pattern.description
                    ),
                    "Ensure project structure matches the architectural pattern",
                )
                .with_category(ViolationCategory::ArchitecturePattern);

                violations.push(violation);
            }
        }

        ViolationReport::new(violations)
    }

    /// Check if a violation should be reported for a rule
    fn should_report_violation(&self, _rule: &GovernanceRule, _project: &ProjectInfo) -> bool {
        // Placeholder implementation - in real implementation, this would evaluate the validation_logic
        false
    }

    /// Validate pattern compliance
    fn validate_pattern_compliance(
        &self,
        _pattern: &ArchitecturalPattern,
        _project: &ProjectInfo,
    ) -> bool {
        // Placeholder implementation - in real implementation, this would check project structure
        true
    }

    /// Categorize a rule
    fn categorize_rule(&self, rule: &GovernanceRule) -> ViolationCategory {
        if rule.id.contains("naming") {
            ViolationCategory::NamingConvention
        } else if rule.id.contains("security") {
            ViolationCategory::Security
        } else if rule.id.contains("compliance") {
            ViolationCategory::Compliance
        } else if rule.id.contains("quality") {
            ViolationCategory::CodeQuality
        } else if rule.id.contains("doc") {
            ViolationCategory::Documentation
        } else {
            ViolationCategory::Other
        }
    }
}

impl Default for ViolationDetector {
    fn default() -> Self {
        Self::new()
    }
}

/// Standards Applier for applying governance rules and patterns
pub struct StandardsApplier {
    /// Governance rules
    pub governance_rules: Vec<GovernanceRule>,

    /// Architectural patterns
    pub architectural_patterns: Vec<ArchitecturalPattern>,

    /// Violation detector
    pub violation_detector: ViolationDetector,
}

impl StandardsApplier {
    /// Create a new StandardsApplier
    pub fn new() -> Self {
        StandardsApplier {
            governance_rules: Vec::new(),
            architectural_patterns: Vec::new(),
            violation_detector: ViolationDetector::new(),
        }
    }

    /// Add a governance rule
    pub fn add_governance_rule(mut self, rule: GovernanceRule) -> Self {
        self.governance_rules.push(rule.clone());
        self.violation_detector = self.violation_detector.add_rule(rule);
        self
    }

    /// Add an architectural pattern
    pub fn add_architectural_pattern(mut self, pattern: ArchitecturalPattern) -> Self {
        self.architectural_patterns.push(pattern.clone());
        self.violation_detector = self.violation_detector.add_pattern(pattern);
        self
    }

    /// Load governance rules from configuration
    pub fn load_governance_rules(&mut self, rules: Vec<GovernanceRule>) -> Result<(), String> {
        // Validate all rules
        for rule in &rules {
            rule.validate()?;
        }

        self.governance_rules = rules;
        Ok(())
    }

    /// Load architectural patterns from configuration
    pub fn load_architectural_patterns(
        &mut self,
        patterns: Vec<ArchitecturalPattern>,
    ) -> Result<(), String> {
        // Validate all patterns
        for pattern in &patterns {
            pattern.validate()?;
        }

        self.architectural_patterns = patterns;
        Ok(())
    }

    /// Get governance rules for a specific technology stack
    pub fn get_rules_for_stack(&self, stack: &str) -> Vec<&GovernanceRule> {
        self.governance_rules
            .iter()
            .filter(|rule| rule.enabled && rule.applies_to_stack(stack))
            .collect()
    }

    /// Get enabled architectural patterns
    pub fn get_enabled_patterns(&self) -> Vec<&ArchitecturalPattern> {
        self.architectural_patterns
            .iter()
            .filter(|p| p.enabled)
            .collect()
    }

    /// Validate standards compliance for a project
    pub fn validate_compliance(&self, project_info: &ProjectInfo) -> ComplianceResult {
        let mut violations = Vec::new();
        let mut warnings = Vec::new();

        // Check governance rules
        let applicable_rules = self.get_rules_for_stack(&project_info.technology_stack);
        for rule in applicable_rules {
            if !rule.enabled {
                continue;
            }

            // Simulate rule validation
            if !self.check_rule_compliance(rule, project_info) {
                let violation = ComplianceViolation {
                    rule_id: rule.id.clone(),
                    rule_name: rule.name.clone(),
                    severity: match rule.enforcement_level {
                        EnforcementLevel::Required => ViolationSeverity::Error,
                        EnforcementLevel::Recommended => ViolationSeverity::Warning,
                        EnforcementLevel::Optional => ViolationSeverity::Info,
                    },
                    message: format!("Rule '{}' not satisfied", rule.name),
                    remediation: rule.remediation_guidance.clone(),
                };

                match rule.enforcement_level {
                    EnforcementLevel::Required => violations.push(violation),
                    _ => warnings.push(violation),
                }
            }
        }

        // Check architectural patterns
        for pattern in self.get_enabled_patterns() {
            if !self.check_pattern_compliance(pattern, project_info) {
                let violation = ComplianceViolation {
                    rule_id: pattern.id.clone(),
                    rule_name: pattern.name.clone(),
                    severity: ViolationSeverity::Warning,
                    message: format!("Pattern '{}' not satisfied", pattern.name),
                    remediation: "Ensure project structure matches the architectural pattern"
                        .to_string(),
                };
                warnings.push(violation);
            }
        }

        ComplianceResult {
            is_compliant: violations.is_empty(),
            violations,
            warnings,
        }
    }

    /// Check if a rule is satisfied
    fn check_rule_compliance(&self, _rule: &GovernanceRule, _project_info: &ProjectInfo) -> bool {
        // This is a placeholder implementation
        // In a real implementation, this would parse and evaluate the validation_logic
        // For now, we assume all rules are satisfied
        true
    }

    /// Check if a pattern is satisfied
    fn check_pattern_compliance(
        &self,
        _pattern: &ArchitecturalPattern,
        _project_info: &ProjectInfo,
    ) -> bool {
        // This is a placeholder implementation
        // In a real implementation, this would check if the project structure matches the pattern
        // For now, we assume all patterns are satisfied
        true
    }

    /// Apply an architectural pattern to a project
    pub fn apply_pattern(
        &self,
        pattern: &ArchitecturalPattern,
        project: &mut ProjectInfo,
    ) -> Result<(), String> {
        // Validate pattern
        pattern.validate()?;

        // Add pattern layers to project structure
        for layer in &pattern.layer_definitions {
            project.structure.push(layer.path.clone());
        }

        Ok(())
    }

    /// Generate documentation for a pattern
    pub fn generate_pattern_documentation(&self, pattern: &ArchitecturalPattern) -> String {
        let mut doc = String::new();

        doc.push_str(&format!("# {}\n\n", pattern.name));
        doc.push_str(&format!("{}\n\n", pattern.description));

        doc.push_str("## Directory Structure\n\n");
        doc.push_str(&format!("```\n{}\n```\n\n", pattern.directory_structure));

        doc.push_str("## Layers\n\n");
        for layer in &pattern.layer_definitions {
            doc.push_str(&format!("### {}\n\n", layer.name));
            doc.push_str(&format!("**Path:** `{}`\n\n", layer.path));

            if !layer.responsibilities.is_empty() {
                doc.push_str("**Responsibilities:**\n");
                for responsibility in &layer.responsibilities {
                    doc.push_str(&format!("- {}\n", responsibility));
                }
                doc.push('\n');
            }

            if !layer.allowed_dependencies.is_empty() {
                doc.push_str("**Allowed Dependencies:**\n");
                for dependency in &layer.allowed_dependencies {
                    doc.push_str(&format!("- {}\n", dependency));
                }
                doc.push('\n');
            }
        }

        doc
    }

    /// Validate dependency constraints between layers
    pub fn validate_layer_dependencies(
        &self,
        pattern: &ArchitecturalPattern,
    ) -> Result<(), String> {
        // Check that all allowed dependencies reference existing layers
        for layer in &pattern.layer_definitions {
            for dependency in &layer.allowed_dependencies {
                if !pattern
                    .layer_definitions
                    .iter()
                    .any(|l| l.name == *dependency)
                {
                    return Err(format!(
                        "Layer '{}' has dependency on non-existent layer '{}'",
                        layer.name, dependency
                    ));
                }
            }
        }

        Ok(())
    }

    /// Get all layers in a pattern
    pub fn get_all_layers<'a>(
        &self,
        pattern: &'a ArchitecturalPattern,
    ) -> Vec<&'a LayerDefinition> {
        pattern.layer_definitions.iter().collect()
    }

    /// Get required layers in a pattern
    pub fn get_required_layers<'a>(
        &self,
        pattern: &'a ArchitecturalPattern,
    ) -> Vec<&'a LayerDefinition> {
        pattern
            .layer_definitions
            .iter()
            .filter(|l| l.required)
            .collect()
    }

    /// Check if a layer can depend on another layer
    pub fn can_layer_depend_on(
        &self,
        pattern: &ArchitecturalPattern,
        from: &str,
        to: &str,
    ) -> bool {
        if let Some(layer) = pattern.get_layer(from) {
            layer.can_depend_on(to)
        } else {
            false
        }
    }

    /// Detect violations in a project
    pub fn detect_violations(&self, project: &ProjectInfo) -> ViolationReport {
        self.violation_detector.detect_violations(project)
    }

    /// Generate a violation report for a project
    pub fn generate_violation_report(&self, project: &ProjectInfo) -> String {
        let report = self.detect_violations(project);
        report.generate_detailed_report()
    }

    /// Generate a summary violation report for a project
    pub fn generate_violation_summary(&self, project: &ProjectInfo) -> String {
        let report = self.detect_violations(project);
        report.generate_summary_report()
    }
}

impl Default for StandardsApplier {
    fn default() -> Self {
        Self::new()
    }
}

/// Information about a project for compliance checking
#[derive(Debug, Clone)]
pub struct ProjectInfo {
    /// Project name
    pub name: String,

    /// Technology stack
    pub technology_stack: String,

    /// Project structure
    pub structure: Vec<String>,

    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

impl ProjectInfo {
    /// Create new project info
    pub fn new(name: impl Into<String>, technology_stack: impl Into<String>) -> Self {
        ProjectInfo {
            name: name.into(),
            technology_stack: technology_stack.into(),
            structure: Vec::new(),
            metadata: HashMap::new(),
        }
    }

    /// Add a directory to the structure
    pub fn with_directory(mut self, dir: impl Into<String>) -> Self {
        self.structure.push(dir.into());
        self
    }

    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

/// Compliance violation
#[derive(Debug, Clone)]
pub struct ComplianceViolation {
    /// Rule ID that was violated
    pub rule_id: String,

    /// Rule name
    pub rule_name: String,

    /// Severity level
    pub severity: ViolationSeverity,

    /// Violation message
    pub message: String,

    /// Remediation guidance
    pub remediation: String,
}

/// Severity level for violations
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ViolationSeverity {
    /// Informational
    Info,

    /// Warning
    Warning,

    /// Critical error
    Error,
}

impl ViolationSeverity {
    /// Get severity as string
    pub fn as_str(&self) -> &'static str {
        match self {
            ViolationSeverity::Error => "error",
            ViolationSeverity::Warning => "warning",
            ViolationSeverity::Info => "info",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "error" => Some(ViolationSeverity::Error),
            "warning" => Some(ViolationSeverity::Warning),
            "info" => Some(ViolationSeverity::Info),
            _ => None,
        }
    }
}

impl std::fmt::Display for ViolationSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Violation location information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationLocation {
    /// File path where violation was detected
    pub file_path: String,

    /// Line number (if applicable)
    pub line_number: Option<usize>,

    /// Column number (if applicable)
    pub column_number: Option<usize>,

    /// Context snippet
    pub context: Option<String>,
}

impl ViolationLocation {
    /// Create a new violation location
    pub fn new(file_path: impl Into<String>) -> Self {
        ViolationLocation {
            file_path: file_path.into(),
            line_number: None,
            column_number: None,
            context: None,
        }
    }

    /// Set line number
    pub fn with_line(mut self, line: usize) -> Self {
        self.line_number = Some(line);
        self
    }

    /// Set column number
    pub fn with_column(mut self, column: usize) -> Self {
        self.column_number = Some(column);
        self
    }

    /// Set context
    pub fn with_context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Format location as string
    pub fn format(&self) -> String {
        let mut result = self.file_path.clone();

        if let Some(line) = self.line_number {
            result.push(':');
            result.push_str(&line.to_string());

            if let Some(column) = self.column_number {
                result.push(':');
                result.push_str(&column.to_string());
            }
        }

        result
    }
}

/// Violation category for grouping and filtering
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViolationCategory {
    /// Naming convention violation
    NamingConvention,

    /// Architecture pattern violation
    ArchitecturePattern,

    /// Security violation
    Security,

    /// Compliance violation
    Compliance,

    /// Code quality violation
    CodeQuality,

    /// Documentation violation
    Documentation,

    /// Other violation
    Other,
}

impl ViolationCategory {
    /// Get category as string
    pub fn as_str(&self) -> &'static str {
        match self {
            ViolationCategory::NamingConvention => "naming_convention",
            ViolationCategory::ArchitecturePattern => "architecture_pattern",
            ViolationCategory::Security => "security",
            ViolationCategory::Compliance => "compliance",
            ViolationCategory::CodeQuality => "code_quality",
            ViolationCategory::Documentation => "documentation",
            ViolationCategory::Other => "other",
        }
    }
}

impl std::fmt::Display for ViolationCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Enhanced compliance violation with location and category
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnhancedComplianceViolation {
    /// Rule ID that was violated
    pub rule_id: String,

    /// Rule name
    pub rule_name: String,

    /// Severity level
    pub severity: ViolationSeverity,

    /// Violation message
    pub message: String,

    /// Remediation guidance
    pub remediation: String,

    /// Violation location
    pub location: Option<ViolationLocation>,

    /// Violation category
    pub category: ViolationCategory,

    /// Additional details
    pub details: HashMap<String, String>,
}

impl EnhancedComplianceViolation {
    /// Create a new enhanced compliance violation
    pub fn new(
        rule_id: impl Into<String>,
        rule_name: impl Into<String>,
        severity: ViolationSeverity,
        message: impl Into<String>,
        remediation: impl Into<String>,
    ) -> Self {
        EnhancedComplianceViolation {
            rule_id: rule_id.into(),
            rule_name: rule_name.into(),
            severity,
            message: message.into(),
            remediation: remediation.into(),
            location: None,
            category: ViolationCategory::Other,
            details: HashMap::new(),
        }
    }

    /// Set location
    pub fn with_location(mut self, location: ViolationLocation) -> Self {
        self.location = Some(location);
        self
    }

    /// Set category
    pub fn with_category(mut self, category: ViolationCategory) -> Self {
        self.category = category;
        self
    }

    /// Add detail
    pub fn with_detail(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.insert(key.into(), value.into());
        self
    }

    /// Format violation as string
    pub fn format(&self) -> String {
        let mut result = String::new();

        result.push_str(&format!(
            "[{}] {}: {}\n",
            self.severity, self.rule_name, self.message
        ));

        if let Some(location) = &self.location {
            result.push_str(&format!("  Location: {}\n", location.format()));

            if let Some(context) = &location.context {
                result.push_str(&format!("  Context: {}\n", context));
            }
        }

        result.push_str(&format!("  Remediation: {}\n", self.remediation));

        if !self.details.is_empty() {
            result.push_str("  Details:\n");
            for (key, value) in &self.details {
                result.push_str(&format!("    {}: {}\n", key, value));
            }
        }

        result
    }
}

/// Violation report with aggregation and categorization
#[derive(Debug, Clone)]
pub struct ViolationReport {
    /// All violations found
    pub violations: Vec<EnhancedComplianceViolation>,

    /// Violations grouped by category
    pub violations_by_category: HashMap<ViolationCategory, Vec<EnhancedComplianceViolation>>,

    /// Violations grouped by severity
    pub violations_by_severity: HashMap<ViolationSeverity, Vec<EnhancedComplianceViolation>>,

    /// Summary statistics
    pub summary: ViolationSummary,
}

/// Summary statistics for violations
#[derive(Debug, Clone)]
pub struct ViolationSummary {
    /// Total violations
    pub total_violations: usize,

    /// Number of errors
    pub error_count: usize,

    /// Number of warnings
    pub warning_count: usize,

    /// Number of info messages
    pub info_count: usize,

    /// Number of unique rules violated
    pub unique_rules_violated: usize,

    /// Categories with violations
    pub categories_with_violations: Vec<ViolationCategory>,
}

impl ViolationReport {
    /// Create a new violation report
    pub fn new(violations: Vec<EnhancedComplianceViolation>) -> Self {
        let mut violations_by_category: HashMap<
            ViolationCategory,
            Vec<EnhancedComplianceViolation>,
        > = HashMap::new();
        let mut violations_by_severity: HashMap<
            ViolationSeverity,
            Vec<EnhancedComplianceViolation>,
        > = HashMap::new();
        let mut unique_rules = std::collections::HashSet::new();
        let mut categories = std::collections::HashSet::new();

        let mut error_count = 0;
        let mut warning_count = 0;
        let mut info_count = 0;

        for violation in &violations {
            // Group by category
            violations_by_category
                .entry(violation.category)
                .or_insert_with(Vec::new)
                .push(violation.clone());

            // Group by severity
            violations_by_severity
                .entry(violation.severity)
                .or_insert_with(Vec::new)
                .push(violation.clone());

            // Track unique rules
            unique_rules.insert(violation.rule_id.clone());

            // Track categories
            categories.insert(violation.category);

            // Count by severity
            match violation.severity {
                ViolationSeverity::Error => error_count += 1,
                ViolationSeverity::Warning => warning_count += 1,
                ViolationSeverity::Info => info_count += 1,
            }
        }

        let mut categories_with_violations: Vec<_> = categories.into_iter().collect();
        categories_with_violations.sort_by_key(|c| c.as_str());

        let summary = ViolationSummary {
            total_violations: violations.len(),
            error_count,
            warning_count,
            info_count,
            unique_rules_violated: unique_rules.len(),
            categories_with_violations,
        };

        ViolationReport {
            violations,
            violations_by_category,
            violations_by_severity,
            summary,
        }
    }

    /// Get violations by category
    pub fn get_violations_by_category(
        &self,
        category: ViolationCategory,
    ) -> Vec<&EnhancedComplianceViolation> {
        self.violations_by_category
            .get(&category)
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    /// Get violations by severity
    pub fn get_violations_by_severity(
        &self,
        severity: ViolationSeverity,
    ) -> Vec<&EnhancedComplianceViolation> {
        self.violations_by_severity
            .get(&severity)
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    /// Generate a detailed report
    pub fn generate_detailed_report(&self) -> String {
        let mut report = String::new();

        // Header
        report.push_str("=== Violation Report ===\n\n");

        // Summary
        report.push_str("Summary:\n");
        report.push_str(&format!(
            "  Total Violations: {}\n",
            self.summary.total_violations
        ));
        report.push_str(&format!("  Errors: {}\n", self.summary.error_count));
        report.push_str(&format!("  Warnings: {}\n", self.summary.warning_count));
        report.push_str(&format!("  Info: {}\n", self.summary.info_count));
        report.push_str(&format!(
            "  Unique Rules Violated: {}\n",
            self.summary.unique_rules_violated
        ));
        report.push('\n');

        // Violations by severity
        if !self.violations_by_severity.is_empty() {
            report.push_str("Violations by Severity:\n\n");

            for severity in &[
                ViolationSeverity::Error,
                ViolationSeverity::Warning,
                ViolationSeverity::Info,
            ] {
                if let Some(violations) = self.violations_by_severity.get(severity) {
                    if !violations.is_empty() {
                        report.push_str(&format!("{}s ({}):\n", severity, violations.len()));
                        for violation in violations {
                            report.push_str(&violation.format());
                            report.push('\n');
                        }
                    }
                }
            }
        }

        // Violations by category
        if !self.violations_by_category.is_empty() {
            report.push_str("\nViolations by Category:\n\n");

            for category in &self.summary.categories_with_violations {
                if let Some(violations) = self.violations_by_category.get(category) {
                    report.push_str(&format!("{} ({}):\n", category, violations.len()));
                    for violation in violations {
                        report.push_str(&format!(
                            "  - {}: {}\n",
                            violation.rule_name, violation.message
                        ));
                    }
                    report.push('\n');
                }
            }
        }

        report
    }

    /// Generate a summary report
    pub fn generate_summary_report(&self) -> String {
        let mut report = String::new();

        report.push_str("=== Violation Summary ===\n\n");
        report.push_str(&format!(
            "Total Violations: {}\n",
            self.summary.total_violations
        ));
        report.push_str(&format!("  Errors: {}\n", self.summary.error_count));
        report.push_str(&format!("  Warnings: {}\n", self.summary.warning_count));
        report.push_str(&format!("  Info: {}\n", self.summary.info_count));
        report.push_str(&format!(
            "Unique Rules Violated: {}\n",
            self.summary.unique_rules_violated
        ));

        if !self.summary.categories_with_violations.is_empty() {
            report.push_str("\nCategories with Violations:\n");
            for category in &self.summary.categories_with_violations {
                let count = self
                    .violations_by_category
                    .get(category)
                    .map(|v| v.len())
                    .unwrap_or(0);
                report.push_str(&format!("  - {}: {}\n", category, count));
            }
        }

        report
    }

    /// Export violations as JSON
    pub fn export_as_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.violations)
    }
}

/// Result of compliance validation
#[derive(Debug, Clone)]
pub struct ComplianceResult {
    /// Whether the project is compliant
    pub is_compliant: bool,

    /// Violations found
    pub violations: Vec<ComplianceViolation>,

    /// Warnings found
    pub warnings: Vec<ComplianceViolation>,
}

impl ComplianceResult {
    /// Get all violations and warnings
    pub fn all_issues(&self) -> Vec<&ComplianceViolation> {
        let mut issues = Vec::new();
        issues.extend(self.violations.iter());
        issues.extend(self.warnings.iter());
        issues
    }

    /// Generate a report
    pub fn generate_report(&self) -> String {
        let mut report = String::new();

        if self.is_compliant {
            report.push_str("✓ Project is compliant with all standards\n");
        } else {
            report.push_str("✗ Project has compliance violations\n\n");

            if !self.violations.is_empty() {
                report.push_str("Violations:\n");
                for violation in &self.violations {
                    report.push_str(&format!(
                        "  - {}: {}\n",
                        violation.rule_name, violation.message
                    ));
                    report.push_str(&format!("    Remediation: {}\n", violation.remediation));
                }
                report.push('\n');
            }
        }

        if !self.warnings.is_empty() {
            report.push_str("Warnings:\n");
            for warning in &self.warnings {
                report.push_str(&format!("  - {}: {}\n", warning.rule_name, warning.message));
                report.push_str(&format!("    Remediation: {}\n", warning.remediation));
            }
        }

        report
    }
}
