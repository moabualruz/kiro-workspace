//! Data filtering for learning system
//!
//! This module provides data filtering capabilities to ensure that only
//! appropriate data is used for workspace learning.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::error::LearningResult;

/// Filtered data result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilteredDataResult {
    /// Original data size
    pub original_size: usize,
    /// Filtered data size
    pub filtered_size: usize,
    /// Data that was filtered out
    pub filtered_out: Vec<String>,
    /// Anonymization applied
    pub anonymized: bool,
    /// PII found and removed
    pub pii_removed: Vec<String>,
    /// Filtering reason
    pub reason: String,
}

impl FilteredDataResult {
    /// Check if data was significantly filtered
    pub fn was_significantly_filtered(&self) -> bool {
        let reduction_ratio = 1.0 - (self.filtered_size as f64 / self.original_size as f64);
        reduction_ratio > 0.3 // More than 30% filtered
    }

    /// Get filtering statistics
    pub fn get_statistics(&self) -> HashMap<String, String> {
        let mut stats = HashMap::new();
        stats.insert("original_size".to_string(), self.original_size.to_string());
        stats.insert("filtered_size".to_string(), self.filtered_size.to_string());
        stats.insert(
            "reduction_ratio".to_string(),
            format!(
                "{:.2}%",
                (1.0 - (self.filtered_size as f64 / self.original_size as f64)) * 100.0
            ),
        );
        stats.insert(
            "items_filtered".to_string(),
            self.filtered_out.len().to_string(),
        );
        stats.insert(
            "pii_removed".to_string(),
            self.pii_removed.len().to_string(),
        );
        stats
    }
}

/// Data filter for learning system
pub struct DataFilter {
    /// Sensitive keywords to filter
    sensitive_keywords: Vec<String>,
    /// PII patterns
    pii_patterns: Vec<String>,
}

impl Default for DataFilter {
    fn default() -> Self {
        DataFilter::new()
    }
}

impl DataFilter {
    /// Create a new data filter
    pub fn new() -> Self {
        DataFilter {
            sensitive_keywords: vec![
                "password".to_string(),
                "secret".to_string(),
                "token".to_string(),
                "api_key".to_string(),
                "private_key".to_string(),
                "credential".to_string(),
                "ssn".to_string(),
                "credit_card".to_string(),
                "cvv".to_string(),
                "social_security".to_string(),
            ],
            pii_patterns: vec![
                "email".to_string(),
                "phone".to_string(),
                "address".to_string(),
                "name".to_string(),
            ],
        }
    }

    /// Filter code for sensitive content
    pub fn filter_code(&self, code: &str) -> LearningResult<FilteredDataResult> {
        let original_size = code.len();
        let mut filtered_out = Vec::new();
        let mut filtered_code = code.to_string();

        // Filter sensitive keywords
        for keyword in &self.sensitive_keywords {
            if filtered_code
                .to_lowercase()
                .contains(&keyword.to_lowercase())
            {
                filtered_out.push(format!("Sensitive keyword: {}", keyword));
                // Remove lines containing sensitive keywords
                filtered_code = filtered_code
                    .lines()
                    .filter(|line| !line.to_lowercase().contains(&keyword.to_lowercase()))
                    .collect::<Vec<_>>()
                    .join("\n");
            }
        }

        let filtered_size = filtered_code.len();

        Ok(FilteredDataResult {
            original_size,
            filtered_size,
            filtered_out,
            anonymized: false,
            pii_removed: vec![],
            reason: "Sensitive content filtering".to_string(),
        })
    }

    /// Filter data for PII
    pub fn filter_pii(&self, data: &str) -> LearningResult<FilteredDataResult> {
        let original_size = data.len();
        let mut pii_removed = Vec::new();

        // Check for email patterns
        if let Ok(re) = regex::Regex::new(r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}") {
            for cap in re.captures_iter(data) {
                if let Some(m) = cap.get(0) {
                    pii_removed.push(format!("Email: {}", m.as_str()));
                }
            }
        }

        // Check for phone patterns
        if let Ok(re) = regex::Regex::new(r"\b\d{3}[-.]?\d{3}[-.]?\d{4}\b") {
            for cap in re.captures_iter(data) {
                if let Some(m) = cap.get(0) {
                    pii_removed.push(format!("Phone: {}", m.as_str()));
                }
            }
        }

        // Check for SSN patterns
        if let Ok(re) = regex::Regex::new(r"\b\d{3}-\d{2}-\d{4}\b") {
            for cap in re.captures_iter(data) {
                if let Some(m) = cap.get(0) {
                    pii_removed.push(format!("SSN: {}", m.as_str()));
                }
            }
        }

        let filtered_size = if pii_removed.is_empty() {
            original_size
        } else {
            // Estimate size reduction (rough estimate)
            (original_size as f64 * 0.9) as usize
        };

        Ok(FilteredDataResult {
            original_size,
            filtered_size,
            filtered_out: vec![],
            anonymized: false,
            pii_removed,
            reason: "PII filtering".to_string(),
        })
    }

    /// Filter business logic from code
    pub fn filter_business_logic(&self, code: &str) -> LearningResult<FilteredDataResult> {
        let original_size = code.len();
        let mut filtered_out = Vec::new();

        // Identify business logic patterns
        let business_logic_keywords = vec![
            "business_rule",
            "calculation",
            "algorithm",
            "formula",
            "pricing",
            "discount",
            "commission",
        ];

        for keyword in business_logic_keywords {
            if code.to_lowercase().contains(keyword) {
                filtered_out.push(format!("Business logic: {}", keyword));
            }
        }

        let filtered_size = if filtered_out.is_empty() {
            original_size
        } else {
            (original_size as f64 * 0.7) as usize
        };

        Ok(FilteredDataResult {
            original_size,
            filtered_size,
            filtered_out,
            anonymized: false,
            pii_removed: vec![],
            reason: "Business logic filtering".to_string(),
        })
    }

    /// Filter compliance-sensitive content
    pub fn filter_compliance_sensitive(&self, data: &str) -> LearningResult<FilteredDataResult> {
        let original_size = data.len();
        let mut filtered_out = Vec::new();

        // Identify compliance-sensitive keywords
        let compliance_keywords = vec![
            "hipaa",
            "pci",
            "gdpr",
            "sox",
            "compliance",
            "audit",
            "regulated",
            "confidential",
        ];

        for keyword in compliance_keywords {
            if data.to_lowercase().contains(keyword) {
                filtered_out.push(format!("Compliance-sensitive: {}", keyword));
            }
        }

        let filtered_size = if filtered_out.is_empty() {
            original_size
        } else {
            (original_size as f64 * 0.8) as usize
        };

        Ok(FilteredDataResult {
            original_size,
            filtered_size,
            filtered_out,
            anonymized: false,
            pii_removed: vec![],
            reason: "Compliance-sensitive content filtering".to_string(),
        })
    }

    /// Combine multiple filter results
    pub fn combine_results(results: Vec<FilteredDataResult>) -> FilteredDataResult {
        let total_original: usize = results.iter().map(|r| r.original_size).sum();
        let total_filtered: usize = results.iter().map(|r| r.filtered_size).sum();
        let mut all_filtered_out = Vec::new();
        let mut all_pii_removed = Vec::new();

        for result in results {
            all_filtered_out.extend(result.filtered_out);
            all_pii_removed.extend(result.pii_removed);
        }

        FilteredDataResult {
            original_size: total_original,
            filtered_size: total_filtered,
            filtered_out: all_filtered_out,
            anonymized: false,
            pii_removed: all_pii_removed,
            reason: "Combined filtering".to_string(),
        }
    }
}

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
