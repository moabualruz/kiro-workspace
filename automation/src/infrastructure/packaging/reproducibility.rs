//! Reproducibility verification

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

use super::checksum::compute_file_hash;
use super::error::PackagingResult;
use super::package::Package;
use super::traits::ReproducibilityVerifier;

/// Result of reproducibility verification for a single package
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageReproducibilityResult {
    /// Package filename
    pub package: String,
    /// Whether the package is reproducible
    pub reproducible: bool,
    /// Hash from first build
    pub hash1: String,
    /// Hash from second build
    pub hash2: String,
    /// Differences found (if any)
    pub differences: Vec<String>,
}

impl PackageReproducibilityResult {
    /// Create a new reproducibility result
    pub fn new(
        package: String,
        hash1: String,
        hash2: String,
    ) -> Self {
        let reproducible = hash1 == hash2;
        let differences = if reproducible {
            vec![]
        } else {
            vec![format!(
                "Hash mismatch: {} vs {}",
                hash1, hash2
            )]
        };

        PackageReproducibilityResult {
            package,
            reproducible,
            hash1,
            hash2,
            differences,
        }
    }

    /// Add a difference description
    pub fn add_difference(&mut self, diff: String) {
        self.differences.push(diff);
    }
}

/// Report from reproducibility verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReproducibilityReport {
    /// Build ID for first build
    pub build1_id: String,
    /// Build ID for second build
    pub build2_id: String,
    /// Results for each package
    pub results: Vec<PackageReproducibilityResult>,
    /// Overall reproducibility status
    pub overall_reproducible: bool,
}

/// Concrete implementation of ReproducibilityVerifier
#[derive(Debug, Clone)]
pub struct ReproducibilityVerifierImpl;

impl ReproducibilityVerifierImpl {
    /// Create a new reproducibility verifier
    pub fn new() -> Self {
        ReproducibilityVerifierImpl
    }

    /// Compare two sets of packages by checksum
    pub fn compare_packages(
        &self,
        build1_packages: &[Package],
        build2_packages: &[Package],
    ) -> PackagingResult<Vec<PackageReproducibilityResult>> {
        // Create a map of filenames to packages for build2
        let build2_map: HashMap<String, &Package> =
            build2_packages.iter().map(|p| (p.filename.clone(), p)).collect();

        let mut results = Vec::new();

        for pkg1 in build1_packages {
            match build2_map.get(&pkg1.filename) {
                Some(pkg2) => {
                    // Compute hashes for both packages
                    let hash1 = compute_file_hash(&pkg1.path)?;
                    let hash2 = compute_file_hash(&pkg2.path)?;

                    let mut result = PackageReproducibilityResult::new(
                        pkg1.filename.clone(),
                        hash1.clone(),
                        hash2.clone(),
                    );

                    // Add detailed differences if hashes don't match
                    if hash1 != hash2 {
                        // Add size difference if present (critical)
                        if pkg1.size != pkg2.size {
                            result.add_difference(format!(
                                "[CRITICAL] File size differs: {} bytes vs {} bytes",
                                pkg1.size, pkg2.size
                            ));
                        }

                        // Add timestamp difference if present (informational)
                        if pkg1.created_at != pkg2.created_at {
                            result.add_difference(format!(
                                "[INFORMATIONAL] Creation timestamp differs: {} vs {}",
                                pkg1.created_at, pkg2.created_at
                            ));
                        }

                        // Add content hash difference (critical)
                        result.add_difference(format!(
                            "[CRITICAL] Content hash differs: {} vs {}",
                            hash1, hash2
                        ));
                    }

                    results.push(result);
                }
                None => {
                    // Package from build1 not found in build2
                    let hash1 = compute_file_hash(&pkg1.path)?;
                    let mut result = PackageReproducibilityResult::new(
                        pkg1.filename.clone(),
                        hash1,
                        String::new(),
                    );
                    result.add_difference("[CRITICAL] Package not found in second build".to_string());
                    results.push(result);
                }
            }
        }

        // Check for packages in build2 that are not in build1
        for pkg2 in build2_packages {
            if !build1_packages.iter().any(|p| p.filename == pkg2.filename) {
                let hash2 = compute_file_hash(&pkg2.path)?;
                let mut result = PackageReproducibilityResult::new(
                    pkg2.filename.clone(),
                    String::new(),
                    hash2,
                );
                result.add_difference("[CRITICAL] Package not found in first build".to_string());
                results.push(result);
            }
        }

        Ok(results)
    }

