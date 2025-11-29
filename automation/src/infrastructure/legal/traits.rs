use crate::infrastructure::legal::types::*;
use crate::infrastructure::legal::error::LegalResult;
use std::path::Path;

/// Trait for verifying LICENSE file compliance
pub trait LicenseChecker {
    /// Check if LICENSE file exists and is valid
    fn check_license_file(&self, project_root: &Path) -> LegalResult<LicenseCheckResult>;
}

/// Trait for validating copyright headers in source files
pub trait HeaderValidator {
    /// Scan all source files for copyright headers
    fn scan_headers(&self, project_root: &Path) -> LegalResult<HeaderScanResult>;
}

/// Trait for checking third-party license compatibility
pub trait DependencyChecker {
    /// Extract dependencies from manifest files
    fn extract_dependencies(&self, project_root: &Path) -> LegalResult<Vec<Dependency>>;

    /// Check license compatibility of dependencies
    fn check_license_compatibility(
        &self,
        deps: &[Dependency],
        project_license: &LicenseType,
    ) -> LegalResult<CompatibilityReport>;
}

/// Trait for detecting and removing private references
pub trait PrivateRefScanner {
    /// Scan for private references in source code
    fn scan_private_refs(&self, project_root: &Path) -> LegalResult<Vec<PrivateReference>>;

    /// Remove or replace private references
    fn remove_private_refs(&self, project_root: &Path) -> LegalResult<Vec<PrivateReference>>;
}

/// Trait for generating compliance reports
pub trait ReportGenerator {
    /// Generate a human-readable compliance report
    fn generate_report(&self, results: &ComplianceResults) -> LegalResult<String>;
}
