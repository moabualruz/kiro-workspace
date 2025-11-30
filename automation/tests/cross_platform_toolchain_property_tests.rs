//! Property-based tests for cross-platform toolchain verification.
//!
//! **Feature: f25-cross-platform, Property 3: Toolchain Availability Reporting**
//! **Validates: Requirements F25-1.3, F25-1.4**
//!
//! **Feature: f25-cross-platform, Property 4: Toolchain Check on Initialization**
//! **Validates: Requirements F25-2.1**
//!
//! **Feature: f25-cross-platform, Property 5: Missing Toolchain Error Messages**
//! **Validates: Requirements F25-2.2**

use proptest::prelude::*;
use workspace_tools::build::{
    BuildTarget, DefaultToolchainStatusReporter, ToolchainStatusReporter,
};

#[cfg(test)]
mod mock_toolchain_checker {
    use std::collections::HashMap;
    use workspace_tools::build::{BuildTarget, ToolchainChecker, ToolchainError, ToolchainInfo};

    /// Mock toolchain checker for property testing
    pub struct MockToolchainChecker {
        installed_targets: Vec<String>,
    }

    impl MockToolchainChecker {
        pub fn new(installed_targets: Vec<String>) -> Self {
            Self { installed_targets }
        }
    }

    impl ToolchainChecker for MockToolchainChecker {
        fn check_toolchain(&self, target: &str) -> Result<ToolchainInfo, ToolchainError> {
            if self.installed_targets.contains(&target.to_string()) {
                Ok(ToolchainInfo::available(target.to_string()))
            } else {
                Ok(ToolchainInfo::missing(target.to_string()))
            }
        }

        fn check_targets(
            &self,
            targets: &[BuildTarget],
        ) -> Result<HashMap<String, ToolchainInfo>, ToolchainError> {
            let mut result = HashMap::new();
            for target in targets {
                let info = if self.installed_targets.contains(&target.rustup_target) {
                    ToolchainInfo::available(target.rustup_target.clone())
                } else {
                    ToolchainInfo::missing(target.rustup_target.clone())
                };
                result.insert(target.name.clone(), info);
            }
            Ok(result)
        }

        fn get_installation_instructions(
            &self,
            targets: &[BuildTarget],
        ) -> Result<Vec<String>, ToolchainError> {
            let status = self.check_targets(targets)?;
            let instructions: Vec<String> = status
                .values()
                .filter_map(|info| info.installation_instruction.clone())
                .collect();
            Ok(instructions)
        }
    }
}

use mock_toolchain_checker::MockToolchainChecker;

/// Property 3: Toolchain Availability Reporting
///
/// For any set of configured targets, the toolchain verification report SHALL accurately
/// identify which targets have available toolchains and which are missing, with no false
/// positives or false negatives.
#[test]
fn property_toolchain_availability_reporting_accurate() {
    proptest!(|(
        num_installed in 0usize..=4,
    )| {
        // Create a set of installed targets
        let all_targets = BuildTarget::all_defaults();
        let installed_targets: Vec<String> = all_targets
            .iter()
            .take(num_installed)
            .map(|t| t.rustup_target.clone())
            .collect();

        let checker = MockToolchainChecker::new(installed_targets.clone());
        let reporter = DefaultToolchainStatusReporter::new(checker);

        let report = reporter
            .generate_report(&all_targets)
            .expect("Failed to generate report");

        // Verify counts are accurate
        prop_assert_eq!(report.total_targets, 4);
        prop_assert_eq!(report.available_count, num_installed);
        prop_assert_eq!(report.missing_count, 4 - num_installed);

        // Verify each target status is correct
        for target in &all_targets {
            let info = report
                .target_status
                .get(&target.name)
                .expect("Target not found in report");

            let is_installed = installed_targets.contains(&target.rustup_target);
            let is_available = info.status == workspace_tools::build::ToolchainStatus::Available;

            prop_assert_eq!(is_available, is_installed, "Status mismatch for {}", target.name);
        }

        // Verify installation instructions are provided for missing toolchains
        let expected_instructions = 4 - num_installed;
        prop_assert_eq!(report.installation_instructions.len(), expected_instructions);

        // Verify all installation instructions are valid
        for instruction in &report.installation_instructions {
            prop_assert!(instruction.starts_with("rustup target add "));
        }
    });
}

