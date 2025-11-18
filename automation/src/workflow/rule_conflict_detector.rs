//! Rule Conflict Detector
//!
//! Detects conflicts between workspace rules including:
//! - Governance rule conflicts
//! - Validation rule conflicts
//! - Naming convention conflicts
//! - Policy conflicts

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Rule conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleConflict {
    /// Conflict type
    pub conflict_type: ConflictType,
    /// Severity level
    pub severity: ConflictSeverity,
    /// First conflicting rule
    pub rule_1: String,
    /// Second conflicting rule
    pub rule_2: String,
    /// Description of the conflict
    pub description: String,
    /// Suggested resolution
    pub resolution: String,
    /// Timestamp when conflict was detected
    pub detected_at: String,
}

/// Types of rule conflicts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictType {
    /// Governance rules conflict
    GovernanceConflict,
    /// Validation rules conflict
    ValidationConflict,
    /// Naming convention conflict
    NamingConflict,
    /// Policy conflict
    PolicyConflict,
    /// Precedence conflict
    PrecedenceConflict,
    /// Scope conflict
    ScopeConflict,
}

impl std::fmt::Display for ConflictType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConflictType::GovernanceConflict => write!(f, "Governance Conflict"),
            ConflictType::ValidationConflict => write!(f, "Validation Conflict"),
            ConflictType::NamingConflict => write!(f, "Naming Conflict"),
            ConflictType::PolicyConflict => write!(f, "Policy Conflict"),
            ConflictType::PrecedenceConflict => write!(f, "Precedence Conflict"),
            ConflictType::ScopeConflict => write!(f, "Scope Conflict"),
        }
    }
}

/// Conflict severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ConflictSeverity {
    /// Low priority conflict
    Low,
    /// Medium priority conflict
    Medium,
    /// High priority conflict
    High,
    /// Critical conflict
    Critical,
}

impl std::fmt::Display for ConflictSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConflictSeverity::Low => write!(f, "Low"),
            ConflictSeverity::Medium => write!(f, "Medium"),
            ConflictSeverity::High => write!(f, "High"),
            ConflictSeverity::Critical => write!(f, "Critical"),
        }
    }
}

/// Rule conflict detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictDetectionResult {
    /// Timestamp of detection
    pub timestamp: String,
    /// Conflicts found
    pub conflicts: Vec<RuleConflict>,
    /// Total conflicts count
    pub total_conflicts: usize,
    /// Critical conflicts count
    pub critical_count: usize,
    /// High priority conflicts count
    pub high_count: usize,
    /// Detection passed (no critical/high conflicts)
    pub passed: bool,
    /// Execution time in milliseconds
    pub execution_time_ms: u64,
}

impl ConflictDetectionResult {
    /// Create a new conflict detection result
    pub fn new() -> Self {
        ConflictDetectionResult {
            timestamp: Local::now().to_rfc3339(),
            conflicts: Vec::new(),
            total_conflicts: 0,
            critical_count: 0,
            high_count: 0,
            passed: true,
            execution_time_ms: 0,
        }
    }

    /// Add a conflict to the result
    pub fn add_conflict(&mut self, conflict: RuleConflict) {
        match conflict.severity {
            ConflictSeverity::Critical => {
                self.critical_count += 1;
                self.passed = false;
            }
            ConflictSeverity::High => {
                self.high_count += 1;
                self.passed = false;
            }
            _ => {}
        }
        self.total_conflicts += 1;
        self.conflicts.push(conflict);
    }
}

impl Default for ConflictDetectionResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Governance rule conflict detector
pub struct GovernanceRuleConflictDetector;

impl GovernanceRuleConflictDetector {
    /// Detect governance rule conflicts
    pub fn detect_conflicts(
        governance_rules: &HashMap<String, serde_json::Value>,
    ) -> Vec<RuleConflict> {
        let mut conflicts = Vec::new();

        // Extract rules
        let mut rules = Vec::new();
        for (rule_id, rule_value) in governance_rules {
            if let Some(rule_obj) = rule_value.as_object() {
                rules.push((rule_id.clone(), rule_obj.clone()));
            }
        }

        // Check for conflicting rules
        for i in 0..rules.len() {
            for j in (i + 1)..rules.len() {
                let (rule_1_id, rule_1) = &rules[i];
                let (rule_2_id, rule_2) = &rules[j];

                // Check if rules have conflicting conditions
                if let (Some(condition_1), Some(condition_2)) = (
                    rule_1.get("condition").and_then(|v| v.as_str()),
                    rule_2.get("condition").and_then(|v| v.as_str()),
                ) {
                    if Self::are_conditions_conflicting(condition_1, condition_2) {
                        // Check if rules have conflicting actions
                        if let (Some(action_1), Some(action_2)) = (
                            rule_1.get("action").and_then(|v| v.as_str()),
                            rule_2.get("action").and_then(|v| v.as_str()),
                        ) {
                            if Self::are_actions_conflicting(action_1, action_2) {
                                conflicts.push(RuleConflict {
                                    conflict_type: ConflictType::GovernanceConflict,
                                    severity: ConflictSeverity::High,
                                    rule_1: rule_1_id.clone(),
                                    rule_2: rule_2_id.clone(),
                                    description: format!(
                                        "Governance rules '{}' and '{}' have conflicting conditions and actions",
                                        rule_1_id, rule_2_id
                                    ),
                                    resolution: format!(
                                        "Review and reconcile rules '{}' and '{}'",
                                        rule_1_id, rule_2_id
                                    ),
                                    detected_at: Local::now().to_rfc3339(),
                                });
                            }
                        }
                    }
                }
            }
        }

        conflicts
    }

