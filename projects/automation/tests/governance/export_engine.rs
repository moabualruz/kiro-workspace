#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_csv_no_special_chars() {
        assert_eq!(escape_csv("simple"), "simple");
    }

    #[test]
    fn test_escape_csv_with_comma() {
        assert_eq!(escape_csv("value,with,comma"), "\"value,with,comma\"");
    }

    #[test]
    fn test_escape_csv_with_quotes() {
        assert_eq!(escape_csv("value\"with\"quotes"), "\"value\"\"with\"\"quotes\"");
    }

    #[test]
    fn test_escape_csv_with_newline() {
        assert_eq!(escape_csv("value\nwith\nnewline"), "\"value\nwith\nnewline\"");
    }

    #[tokio::test]
    async fn test_export_csv_format() {
        let engine = DefaultExportEngine::new();
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
        let filters = ExportFilters::default();

        let result = engine
            .export_report(&report, ExportFormat::CSV, filters)
            .await;

        assert!(result.is_ok());
        let csv = result.unwrap();
        assert!(csv.contains("Compliance Report Export"));
        assert!(csv.contains("Project ID,Project Name"));
    }

    #[tokio::test]
    async fn test_export_json_format() {
        let engine = DefaultExportEngine::new();
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
        let filters = ExportFilters::default();

        let result = engine
            .export_report(&report, ExportFormat::JSON, filters)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        assert!(json_str.contains("metadata"));
        assert!(json_str.contains("projects"));
    }

    #[tokio::test]
    async fn test_export_pdf_format() {
        let engine = DefaultExportEngine::new();
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());
        let filters = ExportFilters::default();

        let result = engine
            .export_report(&report, ExportFormat::PDF, filters)
            .await;

        assert!(result.is_ok());
        let pdf = result.unwrap();
        assert!(pdf.contains("COMPLIANCE REPORT"));
        assert!(pdf.contains("REPORT METADATA"));
    }
}

