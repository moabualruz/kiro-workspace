/// Template Test Reporting
/// 
/// Generates comprehensive test reports, coverage metrics display, and activation readiness checking

use super::template_testing::{
    TemplateTestReport, CoverageMetrics, TestResult, ValidationStatus, SampleProjectType,
};
use std::path::Path;
use std::fs;
use chrono::Utc;

/// Test report generator
pub struct TestReportGenerator;

impl TestReportGenerator {
    /// Generate a human-readable test report
    pub fn generate_text_report(report: &TemplateTestReport) -> String {
        let mut output = String::new();
        
        // Header
        output.push_str(&format!("╔════════════════════════════════════════════════════════════════╗\n"));
        output.push_str(&format!("║ Template Test Report                                           ║\n"));
        output.push_str(&format!("╚════════════════════════════════════════════════════════════════╝\n\n"));
        
        // Template info
        output.push_str(&format!("Template: {}\n", report.template_name));
        output.push_str(&format!("Version: {}\n", report.template_version));
        output.push_str(&format!("Test Time: {}\n\n", 
            report.test_timestamp
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| format!("{:?}", d))
                .unwrap_or_else(|_| "Unknown".to_string())
        ));
        
        // Validation results
        output.push_str("═══ VALIDATION RESULTS ═══\n");
        output.push_str(&format!("Status: {}\n", Self::format_validation_status(report.validation.status)));
        output.push_str(&format!("Syntax: {}\n", Self::format_check_status(&report.validation.syntax)));
        output.push_str(&format!("Semantic: {}\n", Self::format_check_status(&report.validation.semantic)));
        output.push_str(&format!("Generation: {}\n", Self::format_check_status(&report.validation.generation)));
        output.push_str(&format!("Quality: {}\n\n", Self::format_check_status(&report.validation.quality)));
        
        // Test results
        output.push_str("═══ TEST RESULTS ═══\n");
        for result in &report.test_results {
            output.push_str(&Self::format_test_result(result));
        }
        output.push_str("\n");
        
        // Coverage metrics
        output.push_str("═══ COVERAGE METRICS ═══\n");
        output.push_str(&Self::format_coverage_metrics(&report.coverage));
        output.push_str("\n");
        
        // Activation readiness
        output.push_str("═══ ACTIVATION READINESS ═══\n");
        if report.activation_ready {
            output.push_str("✓ READY FOR ACTIVATION\n");
        } else {
            output.push_str("✗ NOT READY FOR ACTIVATION\n");
            output.push_str("\nReasons:\n");
            for reason in &report.readiness_reasons {
                output.push_str(&format!("  • {}\n", reason));
            }
        }
        