/// Property 4: Toolchain Check on Initialization
///
/// For any build system initialization, the system SHALL check for required toolchains
/// for each configured target and report the status before proceeding with compilation.
#[test]
fn property_toolchain_check_on_initialization() {
    proptest!(|(
        num_installed in 0usize..=4,
    )| {
        let all_targets = BuildTarget::all_defaults();
        let installed_targets: Vec<String> = all_targets
            .iter()
            .take(num_installed)
            .map(|t| t.rustup_target.clone())
            .collect();

        let checker = MockToolchainChecker::new(installed_targets.clone());
        let reporter = DefaultToolchainStatusReporter::new(checker);

        // Generate report (simulating initialization check)
        let report = reporter
            .generate_report(&all_targets)
            .expect("Failed to generate report");

        // Verify that all targets were checked
        prop_assert_eq!(report.target_status.len(), all_targets.len());

        // Verify that the report contains status for every target
        for target in &all_targets {
            prop_assert!(
                report.target_status.contains_key(&target.name),
                "Target {} not checked during initialization",
                target.name
            );
        }

        // Verify that the summary is generated
        let summary = report.summary();
        prop_assert!(!summary.is_empty());
    });
}

/// Property 5: Missing Toolchain Error Messages
///
/// For any missing toolchain, the error message SHALL include specific installation
/// instructions (e.g., "rustup target add x86_64-apple-darwin") that can be executed
/// to resolve the issue.
#[test]
fn property_missing_toolchain_error_messages() {
    proptest!(|(
        num_installed in 0usize..=3,
    )| {
        let all_targets = BuildTarget::all_defaults();
        let installed_targets: Vec<String> = all_targets
            .iter()
            .take(num_installed)
            .map(|t| t.rustup_target.clone())
            .collect();

        let checker = MockToolchainChecker::new(installed_targets.clone());
        let reporter = DefaultToolchainStatusReporter::new(checker);

        let report = reporter
            .generate_report(&all_targets)
            .expect("Failed to generate report");

        // For each missing toolchain, verify installation instruction exists
        for target in &all_targets {
            let info = report
                .target_status
                .get(&target.name)
                .expect("Target not found");

            let is_installed = installed_targets.contains(&target.rustup_target);

            if !is_installed {
                // Verify installation instruction is provided
                prop_assert!(
                    info.installation_instruction.is_some(),
                    "No installation instruction for missing target {}",
                    target.name
                );

                let instruction = info.installation_instruction.as_ref().unwrap();

                // Verify instruction format
                prop_assert!(
                    instruction.starts_with("rustup target add "),
                    "Invalid instruction format: {}",
                    instruction
                );

                // Verify instruction contains the correct target
                prop_assert!(
                    instruction.contains(&target.rustup_target),
                    "Instruction doesn't contain target: {}",
                    target.rustup_target
                );

                // Verify instruction is in the report's installation_instructions list
                prop_assert!(
                    report.installation_instructions.contains(instruction),
                    "Instruction not in report: {}",
                    instruction
                );
            }
        }
    });
}

/// Additional test: Verify report summary is accurate
#[test]
fn property_report_summary_accuracy() {
    proptest!(|(
        num_installed in 0usize..=4,
    )| {
        let all_targets = BuildTarget::all_defaults();
        let installed_targets: Vec<String> = all_targets
            .iter()
            .take(num_installed)
            .map(|t| t.rustup_target.clone())
            .collect();

        let checker = MockToolchainChecker::new(installed_targets);
        let reporter = DefaultToolchainStatusReporter::new(checker);

        let report = reporter
            .generate_report(&all_targets)
            .expect("Failed to generate report");

        let summary = report.summary();

        if num_installed == 4 {
            prop_assert!(summary.contains("All 4 toolchains are available"));
        } else {
            let expected_installed = format!("{} of 4", num_installed);
            let expected_missing = format!("{} missing", 4 - num_installed);
            prop_assert!(summary.contains(&expected_installed));
            prop_assert!(summary.contains(&expected_missing));
        }
    });
}

/// Additional test: Verify all_available() method is correct
#[test]
fn property_all_available_correctness() {
    proptest!(|(
        num_installed in 0usize..=4,
    )| {
        let all_targets = BuildTarget::all_defaults();
        let installed_targets: Vec<String> = all_targets
            .iter()
            .take(num_installed)
            .map(|t| t.rustup_target.clone())
            .collect();

        let checker = MockToolchainChecker::new(installed_targets);
        let reporter = DefaultToolchainStatusReporter::new(checker);

        let report = reporter
            .generate_report(&all_targets)
            .expect("Failed to generate report");

        let expected_all_available = num_installed == 4;
        prop_assert_eq!(report.all_available(), expected_all_available);
    });
}
