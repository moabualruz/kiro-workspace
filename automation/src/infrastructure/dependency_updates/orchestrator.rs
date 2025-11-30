//! Orchestrator for coordinating dependency update phases
//!
//! This module provides the main orchestrator that coordinates all phases of the
//! dependency update process: audit, update, verify, and reporting.
//!
//! It also provides a security-focused orchestrator for vulnerability auditing,
//! crate assessment, and compliance verification.

use crate::infrastructure::dependency_updates::{
    AlternativeCrateFinder, AssessmentRecorder, AuditReporter, BreakingChangeAnalyzer, BuildStatus,
    BuildValidator, CargoAuditExecutor, CertificateGenerator, ComplianceChecker, ComplianceReport,
    ComplianceReporter, CrateAssessment, CratesIoClient, Dependency, DependencyScanner,
    DependencyUpdateDetail, Error, ReportGenerator, Result, SecurityAssessor, TestExecutor,
    TestStatus, UpdateReport, VersionResolver, Vulnerability, VulnerabilityParser,
};
use serde::{Deserialize, Serialize};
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

    #[test]
    fn test_security_orchestrator_config_full_audit() {
        let config = SecurityOrchestratorConfig::full_audit();
        assert!(config.perform_audit);
        assert!(config.perform_crate_assessment);
        assert!(config.perform_compliance_check);
        assert!(config.generate_reports);
        assert!(!config.interactive_mode);
    }

    #[test]
    fn test_security_orchestrator_config_audit_only() {
        let config = SecurityOrchestratorConfig::audit_only();
        assert!(config.perform_audit);
        assert!(!config.perform_crate_assessment);
        assert!(!config.perform_compliance_check);
        assert!(config.generate_reports);
        assert!(!config.interactive_mode);
    }

    #[test]
    fn test_security_orchestrator_config_interactive() {
        let config = SecurityOrchestratorConfig::interactive();
        assert!(config.perform_audit);
        assert!(config.perform_crate_assessment);
        assert!(config.perform_compliance_check);
        assert!(config.generate_reports);
        assert!(config.interactive_mode);
    }

    #[test]
    fn test_security_orchestrator_config_default() {
        let config = SecurityOrchestratorConfig::default();
        assert!(config.perform_audit);
        assert!(config.perform_crate_assessment);
        assert!(config.perform_compliance_check);
        assert!(config.generate_reports);
        assert!(!config.interactive_mode);
    }

    #[test]
    fn test_security_report_creation() {
        let vulnerabilities = Vec::new();
        let crate_assessments = Vec::new();
        let compliance_report = ComplianceReport::new("report-001", 0);

        let report = SecurityReport::new(
            vulnerabilities,
            crate_assessments,
            compliance_report,
            "# Audit Report".to_string(),
            "{}".to_string(),
            "# Compliance Report".to_string(),
        );

        assert!(report.audit_passed);
        assert!(report.compliance_passed);
        assert!(report.is_secure());
    }

    #[test]
    fn test_security_report_summary() {
        let vulnerabilities = Vec::new();
        let crate_assessments = Vec::new();
        let compliance_report = ComplianceReport::new("report-001", 0);

        let report = SecurityReport::new(
            vulnerabilities,
            crate_assessments,
            compliance_report,
            "# Audit Report".to_string(),
            "{}".to_string(),
            "# Compliance Report".to_string(),
        );

        let summary = report.summary();
        assert!(summary.contains("Security Audit Summary"));
        assert!(summary.contains("PASSED"));
        assert!(summary.contains("SECURE"));
    }

    #[test]
    fn test_security_report_with_vulnerabilities() {
        use crate::infrastructure::dependency_updates::{RemediationInfo, Severity};

        let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
        let vuln = Vulnerability::new(
            "CVE-2021-12345",
            "serde",
            Severity::High,
            "Deserialization vulnerability",
            remediation,
        );

        let vulnerabilities = vec![vuln];
        let crate_assessments = Vec::new();
        let compliance_report = ComplianceReport::new("report-001", 0);

        let report = SecurityReport::new(
            vulnerabilities,
            crate_assessments,
            compliance_report,
            "# Audit Report".to_string(),
            "{}".to_string(),
            "# Compliance Report".to_string(),
        );

        assert!(!report.audit_passed);
        assert!(!report.is_secure());
    }
}

