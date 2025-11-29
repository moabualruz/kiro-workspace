//! Toolchain status reporting for cross-platform builds.
//!
//! This module provides data structures and utilities for tracking and reporting
//! the availability status of required toolchains.

use crate::infrastructure::build::cross_platform::BuildTarget;
use crate::infrastructure::build::toolchain::{ToolchainChecker, ToolchainInfo, ToolchainStatus};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Report of toolchain availability status for all configured targets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolchainStatusReport {
    /// Total number of targets checked
    pub total_targets: usize,

    /// Number of targets with available toolchains
    pub available_count: usize,

    /// Number of targets with missing toolchains
    pub missing_count: usize,

    /// Status information for each target
    pub target_status: HashMap<String, ToolchainInfo>,

    /// Installation instructions for missing toolchains
    pub installation_instructions: Vec<String>,
}

impl ToolchainStatusReport {
    /// Creates a new toolchain status report.
    pub fn new(
        total_targets: usize,
        available_count: usize,
        missing_count: usize,
        target_status: HashMap<String, ToolchainInfo>,
        installation_instructions: Vec<String>,
    ) -> Self {
        Self {
            total_targets,
            available_count,
            missing_count,
            target_status,
            installation_instructions,
        }
    }

    /// Checks if all toolchains are available.
    pub fn all_available(&self) -> bool {
        self.missing_count == 0
    }

    /// Gets a human-readable summary of the status.
    pub fn summary(&self) -> String {
        if self.all_available() {
            format!(
                "All {} toolchains are available",
                self.total_targets
            )
        } else {
            format!(
                "{} of {} toolchains available, {} missing",
                self.available_count, self.total_targets, self.missing_count
            )
        }
    }

    /// Gets a detailed human-readable report.
    pub fn detailed_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== Toolchain Status Report ===\n");
        report.push_str(&format!("Summary: {}\n", self.summary()));
        report.push_str("\n");

        report.push_str("Target Status:\n");
        for (name, info) in &self.target_status {
            let status_str = match info.status {
                ToolchainStatus::Available => "✓ AVAILABLE",
                ToolchainStatus::Missing => "✗ MISSING",
            };
            report.push_str(&format!("  {}: {} ({})\n", name, status_str, info.target));
        }

        if !self.installation_instructions.is_empty() {
            report.push_str("\nInstallation Instructions:\n");
            for instruction in &self.installation_instructions {
                report.push_str(&format!("  {}\n", instruction));
            }
        }

        report
    }
}

/// Trait for generating toolchain status reports.
pub trait ToolchainStatusReporter {
    /// Generates a status report for the given targets.
    ///
    /// # Arguments
    ///
    /// * `targets` - The build targets to check
    ///
    /// # Returns
    ///
    /// A toolchain status report, or an error if generation fails.
    fn generate_report(&self, targets: &[BuildTarget]) -> Result<ToolchainStatusReport, String>;
}

/// Default implementation of ToolchainStatusReporter.
pub struct DefaultToolchainStatusReporter<T: ToolchainChecker> {
    checker: T,
}

impl<T: ToolchainChecker> DefaultToolchainStatusReporter<T> {
    /// Creates a new toolchain status reporter.
    pub fn new(checker: T) -> Self {
        Self { checker }
    }
}

impl<T: ToolchainChecker> ToolchainStatusReporter for DefaultToolchainStatusReporter<T> {
    fn generate_report(&self, targets: &[BuildTarget]) -> Result<ToolchainStatusReport, String> {
        let target_status = self
            .checker
            .check_targets(targets)
            .map_err(|e| e.to_string())?;

        let available_count = target_status
            .values()
            .filter(|info| info.status == ToolchainStatus::Available)
            .count();

        let missing_count = target_status
            .values()
            .filter(|info| info.status == ToolchainStatus::Missing)
            .count();

        let installation_instructions = self
            .checker
            .get_installation_instructions(targets)
            .map_err(|e| e.to_string())?;

        Ok(ToolchainStatusReport::new(
            targets.len(),
            available_count,
            missing_count,
            target_status,
            installation_instructions,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::build::toolchain::MockToolchainChecker;

    #[test]
    fn test_toolchain_status_report_all_available() {
        let checker = MockToolchainChecker::with_all_installed();
        let targets = BuildTarget::all_defaults();

        let reporter = DefaultToolchainStatusReporter::new(checker);
        let report = reporter
            .generate_report(&targets)
            .expect("Failed to generate report");

        assert_eq!(report.total_targets, 4);
        assert_eq!(report.available_count, 4);
        assert_eq!(report.missing_count, 0);
        assert!(report.all_available());
        assert!(report.installation_instructions.is_empty());
    }

    #[test]
    fn test_toolchain_status_report_none_available() {
        let checker = MockToolchainChecker::with_none_installed();
        let targets = BuildTarget::all_defaults();

        let reporter = DefaultToolchainStatusReporter::new(checker);
        let report = reporter
            .generate_report(&targets)
            .expect("Failed to generate report");

        assert_eq!(report.total_targets, 4);
        assert_eq!(report.available_count, 0);
        assert_eq!(report.missing_count, 4);
        assert!(!report.all_available());
        assert_eq!(report.installation_instructions.len(), 4);
    }

    #[test]
    fn test_toolchain_status_report_mixed() {
        let checker = MockToolchainChecker::new(vec![
            "x86_64-unknown-linux-gnu".to_string(),
            "x86_64-apple-darwin".to_string(),
        ]);
        let targets = BuildTarget::all_defaults();

        let reporter = DefaultToolchainStatusReporter::new(checker);
        let report = reporter
            .generate_report(&targets)
            .expect("Failed to generate report");

        assert_eq!(report.total_targets, 4);
        assert_eq!(report.available_count, 2);
        assert_eq!(report.missing_count, 2);
        assert!(!report.all_available());
        assert_eq!(report.installation_instructions.len(), 2);
    }

    #[test]
    fn test_summary_all_available() {
        let report = ToolchainStatusReport::new(
            4,
            4,
            0,
            HashMap::new(),
            vec![],
        );

        assert_eq!(report.summary(), "All 4 toolchains are available");
    }

    #[test]
    fn test_summary_mixed() {
        let report = ToolchainStatusReport::new(
            4,
            2,
            2,
            HashMap::new(),
            vec![],
        );

        assert_eq!(report.summary(), "2 of 4 toolchains available, 2 missing");
    }

    #[test]
    fn test_detailed_report_all_available() {
        let checker = MockToolchainChecker::with_all_installed();
        let targets = BuildTarget::all_defaults();

        let reporter = DefaultToolchainStatusReporter::new(checker);
        let report = reporter
            .generate_report(&targets)
            .expect("Failed to generate report");

        let detailed = report.detailed_report();
        assert!(detailed.contains("=== Toolchain Status Report ==="));
        assert!(detailed.contains("All 4 toolchains are available"));
        assert!(detailed.contains("✓ AVAILABLE"));
    }

    #[test]
    fn test_detailed_report_with_missing() {
        let checker = MockToolchainChecker::with_none_installed();
        let targets = BuildTarget::all_defaults();

        let reporter = DefaultToolchainStatusReporter::new(checker);
        let report = reporter
            .generate_report(&targets)
            .expect("Failed to generate report");

        let detailed = report.detailed_report();
        assert!(detailed.contains("=== Toolchain Status Report ==="));
        assert!(detailed.contains("✗ MISSING"));
        assert!(detailed.contains("Installation Instructions:"));
        assert!(detailed.contains("rustup target add"));
    }
}
