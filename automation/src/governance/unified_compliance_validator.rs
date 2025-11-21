//! Unified Compliance Validation for Enterprise Features
//!
//! Provides cross-feature compliance validation that checks document collection,
//! boilerplate generation, and governance operations against compliance requirements.

use crate::governance::ComplianceResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Compliance validation context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceValidationContext {
    /// Project ID
    pub project_id: String,

    /// Feature being validated
    pub feature: ComplianceFeature,

    /// Operation being performed
    pub operation: String,

    /// Additional context data
    pub context_data: HashMap<String, String>,
}

/// Compliance features
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComplianceFeature {
    /// Document collection feature
    DocumentCollection,
    /// Boilerplate generation feature
    BoilerplateGeneration,
    /// Governance enforcement
    GovernanceEnforcement,
}

impl ComplianceFeature {
    /// Get feature name
    pub fn name(&self) -> &'static str {
        match self {
            ComplianceFeature::DocumentCollection => "Document Collection",
            ComplianceFeature::BoilerplateGeneration => "Boilerplate Generation",
            ComplianceFeature::GovernanceEnforcement => "Governance Enforcement",
        }
    }
}

/// Simple compliance violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimpleComplianceViolation {
    /// Violation ID
    pub id: String,

    /// Violation description
    pub description: String,

    /// Severity level
    pub severity: String,

    /// Remediation guidance
    pub remediation: Option<String>,
}

/// Compliance validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceValidationResult {
    /// Whether validation passed
    pub is_compliant: bool,

    /// Violations found
    pub violations: Vec<SimpleComplianceViolation>,

    /// Warnings
    pub warnings: Vec<String>,

    /// Recommendations
    pub recommendations: Vec<String>,

    /// Validation timestamp
    pub validated_at: String,

    /// Validation duration in milliseconds
    pub duration_ms: u64,
}

impl ComplianceValidationResult {
    /// Create new validation result
    pub fn new() -> Self {
        ComplianceValidationResult {
            is_compliant: true,
            violations: Vec::new(),
            warnings: Vec::new(),
            recommendations: Vec::new(),
            validated_at: chrono::Utc::now().to_rfc3339(),
            duration_ms: 0,
        }
    }

    /// Add violation
    pub fn add_violation(&mut self, violation: SimpleComplianceViolation) {
        self.is_compliant = false;
        self.violations.push(violation);
    }

    /// Add warning
    pub fn add_warning(&mut self, warning: String) {
        self.warnings.push(warning);
    }

    /// Add recommendation
    pub fn add_recommendation(&mut self, recommendation: String) {
        self.recommendations.push(recommendation);
    }

    /// Get summary
    pub fn get_summary(&self) -> String {
        format!(
            "Compliance Validation: {} violations, {} warnings, {} recommendations",
            self.violations.len(),
            self.warnings.len(),
            self.recommendations.len()
        )
    }

    /// Get detailed report
    pub fn get_detailed_report(&self) -> String {
        let mut report = String::new();
        report.push_str(&format!("Compliance Status: {}\n", if self.is_compliant { "COMPLIANT" } else { "NON-COMPLIANT" }));
        report.push_str(&format!("Validated At: {}\n", self.validated_at));
        report.push_str(&format!("Duration: {} ms\n\n", self.duration_ms));

        if !self.violations.is_empty() {
            report.push_str("Violations:\n");
            for (idx, violation) in self.violations.iter().enumerate() {
                report.push_str(&format!("{}. {} ({})\n", idx + 1, violation.description, violation.severity));
            }
            report.push('\n');
        }

        if !self.warnings.is_empty() {
            report.push_str("Warnings:\n");
            for (idx, warning) in self.warnings.iter().enumerate() {
                report.push_str(&format!("{}. {}\n", idx + 1, warning));
            }
            report.push('\n');
        }

        if !self.recommendations.is_empty() {
            report.push_str("Recommendations:\n");
            for (idx, rec) in self.recommendations.iter().enumerate() {
                report.push_str(&format!("{}. {}\n", idx + 1, rec));
            }
        }

        report
    }
}

/// Document collection compliance rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentCollectionComplianceRules {
    /// Maximum document size (bytes)
    pub max_document_size: usize,

    /// Allowed document types
    pub allowed_types: Vec<String>,

    /// Require document description
    pub require_description: bool,

    /// Require document metadata
    pub require_metadata: bool,

    /// Minimum documents required
    pub min_documents: usize,

    /// Maximum documents allowed
    pub max_documents: usize,

    /// Require virus scanning
    pub require_virus_scan: bool,

    /// Require encryption
    pub require_encryption: bool,
}

