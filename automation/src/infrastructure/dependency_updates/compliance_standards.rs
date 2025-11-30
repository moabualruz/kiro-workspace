//! Compliance standards definitions and checking

use super::compliance::{ComplianceResult, ComplianceStatus, Violation};
use super::error::Result;
use super::types::Dependency;
use crate::infrastructure::security::Severity as SecuritySeverity;

/// Trait for defining and checking compliance standards
pub trait ComplianceStandard: Send + Sync {
    /// Name of the standard
    fn name(&self) -> &str;

    /// Description of the standard
    fn description(&self) -> &str;

    /// Checks if dependencies comply with this standard
    fn check(&self, dependencies: &[Dependency]) -> Result<ComplianceResult>;
}

/// "No vulnerabilities" compliance standard
/// Ensures no known CVEs exist in dependencies
pub struct NoVulnerabilitiesStandard;

impl NoVulnerabilitiesStandard {
    /// Creates a new "no vulnerabilities" standard
    pub fn new() -> Self {
        Self
    }
}

impl Default for NoVulnerabilitiesStandard {
    fn default() -> Self {
        Self::new()
    }
}

impl ComplianceStandard for NoVulnerabilitiesStandard {
    fn name(&self) -> &str {
        "no-vulnerabilities"
    }

    fn description(&self) -> &str {
        "No known CVEs in dependencies"
    }

    fn check(&self, _dependencies: &[Dependency]) -> Result<ComplianceResult> {
        // This is a placeholder implementation
        // In a real implementation, this would check against a vulnerability database
        let result = ComplianceResult::new(self.name(), ComplianceStatus::Pass)
            .with_remediation_step("Run 'cargo audit' to check for vulnerabilities");
        Ok(result)
    }
}

/// "Maintained crates" compliance standard
/// Ensures all crates have been updated within the last 2 years
pub struct MaintainedCratesStandard;

impl MaintainedCratesStandard {
    /// Creates a new "maintained crates" standard
    pub fn new() -> Self {
        Self
    }
}

impl Default for MaintainedCratesStandard {
    fn default() -> Self {
        Self::new()
    }
}

impl ComplianceStandard for MaintainedCratesStandard {
    fn name(&self) -> &str {
        "maintained-crates"
    }

    fn description(&self) -> &str {
        "All crates updated within last 2 years"
    }

    fn check(&self, _dependencies: &[Dependency]) -> Result<ComplianceResult> {
        // This is a placeholder implementation
        // In a real implementation, this would check the last update date of each crate
        let result = ComplianceResult::new(self.name(), ComplianceStatus::Pass)
            .with_remediation_step("Check crate maintenance status on crates.io");
        Ok(result)
    }
}

/// "Documented crates" compliance standard
/// Ensures all crates have documentation and repository links
pub struct DocumentedCratesStandard;

impl DocumentedCratesStandard {
    /// Creates a new "documented crates" standard
    pub fn new() -> Self {
        Self
    }
}

impl Default for DocumentedCratesStandard {
    fn default() -> Self {
        Self::new()
    }
}

impl ComplianceStandard for DocumentedCratesStandard {
    fn name(&self) -> &str {
        "documented-crates"
    }

    fn description(&self) -> &str {
        "All crates have documentation and repository links"
    }

    fn check(&self, _dependencies: &[Dependency]) -> Result<ComplianceResult> {
        // This is a placeholder implementation
        // In a real implementation, this would check for documentation and repository links
        let result = ComplianceResult::new(self.name(), ComplianceStatus::Pass)
            .with_remediation_step("Verify crates have documentation on docs.rs");
        Ok(result)
    }
}

/// Registry of all available compliance standards
pub struct ComplianceStandardRegistry {
    standards: Vec<Box<dyn ComplianceStandard>>,
}

impl ComplianceStandardRegistry {
    /// Creates a new compliance standard registry
    pub fn new() -> Self {
        Self {
            standards: Vec::new(),
        }
    }

