//! Orchestrator for coordinating dependency update phases
//!
//! This module provides the main orchestrator that coordinates all phases of the
//! dependency update process: audit, update, verify, and reporting.

use crate::infrastructure::dependency_updates::{
    BreakingChangeAnalyzer, BuildStatus, BuildValidator, Dependency, DependencyScanner,
    DependencyUpdateDetail, ReportGenerator, Result, TestExecutor, TestStatus, UpdateReport,
    VersionResolver,
};
use std::path::Path;

/// Configuration for the dependency update orchestrator
#[derive(Debug, Clone)]
pub struct OrchestratorConfig {
    /// Whether to perform the audit phase
    pub perform_audit: bool,

    /// Whether to perform the update phase
    pub perform_update: bool,

    /// Whether to perform the verify phase
    pub perform_verify: bool,

    /// Whether to generate a report
    pub generate_report: bool,

    /// Whether to run in dry-run mode (no actual changes)
    pub dry_run: bool,
}

impl OrchestratorConfig {
    /// Creates a new orchestrator configuration with all phases enabled
    pub fn full_workflow() -> Self {
        Self {
            perform_audit: true,
            perform_update: true,
            perform_verify: true,
            generate_report: true,
            dry_run: false,
        }
    }

    /// Creates a new orchestrator configuration for audit only
    pub fn audit_only() -> Self {
        Self {
            perform_audit: true,
            perform_update: false,
            perform_verify: false,
            generate_report: true,
            dry_run: true,
        }
    }

    /// Creates a new orchestrator configuration for dry-run mode
    pub fn dry_run() -> Self {
        Self {
            perform_audit: true,
            perform_update: true,
            perform_verify: true,
            generate_report: true,
            dry_run: true,
        }
    }
}

impl Default for OrchestratorConfig {
    fn default() -> Self {
        Self::full_workflow()
    }
}

/// Main orchestrator for coordinating dependency updates
pub struct DependencyUpdateOrchestrator<
    S: DependencyScanner,
    A: BreakingChangeAnalyzer,
    R: VersionResolver,
    B: BuildValidator,
    T: TestExecutor,
    G: ReportGenerator,
> {
    /// Dependency scanner
    scanner: S,

    /// Breaking change analyzer
    analyzer: A,

    /// Version resolver
    resolver: R,

    /// Build validator
    build_validator: B,

    /// Test executor
    test_executor: T,

    /// Report generator
    report_generator: G,

    /// Orchestrator configuration
    config: OrchestratorConfig,
}

impl<S, A, R, B, T, G> DependencyUpdateOrchestrator<S, A, R, B, T, G>
where
    S: DependencyScanner,
    A: BreakingChangeAnalyzer,
    R: VersionResolver,
    B: BuildValidator,
    T: TestExecutor,
    G: ReportGenerator,
{
    /// Creates a new orchestrator with the given components
    pub fn new(
        scanner: S,
        analyzer: A,
        resolver: R,
        build_validator: B,
        test_executor: T,
        report_generator: G,
        config: OrchestratorConfig,
    ) -> Self {
        Self {
            scanner,
            analyzer,
            resolver,
            build_validator,
            test_executor,
            report_generator,
            config,
        }
    }

    /// Executes the full dependency update workflow
    pub fn execute(&self, project_dir: &Path) -> Result<UpdateReport> {
        // Phase 1: Audit
        let dependencies = if self.config.perform_audit {
            self.audit_phase(project_dir)?
        } else {
            Vec::new()
        };

        // Phase 2: Update
        if self.config.perform_update && !self.config.dry_run {
            self.update_phase(project_dir, &dependencies)?;
        }

        // Phase 3: Verify
        let (build_status, test_status, details) = if self.config.perform_verify {
            self.verify_phase(project_dir, &dependencies)?
        } else {
            (BuildStatus::Success, TestStatus::AllPassed, Vec::new())
        };

        // Phase 4: Report
        if self.config.generate_report {
            let breaking_changes = self.analyzer.analyze_breaking_changes(&dependencies)?;
            self.report_generator.generate_report(
                &dependencies,
                &breaking_changes,
                &details,
                build_status,
                test_status,
            )
        } else {
            Ok(UpdateReport::default())
        }
    }

    /// Executes the audit phase: scan and analyze dependencies
    fn audit_phase(&self, project_dir: &Path) -> Result<Vec<Dependency>> {
        // Scan dependencies
        let dependencies = self.scanner.scan_dependencies(project_dir)?;

        // Analyze breaking changes
        let _breaking_changes = self.analyzer.analyze_breaking_changes(&dependencies)?;

        Ok(dependencies)
    }

    /// Executes the update phase: resolve versions and update files
    fn update_phase(&self, project_dir: &Path, dependencies: &[Dependency]) -> Result<()> {
        // Update dependencies in Cargo.toml
        let _update_result = self
            .resolver
            .update_dependencies(project_dir, dependencies)?;

        // Validate semantic versioning constraints
        self.resolver.validate_semver_constraints(dependencies)?;

        Ok(())
    }

    /// Executes the verify phase: build and test
    fn verify_phase(
        &self,
        project_dir: &Path,
        dependencies: &[Dependency],
    ) -> Result<(BuildStatus, TestStatus, Vec<DependencyUpdateDetail>)> {
        // Build validation
        let build_result = self.build_validator.validate_build(project_dir)?;
        let build_status = if build_result.success {
            BuildStatus::Success
        } else {
            BuildStatus::Failed(build_result.errors.clone())
        };

        // Test execution
        let test_result = self.test_executor.execute_tests(project_dir)?;
        let test_status = if test_result.all_passed() {
            TestStatus::AllPassed
        } else {
            TestStatus::SomeFailed(test_result.failures.clone())
        };

        // Create details for each dependency
        let details = dependencies
            .iter()
            .map(|dep| DependencyUpdateDetail::new(dep.to_owned()))
            .collect();

        Ok((build_status, test_status, details))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_orchestrator_config_full_workflow() {
        let config = OrchestratorConfig::full_workflow();
        assert!(config.perform_audit);
        assert!(config.perform_update);
        assert!(config.perform_verify);
        assert!(config.generate_report);
        assert!(!config.dry_run);
    }

    #[test]
    fn test_orchestrator_config_audit_only() {
        let config = OrchestratorConfig::audit_only();
        assert!(config.perform_audit);
        assert!(!config.perform_update);
        assert!(!config.perform_verify);
        assert!(config.generate_report);
        assert!(config.dry_run);
    }

    #[test]
    fn test_orchestrator_config_dry_run() {
        let config = OrchestratorConfig::dry_run();
        assert!(config.perform_audit);
        assert!(config.perform_update);
        assert!(config.perform_verify);
        assert!(config.generate_report);
        assert!(config.dry_run);
    }

    #[test]
    fn test_orchestrator_config_default() {
        let config = OrchestratorConfig::default();
        assert!(config.perform_audit);
        assert!(config.perform_update);
        assert!(config.perform_verify);
        assert!(config.generate_report);
        assert!(!config.dry_run);
    }
}
