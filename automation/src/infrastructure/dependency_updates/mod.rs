//! # Dependency Updates Module
//!
//! Provides systematic auditing, updating, and verification of project dependencies.
//!
//! ## Overview
//!
//! The dependency updates module follows a three-phase approach:
//!
//! 1. **Audit Phase**: Scan and analyze all dependencies, identifying current versions,
//!    latest versions, and breaking changes
//! 2. **Update Phase**: Apply updates to `Cargo.toml` and resolve conflicts
//! 3. **Verification Phase**: Run tests and validate compatibility
//!
//! This module ensures that dependency updates are safe, well-documented, and maintain
//! project stability while providing access to new features and security patches.
//!
//! ## Core Types
//!
//! - `Dependency` - Represents a project dependency with version information
//! - `BreakingChange` - Represents a breaking change between versions
//! - `UpdateReport` - Comprehensive report of audit, update, and verification results
//! - `Error` - Error types for dependency update operations
//! - `DependencyUpdateOrchestrator` - Main orchestrator coordinating all phases
//!
//! ## Architecture
//!
//! The module is organized into specialized components:
//!
//! - **Scanner** (`scanner.rs`) - Scans `Cargo.toml` and `Cargo.lock` to identify dependencies
//! - **Analyzer** (`analyzer.rs`) - Detects breaking changes between versions
//! - **Resolver** (`resolver.rs`) - Updates `Cargo.toml` with new versions
//! - **Build Validator** (`build_validator.rs`) - Validates builds after updates
//! - **Test Executor** (`test_executor.rs`) - Runs test suite to verify compatibility
//! - **Report Generator** (`report_generator.rs`) - Generates comprehensive reports
//! - **Orchestrator** (`orchestrator.rs`) - Coordinates all phases
//!
//! ## Usage Examples
//!
//! ### Full Workflow
//!
//! ```ignore
//! use workspace_tools::infrastructure::dependency_updates::{
//!     DependencyUpdateOrchestrator, OrchestratorConfig,
//!     DefaultDependencyScanner, DefaultBreakingChangeAnalyzer,
//!     DefaultVersionResolver, DefaultBuildValidator,
//!     DefaultTestExecutor, DefaultReportGenerator,
//! };
//! use std::path::Path;
//!
//! let config = OrchestratorConfig::full_workflow();
//! let orchestrator = DependencyUpdateOrchestrator::new(
//!     DefaultDependencyScanner::new(),
//!     DefaultBreakingChangeAnalyzer::new(),
//!     DefaultVersionResolver::new(),
//!     DefaultBuildValidator::new(),
//!     DefaultTestExecutor::new(),
//!     DefaultReportGenerator::new(),
//!     config,
//! );
//!
//! let report = orchestrator.execute(Path::new("."))?;
//! println!("Updated {} dependencies", report.dependencies_updated);
//! ```
//!
//! ### Audit Only
//!
//! ```ignore
//! use workspace_tools::infrastructure::dependency_updates::OrchestratorConfig;
//!
//! let config = OrchestratorConfig::audit_only();
//! // This will scan dependencies and identify breaking changes
//! // without actually updating anything
//! ```
//!
//! ### Dry Run
//!
//! ```ignore
//! use workspace_tools::infrastructure::dependency_updates::OrchestratorConfig;
//!
//! let config = OrchestratorConfig::dry_run();
//! // This will perform all phases but not write changes to disk
//! ```
//!
//! ## Breaking Changes
//!
//! The module automatically detects and documents breaking changes:
//!
//! - **API Changes**: Function signatures, trait definitions, or public types that changed
//! - **Behavior Changes**: Changes in how functions behave or what they return
//! - **Feature Removals**: Features or APIs that were removed
//! - **Dependency Changes**: Changes in transitive dependencies
//!
//! Each breaking change includes:
//! - Description of what changed
//! - Migration guide with code examples
//! - Severity level (Low, Medium, High, Critical)
//! - Category for classification
//!
//! ## Error Handling
//!
//! The module provides comprehensive error handling:
//!
//! - **Audit Errors**: Failures reading `Cargo.toml`/`Cargo.lock` or fetching versions
//! - **Update Errors**: Conflicts during version resolution or file writing
//! - **Verification Errors**: Build failures or test failures
//! - **Network Errors**: Failures communicating with crates.io
//!
//! All errors include context and suggestions for resolution.
//!
//! ## Reports
//!
//! The module generates comprehensive reports including:
//!
//! - Summary of all dependencies scanned and updated
//! - List of breaking changes with migration guidance
//! - Build and test results
//! - Detailed information about each dependency update
//! - Recommendations for next steps
//!
//! Reports can be exported in multiple formats (JSON, Markdown, HTML).
//!
//! ## Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::dependency_updates::{Dependency, BreakingChange, UpdateReport};
//!
//! let dependency = Dependency::new("serde", "1.0.0", "1.1.0", true);
//! let breaking_change = BreakingChange::new(
//!     "serde",
//!     "1.0.0",
//!     "1.1.0",
//!     "API change in serialization",
//! ).with_migration_guide("Update your code to use the new API");
//!
//! let report = UpdateReport::new()
//!     .with_dependencies_scanned(10)
//!     .with_dependencies_updated(5)
//!     .with_breaking_changes_found(1);
//! ```

