use crate::standards::enforcement_types::{StandardViolation, ViolationSeverity};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Report format options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    PlainText,
    Json,
    Html,
}

/// Report summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    pub total_violations: usize,
    pub critical_count: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub files_affected: usize,
    pub rules_violated: usize,
    pub generated_at: String,
}

impl ReportSummary {
    /// Create summary from violations
    pub fn from_violations(violations: &[StandardViolation]) -> Self {
        let mut critical_count = 0;
        let mut error_count = 0;
        let mut warning_count = 0;
        let mut info_count = 0;
        let mut affected_files = std::collections::HashSet::new();
        let mut affected_rules = std::collections::HashSet::new();

        for violation in violations {
            match violation.severity {
                ViolationSeverity::Critical => critical_count += 1,
                ViolationSeverity::Error => error_count += 1,
                ViolationSeverity::Warning => warning_count += 1,
                ViolationSeverity::Info => info_count += 1,
            }
            affected_files.insert(violation.location.file.clone());
            affected_rules.insert(violation.rule_id.clone());
        }

        Self {
            total_violations: violations.len(),
            critical_count,
            error_count,
            warning_count,
            info_count,
            files_affected: affected_files.len(),
            rules_violated: affected_rules.len(),
            generated_at: Utc::now().to_rfc3339(),
        }
    }
}

/// Violation report in JSON format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonReport {
    pub summary: ReportSummary,
    pub violations: Vec<JsonViolation>,
    pub violations_by_file: HashMap<String, Vec<JsonViolation>>,
    pub violations_by_severity: HashMap<String, Vec<JsonViolation>>,
}

/// Single violation in JSON format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonViolation {
    pub rule_id: String,
    pub rule_name: String,
    pub severity: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub code_snippet: String,
    pub suggestion: Option<String>,
}

impl JsonViolation {
    /// Create from StandardViolation
    pub fn from_violation(violation: &StandardViolation) -> Self {
        Self {
            rule_id: violation.rule_id.clone(),
            rule_name: violation.standard_name.clone(),
            severity: violation.severity.to_string(),
            file: violation.location.file.clone(),
            line: violation.location.line,
            column: violation.location.column,
            message: violation.message.clone(),
            code_snippet: violation.code_snippet.clone(),
            suggestion: violation.remediation_suggestion.clone(),
        }
    }
}

/// Report generator trait
pub trait ReportGenerator: Send + Sync {
    /// Generate report in specified format
    fn generate(&self, violations: &[StandardViolation], format: ReportFormat) -> String;

    /// Generate plain text report
    fn generate_text(&self, violations: &[StandardViolation]) -> String;

    /// Generate JSON report
    fn generate_json(&self, violations: &[StandardViolation]) -> String;

    /// Generate HTML report
    fn generate_html(&self, violations: &[StandardViolation]) -> String;
}

/// Default report generator implementation
pub struct DefaultReportGenerator;

impl DefaultReportGenerator {
    pub fn new() -> Self {
        Self
    }

    /// Group violations by file
    fn group_by_file(violations: &[StandardViolation]) -> HashMap<String, Vec<&StandardViolation>> {
        let mut groups: HashMap<String, Vec<&StandardViolation>> = HashMap::new();
        for violation in violations {
            groups
                .entry(violation.location.file.clone())
                .or_insert_with(Vec::new)
                .push(violation);
        }
        groups
    }

    /// Group violations by severity
    fn group_by_severity(violations: &[StandardViolation]) -> HashMap<String, Vec<&StandardViolation>> {
        let mut groups: HashMap<String, Vec<&StandardViolation>> = HashMap::new();
        for violation in violations {
            let severity_str = violation.severity.to_string();
            groups
                .entry(severity_str)
                .or_insert_with(Vec::new)
                .push(violation);
        }
        groups
    }

    /// Format a code snippet with context
    fn format_snippet(snippet: &str, line: usize, column: usize) -> String {
        let mut output = String::new();
        for (idx, code_line) in snippet.lines().enumerate() {
            let line_num = line.saturating_add(idx);
            output.push_str(&format!("  {} | {}\n", line_num, code_line));
        }
        if column > 0 {
            output.push_str(&format!("  {} | {}\n", " ".repeat(line.to_string().len()), " ".repeat(column - 1)));
            output.push_str(&format!("  {} | ^\n", " ".repeat(line.to_string().len())));
        }
        output
    }

