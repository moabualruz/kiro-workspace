use std::path::Path;
use workspace_tools::infrastructure::legal::*;

/// Helper function to get fixture path
fn fixture_path(name: &str) -> &'static str {
    match name {
        "valid_project" => "tests/fixtures/legal/valid_project",
        "missing_license" => "tests/fixtures/legal/missing_license",
        "missing_headers" => "tests/fixtures/legal/missing_headers",
        "incompatible_deps" => "tests/fixtures/legal/incompatible_deps",
        "private_refs" => "tests/fixtures/legal/private_refs",
        _ => panic!("Unknown fixture: {}", name),
    }
}

#[test]
fn test_license_checker_finds_valid_license() {
    let checker = LicenseCheckerImpl;
    let result = checker.check_license_file(Path::new(fixture_path("valid_project")));

    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.exists);
    assert!(result.format_valid);
    assert_eq!(result.license_type, Some(LicenseType::MIT));
}

#[test]
fn test_license_checker_detects_missing_license() {
    let checker = LicenseCheckerImpl;
    let result = checker.check_license_file(Path::new(fixture_path("missing_license")));

    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(!result.exists);
}

#[test]
fn test_header_validator_scans_headers() {
    let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
    let result = validator.scan_headers(Path::new(fixture_path("valid_project")));

    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.total_files > 0);
    assert!(result.files_with_headers > 0);
}

#[test]
fn test_header_validator_detects_missing_headers() {
    let validator = HeaderValidatorImpl::new().expect("Failed to create validator");
    let result = validator.scan_headers(Path::new(fixture_path("missing_headers")));

    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.total_files > 0);
    assert!(!result.files_without_headers.is_empty());
}

#[test]
fn test_private_ref_scanner_detects_private_refs() {
    let scanner = PrivateRefScannerImpl::new().expect("Failed to create scanner");
    let result = scanner.scan_private_refs(Path::new(fixture_path("private_refs")));

    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(!result.is_empty());
}

#[test]
fn test_private_ref_scanner_no_refs_in_valid_project() {
    let scanner = PrivateRefScannerImpl::new().expect("Failed to create scanner");
    let result = scanner.scan_private_refs(Path::new(fixture_path("valid_project")));

    assert!(result.is_ok());
    let result = result.unwrap();
    assert!(result.is_empty());
}

#[test]
fn test_report_generator_creates_report() {
    let generator = ReportGeneratorImpl::new();
    let results = ComplianceResults {
        license_check: LicenseCheckResult {
            exists: true,
            license_type: Some(LicenseType::MIT),
            format_valid: true,
            message: "License file is valid".to_string(),
        },
        header_scan: HeaderScanResult {
            total_files: 10,
            files_with_headers: 10,
            files_without_headers: vec![],
            malformed_headers: vec![],
        },
        dependency_check: CompatibilityReport {
            compatible_count: 5,
            incompatible_count: 0,
            incompatibilities: vec![],
        },
        private_refs: vec![],
        timestamp: chrono::Utc::now(),
    };

    let report = generator.generate_report(&results);
    assert!(report.is_ok());
    let report = report.unwrap();
    assert!(!report.is_empty());
    assert!(report.contains("MIT"));
}

#[test]
fn test_compliance_results_is_compliant_when_all_pass() {
    let results = ComplianceResults {
        license_check: LicenseCheckResult {
            exists: true,
            license_type: Some(LicenseType::MIT),
            format_valid: true,
            message: "License file is valid".to_string(),
        },
        header_scan: HeaderScanResult {
            total_files: 10,
            files_with_headers: 10,
            files_without_headers: vec![],
            malformed_headers: vec![],
        },
        dependency_check: CompatibilityReport {
            compatible_count: 5,
            incompatible_count: 0,
            incompatibilities: vec![],
        },
        private_refs: vec![],
        timestamp: chrono::Utc::now(),
    };

    assert!(results.is_compliant());
}