pub mod analyzer;
pub mod audit_engine;
pub mod build_validator;
pub mod compliance;
pub mod compliance_standards;
pub mod crate_assessment;
pub mod error;
pub mod orchestrator;
pub mod report_generator;
pub mod resolver;
pub mod scanner;
pub mod test_executor;
pub mod types;

#[allow(unused_imports)]
pub use analyzer::{BreakingChangeAnalyzer, DefaultBreakingChangeAnalyzer};
#[allow(unused_imports)]
pub use audit_engine::{
    AuditReporter, CargoAuditExecutor, DefaultAuditReporter, DefaultCargoAuditExecutor,
    DefaultSeverityCategorizer, DefaultVulnerabilityParser, SeverityCategorizer,
    VulnerabilityParser,
};
#[allow(unused_imports)]
pub use build_validator::{BuildResult, BuildValidator, DefaultBuildValidator};
pub use error::{Error, Result};
#[allow(unused_imports)]
pub use orchestrator::{
    DependencyUpdateOrchestrator, OrchestratorConfig, DependencySecurityOrchestrator,
    SecurityOrchestratorConfig, SecurityReport,
};
#[allow(unused_imports)]
pub use report_generator::{DefaultReportGenerator, ReportGenerator};
#[allow(unused_imports)]
pub use resolver::{DefaultVersionResolver, UpdateResult, VersionResolver};
#[allow(unused_imports)]
pub use scanner::{DefaultDependencyScanner, DependencyScanner};
#[allow(unused_imports)]
pub use test_executor::{DefaultTestExecutor, TestExecutor, TestResult};
pub use compliance::{
    CertificateGenerator, ComplianceCertificate, ComplianceChecker, ComplianceReport,
    ComplianceReporter, ComplianceResult, ComplianceStatus, DefaultCertificateGenerator,
    DefaultComplianceChecker, DefaultComplianceReporter, Violation,
};
pub use compliance_standards::{
    ComplianceStandard, ComplianceStandardRegistry, DocumentedCratesStandard,
    MaintainedCratesStandard, NoVulnerabilitiesStandard,
};
pub use crate_assessment::{
    AlternativeCrate, AlternativeCrateFinder, AssessmentDecision, AssessmentRecorder,
    CrateAssessment, CrateMetadata, CratesIoClient, DefaultAlternativeCrateFinder,
    DefaultAssessmentRecorder, DefaultCratesIoClient, DefaultSecurityAssessor, MaintenanceStatus,
    PublicationRecord, SecurityAssessment, SecurityAssessor,
};
pub use types::{
    BreakingChange, BreakingChangeCategory, BuildStatus, Dependency, DependencyUpdateDetail,
    RemediationInfo, Severity, TestStatus, UpdateReport, Vulnerability,
};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::dependency_updates::prelude::*;
/// ```
#[allow(unused_imports)]
pub mod prelude {
    pub use crate::infrastructure::dependency_updates::{
        analyzer::{BreakingChangeAnalyzer, DefaultBreakingChangeAnalyzer},
        audit_engine::{
            AuditReporter, CargoAuditExecutor, DefaultAuditReporter, DefaultCargoAuditExecutor,
            DefaultSeverityCategorizer, DefaultVulnerabilityParser, SeverityCategorizer,
            VulnerabilityParser,
        },
        build_validator::{BuildResult, BuildValidator, DefaultBuildValidator},
        compliance::{
            CertificateGenerator, ComplianceCertificate, ComplianceChecker, ComplianceReport,
            ComplianceReporter, ComplianceResult, ComplianceStatus, DefaultCertificateGenerator,
            DefaultComplianceChecker, DefaultComplianceReporter, Violation,
        },
        compliance_standards::{
            ComplianceStandard, ComplianceStandardRegistry, DocumentedCratesStandard,
            MaintainedCratesStandard, NoVulnerabilitiesStandard,
        },
        crate_assessment::{
            AlternativeCrate, AlternativeCrateFinder, AssessmentDecision, AssessmentRecorder,
            CrateAssessment, CrateMetadata, CratesIoClient, DefaultAlternativeCrateFinder,
            DefaultAssessmentRecorder, DefaultCratesIoClient, DefaultSecurityAssessor,
            MaintenanceStatus, PublicationRecord, SecurityAssessment, SecurityAssessor,
        },
        error::{Error, Result},
        orchestrator::{
            DependencyUpdateOrchestrator, OrchestratorConfig, DependencySecurityOrchestrator,
            SecurityOrchestratorConfig, SecurityReport,
        },
        report_generator::{DefaultReportGenerator, ReportGenerator},
        resolver::{DefaultVersionResolver, UpdateResult, VersionResolver},
        scanner::{DefaultDependencyScanner, DependencyScanner},
        test_executor::{DefaultTestExecutor, TestExecutor, TestResult},
        types::{
            BreakingChange, BreakingChangeCategory, BuildStatus, Dependency,
            DependencyUpdateDetail, RemediationInfo, Severity, TestStatus, UpdateReport,
            Vulnerability,
        },
    };
}
