//! Security enforcer implementation
//!
//! This module provides the security enforcer that validates operations against
//! security constraints and detects violations.

use super::security::*;
use crate::governance::GovernanceError;
use chrono::Utc;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// Security enforcer that validates operations against security constraints
pub struct SecurityEnforcer {
    /// Registered security constraints
    constraints: Arc<RwLock<HashMap<String, SecurityConstraint>>>,

    /// Security events log
    events: Arc<RwLock<Vec<SecurityEvent>>>,

    /// Validation cache
    cache: Arc<RwLock<HashMap<String, SecurityValidationResult>>>,
}

impl SecurityEnforcer {
    /// Create a new security enforcer
    pub fn new() -> Self {
        Self {
            constraints: Arc::new(RwLock::new(HashMap::new())),
            events: Arc::new(RwLock::new(Vec::new())),
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a security constraint
    pub fn register_constraint(
        &self,
        constraint: SecurityConstraint,
    ) -> Result<(), GovernanceError> {
        let mut constraints = self.constraints.write();
        constraints.insert(constraint.id.clone(), constraint);
        self.invalidate_cache();
        Ok(())
    }

    /// Register multiple security constraints
    pub fn register_constraints(
        &self,
        constraints: Vec<SecurityConstraint>,
    ) -> Result<(), GovernanceError> {
        for constraint in constraints {
            self.register_constraint(constraint)?;
        }
        Ok(())
    }

    /// Get a security constraint by ID
    pub fn get_constraint(&self, id: &str) -> Result<Option<SecurityConstraint>, GovernanceError> {
        let constraints = self.constraints.read();
        Ok(constraints.get(id).cloned())
    }

    /// List all security constraints
    pub fn list_constraints(&self) -> Result<Vec<SecurityConstraint>, GovernanceError> {
        let constraints = self.constraints.read();
        Ok(constraints.values().cloned().collect())
    }

    /// Find constraints matching criteria
    pub fn find_constraints(
        &self,
        criteria: ConstraintCriteria,
    ) -> Result<Vec<SecurityConstraint>, GovernanceError> {
        let constraints = self.constraints.read();
        let mut results = Vec::new();

        for constraint in constraints.values() {
            if !constraint.enabled {
                continue;
            }

            if let Some(ref constraint_type) = criteria.constraint_type {
                if constraint.constraint_type != *constraint_type {
                    continue;
                }
            }

            if let Some(ref severity) = criteria.severity {
                if constraint.severity != *severity {
                    continue;
                }
            }

            if let Some(ref search) = criteria.search {
                let search_lower = search.to_lowercase();
                if !constraint.name.to_lowercase().contains(&search_lower)
                    && !constraint
                        .description
                        .to_lowercase()
                        .contains(&search_lower)
                {
                    continue;
                }
            }

            results.push(constraint.clone());
        }

        Ok(results)
    }

    /// Get constraints for a specific context
    pub fn get_constraints_for_context(
        &self,
        context: &SecurityContext,
    ) -> Result<Vec<SecurityConstraint>, GovernanceError> {
        let constraints = self.constraints.read();
        let mut results = Vec::new();

        for constraint in constraints.values() {
            if !constraint.enabled {
                continue;
            }

            // Check if constraint applies to this context
            if self.applies_to_context(constraint, context) {
                results.push(constraint.clone());
            }
        }

        Ok(results)
    }

    /// Validate an operation against security constraints
    pub fn validate_operation(
        &self,
        context: &SecurityContext,
    ) -> Result<SecurityValidationResult, GovernanceError> {
        let start = std::time::Instant::now();
        let mut violations = Vec::new();
        let mut warnings = Vec::new();

        // Get applicable constraints
        let constraints = self.get_constraints_for_context(context)?;

        // Validate against each constraint
        for constraint in constraints {
            for rule in &constraint.rules {
                if !rule.enabled {
                    continue;
                }

                if self.evaluate_rule(rule, context)? {
                    // Rule matched - apply action
                    match &rule.action.action_type {
                        SecurityActionType::Deny => {
                            let violation = SecurityViolation {
                                id: format!("sv-{}", Uuid::new_v4()),
                                constraint_id: constraint.id.clone(),
                                violation_type: rule.id.clone(),
                                severity: constraint.severity.clone(),
                                location: ViolationLocation {
                                    file: context.file_path.clone().unwrap_or_default(),
                                    line: None,
                                    column: None,
                                    entity: context.entity.clone(),
                                },
                                description: format!(
                                    "Security constraint violated: {}",
                                    constraint.name
                                ),
                                evidence: format!("Operation: {}", context.operation),
                                impact: format!(
                                    "Operation blocked by constraint: {}",
                                    constraint.name
                                ),
                                remediation: constraint.enforcement.remediation.clone(),
                                detected_at: Utc::now(),
                            };
                            violations.push(violation);
                        }
                        SecurityActionType::Warn => {
                            warnings.push(SecurityWarning {
                                message: format!("Security warning: {}", constraint.name),
                                severity: constraint.severity.clone(),
                                location: Some(ViolationLocation {
                                    file: context.file_path.clone().unwrap_or_default(),
                                    line: None,
                                    column: None,
                                    entity: context.entity.clone(),
                                }),
                            });
                        }
                        SecurityActionType::Log => {
                            self.log_security_event(
                                SecurityEventType::ConstraintViolation,
                                constraint.severity.clone(),
                                context,
                                OperationResult::Success,
                            )?;
                        }
                        SecurityActionType::RequireApproval => {
                            self.log_security_event(
                                SecurityEventType::ApprovalRequired,
                                constraint.severity.clone(),
                                context,
                                OperationResult::PendingApproval,
                            )?;
                        }
                        _ => {}
                    }
                }
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        let passed = violations.is_empty();

        // Log the validation event
        if !passed {
            self.log_security_event(
                SecurityEventType::OperationBlocked,
                SecuritySeverity::High,
                context,
                OperationResult::Blocked,
            )?;
        }

        Ok(SecurityValidationResult {
            violations,
            warnings,
            passed,
            timestamp: Utc::now(),
            duration_ms,
        })
    }

    /// Validate access control for a context
    pub fn validate_access_control(
        &self,
        context: &SecurityContext,
    ) -> Result<SecurityValidationResult, GovernanceError> {
        let start = std::time::Instant::now();
        let mut violations = Vec::new();

        // Check role-based access control
        let allowed_roles = self.get_allowed_roles_for_operation(&context.operation)?;
        if !allowed_roles.contains(&context.role) {
            violations.push(SecurityViolation {
                id: format!("sv-{}", Uuid::new_v4()),
                constraint_id: "access-control".to_string(),
                violation_type: "unauthorized_role".to_string(),
                severity: SecuritySeverity::Critical,
                location: ViolationLocation {
                    file: context.file_path.clone().unwrap_or_default(),
                    line: None,
                    column: None,
                    entity: context.entity.clone(),
                },
                description: format!(
                    "Role '{}' not authorized for operation '{}'",
                    context.role, context.operation
                ),
                evidence: format!(
                    "Actor: {}, Role: {}, Operation: {}",
                    context.actor, context.role, context.operation
                ),
                impact: "Access denied".to_string(),
                remediation: "Contact administrator to request access".to_string(),
                detected_at: Utc::now(),
            });

            self.log_security_event(
                SecurityEventType::AccessDenied,
                SecuritySeverity::Critical,
                context,
                OperationResult::Blocked,
            )?;
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        let passed = violations.is_empty();

        Ok(SecurityValidationResult {
            violations,
            warnings: vec![],
            passed,
            timestamp: Utc::now(),
            duration_ms,
        })
    }

    /// Validate resource boundaries
    pub fn validate_resource_boundaries(
        &self,
        context: &SecurityContext,
    ) -> Result<SecurityValidationResult, GovernanceError> {
        let start = std::time::Instant::now();
        let mut violations = Vec::new();

        // Check if resource is within allowed boundaries
        if let Some(ref resource) = context.resource {
            if !self.is_resource_allowed(resource, context)? {
                violations.push(SecurityViolation {
                    id: format!("sv-{}", Uuid::new_v4()),
                    constraint_id: "resource-boundary".to_string(),
                    violation_type: "resource_out_of_bounds".to_string(),
                    severity: SecuritySeverity::Critical,
                    location: ViolationLocation {
                        file: context.file_path.clone().unwrap_or_default(),
                        line: None,
                        column: None,
                        entity: context.entity.clone(),
                    },
                    description: format!("Resource '{}' is outside allowed boundaries", resource),
                    evidence: format!("Resource: {}", resource),
                    impact: "Access denied - resource boundary violation".to_string(),
                    remediation: "Ensure resource is within workspace boundaries".to_string(),
                    detected_at: Utc::now(),
                });

                self.log_security_event(
                    SecurityEventType::OperationBlocked,
                    SecuritySeverity::Critical,
                    context,
                    OperationResult::Blocked,
                )?;
            }
        }

        let duration_ms = start.elapsed().as_millis() as u64;
        let passed = violations.is_empty();

        Ok(SecurityValidationResult {
            violations,
            warnings: vec![],
            passed,
            timestamp: Utc::now(),
            duration_ms,
        })
    }

    /// Get violations from a validation result
    pub fn get_violations(&self, result: &SecurityValidationResult) -> Vec<SecurityViolation> {
        result.violations.clone()
    }

    /// Group violations by various criteria
    pub fn group_violations(&self, violations: &[SecurityViolation]) -> GroupedViolations {
        let mut by_constraint: HashMap<String, Vec<SecurityViolation>> = HashMap::new();
        let mut by_severity: HashMap<String, Vec<SecurityViolation>> = HashMap::new();
        let mut by_location: HashMap<String, Vec<SecurityViolation>> = HashMap::new();
        let mut by_type: HashMap<String, Vec<SecurityViolation>> = HashMap::new();

        for violation in violations {
            by_constraint
                .entry(violation.constraint_id.clone())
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
            by_constraint,
            by_severity,
            by_location,
            by_type,
        }
    }

    /// Calculate security metrics
    pub fn calculate_metrics(&self, result: &SecurityValidationResult) -> SecurityMetrics {
        let mut critical = 0;
        let mut high = 0;
        let mut medium = 0;
        let mut low = 0;

        for violation in &result.violations {
            match violation.severity {
                SecuritySeverity::Critical => critical += 1,
                SecuritySeverity::High => high += 1,
                SecuritySeverity::Medium => medium += 1,
                SecuritySeverity::Low => low += 1,
            }
        }

        let total_violations = result.violations.len();
        let security_score = if total_violations == 0 {
            100.0
        } else {
            100.0
                - (critical as f64 * 10.0
                    + high as f64 * 5.0
                    + medium as f64 * 2.0
                    + low as f64 * 1.0)
                    .min(100.0)
        };
        let violation_rate = (total_violations as f64 / 1000.0) * 1000.0;

        SecurityMetrics {
            total_violations,
            critical,
            high,
            medium,
            low,
            security_score,
            violation_rate,
        }
    }

    /// Log a security event
    pub fn log_security_event(
        &self,
        event_type: SecurityEventType,
        severity: SecuritySeverity,
        context: &SecurityContext,
        result: OperationResult,
    ) -> Result<(), GovernanceError> {
        let event = SecurityEvent {
            id: format!("se-{}", Uuid::new_v4()),
            event_type,
            severity,
            actor: context.actor.clone(),
            operation: context.operation.clone(),
            resource: context.resource.clone(),
            result,
            details: context.metadata.clone(),
            timestamp: Utc::now(),
        };

        let mut events = self.events.write();
        events.push(event);
        Ok(())
    }

    /// Get security events
    pub fn get_events(&self) -> Result<Vec<SecurityEvent>, GovernanceError> {
        let events = self.events.read();
        Ok(events.clone())
    }

    /// Get security events for a specific actor
    pub fn get_events_for_actor(&self, actor: &str) -> Result<Vec<SecurityEvent>, GovernanceError> {
        let events = self.events.read();
        Ok(events
            .iter()
            .filter(|e| e.actor == actor)
            .cloned()
            .collect())
    }

    /// Get security events for a specific operation
    pub fn get_events_for_operation(
        &self,
        operation: &str,
    ) -> Result<Vec<SecurityEvent>, GovernanceError> {
        let events = self.events.read();
        Ok(events
            .iter()
            .filter(|e| e.operation == operation)
            .cloned()
            .collect())
    }

    /// Clear security events (for testing)
    pub fn clear_events(&self) -> Result<(), GovernanceError> {
        let mut events = self.events.write();
        events.clear();
        Ok(())
    }

    /// Invalidate the validation cache
    pub fn invalidate_cache(&self) {
        let mut cache = self.cache.write();
        cache.clear();
    }

    // Private helper methods

    /// Check if a constraint applies to a context
    fn applies_to_context(
        &self,
        constraint: &SecurityConstraint,
        context: &SecurityContext,
    ) -> bool {
        match &constraint.scope.applies_to {
            ScopeTarget::Global => true,
            ScopeTarget::SpecificProjects(projects) => {
                if let Some(ref project) = context.project {
                    projects.contains(project)
                } else {
                    false
                }
            }
            ScopeTarget::SpecificResources(resources) => {
                if let Some(ref resource) = context.resource {
                    resources.contains(resource)
                } else {
                    false
                }
            }
            ScopeTarget::SpecificOperations(operations) => operations.contains(&context.operation),
        }
    }

    /// Evaluate a security rule
    fn evaluate_rule(
        &self,
        rule: &SecurityRule,
        context: &SecurityContext,
    ) -> Result<bool, GovernanceError> {
        let field_value = self.get_context_field(context, &rule.condition.field)?;

        let matches = match rule.condition.operator {
            SecurityOperator::Equals => field_value == rule.condition.value,
            SecurityOperator::NotEquals => field_value != rule.condition.value,
            SecurityOperator::In => {
                let values: Vec<&str> = rule.condition.value.split(',').map(|s| s.trim()).collect();
                values.contains(&field_value.as_str())
            }
            SecurityOperator::NotIn => {
                let values: Vec<&str> = rule.condition.value.split(',').map(|s| s.trim()).collect();
                !values.contains(&field_value.as_str())
            }
            SecurityOperator::Contains => field_value.contains(&rule.condition.value),
            SecurityOperator::StartsWith => field_value.starts_with(&rule.condition.value),
            SecurityOperator::EndsWith => field_value.ends_with(&rule.condition.value),
            SecurityOperator::Matches => {
                // Simple regex matching
                field_value.contains(&rule.condition.value)
            }
        };

        Ok(matches)
    }

    /// Get a field value from context
    fn get_context_field(
        &self,
        context: &SecurityContext,
        field: &str,
    ) -> Result<String, GovernanceError> {
        match field {
            "operation" => Ok(context.operation.clone()),
            "actor" => Ok(context.actor.clone()),
            "role" => Ok(context.role.clone()),
            "resource" => Ok(context.resource.clone().unwrap_or_default()),
            "project" => Ok(context.project.clone().unwrap_or_default()),
            _ => Ok(String::new()),
        }
    }

    /// Get allowed roles for an operation
    fn get_allowed_roles_for_operation(
        &self,
        _operation: &str,
    ) -> Result<Vec<String>, GovernanceError> {
        // Default roles that can perform most operations
        Ok(vec![
            "administrator".to_string(),
            "architect".to_string(),
            "developer".to_string(),
        ])
    }

    /// Check if a resource is allowed
    fn is_resource_allowed(
        &self,
        resource: &str,
        _context: &SecurityContext,
    ) -> Result<bool, GovernanceError> {
        // Check if resource is within workspace boundaries
        // Resources should be under /projects/, /shared/, /templates/, etc.
        const ALLOWED_PREFIXES: &[&str] = &[
            "/projects/",
            "/shared/",
            "/templates/",
            "/boilerplates/",
            "/best-practices/",
            ".kiro/",
        ];

        Ok(ALLOWED_PREFIXES
            .iter()
            .any(|prefix| resource.starts_with(prefix)))
    }
}

impl Default for SecurityEnforcer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enforcer_creation() {
        let enforcer = SecurityEnforcer::new();
        assert!(enforcer.list_constraints().unwrap().is_empty());
    }

    #[test]
    fn test_register_constraint() {
        let enforcer = SecurityEnforcer::new();
        let constraint = SecurityConstraint {
            id: "sc-001".to_string(),
            name: "Test Constraint".to_string(),
            description: "A test constraint".to_string(),
            constraint_type: SecurityConstraintType::AccessControl,
            severity: SecuritySeverity::High,
            scope: ConstraintScope {
                applies_to: ScopeTarget::Global,
                project_types: vec![],
                resource_types: vec![],
                operations: vec![],
            },
            rules: vec![],
            enforcement: SecurityEnforcement {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
                remediation: "Fix the issue".to_string(),
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        enforcer.register_constraint(constraint.clone()).unwrap();
        let constraints = enforcer.list_constraints().unwrap();
        assert_eq!(constraints.len(), 1);
        assert_eq!(constraints[0].id, "sc-001");
    }

    #[test]
    fn test_validate_operation() {
        let enforcer = SecurityEnforcer::new();
        let context = SecurityContext {
            project: Some("test-project".to_string()),
            operation: "read_file".to_string(),
            actor: "user-123".to_string(),
            role: "developer".to_string(),
            resource: Some("/projects/test-project/file.rs".to_string()),
            file_path: None,
            entity: None,
            metadata: HashMap::new(),
        };

        let result = enforcer.validate_operation(&context).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn test_validate_access_control() {
        let enforcer = SecurityEnforcer::new();
        let context = SecurityContext {
            project: Some("test-project".to_string()),
            operation: "generate_code".to_string(),
            actor: "user-123".to_string(),
            role: "developer".to_string(),
            resource: None,
            file_path: None,
            entity: None,
            metadata: HashMap::new(),
        };

        let result = enforcer.validate_access_control(&context).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn test_validate_resource_boundaries() {
        let enforcer = SecurityEnforcer::new();
        let context = SecurityContext {
            project: Some("test-project".to_string()),
            operation: "read_file".to_string(),
            actor: "user-123".to_string(),
            role: "developer".to_string(),
            resource: Some("/projects/test-project/file.rs".to_string()),
            file_path: None,
            entity: None,
            metadata: HashMap::new(),
        };

        let result = enforcer.validate_resource_boundaries(&context).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn test_log_security_event() {
        let enforcer = SecurityEnforcer::new();
        let context = SecurityContext {
            project: Some("test-project".to_string()),
            operation: "read_file".to_string(),
            actor: "user-123".to_string(),
            role: "developer".to_string(),
            resource: None,
            file_path: None,
            entity: None,
            metadata: HashMap::new(),
        };

        enforcer
            .log_security_event(
                SecurityEventType::AccessAttempt,
                SecuritySeverity::Low,
                &context,
                OperationResult::Success,
            )
            .unwrap();

        let events = enforcer.get_events().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, SecurityEventType::AccessAttempt);
    }

    #[test]
    fn test_calculate_metrics() {
        let result = SecurityValidationResult {
            violations: vec![SecurityViolation {
                id: "sv-001".to_string(),
                constraint_id: "sc-001".to_string(),
                violation_type: "test".to_string(),
                severity: SecuritySeverity::Critical,
                location: ViolationLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                    entity: None,
                },
                description: "test".to_string(),
                evidence: "test".to_string(),
                impact: "test".to_string(),
                remediation: "test".to_string(),
                detected_at: Utc::now(),
            }],
            warnings: vec![],
            passed: false,
            timestamp: Utc::now(),
            duration_ms: 100,
        };

        let enforcer = SecurityEnforcer::new();
        let metrics = enforcer.calculate_metrics(&result);
        assert_eq!(metrics.total_violations, 1);
        assert_eq!(metrics.critical, 1);
        assert!(metrics.security_score < 100.0);
    }
}