    /// Log differences between builds with categorization
    pub fn log_differences(&self, results: &[PackageReproducibilityResult]) -> String {
        let mut log = String::new();

        for result in results {
            if !result.reproducible {
                log.push_str(&format!("Package: {}\n", result.package));
                log.push_str(&format!("  Hash 1: {}\n", result.hash1));
                log.push_str(&format!("  Hash 2: {}\n", result.hash2));

                if !result.differences.is_empty() {
                    log.push_str("  Differences:\n");
                    for diff in &result.differences {
                        log.push_str(&format!("    {}\n", diff));
                    }
                }
            }
        }

        log
    }

    /// Log differences with detailed categorization
    pub fn log_differences_detailed(&self, results: &[PackageReproducibilityResult]) -> String {
        let mut log = String::new();
        let mut critical_count = 0;
        let mut informational_count = 0;

        // Count differences by category
        for result in results {
            if !result.reproducible {
                for diff in &result.differences {
                    if diff.contains("[CRITICAL]") {
                        critical_count += 1;
                    } else if diff.contains("[INFORMATIONAL]") {
                        informational_count += 1;
                    }
                }
            }
        }

        // Write summary
        log.push_str("Reproducibility Difference Summary\n");
        log.push_str(&format!("Critical Issues: {}\n", critical_count));
        log.push_str(&format!("Informational Issues: {}\n", informational_count));
        log.push('\n');

        // Write detailed differences
        for result in results {
            if !result.reproducible {
                log.push_str(&format!("Package: {}\n", result.package));

                // Separate critical and informational differences
                let critical_diffs: Vec<_> = result
                    .differences
                    .iter()
                    .filter(|d| d.contains("[CRITICAL]"))
                    .collect();
                let info_diffs: Vec<_> = result
                    .differences
                    .iter()
                    .filter(|d| d.contains("[INFORMATIONAL]"))
                    .collect();

                if !critical_diffs.is_empty() {
                    log.push_str("  Critical Differences:\n");
                    for diff in critical_diffs {
                        log.push_str(&format!("    {}\n", diff));
                    }
                }

                if !info_diffs.is_empty() {
                    log.push_str("  Informational Differences:\n");
                    for diff in info_diffs {
                        log.push_str(&format!("    {}\n", diff));
                    }
                }

                log.push('\n');
            }
        }

        log
    }
}

impl Default for ReproducibilityVerifierImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl ReproducibilityVerifier for ReproducibilityVerifierImpl {
    fn verify_reproducibility(
        &self,
        build1_id: String,
        build1_packages: &[Package],
        build2_id: String,
        build2_packages: &[Package],
    ) -> PackagingResult<ReproducibilityReport> {
        let results = self.compare_packages(build1_packages, build2_packages)?;
        Ok(ReproducibilityReport::new(build1_id, build2_id, results))
    }
}

impl ReproducibilityReport {
    /// Create a new reproducibility report
    pub fn new(
        build1_id: String,
        build2_id: String,
        results: Vec<PackageReproducibilityResult>,
    ) -> Self {
        let overall_reproducible = results.iter().all(|r| r.reproducible);

        ReproducibilityReport {
            build1_id,
            build2_id,
            results,
            overall_reproducible,
        }
    }

    /// Get the number of reproducible packages
    pub fn reproducible_count(&self) -> usize {
        self.results.iter().filter(|r| r.reproducible).count()
    }

    /// Get the number of non-reproducible packages
    pub fn non_reproducible_count(&self) -> usize {
        self.results.iter().filter(|r| !r.reproducible).count()
    }

    /// Get per-package reproducibility status
    pub fn get_package_status(&self, package_name: &str) -> Option<bool> {
        self.results
            .iter()
            .find(|r| r.package == package_name)
            .map(|r| r.reproducible)
    }

