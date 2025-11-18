//! Compliance validator implementation
//!
//! This module provides the compliance validator that validates code and operations
//! against compliance requirements.

use super::compliance::*;
use crate::governance::GovernanceError;
use chrono::Utc;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// Compliance validator
pub struct ComplianceValidator {
    /// Registered compliance requirements
    requirements: Arc<RwLock<HashMap<String, ComplianceRequirement>>>,

    /// Validation cache
    cache: Arc<RwLock<HashMap<String, ValidationResult>>>,
}

impl ComplianceValidator {
    /// Create a new compliance validator
    pub fn new() -> Self {
        Self {
            requirements: Arc::new(RwLock::new(HashMap::new())),
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a compliance requirement
    pub fn register_requirement(
        &self,
        requirement: ComplianceRequirement,
    ) -> Result<(), GovernanceError> {
        let mut reqs = self.requirements.write();
        reqs.insert(requirement.id.clone(), requirement);
        self.invalidate_cache();
        Ok(())
    }

    /// Register multiple compliance requirements
    pub fn register_requirements(
        &self,
        requirements: Vec<ComplianceRequirement>,
    ) -> Result<(), GovernanceError> {
        for req in requirements {
            self.register_requirement(req)?;
        }
        Ok(())
    }

    /// Get a compliance requirement by ID
    pub fn get_requirement(
        &self,
        id: &str,
    ) -> Result<Option<ComplianceRequirement>, GovernanceError> {
        let reqs = self.requirements.read();
        Ok(reqs.get(id).cloned())
    }

    /// List all compliance requirements
    pub fn list_requirements(&self) -> Result<Vec<ComplianceRequirement>, GovernanceError> {
        let reqs = self.requirements.read();
        Ok(reqs.values().cloned().collect())
    }

    /// Find requirements matching criteria
    pub fn find_requirements(
        &self,
        criteria: RequirementCriteria,
    ) -> Result<Vec<ComplianceRequirement>, GovernanceError> {
        let reqs = self.requirements.read();
        let mut results = Vec::new();

        for req in reqs.values() {
            if !req.enabled {
                continue;
            }

            if let Some(ref category) = criteria.category {
                if req.category != *category {
                    continue;
                }
            }

            if let Some(ref severity) = criteria.severity {
                if req.severity != *severity {
                    continue;
                }
            }

            if let Some(ref search) = criteria.search {
                let search_lower = search.to_lowercase();
                if !req.name.to_lowercase().contains(&search_lower)
                    && !req.description.to_lowercase().contains(&search_lower)
                {
                    continue;
                }
            }

            results.push(req.clone());
        }

        Ok(results)
    }

    /// Get requirements for a specific context
    pub fn get_requirements_for_context(
        &self,
        context: &ComplianceContext,
    ) -> Result<Vec<ComplianceRequirement>, GovernanceError> {
        let reqs = self.requirements.read();
        let mut results = Vec::new();

        for req in reqs.values() {
            if !req.enabled {
                continue;
            }

            // Check if requirement applies to this context
            if self.applies_to_context(req, context) {
                results.push(req.clone());
            }
        }

        Ok(results)
    }

    /// Validate code against compliance requirements
    pub fn validate_code(
        &self,
        code: &str,
        _language: &str,
        context: &ComplianceContext,
    ) -> Result<ValidationResult, GovernanceError> {
        let start = std::time::Instant::now();
        let mut violations = Vec::new();
        let mut warnings = Vec::new();

        // Get applicable requirements
        let requirements = self.get_requirements_for_context(context)?;

        // Validate against each requirement
        for req in requirements {
            for criterion in &req.criteria {
                if self.validate_criterion(code, criterion, &req)? {
                    // Criterion passed
                } else {
                    // Criterion failed - create violation
                    let violation = ComplianceViolation {
                        id: format!("viol-{}", Uuid::new_v4()),
                        requirement_id: req.id.clone(),
                        violation_type: criterion.criterion.clone(),
                        severity: req.severity.clone(),
                        location: ViolationLocation {
                            file: context.file_path.clone().unwrap_or_default(),
                            line: None,
                            column: None,
                            entity: context.entity.clone(),
                        },
                        description: format!("Violation of requirement: {}", req.name),
                        evidence: code.to_string(),
                        impact: format!("Code does not meet requirement: {}", req.name),
                        remediation: req.remediation.clone(),
                        detected_at: Utc::now(),
                    };

                    if req.severity == ComplianceSeverity::Critical
                        || req.severity == ComplianceSeverity::High
                    {
                        violations.push(violation);
                    } else {
                        warnings.push(ComplianceWarning {
                            message: format!("Warning: {}", req.name),
                            severity: req.severity.clone(),
                            location: Some(ViolationLocation {
                                file: context.file_path.clone().unwrap_or_default(),
                                line: None,
                                column: None,
                                entity: context.entity.clone(),
                            }),
                        });
                    }
                }
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        let passed = violations.is_empty();

        Ok(ValidationResult {
            violations,
            warnings,
            passed,
            timestamp: Utc::now(),
            duration_ms,
        })
    }

    /// Get violations from a validation result
    pub fn get_violations(&self, result: &ValidationResult) -> Vec<ComplianceViolation> {
        result.violations.clone()
    }

    /// Get remediation for a violation
    pub fn get_remediation(
        &self,
        violation: &ComplianceViolation,
    ) -> Result<RemediationGuide, GovernanceError> {
        Ok(violation.remediation.clone())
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
                .or_insert_with(Vec::new)
                .push(violation.clone());

            by_severity
                .entry(format!("{:?}", violation.severity))
                .or_insert_with(Vec::new)
                .push(violation.clone());

            by_location
                .entry(violation.location.file.clone())
                .or_insert_with(Vec::new)
                .push(violation.clone());

            by_type
                .entry(violation.violation_type.clone())
                .or_insert_with(Vec::new)
                .push(violation.clone());
        }

        GroupedViolations {
            by_requirement,
            by_severity,
            by_location,
            by_type,
        }
    }

    /// Calculate compliance metrics
    pub fn calculate_metrics(&self, result: &ValidationResult) -> ComplianceMetrics {
        let mut critical = 0;
        let mut high = 0;
        let mut medium = 0;
        let mut low = 0;

        for violation in &result.violations {
            match violation.severity {
                ComplianceSeverity::Critical => critical += 1,
                ComplianceSeverity::High => high += 1,
                ComplianceSeverity::Medium => medium += 1,
                ComplianceSeverity::Low => low += 1,
                ComplianceSeverity::Info => {}
            }
        }

        let total_violations = result.violations.len();
        let compliance_rate = if total_violations == 0 { 100.0 } else { 0.0 };
        let violation_rate = (total_violations as f64 / 1000.0) * 1000.0;

        ComplianceMetrics {
            total_violations,
            critical,
            high,
            medium,
            low,
            compliance_rate,
            violation_rate,
        }
    }

    /// Invalidate the validation cache
    pub fn invalidate_cache(&self) {
        let mut cache = self.cache.write();
        cache.clear();
    }

    // Private helper methods

    /// Check if a requirement applies to a context
    fn applies_to_context(
        &self,
        requirement: &ComplianceRequirement,
        context: &ComplianceContext,
    ) -> bool {
        match &requirement.scope.applies_to {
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
        _requirement: &ComplianceRequirement,
    ) -> Result<bool, GovernanceError> {
        // Simple validation: check if validation rule is present in code
        // In a real implementation, this would use a rules engine
        if criterion.validation_rule.is_empty() {
            return Ok(true);
        }

        // For now, just check if the rule pattern appears in the code
        Ok(code.contains(&criterion.validation_rule))
    }
}

impl Default for ComplianceValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validator_creation() {
        let validator = ComplianceValidator::new();
        assert!(validator.list_requirements().unwrap().is_empty());
    }

    #[test]
    fn test_register_requirement() {
        let validator = ComplianceValidator::new();
        let req = ComplianceRequirement {
            id: "req-001".to_string(),
            name: "Test Requirement".to_string(),
            description: "A test requirement".to_string(),
            category: ComplianceCategory::Security,
            severity: ComplianceSeverity::High,
            scope: RequirementScope {
                applies_to: ScopeType::AllProjects,
                project_types: vec![],
                entity_types: vec![],
            },
            criteria: vec![],
            enforcement: EnforcementPolicy {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
            },
            remediation: RemediationGuide {
                steps: vec![],
                examples: vec![],
                effort_estimate: "unknown".to_string(),
                auto_fixable: false,
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        validator.register_requirement(req.clone()).unwrap();
        let requirements = validator.list_requirements().unwrap();
        assert_eq!(requirements.len(), 1);
        assert_eq!(requirements[0].id, "req-001");
    }

    #[test]
    fn test_find_requirements() {
        let validator = ComplianceValidator::new();
        let req = ComplianceRequirement {
            id: "req-001".to_string(),
            name: "Security Requirement".to_string(),
            description: "A security requirement".to_string(),
            category: ComplianceCategory::Security,
            severity: ComplianceSeverity::Critical,
            scope: RequirementScope {
                applies_to: ScopeType::AllProjects,
                project_types: vec![],
                entity_types: vec![],
            },
            criteria: vec![],
            enforcement: EnforcementPolicy {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
            },
            remediation: RemediationGuide {
                steps: vec![],
                examples: vec![],
                effort_estimate: "unknown".to_string(),
                auto_fixable: false,
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        validator.register_requirement(req).unwrap();

        let criteria = RequirementCriteria {
            category: Some(ComplianceCategory::Security),
            severity: None,
            project_type: None,
            entity_type: None,
            search: None,
        };

        let results = validator.find_requirements(criteria).unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_calculate_metrics() {
        let result = ValidationResult {
            violations: vec![ComplianceViolation {
                id: "v1".to_string(),
                requirement_id: "r1".to_string(),
                violation_type: "test".to_string(),
                severity: ComplianceSeverity::Critical,
                location: ViolationLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                    entity: None,
                },
                description: "test".to_string(),
                evidence: "test".to_string(),
                impact: "test".to_string(),
                remediation: RemediationGuide {
                    steps: vec![],
                    examples: vec![],
                    effort_estimate: "unknown".to_string(),
                    auto_fixable: false,
                },
                detected_at: Utc::now(),
            }],
            warnings: vec![],
            passed: false,
            timestamp: Utc::now(),
            duration_ms: 100,
        };

        let validator = ComplianceValidator::new();
        let metrics = validator.calculate_metrics(&result);
        assert_eq!(metrics.total_violations, 1);
        assert_eq!(metrics.critical, 1);
    }
}
