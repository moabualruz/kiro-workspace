#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_text_report_generation() {
        let report = TemplateTestReport::new("test-template".to_string(), "1.0.0".to_string());

        let text = TestReportGenerator::generate_text_report(&report);
        assert!(text.contains("Template Test Report"));
        assert!(text.contains("test-template"));
        assert!(text.contains("1.0.0"));
    }

    #[test]
    fn test_json_report_generation() {
        let report = TemplateTestReport::new("test-template".to_string(), "1.0.0".to_string());

        let json = TestReportGenerator::generate_json_report(&report);
        assert!(json.is_ok());

        let json_str = json.unwrap();
        assert!(json_str.contains("test-template"));
        assert!(json_str.contains("1.0.0"));
    }

    #[test]
    fn test_html_report_generation() {
        let report = TemplateTestReport::new("test-template".to_string(), "1.0.0".to_string());

        let html = TestReportGenerator::generate_html_report(&report);
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("test-template"));
        assert!(html.contains("Template Test Report"));
    }

    #[test]
    fn test_activation_readiness_check() {
        let mut report = TemplateTestReport::new("test-template".to_string(), "1.0.0".to_string());

        report.coverage.overall_coverage = 85.0;
        report.check_activation_readiness();

        let readiness = ActivationReadinessChecker::check_readiness(&report);
        assert!(readiness.ready);
        assert!(readiness.issues.is_empty());
    }

    #[test]
    fn test_activation_readiness_low_coverage() {
        let mut report = TemplateTestReport::new("test-template".to_string(), "1.0.0".to_string());

        report.coverage.overall_coverage = 70.0;
        report.check_activation_readiness();

        let readiness = ActivationReadinessChecker::check_readiness(&report);
        assert!(!readiness.ready);
        assert!(!readiness.issues.is_empty());
    }
}