    /// Check if two conditions are conflicting
    fn are_conditions_conflicting(condition_1: &str, condition_2: &str) -> bool {
        // Simplified conflict detection - in production would use more sophisticated logic
        condition_1.contains("allow") && condition_2.contains("deny")
            || condition_1.contains("deny") && condition_2.contains("allow")
    }

    /// Check if two actions are conflicting
    fn are_actions_conflicting(action_1: &str, action_2: &str) -> bool {
        // Simplified conflict detection
        (action_1.contains("block") && action_2.contains("allow"))
            || (action_1.contains("allow") && action_2.contains("block"))
    }
}

/// Validation rule conflict detector
pub struct ValidationRuleConflictDetector;

impl ValidationRuleConflictDetector {
    /// Detect validation rule conflicts
    pub fn detect_conflicts(
        validation_rules: &HashMap<String, serde_json::Value>,
    ) -> Vec<RuleConflict> {
        let mut conflicts = Vec::new();

        // Extract rules
        let mut rules = Vec::new();
        for (rule_id, rule_value) in validation_rules {
            if let Some(rule_obj) = rule_value.as_object() {
                rules.push((rule_id.clone(), rule_obj.clone()));
            }
        }

        // Check for conflicting validation rules
        for i in 0..rules.len() {
            for j in (i + 1)..rules.len() {
                let (rule_1_id, rule_1) = &rules[i];
                let (rule_2_id, rule_2) = &rules[j];

                // Check if rules apply to same field
                if let (Some(field_1), Some(field_2)) = (
                    rule_1.get("field").and_then(|v| v.as_str()),
                    rule_2.get("field").and_then(|v| v.as_str()),
                ) {
                    if field_1 == field_2 {
                        // Check if validation constraints conflict
                        if let (Some(constraint_1), Some(constraint_2)) = (
                            rule_1.get("constraint").and_then(|v| v.as_str()),
                            rule_2.get("constraint").and_then(|v| v.as_str()),
                        ) {
                            if Self::are_constraints_conflicting(constraint_1, constraint_2) {
                                conflicts.push(RuleConflict {
                                    conflict_type: ConflictType::ValidationConflict,
                                    severity: ConflictSeverity::Medium,
                                    rule_1: rule_1_id.clone(),
                                    rule_2: rule_2_id.clone(),
                                    description: format!(
                                        "Validation rules '{}' and '{}' have conflicting constraints on field '{}'",
                                        rule_1_id, rule_2_id, field_1
                                    ),
                                    resolution: format!(
                                        "Reconcile validation constraints for field '{}'",
                                        field_1
                                    ),
                                    detected_at: Local::now().to_rfc3339(),
                                });
                            }
                        }
                    }
                }
            }
        }

        conflicts
    }

    /// Check if two constraints are conflicting
    fn are_constraints_conflicting(constraint_1: &str, constraint_2: &str) -> bool {
        // Simplified conflict detection
        (constraint_1.contains("required") && constraint_2.contains("optional"))
            || (constraint_1.contains("optional") && constraint_2.contains("required"))
    }
}

/// Naming convention conflict detector
pub struct NamingConventionConflictDetector;

