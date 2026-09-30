//! Integration tests for f20-dependency-security feature
//!
//! Tests the full workflows for:
//! - Audit workflow from project to report
//! - Crate assessment workflow
//! - Compliance verification workflow
//! - End-to-end security report generation

use chrono::Utc;
use workspace_tools::infrastructure::dependency_updates::prelude::*;

#[test]
fn test_audit_workflow_creates_report() {
    // Create a vulnerability
    let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
    let vulnerability = Vulnerability::new(
        "CVE-2021-12345",
        "serde",
        Severity::High,
        "Deserialization vulnerability",
        remediation,
    )
    .with_affected_version("1.0.0")
    .with_affected_version("1.1.0");

    // Create audit reporter
    let reporter = DefaultAuditReporter::new();

    // Generate report
    let report = reporter
        .generate_report(std::slice::from_ref(&vulnerability))
        .expect("Report generation should succeed");

    // Verify report contains vulnerability information
    assert!(report.contains("CVE-2021-12345"));
    assert!(report.contains("serde"));
    assert!(report.contains("High"));
    assert!(report.contains("Deserialization vulnerability"));
    assert!(report.contains("1.2.0"));
}

#[test]
fn test_audit_workflow_json_report() {
    // Create vulnerabilities
    let remediation1 = RemediationInfo::with_patch("1.2.0", "Update to patched version");
    let vuln1 = Vulnerability::new(
        "CVE-2021-12345",
        "serde",
        Severity::High,
        "Deserialization vulnerability",
        remediation1,
    )
    .with_affected_version("1.0.0");

    let remediation2 = RemediationInfo::with_patch("2.0.0", "Update to patched version");
    let vuln2 = Vulnerability::new(
        "CVE-2021-54321",
        "tokio",
        Severity::Critical,
        "Race condition",
        remediation2,
    )
    .with_affected_version("0.9.0");

    // Create audit reporter
    let reporter = DefaultAuditReporter::new();

    // Generate JSON report
    let json_report = reporter
        .generate_json_report(&[vuln1, vuln2])
        .expect("JSON report generation should succeed");

    // Verify JSON is valid
    let parsed: serde_json::Value =
        serde_json::from_str(&json_report).expect("JSON should be valid");

    // Verify structure
    assert_eq!(parsed["total_vulnerabilities"], 2);
    assert_eq!(parsed["by_severity"]["critical"], 1);
    assert_eq!(parsed["by_severity"]["high"], 1);
    assert_eq!(parsed["vulnerabilities"].as_array().unwrap().len(), 2);
}

#[test]
fn test_crate_assessment_workflow() {
    // Create metadata
    let now = Utc::now();
    let metadata = CrateMetadata::new("John Doe", "https://github.com/user/serde", now)
        .with_publication(PublicationRecord::new("1.0.0", now))
        .with_publication(PublicationRecord::new("1.1.0", now))
        .with_publication(PublicationRecord::new("1.2.0", now));

    // Create security assessment
    let assessor = DefaultSecurityAssessor::new();
    let assessment = assessor
        .assess("serde", &metadata)
        .expect("Assessment should succeed");

    // Verify assessment
    assert_eq!(assessment.maintenance_status, MaintenanceStatus::Active);
    assert!(assessment.reputation_score > 50);

    // Create crate assessment
    let decision = AssessmentDecision::Approved {
        justification: "Good security profile".to_string(),
    };
    let crate_assessment = CrateAssessment::new("serde", "1.2.0", metadata, assessment, decision);

    // Verify crate assessment
    assert_eq!(crate_assessment.crate_name, "serde");
    assert_eq!(crate_assessment.version, "1.2.0");
    match crate_assessment.decision {
        AssessmentDecision::Approved { .. } => {
            // Expected
        },
        _ => panic!("Expected Approved decision"),
    }
}

