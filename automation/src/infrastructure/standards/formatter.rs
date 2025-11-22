use crate::infrastructure::standards::enforcement_types::{StandardViolation, ViolationSeverity};
use std::collections::HashMap;

/// Trait for formatting violations into error messages
pub trait ViolationFormatter: Send + Sync {
    /// Format violations into a human-readable error message
    fn format_violations(&self, violations: &[StandardViolation]) -> String;

    /// Format a single violation
    fn format_violation(&self, violation: &StandardViolation, index: usize) -> String;

    /// Format violations grouped by standard
    fn format_by_standard(&self, violations: &[StandardViolation]) -> String;

    /// Format violations grouped by severity
    fn format_by_severity(&self, violations: &[StandardViolation]) -> String;

    /// Generate a summary of violations
    fn format_summary(&self, violations: &[StandardViolation]) -> String;
}

/// Default implementation of ViolationFormatter
pub struct DefaultViolationFormatter {
    /// Maximum violations to show in detail (rest are summarized)
    max_detailed_violations: usize,
    /// Include code snippets in output
    include_snippets: bool,
    /// Include remediation suggestions
    include_suggestions: bool,
}

impl DefaultViolationFormatter {
    /// Create a new DefaultViolationFormatter with default settings
    pub fn new() -> Self {
        Self {
            max_detailed_violations: 100,
            include_snippets: true,
            include_suggestions: true,
        }
    }

    /// Set maximum detailed violations
    pub fn with_max_detailed(mut self, max: usize) -> Self {
        self.max_detailed_violations = max;
        self
    }

    /// Set whether to include code snippets
    pub fn with_snippets(mut self, include: bool) -> Self {
        self.include_snippets = include;
        self
    }

    /// Set whether to include remediation suggestions
    pub fn with_suggestions(mut self, include: bool) -> Self {
        self.include_suggestions = include;
        self
    }

    /// Group violations by standard
    fn group_by_standard<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> Vec<(String, Vec<&'a StandardViolation>)> {
        let mut groups: HashMap<String, Vec<&StandardViolation>> = HashMap::new();

        for violation in violations {
            groups
                .entry(violation.standard_id.clone())
                .or_insert_with(Vec::new)
                .push(violation);
        }

        let mut result: Vec<_> = groups.into_iter().collect();
        result.sort_by(|a, b| a.0.cmp(&b.0));
        result
    }

    /// Group violations by severity
    fn group_by_severity<'a>(
        &self,
        violations: &'a [StandardViolation],
    ) -> (
        Vec<&'a StandardViolation>,
        Vec<&'a StandardViolation>,
        Vec<&'a StandardViolation>,
        Vec<&'a StandardViolation>,
    ) {
        let mut critical = Vec::new();
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut info = Vec::new();

        for violation in violations {
            match violation.severity {
                ViolationSeverity::Critical => critical.push(violation),
                ViolationSeverity::Error => errors.push(violation),
                ViolationSeverity::Warning => warnings.push(violation),
                ViolationSeverity::Info => info.push(violation),
            }
        }

        (critical, errors, warnings, info)
    }

    /// Format a code snippet with context
    fn format_snippet(&self, snippet: &str, line: usize, column: usize) -> String {
        if !self.include_snippets || snippet.is_empty() {
            return String::new();
        }

        let mut output = String::new();
        output.push_str("     Code:\n");

        for (idx, code_line) in snippet.lines().enumerate() {
            let line_num = line.saturating_add(idx);
            output.push_str(&format!("       {} | {}\n", line_num, code_line));
        }

        // Add column indicator
        if column > 0 {
            output.push_str(&format!(
                "       {} | {}\n",
                " ".repeat(line.to_string().len()),
                " ".repeat(column - 1)
            ));
            output.push_str(&format!(
                "       {} | ^\n",
                " ".repeat(line.to_string().len())
            ));
        }

        output
    }

    /// Format remediation suggestions
    fn format_suggestions(&self, suggestions: &[String]) -> String {
        if !self.include_suggestions || suggestions.is_empty() {
            return String::new();
        }

        let mut output = String::new();
        output.push_str("     Suggestions:\n");

        for (idx, suggestion) in suggestions.iter().enumerate() {
            output.push_str(&format!("       {}. {}\n", idx + 1, suggestion));
        }

        output
    }

    /// Collect unique suggestions from violations
    fn collect_suggestions(&self, violations: &[StandardViolation]) -> Vec<String> {
        let mut suggestions = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for violation in violations {
            if let Some(suggestion) = &violation.remediation_suggestion {
                if !seen.contains(suggestion) {
                    suggestions.push(suggestion.clone());
                    seen.insert(suggestion.clone());
                }
            }
        }

        suggestions
    }
}