    /// Get all non-reproducible packages
    pub fn non_reproducible_packages(&self) -> Vec<&PackageReproducibilityResult> {
        self.results.iter().filter(|r| !r.reproducible).collect()
    }

    /// Format as human-readable report
    pub fn to_string(&self) -> String {
        let mut report = format!(
            "Reproducibility Verification Report\n\
             Build 1: {}\n\
             Build 2: {}\n\
             Overall Reproducible: {}\n\
             Reproducible: {}/{}\n",
            self.build1_id,
            self.build2_id,
            self.overall_reproducible,
            self.reproducible_count(),
            self.results.len()
        );

        if !self.results.is_empty() {
            report.push_str("\nPackage Results:\n");
            for result in &self.results {
                let status = if result.reproducible {
                    "✓ PASS"
                } else {
                    "✗ FAIL"
                };
                report.push_str(&format!("  {} {}\n", status, result.package));

                if !result.differences.is_empty() {
                    for diff in &result.differences {
                        report.push_str(&format!("      - {}\n", diff));
                    }
                }
            }
        }

        report
    }
}

impl std::fmt::Display for ReproducibilityReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

impl ReproducibilityReport {
    /// Format as JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Parse from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    #[test]
    fn test_package_reproducibility_result_reproducible() {
        let result = PackageReproducibilityResult::new(
            "file.tar.gz".to_string(),
            "abc123".to_string(),
            "abc123".to_string(),
        );

        assert!(result.reproducible);
        assert_eq!(result.differences.len(), 0);
    }

    #[test]
    fn test_package_reproducibility_result_not_reproducible() {
        let result = PackageReproducibilityResult::new(
            "file.tar.gz".to_string(),
            "abc123".to_string(),
            "def456".to_string(),
        );

        assert!(!result.reproducible);
        assert_eq!(result.differences.len(), 1);
        assert!(result.differences[0].contains("Hash mismatch"));
    }

    #[test]
    fn test_package_reproducibility_result_add_difference() {
        let mut result = PackageReproducibilityResult::new(
            "file.tar.gz".to_string(),
            "abc123".to_string(),
            "def456".to_string(),
        );

        result.add_difference("File size differs".to_string());
        assert_eq!(result.differences.len(), 2);
    }

    #[test]
    fn test_reproducibility_report_all_reproducible() {
        let results = vec![
            PackageReproducibilityResult::new(
                "file1.tar.gz".to_string(),
                "hash1".to_string(),
                "hash1".to_string(),
            ),
            PackageReproducibilityResult::new(
                "file2.tar.gz".to_string(),
                "hash2".to_string(),
                "hash2".to_string(),
            ),
        ];

        let report = ReproducibilityReport::new(
            "build1".to_string(),
            "build2".to_string(),
            results,
        );

        assert!(report.overall_reproducible);
        assert_eq!(report.reproducible_count(), 2);
        assert_eq!(report.non_reproducible_count(), 0);
    }

    #[test]
    fn test_reproducibility_report_some_not_reproducible() {
        let results = vec![
            PackageReproducibilityResult::new(
                "file1.tar.gz".to_string(),
                "hash1".to_string(),
                "hash1".to_string(),
            ),
            PackageReproducibilityResult::new(
                "file2.tar.gz".to_string(),
                "hash2".to_string(),
                "hash3".to_string(),
            ),
        ];

        let report = ReproducibilityReport::new(
            "build1".to_string(),
            "build2".to_string(),
            results,
        );

        assert!(!report.overall_reproducible);
        assert_eq!(report.reproducible_count(), 1);
        assert_eq!(report.non_reproducible_count(), 1);
    }

    #[test]
    fn test_reproducibility_report_to_string() {
        let results = vec![
            PackageReproducibilityResult::new(
                "file1.tar.gz".to_string(),
                "hash1".to_string(),
                "hash1".to_string(),
            ),
        ];

        let report = ReproducibilityReport::new(
            "build1".to_string(),
            "build2".to_string(),
            results,
        );

        let report_str = report.to_string();
        assert!(report_str.contains("Build 1: build1"));
        assert!(report_str.contains("Build 2: build2"));
        assert!(report_str.contains("Overall Reproducible: true"));
    }