    /// Escape HTML special characters
    fn escape_html(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#39;")
    }

    /// Generate plain text report
    fn generate_text_report(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return "No violations detected.\n".to_string();
        }

        let summary = ReportSummary::from_violations(violations);
        let mut output = String::new();

        // Header
        output.push_str("Standards Validation Report\n");
        output.push_str("============================\n\n");

        // Summary
        output.push_str("Summary\n");
        output.push_str("-------\n");
        output.push_str(&format!("Total Violations: {}\n", summary.total_violations));
        output.push_str(&format!("  Critical: {}\n", summary.critical_count));
        output.push_str(&format!("  Errors: {}\n", summary.error_count));
        output.push_str(&format!("  Warnings: {}\n", summary.warning_count));
        output.push_str(&format!("  Info: {}\n", summary.info_count));
        output.push_str(&format!("Files Affected: {}\n", summary.files_affected));
        output.push_str(&format!("Rules Violated: {}\n", summary.rules_violated));
        output.push_str(&format!("Generated: {}\n\n", summary.generated_at));

        // Violations by file
        let by_file = Self::group_by_file(violations);
        output.push_str("Violations by File\n");
        output.push_str("------------------\n");

        let mut files: Vec<_> = by_file.keys().collect();
        files.sort();

        for file in files {
            let file_violations = &by_file[file];
            output.push_str(&format!("\n{}:\n", file));

            for (idx, violation) in file_violations.iter().enumerate() {
                output.push_str(&format!(
                    "  {}. [{}] {} ({})\n",
                    idx + 1,
                    violation.rule_id,
                    violation.message,
                    violation.severity
                ));
                output.push_str(&format!(
                    "     Location: {}:{}\n",
                    violation.location.line, violation.location.column
                ));

                if !violation.code_snippet.is_empty() {
                    output.push_str("     Code:\n");
                    for snippet_line in violation.code_snippet.lines() {
                        output.push_str(&format!("       {}\n", snippet_line));
                    }
                }

                if let Some(suggestion) = &violation.remediation_suggestion {
                    output.push_str(&format!("     Suggestion: {}\n", suggestion));
                }
            }
        }