impl Default for DocumentCollectionComplianceRules {
    fn default() -> Self {
        DocumentCollectionComplianceRules {
            max_document_size: 100 * 1024 * 1024, // 100MB
            allowed_types: vec![
                "requirement".to_string(),
                "specification".to_string(),
                "diagram".to_string(),
                "sample".to_string(),
                "pattern".to_string(),
            ],
            require_description: true,
            require_metadata: true,
            min_documents: 0,
            max_documents: 1000,
            require_virus_scan: true,
            require_encryption: true,
        }
    }
}

/// Boilerplate generation compliance rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateGenerationComplianceRules {
    /// Require security features
    pub require_security_features: bool,

    /// Require compliance features
    pub require_compliance_features: bool,

    /// Require monitoring features
    pub require_monitoring_features: bool,

    /// Require documentation
    pub require_documentation: bool,

    /// Require audit logging
    pub require_audit_logging: bool,

    /// Require standards compliance
    pub require_standards_compliance: bool,

    /// Allowed boilerplates
    pub allowed_boilerplates: Vec<String>,

    /// Require feature validation
    pub require_feature_validation: bool,
}

impl Default for BoilerplateGenerationComplianceRules {
    fn default() -> Self {
        BoilerplateGenerationComplianceRules {
            require_security_features: true,
            require_compliance_features: true,
            require_monitoring_features: true,
            require_documentation: true,
            require_audit_logging: true,
            require_standards_compliance: true,
            allowed_boilerplates: Vec::new(), // Empty = all allowed
            require_feature_validation: true,
        }
    }
}

/// Unified compliance validator
pub struct UnifiedComplianceValidator {
    document_rules: DocumentCollectionComplianceRules,
    boilerplate_rules: BoilerplateGenerationComplianceRules,
}

impl UnifiedComplianceValidator {
    /// Create new validator with default rules
    pub fn new() -> Self {
        UnifiedComplianceValidator {
            document_rules: DocumentCollectionComplianceRules::default(),
            boilerplate_rules: BoilerplateGenerationComplianceRules::default(),
        }
    }

    /// Create with custom rules
    pub fn with_rules(
        document_rules: DocumentCollectionComplianceRules,
        boilerplate_rules: BoilerplateGenerationComplianceRules,
    ) -> Self {
        UnifiedComplianceValidator {
            document_rules,
            boilerplate_rules,
        }
    }

    /// Validate document collection
    pub fn validate_document_collection(
        &self,
        project_id: &str,
        document_count: usize,
        document_types: &[String],
        total_size: usize,
    ) -> ComplianceResult<ComplianceValidationResult> {
        let mut result = ComplianceValidationResult::new();

        // Check document count
        if document_count < self.document_rules.min_documents {
            result.add_violation(SimpleComplianceViolation {
                id: "DOC_MIN_COUNT".to_string(),
                description: format!(
                    "Minimum {} documents required, found {}",
                    self.document_rules.min_documents, document_count
                ),
                severity: "Error".to_string(),
                remediation: Some(format!(
                    "Upload at least {} documents",
                    self.document_rules.min_documents
                )),
            });
        }

        if document_count > self.document_rules.max_documents {
            result.add_violation(SimpleComplianceViolation {
                id: "DOC_MAX_COUNT".to_string(),
                description: format!(
                    "Maximum {} documents allowed, found {}",
                    self.document_rules.max_documents, document_count
                ),
                severity: "Error".to_string(),
                remediation: Some(format!(
                    "Remove documents to stay under {} limit",
                    self.document_rules.max_documents
                )),
            });
        }

        // Check document types
        for doc_type in document_types {
            if !self.document_rules.allowed_types.contains(doc_type) {
                result.add_violation(SimpleComplianceViolation {
                    id: "DOC_INVALID_TYPE".to_string(),
                    description: format!("Document type '{}' is not allowed", doc_type),
                    severity: "Error".to_string(),
                    remediation: Some(format!(
                        "Use only allowed types: {}",
                        self.document_rules.allowed_types.join(", ")
                    )),
                });
            }
        }

        // Check total size
        if total_size > self.document_rules.max_document_size {
            result.add_violation(SimpleComplianceViolation {
                id: "DOC_SIZE_EXCEEDED".to_string(),
                description: format!(
                    "Total document size {} exceeds limit {}",
                    total_size, self.document_rules.max_document_size
                ),
                severity: "Error".to_string(),
                remediation: Some("Remove or compress documents to reduce total size".to_string()),
            });
        }

        // Add recommendations
        if document_count == 0 {
            result.add_recommendation("Upload business documents to improve code generation quality".to_string());
        }

        if self.document_rules.require_encryption {
            result.add_recommendation("Ensure documents are encrypted at rest".to_string());
        }

        if self.document_rules.require_virus_scan {
            result.add_recommendation("Ensure documents have been scanned for viruses".to_string());
        }

        Ok(result)
    }

