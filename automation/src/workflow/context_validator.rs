use crate::workflow::context::{ContextItem, ContextValidationResult, ContextValidator};
use chrono::Utc;
use std::collections::HashSet;

/// Default context validator implementation
pub struct DefaultContextValidator {
    /// Maximum age of context in days before it's considered stale
    max_age_days: i64,
    /// Minimum required context items for completeness
    min_items: usize,
}

impl DefaultContextValidator {
    /// Create a new default context validator
    pub fn new(max_age_days: i64, min_items: usize) -> Self {
        Self {
            max_age_days,
            min_items,
        }
    }

    /// Create with default settings
    pub fn default() -> Self {
        Self {
            max_age_days: 30,
            min_items: 1,
        }
    }
}

impl ContextValidator for DefaultContextValidator {
    fn validate(&self, items: &[ContextItem]) -> ContextValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check for empty context
        if items.is_empty() {
            warnings.push("No context items found".to_string());
        }

        // Validate each item
        for item in items {
            // Check for empty content
            if item.content.trim().is_empty() {
                errors.push(format!(
                    "Context item {:?} has empty content",
                    item.metadata.file_path
                ));
            }

            // Check for duplicate items
            let duplicates = items
                .iter()
                .filter(|i| i.metadata.file_path == item.metadata.file_path)
                .count();
            if duplicates > 1 {
                errors.push(format!(
                    "Duplicate context item: {:?}",
                    item.metadata.file_path
                ));
            }
        }

        // Validate consistency
        let consistency_errors = self.validate_consistency(items);
        errors.extend(consistency_errors);

        // Validate compliance
        let compliance_errors = self.validate_compliance(items);
        errors.extend(compliance_errors);

        // Validate freshness
        let freshness_warnings = self.validate_freshness(items);
        warnings.extend(freshness_warnings);

        // Calculate completeness score
        let completeness_score = self.validate_completeness(items);

        let is_valid = errors.is_empty();

        ContextValidationResult {
            is_valid,
            errors,
            warnings,
            completeness_score,
        }
    }

    fn validate_completeness(&self, items: &[ContextItem]) -> f32 {
        if items.is_empty() {
            return 0.0_f32;
        }

        let mut score: f32 = 0.0;

        // Check for required context types
        let has_business = items
            .iter()
            .any(|i| i.metadata.file_path.to_string_lossy().contains("business"));
        let has_domain = items
            .iter()
            .any(|i| i.metadata.file_path.to_string_lossy().contains("domain"));
        let has_technical = items
            .iter()
            .any(|i| i.metadata.file_path.to_string_lossy().contains("technical"));

        if has_business {
            score += 0.25;
        }
        if has_domain {
            score += 0.25;
        }
        if has_technical {
            score += 0.25;
        }

        // Check for minimum items
        if items.len() >= self.min_items {
            score += 0.25;
        }

        score.min(1.0_f32)
    }

    fn validate_consistency(&self, items: &[ContextItem]) -> Vec<String> {
        let mut errors = Vec::new();

        // Check for conflicting content
        let mut seen_content = HashSet::new();
        for item in items {
            let content_hash = format!("{:?}", item.content.len());
            if seen_content.contains(&content_hash) {
                errors.push(format!(
                    "Potentially duplicate content in {:?}",
                    item.metadata.file_path
                ));
            }
            seen_content.insert(content_hash);
        }

        // Check for contradictory statements (simple heuristic)
        let all_content = items
            .iter()
            .map(|i| i.content.to_lowercase())
            .collect::<Vec<_>>()
            .join(" ");

        if all_content.contains("must not") && all_content.contains("must") {
            // This is a simple heuristic and may produce false positives
            // In a real implementation, this would be more sophisticated
        }

        errors
    }

    fn validate_freshness(&self, items: &[ContextItem]) -> Vec<String> {
        let mut warnings = Vec::new();
        let now = Utc::now();

        for item in items {
            let age = now.signed_duration_since(item.metadata.last_modified);
            if age.num_days() > self.max_age_days {
                warnings.push(format!(
                    "Context item {:?} is {} days old (max: {} days)",
                    item.metadata.file_path,
                    age.num_days(),
                    self.max_age_days
                ));
            }
        }

        warnings
    }

    fn validate_compliance(&self, items: &[ContextItem]) -> Vec<String> {
        let mut errors = Vec::new();

        // Check for compliance-related content
        for item in items {
            let content_lower = item.content.to_lowercase();

            // Check for sensitive data patterns
            if content_lower.contains("password")
                || content_lower.contains("secret")
                || content_lower.contains("key")
            {
                errors.push(format!(
                    "Context item {:?} may contain sensitive data (password/secret/key)",
                    item.metadata.file_path
                ));
            }

            // Check for PII patterns
            if content_lower.contains("ssn") || content_lower.contains("social security") {
                errors.push(format!(
                    "Context item {:?} may contain PII (SSN)",
                    item.metadata.file_path
                ));
            }
        }

        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::context::{ContextMetadata, ContextType};
    use std::path::PathBuf;

    fn create_test_item(content: &str, file_name: &str) -> ContextItem {
        ContextItem {
            metadata: ContextMetadata {
                context_type: ContextType::Business,
                file_path: PathBuf::from(file_name),
                created_at: Utc::now(),
                last_modified: Utc::now(),
                source: "test".to_string(),
                version: "1.0.0".to_string(),
            },
            content: content.to_string(),
            parsed: None,
        }
    }

    #[test]
    fn test_validator_creation() {
        let validator = DefaultContextValidator::new(30, 1);
        assert_eq!(validator.max_age_days, 30);
        assert_eq!(validator.min_items, 1);
    }

    #[test]
    fn test_validate_empty_context() {
        let validator = DefaultContextValidator::default();
        let result = validator.validate(&[]);
        assert!(result.is_valid);
        assert!(!result.warnings.is_empty());
    }

    #[test]
    fn test_validate_with_content() {
        let validator = DefaultContextValidator::default();
        let item = create_test_item("Business requirements", "requirements.md");
        let result = validator.validate(&[item]);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_empty_content() {
        let validator = DefaultContextValidator::default();
        let item = create_test_item("", "empty.md");
        let result = validator.validate(&[item]);
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_completeness_score() {
        let validator = DefaultContextValidator::default();

        let empty_result = validator.validate_completeness(&[]);
        assert_eq!(empty_result, 0.0);

        let item = create_test_item("content", "business/requirements.md");
        let partial_result = validator.validate_completeness(&[item]);
        assert!(partial_result > 0.0);
    }

    #[test]
    fn test_validate_compliance_sensitive_data() {
        let validator = DefaultContextValidator::default();
        let item = create_test_item("Database password: secret123", "config.md");
        let errors = validator.validate_compliance(&[item]);
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_validate_compliance_pii() {
        let validator = DefaultContextValidator::default();
        let item = create_test_item("User SSN: 123-45-6789", "user.md");
        let errors = validator.validate_compliance(&[item]);
        assert!(!errors.is_empty());
    }
}
