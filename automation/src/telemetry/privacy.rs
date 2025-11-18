// Privacy protection and data anonymization

use crate::telemetry::error::{TelemetryError, TelemetryResult};
use crate::telemetry::metrics::Metric;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// Privacy protection levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacyLevel {
    /// No anonymization
    None,
    /// Hash identifiers
    Hashed,
    /// Aggregate data
    Aggregated,
    /// Full anonymization
    Full,
}

/// Privacy protector for telemetry data
pub struct PrivacyProtector {
    level: PrivacyLevel,
    sensitive_fields: Vec<String>,
    hash_salt: String,
}

impl PrivacyProtector {
    /// Create a new privacy protector
    pub fn new(level: PrivacyLevel, hash_salt: impl Into<String>) -> Self {
        Self {
            level,
            sensitive_fields: vec![
                "project_id".to_string(),
                "project_name".to_string(),
                "user_id".to_string(),
                "user_name".to_string(),
                "organization".to_string(),
                "entity_name".to_string(),
                "api_name".to_string(),
            ],
            hash_salt: hash_salt.into(),
        }
    }

    /// Create with default settings (Hashed level)
    pub fn with_defaults() -> Self {
        Self::new(PrivacyLevel::Hashed, "workspace-telemetry")
    }

    /// Add a sensitive field
    pub fn add_sensitive_field(&mut self, field: impl Into<String>) {
        self.sensitive_fields.push(field.into());
    }

    /// Protect a metric
    pub fn protect_metric(&self, metric: Metric) -> TelemetryResult<Metric> {
        match self.level {
            PrivacyLevel::None => Ok(metric),
            PrivacyLevel::Hashed => self.hash_metric(metric),
            PrivacyLevel::Aggregated => self.aggregate_metric(metric),
            PrivacyLevel::Full => self.fully_anonymize_metric(metric),
        }
    }

    /// Protect multiple metrics
    pub fn protect_metrics(&self, metrics: Vec<Metric>) -> TelemetryResult<Vec<Metric>> {
        metrics
            .into_iter()
            .map(|m| self.protect_metric(m))
            .collect()
    }

    /// Hash sensitive fields in a metric
    fn hash_metric(&self, mut metric: Metric) -> TelemetryResult<Metric> {
        for field in &self.sensitive_fields {
            if let Some(value) = metric.tags.get(field) {
                let hashed = self.hash_value(value);
                metric.tags.insert(field.clone(), hashed);
            }
        }
        Ok(metric)
    }

    /// Aggregate metric (remove individual identifiers)
    fn aggregate_metric(&self, mut metric: Metric) -> TelemetryResult<Metric> {
        // Remove sensitive tags
        for field in &self.sensitive_fields {
            metric.tags.remove(field);
        }

        // Keep only operation type and status
        let mut safe_tags = HashMap::new();
        if let Some(op) = metric.tags.get("operation") {
            safe_tags.insert("operation".to_string(), op.clone());
        }
        if let Some(status) = metric.tags.get("status") {
            safe_tags.insert("status".to_string(), status.clone());
        }

        metric.tags = safe_tags;
        Ok(metric)
    }

    /// Fully anonymize metric (remove all identifying information)
    fn fully_anonymize_metric(&self, mut metric: Metric) -> TelemetryResult<Metric> {
        // Keep only metric name and value
        metric.tags.clear();
        Ok(metric)
    }

    /// Hash a value using SHA256
    fn hash_value(&self, value: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(format!("{}{}", value, self.hash_salt));
        format!("{:x}", hasher.finalize())
    }

    /// Check if a field is sensitive
    pub fn is_sensitive(&self, field: &str) -> bool {
        self.sensitive_fields.iter().any(|f| f == field)
    }

    /// Get excluded fields for a privacy level
    pub fn get_excluded_fields(&self) -> Vec<String> {
        match self.level {
            PrivacyLevel::None => Vec::new(),
            PrivacyLevel::Hashed => Vec::new(),
            PrivacyLevel::Aggregated => self.sensitive_fields.clone(),
            PrivacyLevel::Full => {
                // Exclude all tags
                vec!["*".to_string()]
            }
        }
    }

