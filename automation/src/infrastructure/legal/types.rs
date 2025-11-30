use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Supported open-source license types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::upper_case_acronyms)]
pub enum LicenseType {
    MIT,
    Apache2,
    GPL2,
    GPL3,
    BSD2,
    BSD3,
    ISC,
    MPL2,
    AGPL3,
    LGPL2,
    LGPL3,
    Unknown,
}

impl LicenseType {
    /// Parse a license type from a string (case-insensitive)
    pub fn from_str(s: &str) -> Self {
        let normalized = s.to_lowercase();
        match normalized.as_str() {
            "mit" => LicenseType::MIT,
            "apache" | "apache 2.0" | "apache-2.0" | "apache2" => LicenseType::Apache2,
            "gpl" | "gpl v2" | "gpl-2.0" | "gplv2" => LicenseType::GPL2,
            "gpl v3" | "gpl-3.0" | "gplv3" => LicenseType::GPL3,
            "bsd" | "bsd-2-clause" | "bsd 2-clause" => LicenseType::BSD2,
            "bsd-3-clause" | "bsd 3-clause" => LicenseType::BSD3,
            "isc" => LicenseType::ISC,
            "mpl" | "mpl-2.0" | "mpl 2.0" | "mpl2" => LicenseType::MPL2,
            "agpl" | "agpl-3.0" | "agpl v3" | "agplv3" => LicenseType::AGPL3,
            "lgpl" | "lgpl-2.0" | "lgpl v2" | "lgplv2" => LicenseType::LGPL2,
            "lgpl-3.0" | "lgpl v3" | "lgplv3" => LicenseType::LGPL3,
            _ => LicenseType::Unknown,
        }
    }

    /// Get the display name for the license type
    pub fn display_name(&self) -> &'static str {
        match self {
            LicenseType::MIT => "MIT",
            LicenseType::Apache2 => "Apache 2.0",
            LicenseType::GPL2 => "GPL v2",
            LicenseType::GPL3 => "GPL v3",
            LicenseType::BSD2 => "BSD 2-Clause",
            LicenseType::BSD3 => "BSD 3-Clause",
            LicenseType::ISC => "ISC",
            LicenseType::MPL2 => "MPL 2.0",
            LicenseType::AGPL3 => "AGPL v3",
            LicenseType::LGPL2 => "LGPL v2",
            LicenseType::LGPL3 => "LGPL v3",
            LicenseType::Unknown => "Unknown",
        }
    }
}

impl std::fmt::Display for LicenseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// Result of LICENSE file verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseCheckResult {
    pub exists: bool,
    pub license_type: Option<LicenseType>,
    pub format_valid: bool,
    pub message: String,
}

/// Result of copyright header scanning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderScanResult {
    pub total_files: usize,
    pub files_with_headers: usize,
    pub files_without_headers: Vec<PathBuf>,
    pub malformed_headers: Vec<(PathBuf, String)>,
}

impl HeaderScanResult {
    /// Calculate header coverage percentage
    pub fn coverage_percentage(&self) -> f64 {
        if self.total_files == 0 {
            0.0
        } else {
            (self.files_with_headers as f64 / self.total_files as f64) * 100.0
        }
    }
}

/// Represents a single dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub name: String,
    pub version: String,
    pub license: Option<String>,
}

/// License compatibility classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompatibilityLevel {
    Permissive,
    WeakCopyleft,
    StrongCopyleft,
    Unknown,
}

/// Details about a license incompatibility
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncompatibilityDetail {
    pub dependency: String,
    pub dependency_license: String,
    pub project_license: String,
    pub reason: String,
}

/// Result of dependency license compatibility checking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityReport {
    pub compatible_count: usize,
    pub incompatible_count: usize,
    pub incompatibilities: Vec<IncompatibilityDetail>,
}

/// Represents a detected private reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivateReference {
    pub file: PathBuf,
    pub line: usize,
    pub pattern_type: String,
    pub content: String,
}

/// Aggregated compliance check results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceResults {
    pub license_check: LicenseCheckResult,
    pub header_scan: HeaderScanResult,
    pub dependency_check: CompatibilityReport,
    pub private_refs: Vec<PrivateReference>,
    pub timestamp: DateTime<Utc>,
}

impl ComplianceResults {
    /// Check if all compliance checks passed
    pub fn is_compliant(&self) -> bool {
        self.license_check.exists
            && self.license_check.format_valid
            && self.header_scan.files_without_headers.is_empty()
            && self.header_scan.malformed_headers.is_empty()
            && self.dependency_check.incompatible_count == 0
            && self.private_refs.is_empty()
    }
}

/// Supported source file extensions for header scanning
pub const SUPPORTED_SOURCE_EXTENSIONS: &[&str] = &[
    ".rs", ".ts", ".tsx", ".js", ".jsx", ".py", ".go", ".kt", ".kts", ".java", ".php", ".dart",
    ".c", ".cpp", ".h", ".hpp", ".cs",
];

/// Supported dependency manifest files
pub const SUPPORTED_MANIFESTS: &[&str] = &[
    "Cargo.toml",
    "package.json",
    "package-lock.json",
    "yarn.lock",
    "requirements.txt",
    "setup.py",
    "pyproject.toml",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "composer.json",
    "pubspec.yaml",
];

/// Directories to skip during file scanning
pub const SKIP_DIRECTORIES: &[&str] = &[
    "target",
    "node_modules",
    ".git",
    ".venv",
    "venv",
    "dist",
    "build",
    ".cargo",
    "__pycache__",
    ".pytest_cache",
    ".tox",
    "vendor",
    ".bundle",
];