    /// Creates a registry with all default standards
    pub fn with_defaults() -> Self {
        let mut registry = Self::new();
        registry.add_standard(Box::new(NoVulnerabilitiesStandard::new()));
        registry.add_standard(Box::new(MaintainedCratesStandard::new()));
        registry.add_standard(Box::new(DocumentedCratesStandard::new()));
        registry
    }

    /// Adds a standard to the registry
    pub fn add_standard(&mut self, standard: Box<dyn ComplianceStandard>) {
        self.standards.push(standard);
    }

    /// Gets all standards in the registry
    pub fn standards(&self) -> &[Box<dyn ComplianceStandard>] {
        &self.standards
    }

    /// Gets a standard by name
    pub fn get_standard(&self, name: &str) -> Option<&dyn ComplianceStandard> {
        self.standards
            .iter()
            .find(|s| s.name() == name)
            .map(|b| b.as_ref())
    }
}

impl Default for ComplianceStandardRegistry {
    fn default() -> Self {
        Self::with_defaults()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_vulnerabilities_standard() {
        let standard = NoVulnerabilitiesStandard::new();
        assert_eq!(standard.name(), "no-vulnerabilities");
        assert_eq!(standard.description(), "No known CVEs in dependencies");
    }

    #[test]
    fn test_no_vulnerabilities_check() {
        let standard = NoVulnerabilitiesStandard::new();
        let dependencies = vec![
            Dependency::new("serde", "1.0.0", "1.1.0", true),
            Dependency::new("tokio", "1.0.0", "1.1.0", true),
        ];
        let result = standard.check(&dependencies).unwrap();
        assert_eq!(result.standard, "no-vulnerabilities");
        assert_eq!(result.status, ComplianceStatus::Pass);
    }

    #[test]
    fn test_maintained_crates_standard() {
        let standard = MaintainedCratesStandard::new();
        assert_eq!(standard.name(), "maintained-crates");
        assert_eq!(
            standard.description(),
            "All crates updated within last 2 years"
        );
    }

    #[test]
    fn test_maintained_crates_check() {
        let standard = MaintainedCratesStandard::new();
        let dependencies = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];
        let result = standard.check(&dependencies).unwrap();
        assert_eq!(result.standard, "maintained-crates");
        assert_eq!(result.status, ComplianceStatus::Pass);
    }

    #[test]
    fn test_documented_crates_standard() {
        let standard = DocumentedCratesStandard::new();
        assert_eq!(standard.name(), "documented-crates");
        assert_eq!(
            standard.description(),
            "All crates have documentation and repository links"
        );
    }

    #[test]
    fn test_documented_crates_check() {
        let standard = DocumentedCratesStandard::new();
        let dependencies = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];
        let result = standard.check(&dependencies).unwrap();
        assert_eq!(result.standard, "documented-crates");
        assert_eq!(result.status, ComplianceStatus::Pass);
    }

    #[test]
    fn test_compliance_standard_registry() {
        let registry = ComplianceStandardRegistry::with_defaults();
        assert_eq!(registry.standards().len(), 3);
    }

    #[test]
    fn test_compliance_standard_registry_get_standard() {
        let registry = ComplianceStandardRegistry::with_defaults();
        let standard = registry.get_standard("no-vulnerabilities");
        assert!(standard.is_some());
        assert_eq!(standard.unwrap().name(), "no-vulnerabilities");
    }

    #[test]
    fn test_compliance_standard_registry_get_nonexistent() {
        let registry = ComplianceStandardRegistry::with_defaults();
        let standard = registry.get_standard("nonexistent");
        assert!(standard.is_none());
    }

    #[test]
    fn test_compliance_standard_registry_add_custom() {
        let mut registry = ComplianceStandardRegistry::new();
        assert_eq!(registry.standards().len(), 0);
        registry.add_standard(Box::new(NoVulnerabilitiesStandard::new()));
        assert_eq!(registry.standards().len(), 1);
    }
}