    #[test]
    fn test_reproducibility_report_get_package_status() {
        let results = vec![
            PackageReproducibilityResult::new(
                "file1.tar.gz".to_string(),
                "hash1".to_string(),
                "hash1".to_string(),
            ),
            PackageReproducibilityResult::new(
                "file2.tar.gz".to_string(),
                "hash2".to_string(),
                "hash3".to_string(),
            ),
        ];

        let report = ReproducibilityReport::new(
            "build1".to_string(),
            "build2".to_string(),
            results,
        );

        assert_eq!(report.get_package_status("file1.tar.gz"), Some(true));
        assert_eq!(report.get_package_status("file2.tar.gz"), Some(false));
        assert_eq!(report.get_package_status("nonexistent.tar.gz"), None);
    }

    #[test]
    fn test_reproducibility_report_non_reproducible_packages() {
        let results = vec![
            PackageReproducibilityResult::new(
                "file1.tar.gz".to_string(),
                "hash1".to_string(),
                "hash1".to_string(),
            ),
            PackageReproducibilityResult::new(
                "file2.tar.gz".to_string(),
                "hash2".to_string(),
                "hash3".to_string(),
            ),
            PackageReproducibilityResult::new(
                "file3.tar.gz".to_string(),
                "hash4".to_string(),
                "hash5".to_string(),
            ),
        ];

        let report = ReproducibilityReport::new(
            "build1".to_string(),
            "build2".to_string(),
            results,
        );

        let non_repro = report.non_reproducible_packages();
        assert_eq!(non_repro.len(), 2);
        assert_eq!(non_repro[0].package, "file2.tar.gz");
        assert_eq!(non_repro[1].package, "file3.tar.gz");
    }

    #[test]
    fn test_reproducibility_report_to_json() {
        let results = vec![
            PackageReproducibilityResult::new(
                "file1.tar.gz".to_string(),
                "hash1".to_string(),
                "hash1".to_string(),
            ),
        ];

        let report = ReproducibilityReport::new(
            "build1".to_string(),
            "build2".to_string(),
            results,
        );

        let json = report.to_json().unwrap();
        assert!(json.contains("build1"));
        assert!(json.contains("build2"));
        assert!(json.contains("file1.tar.gz"));
    }

    #[test]
    fn test_reproducibility_report_from_json() {
        let results = vec![
            PackageReproducibilityResult::new(
                "file1.tar.gz".to_string(),
                "hash1".to_string(),
                "hash1".to_string(),
            ),
        ];

        let original = ReproducibilityReport::new(
            "build1".to_string(),
            "build2".to_string(),
            results,
        );

        let json = original.to_json().unwrap();
        let restored = ReproducibilityReport::from_json(&json).unwrap();

        assert_eq!(restored.build1_id, "build1");
        assert_eq!(restored.build2_id, "build2");
        assert_eq!(restored.results.len(), 1);
        assert!(restored.overall_reproducible);
    }

    #[test]
    fn test_reproducibility_verifier_creation() {
        let verifier = ReproducibilityVerifierImpl::new();
        assert_eq!(std::mem::size_of_val(&verifier), 0); // Zero-sized type
    }