    /// Validate boilerplate generation
    pub fn validate_boilerplate_generation(
        &self,
        project_id: &str,
        boilerplate_id: &str,
        features: &[String],
        has_documentation: bool,
        has_audit_logging: bool,
    ) -> ComplianceResult<ComplianceValidationResult> {
        let mut result = ComplianceValidationResult::new();

        // Check boilerplate is allowed
        if !self.boilerplate_rules.allowed_boilerplates.is_empty()
            && !self.boilerplate_rules.allowed_boilerplates.contains(&boilerplate_id.to_string())
        {
            result.add_violation(SimpleComplianceViolation {
                id: "BOILERPLATE_NOT_ALLOWED".to_string(),
                description: format!("Boilerplate '{}' is not allowed", boilerplate_id),
                severity: "Error".to_string(),
                remediation: Some(format!(
                    "Use one of the allowed boilerplates: {}",
                    self.boilerplate_rules.allowed_boilerplates.join(", ")
                )),
            });
        }

        // Check required features
        if self.boilerplate_rules.require_security_features
            && !features.iter().any(|f| f.contains("security"))
        {
            result.add_violation(SimpleComplianceViolation {
                id: "SECURITY_FEATURES_REQUIRED".to_string(),
                description: "Security features are required but not enabled".to_string(),
                severity: "Error".to_string(),
                remediation: Some("Enable security features in boilerplate configuration".to_string()),
            });
        }

        if self.boilerplate_rules.require_compliance_features
            && !features.iter().any(|f| f.contains("compliance"))
        {
            result.add_violation(SimpleComplianceViolation {
                id: "COMPLIANCE_FEATURES_REQUIRED".to_string(),
                description: "Compliance features are required but not enabled".to_string(),
                severity: "Error".to_string(),
                remediation: Some("Enable compliance features in boilerplate configuration".to_string()),
            });
        }

        if self.boilerplate_rules.require_monitoring_features
            && !features.iter().any(|f| f.contains("monitoring"))
        {
            result.add_violation(SimpleComplianceViolation {
                id: "MONITORING_FEATURES_REQUIRED".to_string(),
                description: "Monitoring features are required but not enabled".to_string(),
                severity: "Error".to_string(),
                remediation: Some("Enable monitoring features in boilerplate configuration".to_string()),
            });
        }

        // Check documentation
        if self.boilerplate_rules.require_documentation && !has_documentation {
            result.add_violation(SimpleComplianceViolation {
                id: "DOCUMENTATION_REQUIRED".to_string(),
                description: "Documentation is required but not generated".to_string(),
                severity: "Error".to_string(),
                remediation: Some("Enable documentation generation in boilerplate configuration".to_string()),
            });
        }

        // Check audit logging
        if self.boilerplate_rules.require_audit_logging && !has_audit_logging {
            result.add_violation(SimpleComplianceViolation {
                id: "AUDIT_LOGGING_REQUIRED".to_string(),
                description: "Audit logging is required but not enabled".to_string(),
                severity: "Error".to_string(),
                remediation: Some("Enable audit logging in boilerplate configuration".to_string()),
            });
        }

        // Add recommendations
        result.add_recommendation("Review generated code for compliance with organizational standards".to_string());
        result.add_recommendation("Run security scanning on generated code".to_string());

        Ok(result)
    }

