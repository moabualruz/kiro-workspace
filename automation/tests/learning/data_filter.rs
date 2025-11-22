#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_code_for_sensitive_content() {
        let filter = DataFilter::new();
        let code = "let password = 'secret123';\nlet username = 'admin';";

        let result = filter.filter_code(code).unwrap();
        assert!(result.filtered_size < result.original_size);
        assert!(!result.filtered_out.is_empty());
    }

    #[test]
    fn test_filter_pii() {
        let filter = DataFilter::new();
        let data = "Contact john@example.com or call 555-123-4567";

        let result = filter.filter_pii(data).unwrap();
        assert!(!result.pii_removed.is_empty());
        assert!(result.pii_removed.iter().any(|p| p.contains("Email")));
        assert!(result.pii_removed.iter().any(|p| p.contains("Phone")));
    }

    #[test]
    fn test_filter_business_logic() {
        let filter = DataFilter::new();
        let code = "fn calculate_discount(price: f64) -> f64 { price * 0.9 }";

        let result = filter.filter_business_logic(code).unwrap();
        assert!(!result.filtered_out.is_empty());
    }

    #[test]
    fn test_filter_compliance_sensitive() {
        let filter = DataFilter::new();
        let data = "This is HIPAA compliant code";

        let result = filter.filter_compliance_sensitive(data).unwrap();
        assert!(!result.filtered_out.is_empty());
    }

    #[test]
    fn test_combine_results() {
        let result1 = FilteredDataResult {
            original_size: 100,
            filtered_size: 80,
            filtered_out: vec!["item1".to_string()],
            anonymized: false,
            pii_removed: vec![],
            reason: "test1".to_string(),
        };

        let result2 = FilteredDataResult {
            original_size: 100,
            filtered_size: 90,
            filtered_out: vec!["item2".to_string()],
            anonymized: false,
            pii_removed: vec![],
            reason: "test2".to_string(),
        };

        let combined = DataFilter::combine_results(vec![result1, result2]);
        assert_eq!(combined.original_size, 200);
        assert_eq!(combined.filtered_size, 170);
        assert_eq!(combined.filtered_out.len(), 2);
    }
}

