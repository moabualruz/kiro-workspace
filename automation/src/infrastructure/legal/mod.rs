pub mod compliance_checker;
pub mod compliance_manager;
pub mod dependency_checker;
pub mod error;
pub mod file_scanner;
pub mod header_validator;
pub mod license_checker;
pub mod private_ref_scanner;
pub mod report_generator;
pub mod traits;
pub mod types;

// Re-export public types and traits
pub use compliance_checker::ComplianceChecker;
pub use compliance_manager::{ComplianceIssue, ComplianceManager, ComplianceReport, IssueSeverity};
pub use dependency_checker::DependencyCheckerImpl;
pub use error::{LegalError, LegalResult};
pub use file_scanner::FileScanner;
pub use header_validator::HeaderValidatorImpl;
pub use license_checker::LicenseCheckerImpl;
pub use private_ref_scanner::PrivateRefScannerImpl;
pub use report_generator::ReportGeneratorImpl;
pub use traits::{
    DependencyChecker, HeaderValidator, LicenseChecker, PrivateRefScanner, ReportGenerator,
};
pub use types::{
    CompatibilityLevel, CompatibilityReport, ComplianceResults, Dependency, HeaderScanResult,
    IncompatibilityDetail, LicenseCheckResult, LicenseType, PrivateReference, SKIP_DIRECTORIES,
    SUPPORTED_MANIFESTS, SUPPORTED_SOURCE_EXTENSIONS,
};