        output
    }

    /// Generate JSON report
    fn generate_json_report(&self, violations: &[StandardViolation]) -> String {
        let summary = ReportSummary::from_violations(violations);

        let mut violations_by_file: HashMap<String, Vec<JsonViolation>> = HashMap::new();
        let mut violations_by_severity: HashMap<String, Vec<JsonViolation>> = HashMap::new();

        let json_violations: Vec<JsonViolation> = violations
            .iter()
            .map(|v| {
                let json_v = JsonViolation::from_violation(v);

                // Group by file
                violations_by_file
                    .entry(v.location.file.clone())
                    .or_insert_with(Vec::new)
                    .push(json_v.clone());

                // Group by severity
                violations_by_severity
                    .entry(v.severity.to_string())
                    .or_insert_with(Vec::new)
                    .push(json_v.clone());

                json_v
            })
            .collect();

        let report = JsonReport {
            summary,
            violations: json_violations,
            violations_by_file,
            violations_by_severity,
        };

        serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_string())
    }

    /// Generate HTML report
    fn generate_html_report(&self, violations: &[StandardViolation]) -> String {
        if violations.is_empty() {
            return r#"<!DOCTYPE html>
<html>
<head>
    <title>Standards Validation Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        .no-violations { color: green; font-size: 18px; }
    </style>
</head>
<body>
    <h1>Standards Validation Report</h1>
    <p class="no-violations">No violations detected.</p>
</body>
</html>"#
                .to_string();
        }

        let summary = ReportSummary::from_violations(violations);
        let by_file = Self::group_by_file(violations);

        let mut html = String::new();
        html.push_str("<!DOCTYPE html>\n");
        html.push_str("<html>\n");
        html.push_str("<head>\n");
        html.push_str("    <title>Standards Validation Report</title>\n");
        html.push_str("    <style>\n");
        html.push_str("        body { font-family: Arial, sans-serif; margin: 20px; background-color: #f5f5f5; }\n");
        html.push_str("        .container { max-width: 1200px; margin: 0 auto; background-color: white; padding: 20px; border-radius: 8px; box-shadow: 0 2px 4px rgba(0,0,0,0.1); }\n");
        html.push_str("        h1 { color: #333; border-bottom: 2px solid #007bff; padding-bottom: 10px; }\n");
        html.push_str("        h2 { color: #555; margin-top: 30px; }\n");
        html.push_str("        .summary { background-color: #f9f9f9; padding: 15px; border-radius: 5px; margin: 20px 0; }\n");
        html.push_str("        .summary-item { display: inline-block; margin-right: 30px; }\n");
        html.push_str("        .summary-label { font-weight: bold; color: #666; }\n");
        html.push_str("        .summary-value { font-size: 24px; color: #007bff; }\n");
        html.push_str("        .critical { color: #dc3545; font-weight: bold; }\n");
        html.push_str("        .error { color: #fd7e14; font-weight: bold; }\n");
        html.push_str("        .warning { color: #ffc107; font-weight: bold; }\n");
        html.push_str("        .info { color: #17a2b8; font-weight: bold; }\n");
        html.push_str("        .file-section { margin: 20px 0; border-left: 4px solid #007bff; padding-left: 15px; }\n");
        html.push_str("        .violation { background-color: #f9f9f9; padding: 10px; margin: 10px 0; border-radius: 4px; border-left: 3px solid #dc3545; }\n");
        html.push_str("        .violation-header { font-weight: bold; margin-bottom: 5px; }\n");
        html.push_str("        .violation-location { color: #666; font-size: 12px; }\n");
        html.push_str("        .code-snippet { background-color: #f4f4f4; padding: 10px; margin: 10px 0; border-radius: 4px; font-family: monospace; font-size: 12px; overflow-x: auto; }\n");
        html.push_str("        .suggestion { background-color: #e8f5e9; padding: 10px; margin: 10px 0; border-radius: 4px; border-left: 3px solid #4caf50; }\n");
        html.push_str("        .suggestion-label { font-weight: bold; color: #2e7d32; }\n");
        html.push_str("    </style>\n");
        html.push_str("</head>\n");
        html.push_str("<body>\n");
        html.push_str("    <div class=\"container\">\n");
        html.push_str("        <h1>Standards Validation Report</h1>\n");

        // Summary section
        html.push_str("        <div class=\"summary\">\n");
        html.push_str("            <div class=\"summary-item\">\n");
        html.push_str("                <div class=\"summary-label\">Total Violations</div>\n");
        html.push_str(&format!("                <div class=\"summary-value\">{}</div>\n", summary.total_violations));
        html.push_str("            </div>\n");
        html.push_str("            <div class=\"summary-item\">\n");
        html.push_str("                <div class=\"summary-label\">Critical</div>\n");
        html.push_str(&format!("                <div class=\"summary-value critical\">{}</div>\n", summary.critical_count));
        html.push_str("            </div>\n");
        html.push_str("            <div class=\"summary-item\">\n");
        html.push_str("                <div class=\"summary-label\">Errors</div>\n");
        html.push_str(&format!("                <div class=\"summary-value error\">{}</div>\n", summary.error_count));
        html.push_str("            </div>\n");
        html.push_str("            <div class=\"summary-item\">\n");
        html.push_str("                <div class=\"summary-label\">Warnings</div>\n");
        html.push_str(&format!("                <div class=\"summary-value warning\">{}</div>\n", summary.warning_count));
        html.push_str("            </div>\n");
        html.push_str("            <div class=\"summary-item\">\n");
        html.push_str("                <div class=\"summary-label\">Info</div>\n");
        html.push_str(&format!("                <div class=\"summary-value info\">{}</div>\n", summary.info_count));
        html.push_str("            </div>\n");
        html.push_str("        </div>\n");

        // Violations by file
        html.push_str("        <h2>Violations by File</h2>\n");

        let mut files: Vec<_> = by_file.keys().collect();
        files.sort();

        for file in files {
            let file_violations = &by_file[file];
            html.push_str("        <div class=\"file-section\">\n");
            html.push_str(&format!("            <h3>{}</h3>\n", Self::escape_html(file)));

            for violation in file_violations {
                html.push_str("            <div class=\"violation\">\n");
                html.push_str("                <div class=\"violation-header\">\n");
                html.push_str(&format!(
                    "                    [{}] {} <span class=\"{}\">({})</span>\n",
                    Self::escape_html(&violation.rule_id),
                    Self::escape_html(&violation.message),
                    violation.severity.to_string().to_lowercase(),
                    violation.severity
                ));
                html.push_str("                </div>\n");
                html.push_str(&format!(
                    "                <div class=\"violation-location\">Line {}, Column {}</div>\n",
                    violation.location.line, violation.location.column
                ));

                if !violation.code_snippet.is_empty() {
                    html.push_str("                <div class=\"code-snippet\">\n");
                    html.push_str(&format!("                    {}\n", Self::escape_html(&violation.code_snippet)));
                    html.push_str("                </div>\n");
                }

                if let Some(suggestion) = &violation.remediation_suggestion {
                    html.push_str("                <div class=\"suggestion\">\n");
                    html.push_str("                    <div class=\"suggestion-label\">Suggestion:</div>\n");
                    html.push_str(&format!("                    {}\n", Self::escape_html(suggestion)));
                    html.push_str("                </div>\n");
                }

                html.push_str("            </div>\n");
            }

            html.push_str("        </div>\n");
        }

        html.push_str("    </div>\n");
        html.push_str("</body>\n");
        html.push_str("</html>\n");

        html
    }
}

