//! Violation detection and reporting for standards compliance
//!
//! This module provides violation detection for standards violations,
//! violation reporting with guidance, and violation aggregation and categorization.

use super::compliance::*;
use crate::governance::GovernanceError;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Violation detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationDetectionResult {
    /// Detected violations
    pub violations: Vec<ComplianceViolation>,
    /// Whether detection passed (no violations)
    pub passed: bool,
    /// Detection timestamp
    pub timestamp: chrono::DateTime<Utc>,
    /// Detection duration in milliseconds
    pub duration_ms: u64,
}

/// Violation detector
pub struct ViolationDetector {
    /// Registered standards
    standards: std::sync::Arc<parking_lot::RwLock<HashMap<String, ComplianceRequirement>>>,
}

impl ViolationDetector {
    /// Create a new violation detector
    pub fn new() -> Self {
        Self {
            standards: std::sync::Arc::new(parking_lot::RwLock::new(HashMap::new())),
        }
    }

    /// Register a standard for violation detection
    pub fn register_standard(
        &self,
        standard: ComplianceRequirement,
    ) -> Result<(), GovernanceError> {
        let mut standards = self.standards.write();
        standards.insert(standard.id.clone(), standard);
        Ok(())
    }

    /// Detect violations in code
    pub fn detect_violations(
        &self,
        code: &str,
        file_path: &str,
        context: &ComplianceContext,
    ) -> Result<ViolationDetectionResult, GovernanceError> {
        let start = std::time::Instant::now();
        let mut violations = Vec::new();

        let standards = self.standards.read();

        // Check each standard
        for standard in standards.values() {
            if !standard.enabled {
                continue;
            }

            // Check if standard applies to this context
            if !self.applies_to_context(standard, context) {
                continue;
            }

            // Check each criterion
            for criterion in &standard.criteria {
                if !self.validate_criterion(code, criterion)? {
                    // Violation detected
                    let mut location = ViolationLocation {
                        file: file_path.to_string(),
                        line: None,
                        column: None,
                        entity: context.entity.clone(),
                    };

                    let violation = ComplianceViolation {
                        id: format!("viol-{}", Uuid::new_v4()),
                        requirement_id: standard.id.clone(),
                        violation_type: criterion.criterion.clone(),
                        severity: standard.severity.clone(),
                        location,
                        description: format!("Violation of standard: {}", standard.name),
                        evidence: code.to_string(),
                        impact: format!("Code does not meet requirement: {}", standard.name),
                        remediation: standard.remediation.clone(),
                        detected_at: Utc::now(),
                    };

                    violations.push(violation);
                }
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        let passed = violations.is_empty();

        Ok(ViolationDetectionResult {
            violations,
            passed,
            timestamp: Utc::now(),
            duration_ms,
        })
    }

    /// Group violations by various criteria
    pub fn group_violations(&self, violations: &[ComplianceViolation]) -> GroupedViolations {
        let mut by_requirement: HashMap<String, Vec<ComplianceViolation>> = HashMap::new();
        let mut by_severity: HashMap<String, Vec<ComplianceViolation>> = HashMap::new();
        let mut by_location: HashMap<String, Vec<ComplianceViolation>> = HashMap::new();
        let mut by_type: HashMap<String, Vec<ComplianceViolation>> = HashMap::new();

        for violation in violations {
            by_requirement
                .entry(violation.requirement_id.clone())
                .or_default()
                .push(violation.clone());

            by_severity
                .entry(format!("{:?}", violation.severity))
                .or_default()
                .push(violation.clone());

            by_location
                .entry(violation.location.file.clone())
                .or_default()
                .push(violation.clone());

            by_type
                .entry(violation.violation_type.clone())
                .or_default()
                .push(violation.clone());
        }

        GroupedViolations {
            by_requirement,
            by_severity,
            by_location,
            by_type,
        }
    }

    /// Generate a violation report
    pub fn generate_report(&self, violations: &[ComplianceViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut report = String::new();
        report.push_str("=== Standards Violation Report ===\n\n");

        // Summary
        let critical_count = violations
            .iter()
            .filter(|v| v.severity == ComplianceSeverity::Critical)
            .count();
        let high_count = violations
            .iter()
            .filter(|v| v.severity == ComplianceSeverity::High)
            .count();
        let medium_count = violations
            .iter()
            .filter(|v| v.severity == ComplianceSeverity::Medium)
            .count();
        let low_count = violations
            .iter()
            .filter(|v| v.severity == ComplianceSeverity::Low)
            .count();

        report.push_str(&format!(
            "Summary: {} total violations\n",
            violations.len()
        ));
        report.push_str(&format!("  Critical: {}\n", critical_count));
        report.push_str(&format!("  High: {}\n", high_count));
        report.push_str(&format!("  Medium: {}\n", medium_count));
        report.push_str(&format!("  Low: {}\n\n", low_count));

        // Group by severity
        let grouped = self.group_violations(violations);

        // Report by severity
        report.push_str("Violations by Severity:\n");
        report.push_str("----------------------\n\n");

        for (severity, viols) in &grouped.by_severity {
            report.push_str(&format!("{} ({}):\n", severity, viols.len()));
            for (idx, violation) in viols.iter().enumerate() {
                report.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.requirement_id,
                    violation.description
                ));
                report.push_str(&format!(
                    "     Location: {}",
                    violation.location.file
                ));
                if let Some(line) = violation.location.line {
                    report.push_str(&format!(":{}", line));
                }
                if let Some(column) = violation.location.column {
                    report.push_str(&format!(":{}", column));
                }
                report.push_str("\n");

                if let Some(entity) = &violation.location.entity {
                    report.push_str(&format!("     Entity: {}\n", entity));
                }

                report.push_str(&format!("     Impact: {}\n", violation.impact));
                report.push_str(&format!(
                    "     Remediation: {}\n\n",
                    violation.remediation.steps.join("; ")
                ));
            }
        }

        report
    }

    /// Generate remediation guidance for violations
    pub fn generate_remediation_guidance(&self, violations: &[ComplianceViolation]) -> String {
        if violations.is_empty() {
            return "No violations to remediate.".to_string();
        }

        let mut guidance = String::new();
        guidance.push_str("=== Remediation Guidance ===\n\n");

        let grouped = self.group_violations(violations);

        for (standard_id, viols) in &grouped.by_requirement {
            guidance.push_str(&format!("Standard: {}\n", standard_id));
            guidance.push_str(&format!("Violations: {}\n\n", viols.len()));

            for violation in viols {
                guidance.push_str(&format!("Violation: {}\n", violation.description));
                guidance.push_str("Remediation Steps:\n");

                for (idx, step) in violation.remediation.steps.iter().enumerate() {
                    guidance.push_str(&format!("  {}. {}\n", idx + 1, step));
                }

                if !violation.remediation.examples.is_empty() {
                    guidance.push_str("Examples:\n");
                    for example in &violation.remediation.examples {
                        guidance.push_str(&format!("  - {} ({})\n", example.code, example.language));
                    }
                }

                guidance.push_str(&format!(
                    "Effort Estimate: {}\n",
                    violation.remediation.effort_estimate
                ));
                guidance.push_str(&format!(
                    "Auto-fixable: {}\n\n",
                    violation.remediation.auto_fixable
                ));
            }
        }

        guidance
    }

    // Private helper methods

    /// Check if a standard applies to a context
    fn applies_to_context(
        &self,
        standard: &ComplianceRequirement,
        context: &ComplianceContext,
    ) -> bool {
        match &standard.scope.applies_to {
            ScopeType::AllProjects => true,
            ScopeType::SpecificProjects(projects) => {
                if let Some(ref project) = context.project {
                    projects.contains(project)
                } else {
                    false
                }
            }
            ScopeType::SpecificEntities(entities) => {
                if let Some(ref entity) = context.entity {
                    entities.contains(entity)
                } else {
                    false
                }
            }
        }
    }

    /// Validate a single criterion
    fn validate_criterion(
        &self,
        code: &str,
        criterion: &ComplianceCriterion,
    ) -> Result<bool, GovernanceError> {
        // Simple validation: check if validation rule is present in code
        if criterion.validation_rule.is_empty() {
            return Ok(true);
        }

        // Check if the rule pattern appears in the code
        Ok(code.contains(&criterion.validation_rule))
    }
}

impl Default for ViolationDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_standard() -> ComplianceRequirement {
        ComplianceRequirement {
            id: "std-001".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: ComplianceCategory::Security,
            severity: ComplianceSeverity::High,
            scope: RequirementScope {
                applies_to: ScopeType::AllProjects,
                project_types: vec![],
                entity_types: vec![],
            },
            criteria: vec![ComplianceCriterion {
                criterion: "test-rule".to_string(),
                measurable: true,
                validation_rule: "required_pattern".to_string(),
                auto_fixable: false,
            }],
            enforcement: EnforcementPolicy {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
            },
            remediation: RemediationGuide {
                steps: vec!["Step 1".to_string(), "Step 2".to_string()],
                examples: vec![CodeExample {
                    language: "rust".to_string(),
                    code: "let x = 5;".to_string(),
                }],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        }
    }

