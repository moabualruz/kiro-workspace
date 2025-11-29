use crate::infrastructure::legal::error::LegalResult;
use crate::infrastructure::legal::types::*;
use crate::infrastructure::legal::traits::*;
use chrono::Utc;
use std::path::{Path, PathBuf};

/// Unified compliance checker that coordinates all four compliance checks
pub struct ComplianceChecker {
    license_checker: Box<dyn LicenseChecker>,
    header_validator: Box<dyn HeaderValidator>,
    dependency_checker: Box<dyn DependencyChecker>,
    private_ref_scanner: Box<dyn PrivateRefScanner>,
    report_generator: Box<dyn ReportGenerator>,
}

impl ComplianceChecker {
    /// Create a new compliance checker with the provided implementations
    pub fn new(
        license_checker: Box<dyn LicenseChecker>,
        header_validator: Box<dyn HeaderValidator>,
        dependency_checker: Box<dyn DependencyChecker>,
        private_ref_scanner: Box<dyn PrivateRefScanner>,
        report_generator: Box<dyn ReportGenerator>,
    ) -> Self {
        Self {
            license_checker,
            header_validator,
            dependency_checker,
            private_ref_scanner,
            report_generator,
        }
    }

    /// Run all compliance checks on the given project root
    ///
    /// This method executes all four compliance checks in sequence:
    /// 1. LICENSE file verification
    /// 2. Copyright header validation
    /// 3. Dependency license compatibility checking
    /// 4. Private reference detection
    ///
    /// Results are aggregated into a single ComplianceResults struct.
    /// Errors from individual checks are propagated to the caller.
    pub fn check_compliance(&self, project_root: &Path) -> LegalResult<ComplianceResults> {
        // Run all checks in sequence
        let license_check = self.license_checker.check_license_file(project_root)?;
        let header_scan = self.header_validator.scan_headers(project_root)?;
        let private_refs = self.private_ref_scanner.scan_private_refs(project_root)?;

        // For dependency checking, we need the project's license type
        let project_license = license_check.license_type.unwrap_or(LicenseType::Unknown);

        // Extract dependencies and check compatibility
        let deps = self.dependency_checker.extract_dependencies(project_root)?;
        let dependency_check = self
            .dependency_checker
            .check_license_compatibility(&deps, &project_license)?;

        // Aggregate results
        let results = ComplianceResults {
            license_check,
            header_scan,
            dependency_check,
            private_refs,
            timestamp: Utc::now(),
        };

        Ok(results)
    }

    /// Generate a human-readable report from compliance results
    pub fn generate_report(&self, results: &ComplianceResults) -> LegalResult<String> {
        self.report_generator.generate_report(results)
    }