impl Default for DefaultReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl ReportGenerator for DefaultReportGenerator {
    fn generate(&self, violations: &[StandardViolation], format: ReportFormat) -> String {
        match format {
            ReportFormat::PlainText => self.generate_text(violations),
            ReportFormat::Json => self.generate_json(violations),
            ReportFormat::Html => self.generate_html(violations),
        }
    }

    fn generate_text(&self, violations: &[StandardViolation]) -> String {
        self.generate_text_report(violations)
    }

    fn generate_json(&self, violations: &[StandardViolation]) -> String {
        self.generate_json_report(violations)
    }

    fn generate_html(&self, violations: &[StandardViolation]) -> String {
        self.generate_html_report(violations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        rule_id: &str,
        severity: ViolationSeverity,
        message: &str,
        file: &str,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            file.to_string(),
            42,
            10,
            "let x = 5;".to_string(),
        );
        StandardViolation::new(
            "test-standard".to_string(),
            "Test Standard".to_string(),
            rule_id.to_string(),
            severity,
            location,
            message.to_string(),
            "let x = 5;".to_string(),
        )
    }

    #[test]
    fn test_report_summary_creation() {
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs"),
            create_test_violation("rule2", ViolationSeverity::Error, "Error issue", "file1.rs"),
            create_test_violation("rule3", ViolationSeverity::Warning, "Warning issue", "file2.rs"),
        ];