#[test]
fn test_crate_assessment_with_alternatives() {
    // Create metadata
    let now = Utc::now();
    let metadata = CrateMetadata::new("John Doe", "https://github.com/user/serde", now);

    // Create security assessment
    let assessor = DefaultSecurityAssessor::new();
    let assessment = assessor
        .assess("serde", &metadata)
        .expect("Assessment should succeed");

    // Find alternatives
    let finder = DefaultAlternativeCrateFinder::new();
    let alternatives = finder
        .find_alternatives("serde")
        .expect("Finding alternatives should succeed");

    // Verify alternatives
    assert!(!alternatives.is_empty());
    assert!(alternatives.iter().any(|a| a.name == "bincode"));

    // Create crate assessment with alternatives
    let decision = AssessmentDecision::Approved {
        justification: "Good security profile".to_string(),
    };
    let mut crate_assessment =
        CrateAssessment::new("serde", "1.2.0", metadata, assessment, decision);

    for alt in alternatives {
        crate_assessment = crate_assessment.with_alternative(alt);
    }

    // Verify alternatives are included
    assert!(!crate_assessment.alternatives.is_empty());
}

#[test]
fn test_compliance_verification_workflow() {
    // Create dependencies
    let dep1 = Dependency::new("serde", "1.0.0", "1.2.0", true);
    let dep2 = Dependency::new("tokio", "0.9.0", "1.0.0", true);

    // Create compliance checker
    let checker = DefaultComplianceChecker::new();

    // Run compliance check
    let report = checker
        .check_all(&[dep1, dep2])
        .expect("Compliance check should succeed");

    // Verify report
    assert_eq!(report.dependencies_checked, 2);
    assert!(!report.standards_checked.is_empty());
    assert!(!report.results.is_empty());

    // Verify each standard has a result
    for standard in &report.standards_checked {
        assert!(report.results.iter().any(|r| r.standard == *standard));
    }
}

#[test]
fn test_compliance_report_generation() {
    // Create dependencies
    let dep1 = Dependency::new("serde", "1.0.0", "1.2.0", true);
    let dep2 = Dependency::new("tokio", "0.9.0", "1.0.0", true);

    // Create compliance checker
    let checker = DefaultComplianceChecker::new();

    // Run compliance check
    let report = checker
        .check_all(&[dep1, dep2])
        .expect("Compliance check should succeed");

    // Generate markdown report
    let reporter = DefaultComplianceReporter::new();
    let markdown = reporter
        .generate_report(&report)
        .expect("Report generation should succeed");

    // Verify markdown contains expected sections
    assert!(markdown.contains("Security Compliance Report"));
    assert!(markdown.contains("Standards Checked"));
    assert!(markdown.contains("Compliance Results"));

    // Verify all standards are mentioned
    for standard in &report.standards_checked {
        assert!(markdown.contains(standard));
    }
}

#[test]
fn test_compliance_json_report_generation() {
    // Create dependencies
    let dep1 = Dependency::new("serde", "1.0.0", "1.2.0", true);

    // Create compliance checker
    let checker = DefaultComplianceChecker::new();

    // Run compliance check
    let report = checker
        .check_all(&[dep1])
        .expect("Compliance check should succeed");

    // Generate JSON report
    let reporter = DefaultComplianceReporter::new();
    let json = reporter
        .generate_json_report(&report)
        .expect("JSON report generation should succeed");

    // Verify JSON is valid
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("JSON should be valid");

    // Verify structure
    assert_eq!(parsed["dependencies_checked"], 1);
    assert!(parsed["standards_checked"].is_array());
    assert!(parsed["results"].is_array());
}

#[test]
fn test_certificate_generation_on_pass() {
    // Create dependencies
    let dep1 = Dependency::new("serde", "1.0.0", "1.2.0", true);

    // Create compliance checker
    let checker = DefaultComplianceChecker::new();

    // Run compliance check
    let report = checker
        .check_all(&[dep1])
        .expect("Compliance check should succeed");

    // Try to generate certificate
    let generator = DefaultCertificateGenerator::new();
    let result = generator.generate(&report);

    // If all checks pass, certificate should be generated
    if report.overall_status == ComplianceStatus::Pass {
        let cert = result.expect("Certificate generation should succeed");
        assert!(cert.is_valid());
        assert!(!cert.standards_verified.is_empty());
    }
}

