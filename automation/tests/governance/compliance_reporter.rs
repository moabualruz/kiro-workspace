#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_format_violation() {
        let violation = ComplianceViolation {
            id: "viol-001".to_string(),
            requirement_id: "req-001".to_string(),
            violation_type: "missing_auth".to_string(),
            severity: ComplianceSeverity::Critical,
            location: ViolationLocation {
                file: "src/api.rs".to_string(),
                line: Some(42),
                column: Some(5),
                entity: Some("get_users".to_string()),
            },
            description: "Missing authentication".to_string(),
            evidence: "fn get_users() {}".to_string(),
            impact: "Unauthorized access".to_string(),
            remediation: RemediationGuide {
                steps: vec!["Add auth guard".to_string()],
                examples: vec![CodeExample {
                    language: "rust".to_string(),
                    code: "#[get(\"/users\")]\nfn get_users() {}".to_string(),
                }],
                effort_estimate: "10 minutes".to_string(),
                auto_fixable: true,
            },
            detected_at: Utc::now(),
        };

        let formatted = ComplianceViolationReporter::format_violation(&violation);
        assert!(formatted.contains("COMPLIANCE VIOLATION"));
        assert!(formatted.contains("viol-001"));
        assert!(formatted.contains("Critical"));
    }

    #[test]
    fn test_format_summary() {
        let result = ValidationResult {
            violations: vec![],
            warnings: vec![],
            passed: true,
            timestamp: Utc::now(),
            duration_ms: 100,
        };

        let summary = ComplianceViolationReporter::format_summary(&result);
        assert!(summary.contains("COMPLIANCE SUMMARY"));
        assert!(summary.contains("100.0%"));
    }

    #[test]
    fn test_format_json() {
        let result = ValidationResult {
            violations: vec![],
            warnings: vec![],
            passed: true,
            timestamp: Utc::now(),
            duration_ms: 100,
        };

        let json = ComplianceViolationReporter::format_json(&result);
        assert_eq!(json["status"], "passed");
        assert_eq!(json["duration_ms"], 100);
    }
}