    #[test]
    fn test_compare_packages_identical() {
        let temp_dir = TempDir::new().unwrap();
        let verifier = ReproducibilityVerifierImpl::new();

        // Create identical packages
        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
        fs::write(&pkg1_path, "identical content").unwrap();
        fs::write(&pkg2_path, "identical content").unwrap();

        let build1_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg1_path,
            16,
        )];

        let build2_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg2_path,
            16,
        )];

        let results = verifier
            .compare_packages(&build1_packages, &build2_packages)
            .unwrap();

        assert_eq!(results.len(), 1);
        assert!(results[0].reproducible);
        assert_eq!(results[0].differences.len(), 0);
    }

    #[test]
    fn test_compare_packages_different_content() {
        let temp_dir = TempDir::new().unwrap();
        let verifier = ReproducibilityVerifierImpl::new();

        // Create packages with different content
        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
        fs::write(&pkg1_path, "content1").unwrap();
        fs::write(&pkg2_path, "content2").unwrap();

        let build1_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg1_path,
            8,
        )];

        let build2_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg2_path,
            8,
        )];

        let results = verifier
            .compare_packages(&build1_packages, &build2_packages)
            .unwrap();

        assert_eq!(results.len(), 1);
        assert!(!results[0].reproducible);
        assert!(results[0].differences.len() > 0);
    }

    #[test]
    fn test_compare_packages_missing_in_build2() {
        let temp_dir = TempDir::new().unwrap();
        let verifier = ReproducibilityVerifierImpl::new();

        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        fs::write(&pkg1_path, "content").unwrap();

        let build1_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg1_path,
            7,
        )];

        let results = verifier
            .compare_packages(&build1_packages, &[])
            .unwrap();

        assert_eq!(results.len(), 1);
        assert!(!results[0].reproducible);
        assert!(results[0]
            .differences
            .iter()
            .any(|d| d.contains("not found in second build")));
    }

    #[test]
    fn test_compare_packages_extra_in_build2() {
        let temp_dir = TempDir::new().unwrap();
        let verifier = ReproducibilityVerifierImpl::new();

        let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
        fs::write(&pkg2_path, "content").unwrap();

        let build2_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg2.tar.gz".to_string(),
            pkg2_path,
            7,
        )];

        let results = verifier
            .compare_packages(&[], &build2_packages)
            .unwrap();

        assert_eq!(results.len(), 1);
        assert!(!results[0].reproducible);
        assert!(results[0]
            .differences
            .iter()
            .any(|d| d.contains("not found in first build")));
    }

    #[test]
    fn test_log_differences() {
        let verifier = ReproducibilityVerifierImpl::new();

        let results = vec![
            PackageReproducibilityResult::new(
                "file1.tar.gz".to_string(),
                "hash1".to_string(),
                "hash1".to_string(),
            ),
            {
                let mut result = PackageReproducibilityResult::new(
                    "file2.tar.gz".to_string(),
                    "hash2".to_string(),
                    "hash3".to_string(),
                );
                result.add_difference("[CRITICAL] File size differs: 100 vs 200".to_string());
                result
            },
        ];

        let log = verifier.log_differences(&results);

        // Should only log non-reproducible packages
        assert!(log.contains("file2.tar.gz"));
        assert!(!log.contains("file1.tar.gz"));
        assert!(log.contains("File size differs"));
    }

    #[test]
    fn test_log_differences_detailed() {
        let verifier = ReproducibilityVerifierImpl::new();

        let results = vec![
            {
                let mut result = PackageReproducibilityResult::new(
                    "file1.tar.gz".to_string(),
                    "hash1".to_string(),
                    "hash2".to_string(),
                );
                result.add_difference("[CRITICAL] File size differs: 100 vs 200".to_string());
                result.add_difference("[INFORMATIONAL] Timestamp differs".to_string());
                result
            },
            {
                let mut result = PackageReproducibilityResult::new(
                    "file2.tar.gz".to_string(),
                    "hash3".to_string(),
                    "hash4".to_string(),
                );
                result.add_difference("[CRITICAL] Content hash differs".to_string());
                result
            },
        ];

        let log = verifier.log_differences_detailed(&results);

        // Should contain summary
        assert!(log.contains("Reproducibility Difference Summary"));
        assert!(log.contains("Critical Issues: 2"));
        assert!(log.contains("Informational Issues: 1"));

        // Should contain detailed differences
        assert!(log.contains("file1.tar.gz"));
        assert!(log.contains("file2.tar.gz"));
        assert!(log.contains("Critical Differences:"));
        assert!(log.contains("Informational Differences:"));
    }

    #[test]
    fn test_compare_packages_with_categorized_differences() {
        let temp_dir = TempDir::new().unwrap();
        let verifier = ReproducibilityVerifierImpl::new();

        // Create packages with different content
        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
        fs::write(&pkg1_path, "content1").unwrap();
        fs::write(&pkg2_path, "content2").unwrap();

        let build1_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg1_path,
            8,
        )];

        let build2_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg2_path,
            9,
        )];

        let results = verifier
            .compare_packages(&build1_packages, &build2_packages)
            .unwrap();

        assert_eq!(results.len(), 1);
        assert!(!results[0].reproducible);

        // Should have categorized differences
        let has_critical = results[0]
            .differences
            .iter()
            .any(|d| d.contains("[CRITICAL]"));
        assert!(has_critical);
    }

    #[test]
    fn test_verify_reproducibility_trait() {
        let temp_dir = TempDir::new().unwrap();
        let verifier = ReproducibilityVerifierImpl::new();

        // Create identical packages
        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
        fs::write(&pkg1_path, "identical content").unwrap();
        fs::write(&pkg2_path, "identical content").unwrap();

        let build1_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg1_path,
            16,
        )];

        let build2_packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg2_path,
            16,
        )];

        let report = verifier
            .verify_reproducibility(
                "build1".to_string(),
                &build1_packages,
                "build2".to_string(),
                &build2_packages,
            )
            .unwrap();

        assert_eq!(report.build1_id, "build1");
        assert_eq!(report.build2_id, "build2");
        assert!(report.overall_reproducible);
        assert_eq!(report.reproducible_count(), 1);
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use tempfile::TempDir;
    use std::fs;

    // **Feature: f26-packaging, Property 2: Reproducible Builds Produce Identical Hashes**
    // **Validates: Requirements F26-4**
    proptest! {
        #[test]
        fn prop_reproducible_builds_identical_hashes(
            content in prop::collection::vec(0u8..255, 1..1000)
        ) {
            let temp_dir = TempDir::new().unwrap();
            let verifier = ReproducibilityVerifierImpl::new();

            // Create two packages with identical content
            let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
            let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
            fs::write(&pkg1_path, &content).unwrap();
            fs::write(&pkg2_path, &content).unwrap();

            let build1_packages = vec![Package::new(
                super::super::models::Platform::LinuxX86_64,
                "pkg.tar.gz".to_string(),
                pkg1_path,
                content.len() as u64,
            )];

            let build2_packages = vec![Package::new(
                super::super::models::Platform::LinuxX86_64,
                "pkg.tar.gz".to_string(),
                pkg2_path,
                content.len() as u64,
            )];

            let report = verifier
                .verify_reproducibility(
                    "build1".to_string(),
                    &build1_packages,
                    "build2".to_string(),
                    &build2_packages,
                )
                .unwrap();

            // Identical content should produce identical hashes
            prop_assert!(report.overall_reproducible);
            prop_assert_eq!(report.reproducible_count(), 1);
            prop_assert_eq!(report.non_reproducible_count(), 0);
        }
    }

    // **Feature: f26-packaging, Property 2: Reproducible Builds Produce Identical Hashes (Multiple Packages)**
    // **Validates: Requirements F26-4**
    proptest! {
        #[test]
        fn prop_reproducible_builds_multiple_packages(
            num_packages in 1usize..10,
            seed in 0u64..1000,
        ) {
            let temp_dir = TempDir::new().unwrap();
            let verifier = ReproducibilityVerifierImpl::new();

            // Create multiple packages with deterministic content
            let mut build1_packages = Vec::new();
            let mut build2_packages = Vec::new();

            for i in 0..num_packages {
                let content = format!("package_{}_seed_{}", i, seed).into_bytes();
                let pkg1_path = temp_dir.path().join(format!("build1_pkg{}.tar.gz", i));
                let pkg2_path = temp_dir.path().join(format!("build2_pkg{}.tar.gz", i));
                fs::write(&pkg1_path, &content).unwrap();
                fs::write(&pkg2_path, &content).unwrap();

                build1_packages.push(Package::new(
                    super::super::models::Platform::LinuxX86_64,
                    format!("pkg{}.tar.gz", i),
                    pkg1_path,
                    content.len() as u64,
                ));

                build2_packages.push(Package::new(
                    super::super::models::Platform::LinuxX86_64,
                    format!("pkg{}.tar.gz", i),
                    pkg2_path,
                    content.len() as u64,
                ));
            }

            let report = verifier
                .verify_reproducibility(
                    "build1".to_string(),
                    &build1_packages,
                    "build2".to_string(),
                    &build2_packages,
                )
                .unwrap();

            // All packages with identical content should be reproducible
            prop_assert!(report.overall_reproducible);
            prop_assert_eq!(report.reproducible_count(), num_packages);
            prop_assert_eq!(report.non_reproducible_count(), 0);
        }
    }
}
