//! Generation Blocker
//!
//! Implements generation blocking logic based on standards violations.
//! Provides decision-making for whether to allow or block code generation.

use crate::standards::{
    EnforcementResult, StandardViolation, ValidationResult, ViolationSeverity,
};

/// Configuration for generation blocking behavior
#[derive(Debug, Clone)]
pub struct GenerationBlockerConfig {
    /// Block on critical violations
    pub block_on_critical: bool,

    /// Block on error violations
    pub block_on_error: bool,

    /// Block on warning violations
    pub block_on_warning: bool,

    /// Allow override with approval
    pub allow_override: bool,

    /// Maximum violations before blocking
    pub max_violations: Option<usize>,
}

impl Default for GenerationBlockerConfig {
    fn default() -> Self {
        Self {
            block_on_critical: true,
            block_on_error: true,
            block_on_warning: false,
            allow_override: true,
            max_violations: None,
        }
    }
}

/// Generation blocker for enforcing standards
pub struct GenerationBlocker {
    config: GenerationBlockerConfig,
}

impl GenerationBlocker {
    /// Create a new generation blocker
    pub fn new(config: GenerationBlockerConfig) -> Self {
        Self { config }
    }

    /// Create a generation blocker with default configuration
    pub fn default() -> Self {
        Self::new(GenerationBlockerConfig::default())
    }

    /// Check if generation should be blocked based on violations
    pub fn should_block(&self, violations: &[StandardViolation]) -> bool {
        // Check max violations limit
        if let Some(max) = self.config.max_violations {
            if violations.len() > max {
                return true;
            }
        }

        // Check for blocking violations
        for violation in violations {
            match violation.severity {
                ViolationSeverity::Critical if self.config.block_on_critical => return true,
                ViolationSeverity::Error if self.config.block_on_error => return true,
                ViolationSeverity::Warning if self.config.block_on_warning => return true,
                _ => {}
            }
        }

        false
    }

    /// Get blocking reason if generation should be blocked
    pub fn get_blocking_reason(&self, violations: &[StandardViolation]) -> Option<String> {
        if !self.should_block(violations) {
            return None;
        }

        let mut reasons = Vec::new();

        // Check max violations
        if let Some(max) = self.config.max_violations {
            if violations.len() > max {
                reasons.push(format!(
                    "Too many violations: {} (max: {})",
                    violations.len(),
                    max
                ));
            }
        }

        // Check for critical violations
        let critical_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Critical)
            .count();
        if critical_count > 0 && self.config.block_on_critical {
            reasons.push(format!("{} critical violations found", critical_count));
        }

        // Check for error violations
        let error_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Error)
            .count();
        if error_count > 0 && self.config.block_on_error {
            reasons.push(format!("{} error violations found", error_count));
        }

        // Check for warning violations
        let warning_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Warning)
            .count();
        if warning_count > 0 && self.config.block_on_warning {
            reasons.push(format!("{} warning violations found", warning_count));
        }

        if reasons.is_empty() {
            Some("Generation blocked due to standards violations".to_string())
        } else {
            Some(format!(
                "Generation blocked: {}",
                reasons.join("; ")
            ))
        }
    }

    /// Check if generation can be overridden
    pub fn can_override(&self) -> bool {
        self.config.allow_override
    }

    /// Create enforcement result based on blocking decision
    pub fn create_enforcement_result(
        &self,
        validation_result: &ValidationResult,
        error_message: String,
        suggestions: Vec<String>,
    ) -> EnforcementResult {
        if self.should_block(&validation_result.violations) {
            EnforcementResult::blocked(error_message, suggestions)
        } else if validation_result.has_warnings {
            EnforcementResult::warned(error_message, suggestions)
        } else {
            EnforcementResult::allowed(error_message)
        }
    }

    /// Get violation summary
    pub fn get_violation_summary(&self, violations: &[StandardViolation]) -> ViolationSummary {
        let critical_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Critical)
            .count();
        let error_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Error)
            .count();
        let warning_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Warning)
            .count();
        let info_count = violations
            .iter()
            .filter(|v| v.severity == ViolationSeverity::Info)
            .count();

        ViolationSummary {
            total: violations.len(),
            critical: critical_count,
            errors: error_count,
            warnings: warning_count,
            info: info_count,
            should_block: self.should_block(violations),
        }
    }
}

