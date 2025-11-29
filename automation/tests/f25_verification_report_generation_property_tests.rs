//! Property-based tests for F25 Verification Report Generation
//!
//! **Feature: f25-cross-platform, Property 14: Verification Report Generation**
//! **Validates: Requirements F25-4.3**

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::build::{
    BinaryVerificationResult, BuildResult, BuildStatus, BuildTarget, DefaultVerificationReportGenerator,
    OperatingSystem, Architecture, VerificationReportGenerator,
};

/// Helper function to create a test build target
fn create_test_target(name: &str) -> BuildTarget {
    BuildTarget {
        name: name.to_string(),
        rustup_target: format!("{}-unknown-linux-gnu", name),
        os: OperatingSystem::Linux,
        arch: Architecture::X86_64,
        binary_suffix: String::new(),
        compiler_flags: Vec::new(),
    }
}

/// Helper function to create a successful build result
fn create_successful_build_result(target_name: &str) -> BuildResult {
    let target = create_test_target(target_name);
    BuildResult::success(target, "/path/to/binary".into(), 1000)
}

/// Helper function to create a failed build result
fn create_failed_build_result(target_name: &str) -> BuildResult {
    let target = create_test_target(target_name);
    BuildResult::failed(target, "Compilation failed".to_string(), 500)
}

/// Helper function to create a verification result
fn create_verification_result(target_name: &str, verified: bool) -> BinaryVerificationResult {
    let mut result = BinaryVerificationResult::new(target_name.to_string());
    result.binary_exists = verified;
    result.binary_size = if verified { 1024 } else { 0 };
    result.version_test_passed = verified;
    result.help_test_passed = verified;
    result.verified = verified;
    result
}

/// Property 14: Verification Report Generation
///
/// *For any* set of verified binaries, the system SHALL generate a verification report
/// documenting each binary tested, its verification status, and any errors encountered.
///
/// This property verifies that:
/// 1. Reports are generated successfully from build and verification results
/// 2. Reports contain all provided build results
/// 3. Reports contain all provided verification results
/// 4. Reports can be serialized to JSON
/// 5. Reports can be saved to files
/// 6. Reports include accurate summary statistics
#[test]
fn prop_verification_report_generation_creates_report() {
    let generator = DefaultVerificationReportGenerator::new();
    let build_results = vec![create_successful_build_result("linux-x86_64")];
    let verification_results = vec![create_verification_result("linux-x86_64", true)];

    let report = generator
        .generate(build_results, verification_results)
        .expect("Report generation should succeed");

    assert_eq!(report.summary.total_targets, 1);
    assert_eq!(report.summary.successful_builds, 1);
    assert_eq!(report.summary.verified_binaries, 1);
    assert!(report.summary.overall_success);
}

#[test]
fn prop_verification_report_contains_all_build_results() {
    let generator = DefaultVerificationReportGenerator::new();
    let build_results = vec![
        create_successful_build_result("linux-x86_64"),
        create_successful_build_result("macos-x86_64"),
    ];
    let verification_results = vec![
        create_verification_result("linux-x86_64", true),
        create_verification_result("macos-x86_64", true),
    ];

    let report = generator
        .generate(build_results.clone(), verification_results)
        .expect("Report generation should succeed");

    assert_eq!(report.build_results.len(), 2);
    assert_eq!(report.build_results[0].target.name, "linux-x86_64");
    assert_eq!(report.build_results[1].target.name, "macos-x86_64");
}

#[test]
fn prop_verification_report_contains_all_verification_results() {
    let generator = DefaultVerificationReportGenerator::new();
    let build_results = vec![
        create_successful_build_result("linux-x86_64"),
        create_successful_build_result("macos-x86_64"),
    ];
    let verification_results = vec![
        create_verification_result("linux-x86_64", true),
        create_verification_result("macos-x86_64", true),
    ];

    let report = generator
        .generate(build_results, verification_results.clone())
        .expect("Report generation should succeed");

    assert_eq!(report.verification_results.len(), 2);
    assert_eq!(report.verification_results[0].target_name, "linux-x86_64");
    assert_eq!(report.verification_results[1].target_name, "macos-x86_64");
}