impl NamingConventionConflictDetector {
    /// Detect naming convention conflicts
    pub fn detect_conflicts(
        naming_rules: &HashMap<String, serde_json::Value>,
    ) -> Vec<RuleConflict> {
        let mut conflicts = Vec::new();

        // Extract naming rules
        let mut rules = Vec::new();
        for (rule_id, rule_value) in naming_rules {
            if let Some(rule_obj) = rule_value.as_object() {
                rules.push((rule_id.clone(), rule_obj.clone()));
            }
        }

        // Check for conflicting naming rules
        for i in 0..rules.len() {
            for j in (i + 1)..rules.len() {
                let (rule_1_id, rule_1) = &rules[i];
                let (rule_2_id, rule_2) = &rules[j];

                // Check if rules apply to same entity type
                if let (Some(entity_type_1), Some(entity_type_2)) = (
                    rule_1.get("entity_type").and_then(|v| v.as_str()),
                    rule_2.get("entity_type").and_then(|v| v.as_str()),
                ) {
                    if entity_type_1 == entity_type_2 {
                        // Check if naming patterns conflict
                        if let (Some(pattern_1), Some(pattern_2)) = (
                            rule_1.get("pattern").and_then(|v| v.as_str()),
                            rule_2.get("pattern").and_then(|v| v.as_str()),
                        ) {
                            if Self::are_patterns_conflicting(pattern_1, pattern_2) {
                                conflicts.push(RuleConflict {
                                    conflict_type: ConflictType::NamingConflict,
                                    severity: ConflictSeverity::Medium,
                                    rule_1: rule_1_id.clone(),
                                    rule_2: rule_2_id.clone(),
                                    description: format!(
                                        "Naming rules '{}' and '{}' have conflicting patterns for '{}'",
                                        rule_1_id, rule_2_id, entity_type_1
                                    ),
                                    resolution: format!(
                                        "Standardize naming pattern for '{}'",
                                        entity_type_1
                                    ),
                                    detected_at: Local::now().to_rfc3339(),
                                });
                            }
                        }
                    }
                }
            }
        }

        conflicts
    }

    /// Check if two naming patterns are conflicting
    fn are_patterns_conflicting(pattern_1: &str, pattern_2: &str) -> bool {
        // Simplified conflict detection
        (pattern_1.contains("snake_case") && pattern_2.contains("kebab-case"))
            || (pattern_1.contains("kebab-case") && pattern_2.contains("snake_case"))
            || (pattern_1.contains("camelCase") && pattern_2.contains("PascalCase"))
            || (pattern_1.contains("PascalCase") && pattern_2.contains("camelCase"))
    }
}

/// Policy conflict detector
pub struct PolicyConflictDetector;

impl PolicyConflictDetector {
    /// Detect policy conflicts
    pub fn detect_conflicts(policies: &HashMap<String, serde_json::Value>) -> Vec<RuleConflict> {
        let mut conflicts = Vec::new();

        // Extract policies
        let mut policy_list = Vec::new();
        for (policy_id, policy_value) in policies {
            if let Some(policy_obj) = policy_value.as_object() {
                policy_list.push((policy_id.clone(), policy_obj.clone()));
            }
        }

        // Check for conflicting policies
        for i in 0..policy_list.len() {
            for j in (i + 1)..policy_list.len() {
                let (policy_1_id, policy_1) = &policy_list[i];
                let (policy_2_id, policy_2) = &policy_list[j];

                // Check if policies have conflicting requirements
                if let (Some(requirement_1), Some(requirement_2)) = (
                    policy_1.get("requirement").and_then(|v| v.as_str()),
                    policy_2.get("requirement").and_then(|v| v.as_str()),
                ) {
                    if Self::are_requirements_conflicting(requirement_1, requirement_2) {
                        conflicts.push(RuleConflict {
                            conflict_type: ConflictType::PolicyConflict,
                            severity: ConflictSeverity::High,
                            rule_1: policy_1_id.clone(),
                            rule_2: policy_2_id.clone(),
                            description: format!(
                                "Policies '{}' and '{}' have conflicting requirements",
                                policy_1_id, policy_2_id
                            ),
                            resolution: format!(
                                "Reconcile policy requirements between '{}' and '{}'",
                                policy_1_id, policy_2_id
                            ),
                            detected_at: Local::now().to_rfc3339(),
                        });
                    }
                }
            }
        }

        conflicts
    }

    /// Check if two requirements are conflicting
    fn are_requirements_conflicting(requirement_1: &str, requirement_2: &str) -> bool {
        // Simplified conflict detection
        (requirement_1.contains("must") && requirement_2.contains("must not"))
            || (requirement_1.contains("must not") && requirement_2.contains("must"))
    }
}

/// Rule conflict detector
pub struct RuleConflictDetector;

