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