/// Comprehensive security report from dependency security audit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityReport {
    /// Vulnerabilities found during audit
    pub vulnerabilities: Vec<Vulnerability>,

    /// Crate assessments performed
    pub crate_assessments: Vec<CrateAssessment>,

    /// Compliance report
    pub compliance_report: ComplianceReport,

    /// Markdown audit report
    pub audit_report_markdown: String,

    /// JSON audit report
    pub audit_report_json: String,

    /// Markdown compliance report
    pub compliance_report_markdown: String,

    /// Whether the security audit passed (no critical/high vulnerabilities)
    pub audit_passed: bool,

    /// Whether compliance checks passed
    pub compliance_passed: bool,
}

impl SecurityReport {
    /// Creates a new security report
    pub fn new(
        vulnerabilities: Vec<Vulnerability>,
        crate_assessments: Vec<CrateAssessment>,
        compliance_report: ComplianceReport,
        audit_report_markdown: String,
        audit_report_json: String,
        compliance_report_markdown: String,
    ) -> Self {
        // Determine if audit passed (no critical or high vulnerabilities)
        let audit_passed = vulnerabilities.iter().all(|v| {
            v.severity != crate::infrastructure::dependency_updates::Severity::Critical
                && v.severity != crate::infrastructure::dependency_updates::Severity::High
        });

        // Determine if compliance passed
        let compliance_passed = compliance_report.overall_status
            == crate::infrastructure::dependency_updates::ComplianceStatus::Pass;

        Self {
            vulnerabilities,
            crate_assessments,
            compliance_report,
            audit_report_markdown,
            audit_report_json,
            compliance_report_markdown,
            audit_passed,
            compliance_passed,
        }
    }

    /// Checks if the entire security audit passed
    pub fn is_secure(&self) -> bool {
        self.audit_passed && self.compliance_passed
    }

    /// Gets a summary of the security report
    pub fn summary(&self) -> String {
        let mut summary = String::new();
        summary.push_str("# Security Audit Summary\n\n");
        summary.push_str(&format!(
            "**Vulnerabilities Found**: {}\n",
            self.vulnerabilities.len()
        ));
        summary.push_str(&format!(
            "**Crates Assessed**: {}\n",
            self.crate_assessments.len()
        ));
        summary.push_str(&format!(
            "**Audit Status**: {}\n",
            if self.audit_passed {
                "PASSED"
            } else {
                "FAILED"
            }
        ));
        summary.push_str(&format!(
            "**Compliance Status**: {}\n",
            if self.compliance_passed {
                "PASSED"
            } else {
                "FAILED"
            }
        ));
        summary.push_str(&format!(
            "**Overall Security**: {}\n",
            if self.is_secure() {
                "SECURE"
            } else {
                "INSECURE"
            }
        ));
        summary
    }
}

/// Configuration for the dependency security orchestrator
#[derive(Debug, Clone)]
pub struct SecurityOrchestratorConfig {
    /// Whether to perform vulnerability audit
    pub perform_audit: bool,

    /// Whether to assess crates
    pub perform_crate_assessment: bool,

    /// Whether to verify compliance
    pub perform_compliance_check: bool,

    /// Whether to generate reports
    pub generate_reports: bool,

    /// Whether to run in interactive mode
    pub interactive_mode: bool,
}

impl SecurityOrchestratorConfig {
    /// Creates a full security audit configuration
    pub fn full_audit() -> Self {
        Self {
            perform_audit: true,
            perform_crate_assessment: true,
            perform_compliance_check: true,
            generate_reports: true,
            interactive_mode: false,
        }
    }