impl RuleConflictDetector {
    /// Run comprehensive rule conflict detection
    pub fn detect_conflicts(
        governance_rules: &HashMap<String, serde_json::Value>,
        validation_rules: &HashMap<String, serde_json::Value>,
        naming_rules: &HashMap<String, serde_json::Value>,
        policies: &HashMap<String, serde_json::Value>,
    ) -> ConflictDetectionResult {
        let start = std::time::Instant::now();
        let mut result = ConflictDetectionResult::new();

        // Detect governance rule conflicts
        let governance_conflicts =
            GovernanceRuleConflictDetector::detect_conflicts(governance_rules);
        for conflict in governance_conflicts {
            result.add_conflict(conflict);
        }

        // Detect validation rule conflicts
        let validation_conflicts =
            ValidationRuleConflictDetector::detect_conflicts(validation_rules);
        for conflict in validation_conflicts {
            result.add_conflict(conflict);
        }

        // Detect naming convention conflicts
        let naming_conflicts = NamingConventionConflictDetector::detect_conflicts(naming_rules);
        for conflict in naming_conflicts {
            result.add_conflict(conflict);
        }

        // Detect policy conflicts
        let policy_conflicts = PolicyConflictDetector::detect_conflicts(policies);
        for conflict in policy_conflicts {
            result.add_conflict(conflict);
        }

        result.execution_time_ms = start.elapsed().as_millis() as u64;
        result
    }

    /// Detect conflicts for specific rule categories
    pub fn detect_conflicts_for_categories(
        governance_rules: &HashMap<String, serde_json::Value>,
        validation_rules: &HashMap<String, serde_json::Value>,
        naming_rules: &HashMap<String, serde_json::Value>,
        policies: &HashMap<String, serde_json::Value>,
        categories: &[&str],
    ) -> ConflictDetectionResult {
        let start = std::time::Instant::now();
        let mut result = ConflictDetectionResult::new();

        for category in categories {
            match *category {
                "governance" => {
                    let conflicts =
                        GovernanceRuleConflictDetector::detect_conflicts(governance_rules);
                    for conflict in conflicts {
                        result.add_conflict(conflict);
                    }
                }
                "validation" => {
                    let conflicts =
                        ValidationRuleConflictDetector::detect_conflicts(validation_rules);
                    for conflict in conflicts {
                        result.add_conflict(conflict);
                    }
                }
                "naming" => {
                    let conflicts =
                        NamingConventionConflictDetector::detect_conflicts(naming_rules);
                    for conflict in conflicts {
                        result.add_conflict(conflict);
                    }
                }
                "policy" => {
                    let conflicts = PolicyConflictDetector::detect_conflicts(policies);
                    for conflict in conflicts {
                        result.add_conflict(conflict);
                    }
                }
                _ => {}
            }
        }

        result.execution_time_ms = start.elapsed().as_millis() as u64;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_conflict_creation() {
        let conflict = RuleConflict {
            conflict_type: ConflictType::GovernanceConflict,
            severity: ConflictSeverity::High,
            rule_1: "rule-1".to_string(),
            rule_2: "rule-2".to_string(),
            description: "Test conflict".to_string(),
            resolution: "Fix it".to_string(),
            detected_at: Local::now().to_rfc3339(),
        };

        assert_eq!(conflict.conflict_type, ConflictType::GovernanceConflict);
        assert_eq!(conflict.severity, ConflictSeverity::High);
    }

    #[test]
    fn test_conflict_detection_result_add_conflict() {
        let mut result = ConflictDetectionResult::new();
        let conflict = RuleConflict {
            conflict_type: ConflictType::PolicyConflict,
            severity: ConflictSeverity::Critical,
            rule_1: "policy-1".to_string(),
            rule_2: "policy-2".to_string(),
            description: "Conflict".to_string(),
            resolution: "Resolve".to_string(),
            detected_at: Local::now().to_rfc3339(),
        };

        result.add_conflict(conflict);

        assert_eq!(result.total_conflicts, 1);
        assert_eq!(result.critical_count, 1);
        assert!(!result.passed);
    }

    #[test]
    fn test_governance_rule_conflict_detector() {
        let mut rules = HashMap::new();
        let mut rule_1 = serde_json::Map::new();
        rule_1.insert("condition".to_string(), serde_json::json!("allow"));
        rule_1.insert("action".to_string(), serde_json::json!("block"));
        rules.insert("rule-1".to_string(), serde_json::json!(rule_1));

        let mut rule_2 = serde_json::Map::new();
        rule_2.insert("condition".to_string(), serde_json::json!("deny"));
        rule_2.insert("action".to_string(), serde_json::json!("allow"));
        rules.insert("rule-2".to_string(), serde_json::json!(rule_2));

        let conflicts = GovernanceRuleConflictDetector::detect_conflicts(&rules);
        assert!(!conflicts.is_empty());
    }

    #[test]
    fn test_conflict_severity_ordering() {
        assert!(ConflictSeverity::Low < ConflictSeverity::Medium);
        assert!(ConflictSeverity::Medium < ConflictSeverity::High);
        assert!(ConflictSeverity::High < ConflictSeverity::Critical);
    }

    #[test]
    fn test_conflict_type_display() {
        assert_eq!(
            ConflictType::GovernanceConflict.to_string(),
            "Governance Conflict"
        );
        assert_eq!(ConflictType::PolicyConflict.to_string(), "Policy Conflict");
    }
}
