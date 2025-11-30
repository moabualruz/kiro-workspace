//! Core data types for dependency updates

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Information about how to remediate a vulnerability
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemediationInfo {
    /// Minimum secure version if a patch is available
    pub patched_version: Option<String>,

    /// Workaround if no patch is available
    pub workaround: Option<String>,

    /// Recommended action to take
    pub recommendation: String,
}

impl RemediationInfo {
    /// Creates a new remediation info with a patched version
    pub fn with_patch(version: impl Into<String>, recommendation: impl Into<String>) -> Self {
        Self {
            patched_version: Some(version.into()),
            workaround: None,
            recommendation: recommendation.into(),
        }
    }

    /// Creates a new remediation info with a workaround
    pub fn with_workaround(
        workaround: impl Into<String>,
        recommendation: impl Into<String>,
    ) -> Self {
        Self {
            patched_version: None,
            workaround: Some(workaround.into()),
            recommendation: recommendation.into(),
        }
    }
}

/// Represents a known vulnerability in a dependency
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Vulnerability {
    /// CVE identifier (e.g., "CVE-2021-12345")
    pub cve_id: String,

    /// Name of the affected crate
    pub crate_name: String,

    /// Affected version ranges
    pub affected_versions: Vec<String>,

    /// Severity level of the vulnerability
    pub severity: Severity,

    /// Description of the vulnerability
    pub description: String,

    /// Remediation information
    pub remediation: RemediationInfo,

    /// When the vulnerability was discovered
    pub discovered_date: DateTime<Utc>,
}

impl Vulnerability {
    /// Creates a new vulnerability
    pub fn new(
        cve_id: impl Into<String>,
        crate_name: impl Into<String>,
        severity: Severity,
        description: impl Into<String>,
        remediation: RemediationInfo,
    ) -> Self {
        Self {
            cve_id: cve_id.into(),
            crate_name: crate_name.into(),
            affected_versions: Vec::new(),
            severity,
            description: description.into(),
            remediation,
            discovered_date: Utc::now(),
        }
    }

    /// Adds an affected version range
    pub fn with_affected_version(mut self, version: impl Into<String>) -> Self {
        self.affected_versions.push(version.into());
        self
    }

    /// Sets the discovered date
    pub fn with_discovered_date(mut self, date: DateTime<Utc>) -> Self {
        self.discovered_date = date;
        self
    }
}

/// Represents a project dependency with version information
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Dependency {
    /// Name of the dependency
    pub name: String,

    /// Current version
    pub current_version: String,

    /// Latest available version
    pub latest_version: String,

    /// Whether this is a direct dependency (vs transitive)
    pub is_direct: bool,

    /// Features enabled for this dependency
    pub features: Vec<String>,

    /// Whether this version is yanked
    pub yanked: bool,
}

impl Dependency {
    /// Creates a new dependency
    pub fn new(
        name: impl Into<String>,
        current_version: impl Into<String>,
        latest_version: impl Into<String>,
        is_direct: bool,
    ) -> Self {
        Self {
            name: name.into(),
            current_version: current_version.into(),
            latest_version: latest_version.into(),
            is_direct,
            features: Vec::new(),
            yanked: false,
        }
    }

    /// Sets the features for this dependency
    pub fn with_features(mut self, features: Vec<String>) -> Self {
        self.features = features;
        self
    }

    /// Sets whether this version is yanked
    pub fn with_yanked(mut self, yanked: bool) -> Self {
        self.yanked = yanked;
        self
    }

    /// Checks if an update is available
    pub fn has_update(&self) -> bool {
        self.current_version != self.latest_version
    }
}

/// Represents a breaking change between versions
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BreakingChange {
    /// Name of the dependency
    pub dependency: String,

    /// Version this change is from
    pub from_version: String,

    /// Version this change is to
    pub to_version: String,

    /// Category of the breaking change
    pub category: BreakingChangeCategory,

    /// Description of the breaking change
    pub description: String,

    /// Migration guide for this breaking change
    pub migration_guide: String,

    /// Severity of the breaking change
    pub severity: Severity,
}

impl BreakingChange {
    /// Creates a new breaking change
    pub fn new(
        dependency: impl Into<String>,
        from_version: impl Into<String>,
        to_version: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            dependency: dependency.into(),
            from_version: from_version.into(),
            to_version: to_version.into(),
            category: BreakingChangeCategory::ApiChange,
            description: description.into(),
            migration_guide: String::new(),
            severity: Severity::Medium,
        }
    }

    /// Sets the category of this breaking change
    pub fn with_category(mut self, category: BreakingChangeCategory) -> Self {
        self.category = category;
        self
    }

    /// Sets the migration guide for this breaking change
    pub fn with_migration_guide(mut self, guide: impl Into<String>) -> Self {
        self.migration_guide = guide.into();
        self
    }

    /// Sets the severity of this breaking change
    pub fn with_severity(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self
    }
}