    /// Validate unified compliance
    pub fn validate_unified(
        &self,
        project_id: &str,
        document_count: usize,
        document_types: &[String],
        total_doc_size: usize,
        boilerplate_id: &str,
        features: &[String],
        has_documentation: bool,
        has_audit_logging: bool,
    ) -> ComplianceResult<ComplianceValidationResult> {
        let mut combined_result = ComplianceValidationResult::new();

        // Validate document collection
        let doc_result = self.validate_document_collection(
            project_id,
            document_count,
            document_types,
            total_doc_size,
        )?;

        // Validate boilerplate generation
        let boilerplate_result = self.validate_boilerplate_generation(
            project_id,
            boilerplate_id,
            features,
            has_documentation,
            has_audit_logging,
        )?;

        // Combine results
        combined_result.is_compliant = doc_result.is_compliant && boilerplate_result.is_compliant;
        combined_result.violations.extend(doc_result.violations);
        combined_result.violations.extend(boilerplate_result.violations);
        combined_result.warnings.extend(doc_result.warnings);
        combined_result.warnings.extend(boilerplate_result.warnings);
        combined_result.recommendations.extend(doc_result.recommendations);
        combined_result.recommendations.extend(boilerplate_result.recommendations);

        Ok(combined_result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_validation_result_creation() {
        let result = ComplianceValidationResult::new();

        assert!(result.is_compliant);
        assert!(result.violations.is_empty());
        assert!(result.warnings.is_empty());
        assert!(result.recommendations.is_empty());
    }

    #[test]
    fn test_compliance_validation_result_add_violation() {
        let mut result = ComplianceValidationResult::new();

        let violation = SimpleComplianceViolation {
            id: "TEST".to_string(),
            description: "Test violation".to_string(),
            severity: "Error".to_string(),
            remediation: None,
        };

        result.add_violation(violation);

        assert!(!result.is_compliant);
        assert_eq!(result.violations.len(), 1);
    }

    #[test]
    fn test_compliance_validation_result_add_warning() {
        let mut result = ComplianceValidationResult::new();

        result.add_warning("Test warning".to_string());

        assert!(result.is_compliant);
        assert_eq!(result.warnings.len(), 1);
    }

    #[test]
    fn test_compliance_validation_result_add_recommendation() {
        let mut result = ComplianceValidationResult::new();

        result.add_recommendation("Test recommendation".to_string());

        assert_eq!(result.recommendations.len(), 1);
    }

    #[test]
    fn test_compliance_feature_name() {
        assert_eq!(ComplianceFeature::DocumentCollection.name(), "Document Collection");
        assert_eq!(ComplianceFeature::BoilerplateGeneration.name(), "Boilerplate Generation");
        assert_eq!(ComplianceFeature::GovernanceEnforcement.name(), "Governance Enforcement");
    }

    #[test]
    fn test_document_collection_compliance_rules_default() {
        let rules = DocumentCollectionComplianceRules::default();

        assert_eq!(rules.max_document_size, 100 * 1024 * 1024);
        assert!(!rules.allowed_types.is_empty());
        assert!(rules.require_description);
        assert!(rules.require_metadata);
    }

    #[test]
    fn test_boilerplate_generation_compliance_rules_default() {
        let rules = BoilerplateGenerationComplianceRules::default();

        assert!(rules.require_security_features);
        assert!(rules.require_compliance_features);
        assert!(rules.require_monitoring_features);
        assert!(rules.require_documentation);
    }

    #[test]
    fn test_unified_compliance_validator_creation() {
        let validator = UnifiedComplianceValidator::new();

        assert!(!validator.document_rules.allowed_types.is_empty());
        assert!(validator.boilerplate_rules.require_security_features);
    }

    #[test]
    fn test_validate_document_collection_compliant() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_document_collection(
                "proj-1",
                5,
                &vec!["requirement".to_string(), "specification".to_string()],
                50 * 1024 * 1024,
            )
            .unwrap();

        assert!(result.is_compliant);
    }

    #[test]
    fn test_validate_document_collection_invalid_type() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_document_collection(
                "proj-1",
                1,
                &vec!["invalid_type".to_string()],
                1024,
            )
            .unwrap();

        assert!(!result.is_compliant);
        assert!(!result.violations.is_empty());
    }

    #[test]
    fn test_validate_boilerplate_generation_compliant() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_boilerplate_generation(
                "proj-1",
                "spring-boot",
                &vec![
                    "security".to_string(),
                    "compliance".to_string(),
                    "monitoring".to_string(),
                ],
                true,
                true,
            )
            .unwrap();

        assert!(result.is_compliant);
    }

    #[test]
    fn test_validate_boilerplate_generation_missing_security() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_boilerplate_generation(
                "proj-1",
                "spring-boot",
                &vec!["compliance".to_string()],
                true,
                true,
            )
            .unwrap();

        assert!(!result.is_compliant);
        assert!(!result.violations.is_empty());
    }

    #[test]
    fn test_validate_unified_compliant() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_unified(
                "proj-1",
                5,
                &vec!["requirement".to_string()],
                50 * 1024 * 1024,
                "spring-boot",
                &vec![
                    "security".to_string(),
                    "compliance".to_string(),
                    "monitoring".to_string(),
                ],
                true,
                true,
            )
            .unwrap();

        assert!(result.is_compliant);
    }

    #[test]
    fn test_compliance_validation_result_summary() {
        let mut result = ComplianceValidationResult::new();
        result.add_warning("Test warning".to_string());
        result.add_recommendation("Test recommendation".to_string());

        let summary = result.get_summary();

        assert!(summary.contains("0 violations"));
        assert!(summary.contains("1 warnings"));
        assert!(summary.contains("1 recommendations"));
    }

    #[test]
    fn test_compliance_validation_result_detailed_report() {
        let mut result = ComplianceValidationResult::new();
        result.add_warning("Test warning".to_string());

        let report = result.get_detailed_report();

        assert!(report.contains("COMPLIANT"));
        assert!(report.contains("Warnings"));
    }
}