    #[test]
    fn test_detector_creation() {
        let detector = ViolationDetector::new();
        assert_eq!(detector.standards.read().len(), 0);
    }

    #[test]
    fn test_register_standard() {
        let detector = ViolationDetector::new();
        let standard = create_test_standard();

        detector.register_standard(standard.clone()).unwrap();
        assert_eq!(detector.standards.read().len(), 1);
    }

    #[test]
    fn test_detect_violations() {
        let detector = ViolationDetector::new();
        let standard = create_test_standard();
        detector.register_standard(standard).unwrap();

        let context = ComplianceContext {
            project: Some("test-project".to_string()),
            project_type: None,
            entity: Some("test_entity".to_string()),
            entity_type: None,
            operation: None,
            file_path: Some("test.rs".to_string()),
            code: None,
            language: None,
        };

        // Code without required pattern should have violation
        let result = detector
            .detect_violations("let x = 5;", "test.rs", &context)
            .unwrap();
        assert!(!result.passed);
        assert_eq!(result.violations.len(), 1);

        // Code with required pattern should pass
        let result = detector
            .detect_violations("required_pattern let x = 5;", "test.rs", &context)
            .unwrap();
        assert!(result.passed);
        assert_eq!(result.violations.len(), 0);
    }

    #[test]
    fn test_group_violations() {
        let detector = ViolationDetector::new();

        let violation1 = ComplianceViolation {
            id: "v1".to_string(),
            requirement_id: "std-001".to_string(),
            violation_type: "rule-1".to_string(),
            severity: ComplianceSeverity::Critical,
            location: ViolationLocation {
                file: "file1.rs".to_string(),
                line: None,
                column: None,
                entity: None,
            },
            description: "Violation 1".to_string(),
            evidence: "code".to_string(),
            impact: "impact".to_string(),
            remediation: RemediationGuide {
                steps: vec![],
                examples: vec![],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            detected_at: Utc::now(),
        };

        let violation2 = ComplianceViolation {
            id: "v2".to_string(),
            requirement_id: "std-002".to_string(),
            violation_type: "rule-2".to_string(),
            severity: ComplianceSeverity::High,
            location: ViolationLocation {
                file: "file2.rs".to_string(),
                line: None,
                column: None,
                entity: None,
            },
            description: "Violation 2".to_string(),
            evidence: "code".to_string(),
            impact: "impact".to_string(),
            remediation: RemediationGuide {
                steps: vec![],
                examples: vec![],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            detected_at: Utc::now(),
        };

        let grouped = detector.group_violations(&[violation1, violation2]);

        assert_eq!(grouped.by_requirement.len(), 2);
        assert_eq!(grouped.by_severity.len(), 2);
        assert_eq!(grouped.by_location.len(), 2);
        assert_eq!(grouped.by_type.len(), 2);
    }

    #[test]
    fn test_generate_report() {
        let detector = ViolationDetector::new();

        let violation = ComplianceViolation {
            id: "v1".to_string(),
            requirement_id: "std-001".to_string(),
            violation_type: "test-rule".to_string(),
            severity: ComplianceSeverity::Critical,
            location: ViolationLocation {
                file: "test.rs".to_string(),
                line: Some(42),
                column: None,
                entity: None,
            },
            description: "Test violation".to_string(),
            evidence: "code".to_string(),
            impact: "Test impact".to_string(),
            remediation: RemediationGuide {
                steps: vec!["Fix it".to_string()],
                examples: vec![],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            detected_at: Utc::now(),
        };

        let report = detector.generate_report(&[violation]);
        assert!(report.contains("Standards Violation Report"));
        assert!(report.contains("1 total violations"));
        assert!(report.contains("Critical: 1"));
    }

    #[test]
    fn test_generate_remediation_guidance() {
        let detector = ViolationDetector::new();

        let violation = ComplianceViolation {
            id: "v1".to_string(),
            requirement_id: "std-001".to_string(),
            violation_type: "test-rule".to_string(),
            severity: ComplianceSeverity::High,
            location: ViolationLocation {
                file: "test.rs".to_string(),
                line: None,
                column: None,
                entity: None,
            },
            description: "Test violation".to_string(),
            evidence: "code".to_string(),
            impact: "Test impact".to_string(),
            remediation: RemediationGuide {
                steps: vec!["Step 1".to_string(), "Step 2".to_string()],
                examples: vec![CodeExample {
                    language: "rust".to_string(),
                    code: "let x = 5;".to_string(),
                }],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            detected_at: Utc::now(),
        };

        let guidance = detector.generate_remediation_guidance(&[violation]);
        assert!(guidance.contains("Remediation Guidance"));
        assert!(guidance.contains("Step 1"));
        assert!(guidance.contains("rust"));
    }

    #[test]
    fn test_empty_violations() {
        let detector = ViolationDetector::new();

        let report = detector.generate_report(&[]);
        assert_eq!(report, "No violations detected.");

        let guidance = detector.generate_remediation_guidance(&[]);
        assert_eq!(guidance, "No violations to remediate.");
    }
}