/// Summary of violations
#[derive(Debug, Clone)]
pub struct ViolationSummary {
    /// Total number of violations
    pub total: usize,

    /// Number of critical violations
    pub critical: usize,

    /// Number of error violations
    pub errors: usize,

    /// Number of warning violations
    pub warnings: usize,

    /// Number of info violations
    pub info: usize,

    /// Whether generation should be blocked
    pub should_block: bool,
}

impl ViolationSummary {
    /// Check if there are any violations
    pub fn has_violations(&self) -> bool {
        self.total > 0
    }

    /// Check if there are critical violations
    pub fn has_critical(&self) -> bool {
        self.critical > 0
    }

    /// Check if there are error violations
    pub fn has_errors(&self) -> bool {
        self.errors > 0
    }

    /// Check if there are warning violations
    pub fn has_warnings(&self) -> bool {
        self.warnings > 0
    }

    /// Get formatted summary string
    pub fn to_string(&self) -> String {
        format!(
            "Violations: {} total ({} critical, {} errors, {} warnings, {} info)",
            self.total, self.critical, self.errors, self.warnings, self.info
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::CodeLocation;

    fn create_test_violation(severity: ViolationSeverity) -> StandardViolation {
        let location = CodeLocation::new(
            "test.rs".to_string(),
            1,
            1,
            "test code".to_string(),
        );
        StandardViolation::new(
            "test-standard".to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            severity,
            location,
            "Test violation".to_string(),
            "test snippet".to_string(),
        )
    }

    #[test]
    fn test_blocker_creation() {
        let blocker = GenerationBlocker::default();
        assert!(blocker.config.block_on_critical);
        assert!(blocker.config.block_on_error);
        assert!(!blocker.config.block_on_warning);
    }

    #[test]
    fn test_should_block_on_critical() {
        let blocker = GenerationBlocker::default();
        let violations = vec![create_test_violation(ViolationSeverity::Critical)];

        assert!(blocker.should_block(&violations));
    }

    #[test]
    fn test_should_not_block_on_warning() {
        let blocker = GenerationBlocker::default();
        let violations = vec![create_test_violation(ViolationSeverity::Warning)];

        assert!(!blocker.should_block(&violations));
    }

    #[test]
    fn test_should_block_on_warning_if_configured() {
        let config = GenerationBlockerConfig {
            block_on_warning: true,
            ..Default::default()
        };
        let blocker = GenerationBlocker::new(config);
        let violations = vec![create_test_violation(ViolationSeverity::Warning)];

        assert!(blocker.should_block(&violations));
    }

    #[test]
    fn test_get_blocking_reason() {
        let blocker = GenerationBlocker::default();
        let violations = vec![
            create_test_violation(ViolationSeverity::Critical),
            create_test_violation(ViolationSeverity::Error),
        ];

        let reason = blocker.get_blocking_reason(&violations);
        assert!(reason.is_some());
        assert!(reason.unwrap().contains("critical"));
    }

    #[test]
    fn test_violation_summary() {
        let blocker = GenerationBlocker::default();
        let violations = vec![
            create_test_violation(ViolationSeverity::Critical),
            create_test_violation(ViolationSeverity::Error),
            create_test_violation(ViolationSeverity::Warning),
            create_test_violation(ViolationSeverity::Info),
        ];

        let summary = blocker.get_violation_summary(&violations);
        assert_eq!(summary.total, 4);
        assert_eq!(summary.critical, 1);
        assert_eq!(summary.errors, 1);
        assert_eq!(summary.warnings, 1);
        assert_eq!(summary.info, 1);
        assert!(summary.should_block);
    }

    #[test]
    fn test_can_override() {
        let blocker = GenerationBlocker::default();
        assert!(blocker.can_override());
    }

    #[test]
    fn test_max_violations_limit() {
        let config = GenerationBlockerConfig {
            max_violations: Some(2),
            ..Default::default()
        };
        let blocker = GenerationBlocker::new(config);
        let violations = vec![
            create_test_violation(ViolationSeverity::Warning),
            create_test_violation(ViolationSeverity::Warning),
            create_test_violation(ViolationSeverity::Warning),
        ];

        assert!(blocker.should_block(&violations));
    }
}