    /// Validate metric for privacy compliance
    pub fn validate_metric(&self, metric: &Metric) -> TelemetryResult<()> {
        // Check for forbidden patterns
        let forbidden_patterns = vec![
            "password",
            "secret",
            "key",
            "token",
            "credential",
            "api_key",
            "private_key",
            "access_token",
        ];

        for (key, value) in &metric.tags {
            let key_lower = key.to_lowercase();
            let value_lower = value.to_lowercase();

            for pattern in &forbidden_patterns {
                if key_lower.contains(pattern) || value_lower.contains(pattern) {
                    return Err(TelemetryError::PrivacyError(format!(
                        "Forbidden pattern '{}' found in metric",
                        pattern
                    )));
                }
            }
        }

        Ok(())
    }

    /// Get privacy policy description
    pub fn get_policy_description(&self) -> String {
        match self.level {
            PrivacyLevel::None => "No privacy protection applied".to_string(),
            PrivacyLevel::Hashed => "Project and user identifiers are hashed".to_string(),
            PrivacyLevel::Aggregated => {
                "Individual identifiers are removed, only aggregated data retained".to_string()
            }
            PrivacyLevel::Full => "All identifying information is removed".to_string(),
        }
    }
}

/// Data retention policy
#[derive(Debug, Clone)]
pub struct RetentionPolicy {
    /// Keep raw metrics for N days
    pub raw_retention_days: u32,
    /// Keep hourly aggregates for N days
    pub hourly_retention_days: u32,
    /// Keep daily aggregates for N days
    pub daily_retention_days: u32,
    /// Keep yearly aggregates indefinitely
    pub yearly_retention_indefinite: bool,
}

impl RetentionPolicy {
    /// Create a new retention policy
    pub fn new(raw_days: u32, hourly_days: u32, daily_days: u32, yearly_indefinite: bool) -> Self {
        Self {
            raw_retention_days: raw_days,
            hourly_retention_days: hourly_days,
            daily_retention_days: daily_days,
            yearly_retention_indefinite: yearly_indefinite,
        }
    }

    /// Create default policy (7 days raw, 30 days hourly, 365 days daily, indefinite yearly)
    pub fn with_defaults() -> Self {
        Self::new(7, 30, 365, true)
    }

    /// Check if data should be retained
    pub fn should_retain(&self, age_days: u32, aggregation_level: &str) -> bool {
        match aggregation_level {
            "raw" => age_days <= self.raw_retention_days,
            "hourly" => age_days <= self.hourly_retention_days,
            "daily" => age_days <= self.daily_retention_days,
            "yearly" => self.yearly_retention_indefinite,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::metrics::MetricType;

    #[test]
    fn test_privacy_protector_creation() {
        let protector = PrivacyProtector::new(PrivacyLevel::Hashed, "salt");
        assert_eq!(protector.level, PrivacyLevel::Hashed);
    }

    #[test]
    fn test_hash_metric() {
        let protector = PrivacyProtector::new(PrivacyLevel::Hashed, "salt");
        let mut metric = Metric::counter("test", 42);
        metric
            .tags
            .insert("project_id".to_string(), "my-project".to_string());

        let protected = protector.hash_metric(metric).unwrap();
        assert_ne!(protected.tags.get("project_id").unwrap(), "my-project");
    }

    #[test]
    fn test_aggregate_metric() {
        let protector = PrivacyProtector::new(PrivacyLevel::Aggregated, "salt");
        let mut metric = Metric::counter("test", 42);
        metric
            .tags
            .insert("project_id".to_string(), "my-project".to_string());
        metric
            .tags
            .insert("operation".to_string(), "generation".to_string());

        let protected = protector.aggregate_metric(metric).unwrap();
        assert!(!protected.tags.contains_key("project_id"));
        assert!(protected.tags.contains_key("operation"));
    }

    #[test]
    fn test_validate_metric() {
        let protector = PrivacyProtector::with_defaults();
        let mut metric = Metric::counter("test", 42);
        metric
            .tags
            .insert("api_key".to_string(), "secret123".to_string());

        let result = protector.validate_metric(&metric);
        assert!(result.is_err());
    }

    #[test]
    fn test_retention_policy() {
        let policy = RetentionPolicy::with_defaults();
        assert!(policy.should_retain(5, "raw"));
        assert!(!policy.should_retain(10, "raw"));
        assert!(policy.should_retain(365, "yearly"));
    }
}