#[test]
fn test_compliance_results_not_compliant_when_license_missing() {
    let results = ComplianceResults {
        license_check: LicenseCheckResult {
            exists: false,
            license_type: None,
            format_valid: false,
            message: "License file not found".to_string(),
        },
        header_scan: HeaderScanResult {
            total_files: 10,
            files_with_headers: 10,
            files_without_headers: vec![],
            malformed_headers: vec![],
        },
        dependency_check: CompatibilityReport {
            compatible_count: 5,
            incompatible_count: 0,
            incompatibilities: vec![],
        },
        private_refs: vec![],
        timestamp: chrono::Utc::now(),
    };

    assert!(!results.is_compliant());
}

#[test]
fn test_compliance_results_not_compliant_when_headers_missing() {
    let results = ComplianceResults {
        license_check: LicenseCheckResult {
            exists: true,
            license_type: Some(LicenseType::MIT),
            format_valid: true,
            message: "License file is valid".to_string(),
        },
        header_scan: HeaderScanResult {
            total_files: 10,
            files_with_headers: 5,
            files_without_headers: vec![std::path::PathBuf::from("src/main.rs")],
            malformed_headers: vec![],
        },
        dependency_check: CompatibilityReport {
            compatible_count: 5,
            incompatible_count: 0,
            incompatibilities: vec![],
        },
        private_refs: vec![],
        timestamp: chrono::Utc::now(),
    };

    assert!(!results.is_compliant());
}

#[test]
fn test_compliance_results_not_compliant_when_incompatible_deps() {
    let results = ComplianceResults {
        license_check: LicenseCheckResult {
            exists: true,
            license_type: Some(LicenseType::MIT),
            format_valid: true,
            message: "License file is valid".to_string(),
        },
        header_scan: HeaderScanResult {
            total_files: 10,
            files_with_headers: 10,
            files_without_headers: vec![],
            malformed_headers: vec![],
        },
        dependency_check: CompatibilityReport {
            compatible_count: 5,
            incompatible_count: 1,
            incompatibilities: vec![IncompatibilityDetail {
                dependency: "some-lib".to_string(),
                dependency_license: "GPL".to_string(),
                project_license: "MIT".to_string(),
                reason: "GPL is incompatible with MIT".to_string(),
            }],
        },
        private_refs: vec![],
        timestamp: chrono::Utc::now(),
    };

    assert!(!results.is_compliant());
}

#[test]
fn test_compliance_results_not_compliant_when_private_refs_found() {
    let results = ComplianceResults {
        license_check: LicenseCheckResult {
            exists: true,
            license_type: Some(LicenseType::MIT),
            format_valid: true,
            message: "License file is valid".to_string(),
        },
        header_scan: HeaderScanResult {
            total_files: 10,
            files_with_headers: 10,
            files_without_headers: vec![],
            malformed_headers: vec![],
        },
        dependency_check: CompatibilityReport {
            compatible_count: 5,
            incompatible_count: 0,
            incompatibilities: vec![],
        },
        private_refs: vec![PrivateReference {
            file: std::path::PathBuf::from("src/config.rs"),
            line: 42,
            pattern_type: "internal_url".to_string(),
            content: "internal.company.com".to_string(),
        }],
        timestamp: chrono::Utc::now(),
    };

    assert!(!results.is_compliant());
}

#[test]
fn test_license_type_parsing() {
    assert_eq!(LicenseType::from_str("MIT"), LicenseType::MIT);
    assert_eq!(LicenseType::from_str("mit"), LicenseType::MIT);
    assert_eq!(LicenseType::from_str("Apache 2.0"), LicenseType::Apache2);
    assert_eq!(LicenseType::from_str("GPL v3"), LicenseType::GPL3);
    assert_eq!(LicenseType::from_str("BSD 3-Clause"), LicenseType::BSD3);
    assert_eq!(LicenseType::from_str("unknown"), LicenseType::Unknown);
}

#[test]
fn test_header_scan_result_coverage_percentage() {
    let result = HeaderScanResult {
        total_files: 10,
        files_with_headers: 8,
        files_without_headers: vec![],
        malformed_headers: vec![],
    };

    assert_eq!(result.coverage_percentage(), 80.0);
}

#[test]
fn test_header_scan_result_coverage_percentage_zero() {
    let result = HeaderScanResult {
        total_files: 0,
        files_with_headers: 0,
        files_without_headers: vec![],
        malformed_headers: vec![],
    };

    assert_eq!(result.coverage_percentage(), 0.0);
}
