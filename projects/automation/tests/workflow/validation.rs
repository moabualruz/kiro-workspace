#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_rule_id() {
        let id = ValidationRuleId::new("rule-001".to_string());
        assert_eq!(id.to_string(), "rule-001");
    }

    #[test]
    fn test_location_creation() {
        let loc = Location::new("main.rs".to_string());
        assert_eq!(loc.file, "main.rs");
        assert_eq!(loc.line, None);
        assert_eq!(loc.column, None);

        let loc_with_pos = Location::with_position("main.rs".to_string(), 10, 5);
        assert_eq!(loc_with_pos.line, Some(10));
        assert_eq!(loc_with_pos.column, Some(5));
    }

    #[test]
    fn test_correction_suggestion() {
        let suggestion = CorrectionSuggestion::new(
            "sugg-001".to_string(),
            "Add semicolon".to_string(),
            "Missing semicolon at end of statement".to_string(),
            SuggestionCategory::SyntaxFix,
        )
        .with_fix("let x = 5;".to_string())
        .with_confidence(0.95)
        .auto_applicable();

        assert_eq!(suggestion.title, "Add semicolon");
        assert_eq!(suggestion.confidence, 0.95);
        assert!(suggestion.auto_applicable);
        assert_eq!(suggestion.fix, Some("let x = 5;".to_string()));
    }

    #[test]
    fn test_validation_error() {
        let error = ValidationError::new(
            "E001".to_string(),
            Severity::Error,
            "Syntax error".to_string(),
        )
        .with_location(Location::with_position("main.rs".to_string(), 10, 5));

        assert_eq!(error.code, "E001");
        assert_eq!(error.severity, Severity::Error);
        assert!(error.location.is_some());
    }

    #[test]
    fn test_validation_result_status_update() {
        let result = ValidationResult::success("1.0.0".to_string());
        assert_eq!(result.status, ValidationStatus::Success);

        let result = result.add_warning(ValidationWarning::new(
            "W001".to_string(),
            "Warning message".to_string(),
        ));
        assert_eq!(result.status, ValidationStatus::Warning);

        let result = result.add_error(ValidationError::new(
            "E001".to_string(),
            Severity::Error,
            "Error message".to_string(),
        ));
        assert_eq!(result.status, ValidationStatus::Error);
    }

    #[test]
    fn test_validation_result_is_valid() {
        let result = ValidationResult::success("1.0.0".to_string());
        assert!(result.is_valid());

        let result = result.add_warning(ValidationWarning::new(
            "W001".to_string(),
            "Warning".to_string(),
        ));
        assert!(result.is_valid()); // Warnings don't make it invalid

        let result = result.add_error(ValidationError::new(
            "E001".to_string(),
            Severity::Error,
            "Error".to_string(),
        ));
        assert!(!result.is_valid()); // Errors make it invalid
    }

    #[test]
    fn test_validation_rule_registry() {
        let mut registry = ValidationRuleRegistry::new();

        let rule1 = ValidationRule::new(
            ValidationRuleId::new("rule-001".to_string()),
            "Syntax Check".to_string(),
            ValidationCategory::Syntax,
            Severity::Error,
            "Check syntax".to_string(),
        );

        let rule2 = ValidationRule::new(
            ValidationRuleId::new("rule-002".to_string()),
            "Style Check".to_string(),
            ValidationCategory::Quality,
            Severity::Warning,
            "Check style".to_string(),
        );

        registry.register(rule1);
        registry.register(rule2);

        assert_eq!(registry.total_rules(), 2);
        assert_eq!(registry.enabled_count(), 2);

        let syntax_rules = registry.rules_by_category(ValidationCategory::Syntax);
        assert_eq!(syntax_rules.len(), 1);

        let error_rules = registry.rules_by_severity(Severity::Error);
        assert_eq!(error_rules.len(), 1);
    }

    #[test]
    fn test_auto_applicable_suggestions() {
        let mut result = ValidationResult::success("1.0.0".to_string());

        let sugg1 = CorrectionSuggestion::new(
            "sugg-001".to_string(),
            "Fix 1".to_string(),
            "Description".to_string(),
            SuggestionCategory::SyntaxFix,
        )
        .with_confidence(0.95)
        .auto_applicable();

        let sugg2 = CorrectionSuggestion::new(
            "sugg-002".to_string(),
            "Fix 2".to_string(),
            "Description".to_string(),
            SuggestionCategory::PatternFix,
        )
        .with_confidence(0.5);

        result = result.add_suggestion(sugg1).add_suggestion(sugg2);

        let auto_applicable = result.auto_applicable_suggestions();
        assert_eq!(auto_applicable.len(), 1);
    }
}