    /// Creates an audit-only configuration
    pub fn audit_only() -> Self {
        Self {
            perform_audit: true,
            perform_crate_assessment: false,
            perform_compliance_check: false,
            generate_reports: true,
            interactive_mode: false,
        }
    }

    /// Creates an interactive configuration
    pub fn interactive() -> Self {
        Self {
            perform_audit: true,
            perform_crate_assessment: true,
            perform_compliance_check: true,
            generate_reports: true,
            interactive_mode: true,
        }
    }
}

impl Default for SecurityOrchestratorConfig {
    fn default() -> Self {
        Self::full_audit()
    }
}

/// Orchestrator for coordinating dependency security operations
///
/// This orchestrator coordinates all security-related operations:
/// - Vulnerability auditing using cargo audit
/// - Third-party crate assessment
/// - Security compliance verification
/// - Comprehensive reporting
pub struct DependencySecurityOrchestrator<
    A: CargoAuditExecutor,
    P: VulnerabilityParser,
    R: AuditReporter,
    C: CratesIoClient,
    S: SecurityAssessor,
    F: AlternativeCrateFinder,
    Rec: AssessmentRecorder,
    Ch: ComplianceChecker,
    Cr: ComplianceReporter,
    G: CertificateGenerator,
> {
    /// Cargo audit executor
    audit_executor: A,

    /// Vulnerability parser
    vulnerability_parser: P,

    /// Audit reporter
    audit_reporter: R,

    /// Crates.io client for metadata
    crates_io_client: C,

    /// Security assessor
    security_assessor: S,

    /// Alternative crate finder
    alternative_finder: F,

    /// Assessment recorder
    assessment_recorder: Rec,

    /// Compliance checker
    compliance_checker: Ch,

    /// Compliance reporter
    compliance_reporter: Cr,

    /// Certificate generator
    certificate_generator: G,

    /// Configuration
    config: SecurityOrchestratorConfig,
}

impl<A, P, R, C, S, F, Rec, Ch, Cr, G>
    DependencySecurityOrchestrator<A, P, R, C, S, F, Rec, Ch, Cr, G>