    /// Run compliance checks and generate a report
    pub fn check_and_report(&self, project_root: &Path) -> LegalResult<String> {
        let results = self.check_compliance(project_root)?;
        self.generate_report(&results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Mock implementations for testing
    struct MockLicenseChecker {
        result: Arc<Mutex<Option<LicenseCheckResult>>>,
    }

    impl LicenseChecker for MockLicenseChecker {
        fn check_license_file(&self, _project_root: &Path) -> LegalResult<LicenseCheckResult> {
            Ok(self
                .result
                .lock()
                .unwrap()
                .take()
                .unwrap_or_else(|| LicenseCheckResult {
                    exists: true,
                    license_type: Some(LicenseType::MIT),
                    format_valid: true,
                    message: "License file is valid".to_string(),
                }))
        }
    }

    struct MockHeaderValidator {
        result: Arc<Mutex<Option<HeaderScanResult>>>,
    }

    impl HeaderValidator for MockHeaderValidator {
        fn scan_headers(&self, _project_root: &Path) -> LegalResult<HeaderScanResult> {
            Ok(self
                .result
                .lock()
                .unwrap()
                .take()
                .unwrap_or_else(|| HeaderScanResult {
                    total_files: 10,
                    files_with_headers: 10,
                    files_without_headers: vec![],
                    malformed_headers: vec![],
                }))
        }
    }

    struct MockDependencyChecker {
        result: Arc<Mutex<Option<CompatibilityReport>>>,
    }

    impl DependencyChecker for MockDependencyChecker {
        fn extract_dependencies(&self, _project_root: &Path) -> LegalResult<Vec<Dependency>> {
            Ok(vec![])
        }

        fn check_license_compatibility(
            &self,
            _deps: &[Dependency],
            _project_license: &LicenseType,
        ) -> LegalResult<CompatibilityReport> {
            Ok(self
                .result
                .lock()
                .unwrap()
                .take()
                .unwrap_or_else(|| CompatibilityReport {
                    compatible_count: 0,
                    incompatible_count: 0,
                    incompatibilities: vec![],
                }))
        }
    }

    struct MockPrivateRefScanner {
        result: Arc<Mutex<Option<Vec<PrivateReference>>>>,
    }

    impl PrivateRefScanner for MockPrivateRefScanner {
        fn scan_private_refs(&self, _project_root: &Path) -> LegalResult<Vec<PrivateReference>> {
            Ok(self
                .result
                .lock()
                .unwrap()
                .take()
                .unwrap_or_else(Vec::new))
        }

        fn remove_private_refs(&self, _project_root: &Path) -> LegalResult<Vec<PrivateReference>> {
            Ok(vec![])
        }
    }

    struct MockReportGenerator;

    impl ReportGenerator for MockReportGenerator {
        fn generate_report(&self, _results: &ComplianceResults) -> LegalResult<String> {
            Ok("Mock report".to_string())
        }
    }

    #[test]
    fn test_compliance_checker_aggregates_results() {
        let checker = ComplianceChecker::new(
            Box::new(MockLicenseChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockHeaderValidator {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockDependencyChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockPrivateRefScanner {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockReportGenerator),
        );

        let results = checker.check_compliance(Path::new(".")).unwrap();

        assert!(results.license_check.exists);
        assert_eq!(results.license_check.license_type, Some(LicenseType::MIT));
        assert_eq!(results.header_scan.total_files, 10);
        assert_eq!(results.dependency_check.compatible_count, 0);
        assert!(results.private_refs.is_empty());
    }

    #[test]
    fn test_compliance_checker_is_compliant_when_all_checks_pass() {
        let checker = ComplianceChecker::new(
            Box::new(MockLicenseChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockHeaderValidator {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockDependencyChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockPrivateRefScanner {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockReportGenerator),
        );

        let results = checker.check_compliance(Path::new(".")).unwrap();
        assert!(results.is_compliant());
    }

    #[test]
    fn test_compliance_checker_not_compliant_when_license_missing() {
        let checker = ComplianceChecker::new(
            Box::new(MockLicenseChecker {
                result: Arc::new(Mutex::new(Some(LicenseCheckResult {
                    exists: false,
                    license_type: None,
                    format_valid: false,
                    message: "License file not found".to_string(),
                }))),
            }),
            Box::new(MockHeaderValidator {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockDependencyChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockPrivateRefScanner {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockReportGenerator),
        );

        let results = checker.check_compliance(Path::new(".")).unwrap();
        assert!(!results.is_compliant());
    }

    #[test]
    fn test_compliance_checker_not_compliant_when_headers_missing() {
        let checker = ComplianceChecker::new(
            Box::new(MockLicenseChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockHeaderValidator {
                result: Arc::new(Mutex::new(Some(HeaderScanResult {
                    total_files: 10,
                    files_with_headers: 5,
                    files_without_headers: vec![PathBuf::from("src/main.rs")],
                    malformed_headers: vec![],
                }))),
            }),
            Box::new(MockDependencyChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockPrivateRefScanner {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockReportGenerator),
        );

        let results = checker.check_compliance(Path::new(".")).unwrap();
        assert!(!results.is_compliant());
    }

    #[test]
    fn test_compliance_checker_not_compliant_when_incompatible_deps() {
        let checker = ComplianceChecker::new(
            Box::new(MockLicenseChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockHeaderValidator {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockDependencyChecker {
                result: Arc::new(Mutex::new(Some(CompatibilityReport {
                    compatible_count: 5,
                    incompatible_count: 1,
                    incompatibilities: vec![IncompatibilityDetail {
                        dependency: "some-lib".to_string(),
                        dependency_license: "GPL".to_string(),
                        project_license: "MIT".to_string(),
                        reason: "GPL is incompatible with MIT".to_string(),
                    }],
                }))),
            }),
            Box::new(MockPrivateRefScanner {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockReportGenerator),
        );

        let results = checker.check_compliance(Path::new(".")).unwrap();
        assert!(!results.is_compliant());
    }

    #[test]
    fn test_compliance_checker_not_compliant_when_private_refs_found() {
        let checker = ComplianceChecker::new(
            Box::new(MockLicenseChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockHeaderValidator {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockDependencyChecker {
                result: Arc::new(Mutex::new(None)),
            }),
            Box::new(MockPrivateRefScanner {
                result: Arc::new(Mutex::new(Some(vec![PrivateReference {
                    file: PathBuf::from("src/config.rs"),
                    line: 42,
                    pattern_type: "internal_url".to_string(),
                    content: "internal.company.com".to_string(),
                }]))),
            }),
            Box::new(MockReportGenerator),
        );

        let results = checker.check_compliance(Path::new(".")).unwrap();
        assert!(!results.is_compliant());
    }
}