        let summary = ReportSummary::from_violations(&violations);
        assert_eq!(summary.total_violations, 3);
        assert_eq!(summary.critical_count, 1);
        assert_eq!(summary.error_count, 1);
        assert_eq!(summary.warning_count, 1);
        assert_eq!(summary.files_affected, 2);
        assert_eq!(summary.rules_violated, 3);
    }

    #[test]
    fn test_generate_text_report_empty() {
        let generator = DefaultReportGenerator::new();
        let result = generator.generate_text(&[]);
        assert!(result.contains("No violations detected"));
    }

    #[test]
    fn test_generate_text_report_with_violations() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs"),
            create_test_violation("rule2", ViolationSeverity::Warning, "Warning issue", "file2.rs"),
        ];

        let result = generator.generate_text(&violations);
        assert!(result.contains("Standards Validation Report"));
        assert!(result.contains("Summary"));
        assert!(result.contains("Total Violations: 2"));
        assert!(result.contains("Critical: 1"));
        assert!(result.contains("Warnings: 1"));
        assert!(result.contains("file1.rs"));
        assert!(result.contains("file2.rs"));
    }

    #[test]
    fn test_generate_json_report_empty() {
        let generator = DefaultReportGenerator::new();
        let result = generator.generate_json(&[]);
        assert!(result.contains("\"summary\""));
        assert!(result.contains("\"violations\""));
    }

    #[test]
    fn test_generate_json_report_with_violations() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs"),
        ];

        let result = generator.generate_json(&violations);
        assert!(result.contains("\"rule_id\""));
        assert!(result.contains("\"rule1\""));
        assert!(result.contains("\"critical\""));
        assert!(result.contains("\"file1.rs\""));
    }

    #[test]
    fn test_generate_html_report_empty() {
        let generator = DefaultReportGenerator::new();
        let result = generator.generate_html(&[]);
        assert!(result.contains("<!DOCTYPE html>"));
        assert!(result.contains("No violations detected"));
    }

    #[test]
    fn test_generate_html_report_with_violations() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs"),
        ];

        let result = generator.generate_html(&violations);
        assert!(result.contains("<!DOCTYPE html>"));
        assert!(result.contains("Standards Validation Report"));
        assert!(result.contains("file1.rs"));
        assert!(result.contains("Critical issue"));
    }

    #[test]
    fn test_generate_with_format_text() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs"),
        ];

        let result = generator.generate(&violations, ReportFormat::PlainText);
        assert!(result.contains("Standards Validation Report"));
    }

    #[test]
    fn test_generate_with_format_json() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs"),
        ];

        let result = generator.generate(&violations, ReportFormat::Json);
        assert!(result.contains("\"summary\""));
    }

    #[test]
    fn test_generate_with_format_html() {
        let generator = DefaultReportGenerator::new();
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs"),
        ];

        let result = generator.generate(&violations, ReportFormat::Html);
        assert!(result.contains("<!DOCTYPE html>"));
    }

    #[test]
    fn test_json_violation_creation() {
        let violation = create_test_violation("rule1", ViolationSeverity::Critical, "Critical issue", "file1.rs");
        let json_v = JsonViolation::from_violation(&violation);

        assert_eq!(json_v.rule_id, "rule1");
        assert_eq!(json_v.severity, "critical");
        assert_eq!(json_v.file, "file1.rs");
        assert_eq!(json_v.line, 42);
        assert_eq!(json_v.column, 10);
    }

    #[test]
    fn test_escape_html() {
        let input = "<script>alert('xss')</script>";
        let escaped = DefaultReportGenerator::escape_html(input);
        assert!(!escaped.contains("<script>"));
        assert!(escaped.contains("&lt;"));
        assert!(escaped.contains("&gt;"));
    }

    #[test]
    fn test_group_by_file() {
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Issue 1", "file1.rs"),
            create_test_violation("rule2", ViolationSeverity::Warning, "Issue 2", "file1.rs"),
            create_test_violation("rule3", ViolationSeverity::Warning, "Issue 3", "file2.rs"),
        ];

        let groups = DefaultReportGenerator::group_by_file(&violations);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups["file1.rs"].len(), 2);
        assert_eq!(groups["file2.rs"].len(), 1);
    }

    #[test]
    fn test_group_by_severity() {
        let violations = vec![
            create_test_violation("rule1", ViolationSeverity::Critical, "Issue 1", "file1.rs"),
            create_test_violation("rule2", ViolationSeverity::Warning, "Issue 2", "file1.rs"),
            create_test_violation("rule3", ViolationSeverity::Warning, "Issue 3", "file2.rs"),
        ];

        let groups = DefaultReportGenerator::group_by_severity(&violations);
        assert_eq!(groups["critical"].len(), 1);
        assert_eq!(groups["warning"].len(), 2);
    }

    #[test]
    fn test_text_report_with_suggestions() {
        let generator = DefaultReportGenerator::new();
        let mut violation = create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs");
        violation.remediation_suggestion = Some("Fix this by doing X".to_string());

        let result = generator.generate_text(&[violation]);
        assert!(result.contains("Fix this by doing X"));
    }

    #[test]
    fn test_html_report_with_suggestions() {
        let generator = DefaultReportGenerator::new();
        let mut violation = create_test_violation("rule1", ViolationSeverity::Warning, "Warning issue", "file1.rs");
        violation.remediation_suggestion = Some("Fix this by doing X".to_string());

        let result = generator.generate_html(&[violation]);
        assert!(result.contains("Suggestion"));
        assert!(result.contains("Fix this by doing X"));
    }
}