/// Category of a breaking change
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BreakingChangeCategory {
    /// API change (function signature, trait, etc.)
    ApiChange,

    /// Behavior change (different output or side effects)
    BehaviorChange,

    /// Feature removal
    FeatureRemoval,

    /// Dependency change
    DependencyChange,
}

/// Severity level of a breaking change
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Low severity - minor impact
    Low,

    /// Medium severity - moderate impact
    Medium,

    /// High severity - significant impact
    High,

    /// Critical severity - breaking impact
    Critical,
}

/// Comprehensive report of dependency updates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateReport {
    /// Timestamp when the report was generated
    pub timestamp: DateTime<Utc>,

    /// Number of dependencies scanned
    pub dependencies_scanned: usize,

    /// Number of dependencies updated
    pub dependencies_updated: usize,

    /// Number of breaking changes found
    pub breaking_changes_found: usize,

    /// Build status after updates
    pub build_status: BuildStatus,

    /// Test status after updates
    pub test_status: TestStatus,

    /// Detailed information about each dependency update
    pub details: Vec<DependencyUpdateDetail>,
}

impl UpdateReport {
    /// Creates a new update report
    pub fn new() -> Self {
        Self {
            timestamp: Utc::now(),
            dependencies_scanned: 0,
            dependencies_updated: 0,
            breaking_changes_found: 0,
            build_status: BuildStatus::Success,
            test_status: TestStatus::AllPassed,
            details: Vec::new(),
        }
    }

    /// Sets the number of dependencies scanned
    pub fn with_dependencies_scanned(mut self, count: usize) -> Self {
        self.dependencies_scanned = count;
        self
    }

    /// Sets the number of dependencies updated
    pub fn with_dependencies_updated(mut self, count: usize) -> Self {
        self.dependencies_updated = count;
        self
    }

    /// Sets the number of breaking changes found
    pub fn with_breaking_changes_found(mut self, count: usize) -> Self {
        self.breaking_changes_found = count;
        self
    }

    /// Sets the build status
    pub fn with_build_status(mut self, status: BuildStatus) -> Self {
        self.build_status = status;
        self
    }

    /// Sets the test status
    pub fn with_test_status(mut self, status: TestStatus) -> Self {
        self.test_status = status;
        self
    }

    /// Adds a detail to the report
    pub fn add_detail(mut self, detail: DependencyUpdateDetail) -> Self {
        self.details.push(detail);
        self
    }
}

impl Default for UpdateReport {
    fn default() -> Self {
        Self::new()
    }
}

/// Build status after dependency updates
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", content = "errors")]
pub enum BuildStatus {
    /// Build succeeded
    Success,

    /// Build failed with errors
    Failed(Vec<String>),
}

/// Test status after dependency updates
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", content = "failures")]
pub enum TestStatus {
    /// All tests passed
    AllPassed,

    /// Some tests failed
    SomeFailed(Vec<String>),
}

/// Detailed information about a dependency update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyUpdateDetail {
    /// The dependency that was updated
    pub dependency: Dependency,

    /// Breaking changes for this dependency
    pub breaking_changes: Vec<BreakingChange>,

    /// Whether the update was successful
    pub success: bool,

    /// Error message if update failed
    pub error: Option<String>,
}

impl DependencyUpdateDetail {
    /// Creates a new dependency update detail
    pub fn new(dependency: Dependency) -> Self {
        Self {
            dependency,
            breaking_changes: Vec::new(),
            success: true,
            error: None,
        }
    }

    /// Adds a breaking change to this detail
    pub fn add_breaking_change(mut self, change: BreakingChange) -> Self {
        self.breaking_changes.push(change);
        self
    }