        output
    }
    
    /// Generate a JSON test report
    pub fn generate_json_report(report: &TemplateTestReport) -> Result<String, String> {
        serde_json::to_string_pretty(report)
            .map_err(|e| format!("Failed to serialize report: {}", e))
    }
    
    /// Save test report to file
    pub fn save_report(
        report: &TemplateTestReport,
        output_path: &Path,
        format: ReportFormat,
    ) -> Result<(), String> {
        // Create output directory if needed
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create output directory: {}", e))?;
        }
        
        let content = match format {
            ReportFormat::Text => Self::generate_text_report(report),
            ReportFormat::Json => Self::generate_json_report(report)?,
            ReportFormat::Html => Self::generate_html_report(report),
        };
        
        fs::write(output_path, content)
            .map_err(|e| format!("Failed to write report: {}", e))?;
        
        Ok(())
    }
    
    /// Generate an HTML test report
    pub fn generate_html_report(report: &TemplateTestReport) -> String {
        let mut html = String::from(
            r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>Template Test Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; background-color: #f5f5f5; }
        .container { max-width: 1000px; margin: 0 auto; background-color: white; padding: 20px; border-radius: 8px; }
        h1 { color: #333; border-bottom: 2px solid #007bff; padding-bottom: 10px; }
        h2 { color: #555; margin-top: 20px; }
        .info { background-color: #f9f9f9; padding: 10px; border-left: 4px solid #007bff; margin: 10px 0; }
        .passed { color: #28a745; font-weight: bold; }
        .failed { color: #dc3545; font-weight: bold; }
        .warning { color: #ffc107; font-weight: bold; }
        table { width: 100%; border-collapse: collapse; margin: 10px 0; }
        th, td { padding: 10px; text-align: left; border-bottom: 1px solid #ddd; }
        th { background-color: #f9f9f9; font-weight: bold; }
        .metric-bar { width: 100%; height: 20px; background-color: #e9ecef; border-radius: 4px; overflow: hidden; }
        .metric-fill { height: 100%; background-color: #28a745; transition: width 0.3s; }
        .metric-fill.warning { background-color: #ffc107; }
        .metric-fill.danger { background-color: #dc3545; }
        .readiness { padding: 15px; border-radius: 4px; margin: 10px 0; }
        .readiness.ready { background-color: #d4edda; border: 1px solid #c3e6cb; color: #155724; }
        .readiness.not-ready { background-color: #f8d7da; border: 1px solid #f5c6cb; color: #721c24; }
    </style>
</head>
<body>
    <div class="container">
"#
        );
        
        // Header
        html.push_str(&format!(
            "<h1>Template Test Report: {}</h1>\n",
            report.template_name
        ));
        
        // Template info
        html.push_str(&format!(
            "<div class=\"info\">\n\
             <strong>Template:</strong> {}<br>\n\
             <strong>Version:</strong> {}<br>\n\
             <strong>Test Time:</strong> {}\n\
             </div>\n",
            report.template_name,
            report.template_version,
            Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
        ));
        
        // Validation results
        html.push_str("<h2>Validation Results</h2>\n");
        html.push_str(&format!(
            "<div class=\"info\">\n\
             <strong>Overall Status:</strong> <span class=\"{}\">{}</span>\n\
             </div>\n",
            match report.validation.status {
                ValidationStatus::Passed => "passed",
                ValidationStatus::PassedWithWarnings => "warning",
                ValidationStatus::Failed => "failed",
            },
            match report.validation.status {
                ValidationStatus::Passed => "✓ Passed",
                ValidationStatus::PassedWithWarnings => "⚠ Passed with Warnings",
                ValidationStatus::Failed => "✗ Failed",
            }
        ));
        
        // Test results table
        html.push_str("<h2>Test Results</h2>\n");
        html.push_str("<table>\n");
        html.push_str("<tr><th>Project Type</th><th>Status</th><th>Time (ms)</th><th>Files</th><th>Errors</th></tr>\n");
        
        for result in &report.test_results {
            let status_class = if result.passed { "passed" } else { "failed" };
            let status_text = if result.passed { "✓ Passed" } else { "✗ Failed" };
            html.push_str(&format!(
                "<tr>\n\
                 <td>{:?}</td>\n\
                 <td><span class=\"{}\">{}</span></td>\n\
                 <td>{}</td>\n\
                 <td>{}</td>\n\
                 <td>{}</td>\n\
                 </tr>\n",
                result.project_type,
                status_class,
                status_text,
                result.execution_time_ms,
                result.files_generated,
                result.errors.len()
            ));
        }
        
        html.push_str("</table>\n");
        
        // Coverage metrics
        html.push_str("<h2>Coverage Metrics</h2>\n");
        html.push_str(&Self::format_coverage_html(&report.coverage));
        
        // Activation readiness
        html.push_str("<h2>Activation Readiness</h2>\n");
        let readiness_class = if report.activation_ready { "ready" } else { "not-ready" };
        let readiness_text = if report.activation_ready {
            "✓ READY FOR ACTIVATION"
        } else {
            "✗ NOT READY FOR ACTIVATION"
        };
        
        html.push_str(&format!(
            "<div class=\"readiness {}\">\n\
             <strong>{}</strong>\n",
            readiness_class,
            readiness_text
        ));
        
        if !report.activation_ready {
            html.push_str("<ul>\n");
            for reason in &report.readiness_reasons {
                html.push_str(&format!("<li>{}</li>\n", reason));
            }
            html.push_str("</ul>\n");
        }
        
        html.push_str("</div>\n");
        
        // Footer
        html.push_str(
            "    </div>\n\
             </body>\n\
             </html>"
        );
        
        html
    }
    
    /// Format validation status
    fn format_validation_status(status: ValidationStatus) -> String {
        match status {
            ValidationStatus::Passed => "✓ Passed".to_string(),
            ValidationStatus::PassedWithWarnings => "⚠ Passed with Warnings".to_string(),
            ValidationStatus::Failed => "✗ Failed".to_string(),
        }
    }
    
    /// Format check status
    fn format_check_status(check: &super::template_testing::ValidationCheck) -> String {
        if check.passed {
            if check.warnings.is_empty() {
                "✓ Passed".to_string()
            } else {
                format!("⚠ Passed ({} warnings)", check.warnings.len())
            }
        } else {
            format!("✗ Failed ({} errors)", check.errors.len())
        }
    }
    
    /// Format test result
    fn format_test_result(result: &TestResult) -> String {
        let mut output = String::new();
        
        let status = if result.passed { "✓" } else { "✗" };
        output.push_str(&format!(
            "{} {:?}: {} ms, {} files generated\n",
            status,
            result.project_type,
            result.execution_time_ms,
            result.files_generated
        ));
        
        if !result.errors.is_empty() {
            for error in &result.errors {
                output.push_str(&format!("  Error: {}\n", error));
            }
        }
        
        if !result.warnings.is_empty() {
            for warning in &result.warnings {
                output.push_str(&format!("  Warning: {}\n", warning));
            }
        }
        
        output
    }
    
    /// Format coverage metrics
    fn format_coverage_metrics(metrics: &CoverageMetrics) -> String {
        let mut output = String::new();
        
        output.push_str(&format!("Line Coverage:     {:.1}%\n", metrics.line_coverage));
        output.push_str(&format!("Branch Coverage:   {:.1}%\n", metrics.branch_coverage));
        output.push_str(&format!("Function Coverage: {:.1}%\n", metrics.function_coverage));
        output.push_str(&format!("Entity Coverage:   {:.1}%\n", metrics.entity_coverage));
        output.push_str(&format!("Pattern Coverage:  {:.1}%\n", metrics.pattern_coverage));
        output.push_str(&format!("Overall Coverage:  {:.1}%\n", metrics.overall_coverage));
        
        if metrics.meets_minimum_threshold() {
            output.push_str("✓ Meets minimum threshold (80%)\n");
        } else {
            output.push_str("✗ Below minimum threshold (80%)\n");
        }
        
        if metrics.meets_target_threshold() {
            output.push_str("✓ Meets target threshold (90%)\n");
        }
        
        output
    }
    
    /// Format coverage metrics as HTML
    fn format_coverage_html(metrics: &CoverageMetrics) -> String {
        let mut html = String::from("<table>\n");
        html.push_str("<tr><th>Metric</th><th>Coverage</th><th>Visualization</th></tr>\n");
        
        let metrics_data = vec![
            ("Line Coverage", metrics.line_coverage),
            ("Branch Coverage", metrics.branch_coverage),
            ("Function Coverage", metrics.function_coverage),
            ("Entity Coverage", metrics.entity_coverage),
            ("Pattern Coverage", metrics.pattern_coverage),
            ("Overall Coverage", metrics.overall_coverage),
        ];
        
        for (name, value) in metrics_data {
            let bar_class = if value >= 90.0 {
                ""
            } else if value >= 80.0 {
                "warning"
            } else {
                "danger"
            };
            
            html.push_str(&format!(
                "<tr>\n\
                 <td>{}</td>\n\
                 <td>{:.1}%</td>\n\
                 <td>\n\
                 <div class=\"metric-bar\">\n\
                 <div class=\"metric-fill {}\" style=\"width: {:.1}%\"></div>\n\
                 </div>\n\
                 </td>\n\
                 </tr>\n",
                name, value, bar_class, value
            ));
        }
        
        html.push_str("</table>\n");
        html
    }
}

/// Report format options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    /// Plain text format
    Text,
    /// JSON format
    Json,
    /// HTML format
    Html,
}

/// Activation readiness checker
pub struct ActivationReadinessChecker;

impl ActivationReadinessChecker {
    /// Check if template is ready for activation
    pub fn check_readiness(report: &TemplateTestReport) -> ActivationReadiness {
        let mut readiness = ActivationReadiness {
            ready: true,
            issues: Vec::new(),
            recommendations: Vec::new(),
        };
        
        // Check coverage threshold
        if !report.coverage.meets_minimum_threshold() {
            readiness.ready = false;
            readiness.issues.push(format!(
                "Coverage below 80% threshold: {:.1}%",
                report.coverage.overall_coverage
            ));
            readiness.recommendations.push(
                "Improve template to increase coverage".to_string()
            );
        }
        
        // Check for critical validation errors
        if report.validation.status == ValidationStatus::Failed {
            readiness.ready = false;
            readiness.issues.push("Validation failed with critical errors".to_string());
            
            let mut error_details = Vec::new();
            if !report.validation.syntax.errors.is_empty() {
                error_details.push(format!(
                    "Syntax errors: {}",
                    report.validation.syntax.errors.join(", ")
                ));
            }
            if !report.validation.semantic.errors.is_empty() {
                error_details.push(format!(
                    "Semantic errors: {}",
                    report.validation.semantic.errors.join(", ")
                ));
            }
            if !report.validation.generation.errors.is_empty() {
                error_details.push(format!(
                    "Generation errors: {}",
                    report.validation.generation.errors.join(", ")
                ));
            }
            if !report.validation.quality.errors.is_empty() {
                error_details.push(format!(
                    "Quality errors: {}",
                    report.validation.quality.errors.join(", ")
                ));
            }
            
            readiness.recommendations.extend(error_details);
        }
        
        // Check test results
        let failed_tests: Vec<_> = report.test_results.iter()
            .filter(|r| !r.passed)
            .collect();
        
        if !failed_tests.is_empty() {
            readiness.ready = false;
            readiness.issues.push(format!(
                "{} test(s) failed",
                failed_tests.len()
            ));
            
            for test in failed_tests {
                readiness.recommendations.push(format!(
                    "Fix failures in {:?} test: {}",
                    test.project_type,
                    test.errors.join(", ")
                ));
            }
        }
        
        // Check for blocking warnings
        if report.validation.status == ValidationStatus::PassedWithWarnings {
            readiness.recommendations.push(
                "Address validation warnings before activation".to_string()
            );
        }
        
        readiness
    }
}

/// Activation readiness result
#[derive(Debug, Clone)]
pub struct ActivationReadiness {
    /// Whether template is ready for activation
    pub ready: bool,
    /// Issues preventing activation
    pub issues: Vec<String>,
    /// Recommendations for improvement
    pub recommendations: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::template_testing::{ValidationResult, ValidationCheck, ValidationStatus};
    
    #[test]
    fn test_text_report_generation() {
        let report = TemplateTestReport::new(
            "test-template".to_string(),
            "1.0.0".to_string(),
        );
        
        let text = TestReportGenerator::generate_text_report(&report);
        assert!(text.contains("Template Test Report"));
        assert!(text.contains("test-template"));
        assert!(text.contains("1.0.0"));
    }
    
    #[test]
    fn test_json_report_generation() {
        let report = TemplateTestReport::new(
            "test-template".to_string(),
            "1.0.0".to_string(),
        );
        
        let json = TestReportGenerator::generate_json_report(&report);
        assert!(json.is_ok());
        
        let json_str = json.unwrap();
        assert!(json_str.contains("test-template"));
        assert!(json_str.contains("1.0.0"));
    }
    
    #[test]
    fn test_html_report_generation() {
        let report = TemplateTestReport::new(
            "test-template".to_string(),
            "1.0.0".to_string(),
        );
        
        let html = TestReportGenerator::generate_html_report(&report);
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("test-template"));
        assert!(html.contains("Template Test Report"));
    }
    
    #[test]
    fn test_activation_readiness_check() {
        let mut report = TemplateTestReport::new(
            "test-template".to_string(),
            "1.0.0".to_string(),
        );
        
        report.coverage.overall_coverage = 85.0;
        report.check_activation_readiness();
        
        let readiness = ActivationReadinessChecker::check_readiness(&report);
        assert!(readiness.ready);
        assert!(readiness.issues.is_empty());
    }
    
    #[test]
    fn test_activation_readiness_low_coverage() {
        let mut report = TemplateTestReport::new(
            "test-template".to_string(),
            "1.0.0".to_string(),
        );
        
        report.coverage.overall_coverage = 70.0;
        report.check_activation_readiness();
        
        let readiness = ActivationReadinessChecker::check_readiness(&report);
        assert!(!readiness.ready);
        assert!(!readiness.issues.is_empty());
    }
}