#[test]
fn test_end_to_end_security_workflow() {
    // Step 1: Create vulnerabilities
    let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
    let vulnerability = Vulnerability::new(
        "CVE-2021-12345",
        "serde",
        Severity::High,
        "Deserialization vulnerability",
        remediation,
    )
    .with_affected_version("1.0.0");

    // Step 2: Generate audit report
    let audit_reporter = DefaultAuditReporter::new();
    let audit_report = audit_reporter
        .generate_report(&[vulnerability])
        .expect("Audit report generation should succeed");
    assert!(audit_report.contains("CVE-2021-12345"));

    // Step 3: Create crate assessment
    let now = Utc::now();
    let metadata = CrateMetadata::new("John Doe", "https://github.com/user/serde", now);
    let assessor = DefaultSecurityAssessor::new();
    let assessment = assessor
        .assess("serde", &metadata)
        .expect("Assessment should succeed");
    let decision = AssessmentDecision::Approved {
        justification: "Good security profile".to_string(),
    };
    let crate_assessment = CrateAssessment::new("serde", "1.2.0", metadata, assessment, decision);
    assert_eq!(crate_assessment.crate_name, "serde");

    // Step 4: Run compliance check
    let dep = Dependency::new("serde", "1.0.0", "1.2.0", true);
    let checker = DefaultComplianceChecker::new();
    let compliance_report = checker
        .check_all(&[dep])
        .expect("Compliance check should succeed");
    assert_eq!(compliance_report.dependencies_checked, 1);

    // Step 5: Generate compliance report
    let compliance_reporter = DefaultComplianceReporter::new();
    let compliance_markdown = compliance_reporter
        .generate_report(&compliance_report)
        .expect("Compliance report generation should succeed");
    assert!(compliance_markdown.contains("Security Compliance Report"));

    // Verify all components worked together
    assert!(!audit_report.is_empty());
    assert!(!compliance_markdown.is_empty());
}

#[test]
fn test_assessment_recording_and_retrieval() {
    let temp_dir = tempfile::tempdir().expect("Should create temp dir");
    let assessments_path = temp_dir.path().join("assessments.json");
    let recorder = DefaultAssessmentRecorder::new(&assessments_path);

    // Create and record assessment
    let now = Utc::now();
    let metadata = CrateMetadata::new("John Doe", "https://github.com/user/serde", now);
    let security = SecurityAssessment::new(MaintenanceStatus::Active, 85);
    let decision = AssessmentDecision::Approved {
        justification: "Good security profile".to_string(),
    };
    let assessment = CrateAssessment::new("serde", "1.2.0", metadata, security, decision);

    recorder
        .record(&assessment)
        .expect("Recording should succeed");

    // Retrieve assessment
    let retrieved = recorder
        .retrieve("serde", "1.2.0")
        .expect("Retrieval should succeed");

    assert!(retrieved.is_some());
    let retrieved_assessment = retrieved.unwrap();
    assert_eq!(retrieved_assessment.crate_name, "serde");
    assert_eq!(retrieved_assessment.version, "1.2.0");
}

#[test]
fn test_multiple_assessments_workflow() {
    let temp_dir = tempfile::tempdir().expect("Should create temp dir");
    let assessments_path = temp_dir.path().join("assessments.json");
    let recorder = DefaultAssessmentRecorder::new(&assessments_path);

    let now = Utc::now();

    // Create and record first assessment
    let metadata1 = CrateMetadata::new("John Doe", "https://github.com/user/serde", now);
    let security1 = SecurityAssessment::new(MaintenanceStatus::Active, 85);
    let decision1 = AssessmentDecision::Approved {
        justification: "Good security profile".to_string(),
    };
    let assessment1 = CrateAssessment::new("serde", "1.2.0", metadata1, security1, decision1);
    recorder
        .record(&assessment1)
        .expect("Recording should succeed");

    // Create and record second assessment
    let metadata2 = CrateMetadata::new("Jane Doe", "https://github.com/user/tokio", now);
    let security2 = SecurityAssessment::new(MaintenanceStatus::Maintained, 75);
    let decision2 = AssessmentDecision::Pending {
        review_notes: "Awaiting review".to_string(),
    };
    let assessment2 = CrateAssessment::new("tokio", "1.0.0", metadata2, security2, decision2);
    recorder
        .record(&assessment2)
        .expect("Recording should succeed");

    // Retrieve both assessments
    let retrieved1 = recorder
        .retrieve("serde", "1.2.0")
        .expect("Retrieval should succeed");
    let retrieved2 = recorder
        .retrieve("tokio", "1.0.0")
        .expect("Retrieval should succeed");

    assert!(retrieved1.is_some());
    assert!(retrieved2.is_some());
    assert_eq!(retrieved1.unwrap().crate_name, "serde");
    assert_eq!(retrieved2.unwrap().crate_name, "tokio");
}