#[test]
fn prop_verification_report_serializes_to_json() {
    let generator = DefaultVerificationReportGenerator::new();
    let build_results = vec![create_successful_build_result("linux-x86_64")];
    let verification_results = vec![create_verification_result("linux-x86_64", true)];

    let report = generator
        .generate(build_results, verification_results)
        .expect("Report generation should succeed");

    // Verify report can be serialized to JSON
    let json = serde_json::to_string(&report).expect("Serialization should succeed");
    assert!(json.contains("\"summary\""));
    assert!(json.contains("\"build_results\""));
    assert!(json.contains("\"verification_results\""));

    // Verify report can be deserialized from JSON
    let deserialized: workspace_tools::build::VerificationReport =
        serde_json::from_str(&json).expect("Deserialization should succeed");
    assert_eq!(deserialized.summary.total_targets, 1);
}

#[test]
fn prop_verification_report_saves_to_json_file() {
    let generator = DefaultVerificationReportGenerator::new();
    let build_results = vec![create_successful_build_result("linux-x86_64")];
    let verification_results = vec![create_verification_result("linux-x86_64", true)];

    let report = generator
        .generate(build_results, verification_results)
        .expect("Report generation should succeed");

    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let output_path = temp_dir.path().join("report.json");

    generator
        .save_json(&report, &output_path)
        .expect("Save should succeed");

    assert!(output_path.exists(), "Report file should exist");

    let content = fs::read_to_string(&output_path).expect("Read should succeed");
    assert!(content.contains("\"summary\""));
    assert!(content.contains("\"build_results\""));
}

#[test]
fn prop_verification_report_saves_to_text_file() {
    let generator = DefaultVerificationReportGenerator::new();
    let build_results = vec![create_successful_build_result("linux-x86_64")];
    let verification_results = vec![create_verification_result("linux-x86_64", true)];

    let report = generator
        .generate(build_results, verification_results)
        .expect("Report generation should succeed");

    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let output_path = temp_dir.path().join("report.txt");

    generator
        .save_text(&report, &output_path)
        .expect("Save should succeed");

    assert!(output_path.exists(), "Report file should exist");

    let content = fs::read_to_string(&output_path).expect("Read should succeed");
    assert!(content.contains("Verification Report"));
    assert!(content.contains("Summary"));
    assert!(content.contains("Build Results"));
}

#[test]
fn prop_verification_report_summary_accuracy_all_success() {
    let generator = DefaultVerificationReportGenerator::new();
    let build_results = vec![
        create_successful_build_result("linux-x86_64"),
        create_successful_build_result("macos-x86_64"),
        create_successful_build_result("windows-x86_64"),
    ];
    let verification_results = vec![
        create_verification_result("linux-x86_64", true),
        create_verification_result("macos-x86_64", true),
        create_verification_result("windows-x86_64", true),
    ];

    let report = generator
        .generate(build_results, verification_results)
        .expect("Report generation should succeed");

    assert_eq!(report.summary.total_targets, 3);
    assert_eq!(report.summary.successful_builds, 3);
    assert_eq!(report.summary.failed_builds, 0);
    assert_eq!(report.summary.verified_binaries, 3);
    assert_eq!(report.summary.failed_verifications, 0);
    assert!(report.summary.overall_success);
}

#[test]
fn prop_verification_report_summary_accuracy_with_failures() {
    let generator = DefaultVerificationReportGenerator::new();
    let build_results = vec![
        create_successful_build_result("linux-x86_64"),
        create_failed_build_result("macos-x86_64"),
        create_successful_build_result("windows-x86_64"),
    ];
    let verification_results = vec![
        create_verification_result("linux-x86_64", true),
        create_verification_result("macos-x86_64", false),
        create_verification_result("windows-x86_64", false),
    ];

    let report = generator
        .generate(build_results, verification_results)
        .expect("Report generation should succeed");

    assert_eq!(report.summary.total_targets, 3);
    assert_eq!(report.summary.successful_builds, 2);
    assert_eq!(report.summary.failed_builds, 1);
    assert_eq!(report.summary.verified_binaries, 1);
    assert_eq!(report.summary.failed_verifications, 2);
    assert!(!report.summary.overall_success);
}