where
    A: CargoAuditExecutor,
    P: VulnerabilityParser,
    R: AuditReporter,
    C: CratesIoClient,
    S: SecurityAssessor,
    F: AlternativeCrateFinder,
    Rec: AssessmentRecorder,
    Ch: ComplianceChecker,
    Cr: ComplianceReporter,
    G: CertificateGenerator,
{
    /// Creates a new dependency security orchestrator
    pub fn new(
        audit_executor: A,
        vulnerability_parser: P,
        audit_reporter: R,
        crates_io_client: C,
        security_assessor: S,
        alternative_finder: F,
        assessment_recorder: Rec,
        compliance_checker: Ch,
        compliance_reporter: Cr,
        certificate_generator: G,
        config: SecurityOrchestratorConfig,
    ) -> Self {
        Self {
            audit_executor,
            vulnerability_parser,
            audit_reporter,
            crates_io_client,
            security_assessor,
            alternative_finder,
            assessment_recorder,
            compliance_checker,
            compliance_reporter,
            certificate_generator,
            config,
        }
    }

    /// Runs a full security audit
    ///
    /// This method coordinates all security operations:
    /// 1. Executes cargo audit to find vulnerabilities
    /// 2. Assesses third-party crates for trustworthiness
    /// 3. Verifies compliance with security standards
    /// 4. Generates comprehensive reports
    ///
    /// # Arguments
    ///
    /// * `project_dir` - Path to the project directory
    /// * `dependencies` - List of dependencies to audit
    ///
    /// # Returns
    ///
    /// A comprehensive security report with all findings
    pub fn run_full_audit(
        &self,
        project_dir: &Path,
        dependencies: &[Dependency],
    ) -> Result<SecurityReport> {
        // Phase 1: Vulnerability Audit
        let vulnerabilities = if self.config.perform_audit {
            self.audit_phase(project_dir)?
        } else {
            Vec::new()
        };

        // Phase 2: Crate Assessment
        let crate_assessments = if self.config.perform_crate_assessment {
            self.assessment_phase(dependencies)?
        } else {
            Vec::new()
        };

        // Phase 3: Compliance Verification
        let compliance_report = if self.config.perform_compliance_check {
            self.compliance_phase(dependencies)?
        } else {
            ComplianceReport::new("compliance-report-skipped", dependencies.len())
        };

        // Phase 4: Report Generation
        if self.config.generate_reports {
            let audit_report_markdown = self.audit_reporter.generate_report(&vulnerabilities)?;
            let audit_report_json = self.audit_reporter.generate_json_report(&vulnerabilities)?;
            let compliance_report_markdown = self
                .compliance_reporter
                .generate_report(&compliance_report)?;

            Ok(SecurityReport::new(
                vulnerabilities,
                crate_assessments,
                compliance_report,
                audit_report_markdown,
                audit_report_json,
                compliance_report_markdown,
            ))
        } else {
            Ok(SecurityReport::new(
                vulnerabilities,
                crate_assessments,
                compliance_report,
                String::new(),
                String::new(),
                String::new(),
            ))
        }
    }

    /// Executes the vulnerability audit phase
    fn audit_phase(&self, _project_dir: &Path) -> Result<Vec<Vulnerability>> {
        // Execute cargo audit
        let audit_output = self.audit_executor.execute()?;

        // Parse vulnerabilities
        let vulnerabilities = self.vulnerability_parser.parse(&audit_output)?;

        Ok(vulnerabilities)
    }

    /// Executes the crate assessment phase
    fn assessment_phase(&self, dependencies: &[Dependency]) -> Result<Vec<CrateAssessment>> {
        let mut assessments = Vec::new();

        for dependency in dependencies {
            // Fetch metadata from crates.io
            let metadata = self
                .crates_io_client
                .fetch_metadata(&dependency.name)
                .unwrap_or_else(|_| {
                    // If metadata fetch fails, create a default one
                    use chrono::Utc;
                    crate::infrastructure::dependency_updates::CrateMetadata::new(
                        "Unknown",
                        "Unknown",
                        Utc::now(),
                    )
                });

            // Assess security
            let security_assessment = self
                .security_assessor
                .assess(&dependency.name, &metadata)
                .unwrap_or_else(|_| {
                    // If assessment fails, create a default one
                    crate::infrastructure::dependency_updates::SecurityAssessment::new(
                        crate::infrastructure::dependency_updates::MaintenanceStatus::Maintained,
                        50,
                    )
                });

            // Find alternatives
            let alternatives = self
                .alternative_finder
                .find_alternatives(&dependency.name)
                .unwrap_or_default();

            // Create assessment
            let decision = crate::infrastructure::dependency_updates::AssessmentDecision::Pending {
                review_notes: "Awaiting review".to_string(),
            };

            let mut assessment = CrateAssessment::new(
                &dependency.name,
                &dependency.current_version,
                metadata,
                security_assessment,
                decision,
            );

            // Add alternatives
            for alt in alternatives {
                assessment = assessment.with_alternative(alt);
            }

            // Record assessment
            let _ = self.assessment_recorder.record(&assessment);

            assessments.push(assessment);
        }

        Ok(assessments)
    }

    /// Executes the compliance verification phase
    fn compliance_phase(&self, dependencies: &[Dependency]) -> Result<ComplianceReport> {
        // Check compliance
        let mut report = self.compliance_checker.check_all(dependencies)?;

        // Generate certificate if all checks passed
        if report.overall_status
            == crate::infrastructure::dependency_updates::ComplianceStatus::Pass
        {
            if let Ok(certificate) = self.certificate_generator.generate(&report) {
                report = report.with_certificate(certificate);
            }
        }

        Ok(report)
    }
}