impl Default for DefaultViolationFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl ViolationFormatter for DefaultViolationFormatter {
    fn format_violations(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut output = String::new();
        output.push_str("Standards Enforcement Report\n");
        output.push_str("============================\n\n");

        let (critical, errors, warnings, info) = self.group_by_severity(violations);

        // Format critical violations
        if !critical.is_empty() {
            output.push_str(&format!("Critical Violations ({}):\n", critical.len()));
            for (idx, violation) in critical.iter().enumerate() {
                if idx < self.max_detailed_violations {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
            }
            if critical.len() > self.max_detailed_violations {
                output.push_str(&format!(
                    "  ... and {} more critical violations\n",
                    critical.len() - self.max_detailed_violations
                ));
            }
            output.push('\n');
        }

        // Format error violations
        if !errors.is_empty() {
            output.push_str(&format!("Errors ({}):\n", errors.len()));
            for (idx, violation) in errors.iter().enumerate() {
                if idx < self.max_detailed_violations {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
            }
            if errors.len() > self.max_detailed_violations {
                output.push_str(&format!(
                    "  ... and {} more errors\n",
                    errors.len() - self.max_detailed_violations
                ));
            }
            output.push('\n');
        }

        // Format warnings
        if !warnings.is_empty() {
            output.push_str(&format!("Warnings ({}):\n", warnings.len()));
            for (idx, violation) in warnings.iter().enumerate() {
                if idx < self.max_detailed_violations {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
            }
            if warnings.len() > self.max_detailed_violations {
                output.push_str(&format!(
                    "  ... and {} more warnings\n",
                    warnings.len() - self.max_detailed_violations
                ));
            }
            output.push('\n');
        }

        // Format info
        if !info.is_empty() {
            output.push_str(&format!("Information ({}):\n", info.len()));
            for (idx, violation) in info.iter().enumerate() {
                if idx < self.max_detailed_violations {
                    output.push_str(&self.format_violation(violation, idx + 1));
                }
            }
            if info.len() > self.max_detailed_violations {
                output.push_str(&format!(
                    "  ... and {} more info messages\n",
                    info.len() - self.max_detailed_violations
                ));
            }
            output.push('\n');
        }

        // Add summary
        output.push_str(&self.format_summary(violations));

        // Add suggestions
        let suggestions = self.collect_suggestions(violations);
        if !suggestions.is_empty() {
            output.push('\n');
            output.push_str(&self.format_suggestions(&suggestions));
        }

        output
    }

    fn format_violation(&self, violation: &StandardViolation, index: usize) -> String {
        let mut output = String::new();

        output.push_str(&format!(
            "  {}. [{}] {}\n",
            index, violation.standard_id, violation.message
        ));
        output.push_str(&format!(
            "     Location: {}:{}:{}\n",
            violation.location.file, violation.location.line, violation.location.column
        ));

        // Add code snippet
        output.push_str(&self.format_snippet(
            &violation.code_snippet,
            violation.location.line,
            violation.location.column,
        ));

        // Add remediation suggestion if present
        if let Some(suggestion) = &violation.remediation_suggestion {
            if self.include_suggestions {
                output.push_str(&format!("     Suggestion: {}\n", suggestion));
            }
        }

        output.push('\n');
        output
    }

    fn format_by_standard(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut output = String::new();
        output.push_str("Standards Enforcement Report (Grouped by Standard)\n");
        output.push_str("==================================================\n\n");

        let groups = self.group_by_standard(violations);

        for (standard_id, group_violations) in groups {
            output.push_str(&format!("Standard: {}\n", standard_id));
            output.push_str(&format!("Violations: {}\n", group_violations.len()));

            for (idx, violation) in group_violations.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. {} ({})\n",
                    idx + 1,
                    violation.message,
                    violation.severity
                ));
                output.push_str(&format!(
                    "     Location: {}:{}:{}\n",
                    violation.location.file, violation.location.line, violation.location.column
                ));
            }

            output.push('\n');
        }

        output
    }

    fn format_by_severity(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.".to_string();
        }

        let mut output = String::new();
        output.push_str("Standards Enforcement Report (Grouped by Severity)\n");
        output.push_str("==================================================\n\n");

        let (critical, errors, warnings, info) = self.group_by_severity(violations);

        if !critical.is_empty() {
            output.push_str(&format!("Critical ({}):\n", critical.len()));
            for (idx, violation) in critical.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.standard_id,
                    violation.message
                ));
            }
            output.push('\n');
        }

        if !errors.is_empty() {
            output.push_str(&format!("Errors ({}):\n", errors.len()));
            for (idx, violation) in errors.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.standard_id,
                    violation.message
                ));
            }
            output.push('\n');
        }

        if !warnings.is_empty() {
            output.push_str(&format!("Warnings ({}):\n", warnings.len()));
            for (idx, violation) in warnings.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.standard_id,
                    violation.message
                ));
            }
            output.push('\n');
        }

        if !info.is_empty() {
            output.push_str(&format!("Information ({}):\n", info.len()));
            for (idx, violation) in info.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {}\n",
                    idx + 1,
                    violation.standard_id,
                    violation.message
                ));
            }
            output.push('\n');
        }

        output
    }

    fn format_summary(&self, violations: &[StandardViolation]) -> String {
        let (critical, errors, warnings, info) = self.group_by_severity(violations);

        format!(
            "Summary: {} total violations ({} critical, {} errors, {} warnings, {} info)\n",
            violations.len(),
            critical.len(),
            errors.len(),
            warnings.len(),
            info.len()
        )
    }
}