proptest! {
    /// Property test: Report generation is deterministic
    ///
    /// For any set of build and verification results, generating a report multiple times
    /// should produce reports with identical summary statistics.
    #[test]
    fn prop_report_generation_is_deterministic(
        num_targets in 1usize..=10,
        num_verified in 0usize..=10
    ) {
        let generator = DefaultVerificationReportGenerator::new();

        // Create build results
        let build_results: Vec<_> = (0..num_targets)
            .map(|i| create_successful_build_result(&format!("target-{}", i)))
            .collect();

        // Create verification results (some verified, some not)
        let verification_results: Vec<_> = (0..num_targets)
            .map(|i| create_verification_result(&format!("target-{}", i), i < num_verified))
            .collect();

        // Generate report twice
        let report1 = generator
            .generate(build_results.clone(), verification_results.clone())
            .expect("First generation should succeed");

        let report2 = generator
            .generate(build_results, verification_results)
            .expect("Second generation should succeed");

        // Verify summaries are identical
        assert_eq!(report1.summary.total_targets, report2.summary.total_targets);
        assert_eq!(report1.summary.successful_builds, report2.summary.successful_builds);
        assert_eq!(report1.summary.failed_builds, report2.summary.failed_builds);
        assert_eq!(report1.summary.verified_binaries, report2.summary.verified_binaries);
        assert_eq!(report1.summary.failed_verifications, report2.summary.failed_verifications);
        assert_eq!(report1.summary.overall_success, report2.summary.overall_success);
    }

    /// Property test: Report contains all results
    ///
    /// For any set of build and verification results, the generated report should
    /// contain all provided results.
    #[test]
    fn prop_report_contains_all_results(num_targets in 1usize..=10) {
        let generator = DefaultVerificationReportGenerator::new();

        // Create build results
        let build_results: Vec<_> = (0..num_targets)
            .map(|i| create_successful_build_result(&format!("target-{}", i)))
            .collect();

        // Create verification results
        let verification_results: Vec<_> = (0..num_targets)
            .map(|i| create_verification_result(&format!("target-{}", i), true))
            .collect();

        let report = generator
            .generate(build_results.clone(), verification_results.clone())
            .expect("Generation should succeed");

        // Verify all results are in the report
        assert_eq!(report.build_results.len(), num_targets);
        assert_eq!(report.verification_results.len(), num_targets);

        // Verify each result is present
        for (i, build_result) in report.build_results.iter().enumerate() {
            assert_eq!(build_result.target.name, format!("target-{}", i));
        }

        for (i, verification_result) in report.verification_results.iter().enumerate() {
            assert_eq!(verification_result.target_name, format!("target-{}", i));
        }
    }

    /// Property test: Report can be saved and loaded
    ///
    /// For any generated report, saving to JSON and loading should preserve all data.
    #[test]
    fn prop_report_save_and_load_preserves_data(num_targets in 1usize..=5) {
        let generator = DefaultVerificationReportGenerator::new();

        // Create build results
        let build_results: Vec<_> = (0..num_targets)
            .map(|i| create_successful_build_result(&format!("target-{}", i)))
            .collect();

        // Create verification results
        let verification_results: Vec<_> = (0..num_targets)
            .map(|i| create_verification_result(&format!("target-{}", i), i % 2 == 0))
            .collect();

        let report = generator
            .generate(build_results, verification_results)
            .expect("Generation should succeed");

        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let output_path = temp_dir.path().join("report.json");

        // Save report
        generator
            .save_json(&report, &output_path)
            .expect("Save should succeed");

        // Load report
        let content = fs::read_to_string(&output_path).expect("Read should succeed");
        let loaded_report: workspace_tools::build::VerificationReport =
            serde_json::from_str(&content).expect("Deserialization should succeed");

        // Verify data is preserved
        assert_eq!(loaded_report.summary.total_targets, report.summary.total_targets);
        assert_eq!(loaded_report.summary.successful_builds, report.summary.successful_builds);
        assert_eq!(loaded_report.summary.verified_binaries, report.summary.verified_binaries);
        assert_eq!(loaded_report.build_results.len(), report.build_results.len());
        assert_eq!(loaded_report.verification_results.len(), report.verification_results.len());
    }
}