    /// Marks this update as failed with an error message
    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.success = false;
        self.error = Some(error.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dependency_creation() {
        let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
        assert_eq!(dep.name, "serde");
        assert_eq!(dep.current_version, "1.0.0");
        assert_eq!(dep.latest_version, "1.1.0");
        assert!(dep.is_direct);
        assert!(!dep.yanked);
    }

    #[test]
    fn test_dependency_has_update() {
        let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
        assert!(dep.has_update());

        let dep_no_update = Dependency::new("serde", "1.0.0", "1.0.0", true);
        assert!(!dep_no_update.has_update());
    }

    #[test]
    fn test_dependency_with_features() {
        let dep = Dependency::new("serde", "1.0.0", "1.1.0", true)
            .with_features(vec!["derive".to_string(), "json".to_string()]);
        assert_eq!(dep.features.len(), 2);
        assert!(dep.features.contains(&"derive".to_string()));
    }

    #[test]
    fn test_breaking_change_creation() {
        let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed");
        assert_eq!(change.dependency, "serde");
        assert_eq!(change.from_version, "1.0.0");
        assert_eq!(change.to_version, "2.0.0");
        assert_eq!(change.description, "API changed");
    }

    #[test]
    fn test_breaking_change_with_category() {
        let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
            .with_category(BreakingChangeCategory::ApiChange)
            .with_severity(Severity::High);
        assert_eq!(change.category, BreakingChangeCategory::ApiChange);
        assert_eq!(change.severity, Severity::High);
    }

    #[test]
    fn test_update_report_creation() {
        let report = UpdateReport::new()
            .with_dependencies_scanned(10)
            .with_dependencies_updated(5)
            .with_breaking_changes_found(2);
        assert_eq!(report.dependencies_scanned, 10);
        assert_eq!(report.dependencies_updated, 5);
        assert_eq!(report.breaking_changes_found, 2);
    }

    #[test]
    fn test_update_report_default() {
        let report = UpdateReport::default();
        assert_eq!(report.dependencies_scanned, 0);
        assert_eq!(report.build_status, BuildStatus::Success);
        assert_eq!(report.test_status, TestStatus::AllPassed);
    }

    #[test]
    fn test_dependency_update_detail() {
        let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
        let detail = DependencyUpdateDetail::new(dep.clone());
        assert_eq!(detail.dependency, dep);
        assert!(detail.success);
        assert!(detail.error.is_none());
    }

    #[test]
    fn test_dependency_update_detail_with_error() {
        let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
        let detail = DependencyUpdateDetail::new(dep).with_error("Update failed");
        assert!(!detail.success);
        assert_eq!(detail.error, Some("Update failed".to_string()));
    }

    #[test]
    fn test_serialization_dependency() {
        let dep = Dependency::new("serde", "1.0.0", "1.1.0", true);
        let json = serde_json::to_string(&dep).unwrap();
        let deserialized: Dependency = serde_json::from_str(&json).unwrap();
        assert_eq!(dep, deserialized);
    }

    #[test]
    fn test_serialization_breaking_change() {
        let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed");
        let json = serde_json::to_string(&change).unwrap();
        let deserialized: BreakingChange = serde_json::from_str(&json).unwrap();
        assert_eq!(change, deserialized);
    }

    #[test]
    fn test_serialization_update_report() {
        let report = UpdateReport::new()
            .with_dependencies_scanned(10)
            .with_dependencies_updated(5);
        let json = serde_json::to_string(&report).unwrap();
        let deserialized: UpdateReport = serde_json::from_str(&json).unwrap();
        assert_eq!(
            report.dependencies_scanned,
            deserialized.dependencies_scanned
        );
        assert_eq!(
            report.dependencies_updated,
            deserialized.dependencies_updated
        );
    }

    #[test]
    fn test_remediation_info_with_patch() {
        let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
        assert_eq!(remediation.patched_version, Some("1.2.0".to_string()));
        assert!(remediation.workaround.is_none());
        assert_eq!(remediation.recommendation, "Update to patched version");
    }

    #[test]
    fn test_remediation_info_with_workaround() {
        let remediation = RemediationInfo::with_workaround(
            "Disable feature X",
            "Apply workaround until patch available",
        );
        assert!(remediation.patched_version.is_none());
        assert_eq!(
            remediation.workaround,
            Some("Disable feature X".to_string())
        );
        assert_eq!(
            remediation.recommendation,
            "Apply workaround until patch available"
        );
    }

    #[test]
    fn test_vulnerability_creation() {
        let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
        let vuln = Vulnerability::new(
            "CVE-2021-12345",
            "serde",
            Severity::High,
            "Deserialization vulnerability",
            remediation,
        );
        assert_eq!(vuln.cve_id, "CVE-2021-12345");
        assert_eq!(vuln.crate_name, "serde");
        assert_eq!(vuln.severity, Severity::High);
        assert_eq!(vuln.description, "Deserialization vulnerability");
        assert!(vuln.affected_versions.is_empty());
    }

    #[test]
    fn test_vulnerability_with_affected_versions() {
        let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
        let vuln = Vulnerability::new(
            "CVE-2021-12345",
            "serde",
            Severity::High,
            "Deserialization vulnerability",
            remediation,
        )
        .with_affected_version("1.0.0")
        .with_affected_version("1.1.0");
        assert_eq!(vuln.affected_versions.len(), 2);
        assert!(vuln.affected_versions.contains(&"1.0.0".to_string()));
        assert!(vuln.affected_versions.contains(&"1.1.0".to_string()));
    }

    #[test]
    fn test_vulnerability_serialization() {
        let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
        let vuln = Vulnerability::new(
            "CVE-2021-12345",
            "serde",
            Severity::High,
            "Deserialization vulnerability",
            remediation,
        )
        .with_affected_version("1.0.0");
        let json = serde_json::to_string(&vuln).unwrap();
        let deserialized: Vulnerability = serde_json::from_str(&json).unwrap();
        assert_eq!(vuln.cve_id, deserialized.cve_id);
        assert_eq!(vuln.crate_name, deserialized.crate_name);
        assert_eq!(vuln.severity, deserialized.severity);
    }
}
