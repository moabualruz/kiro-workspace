//! Checksum generation and verification

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

use super::error::PackagingResult;
use super::models::{ChecksumEntry, ChecksumFile};
use super::package::Package;
use super::traits::ChecksumGenerator;



/// Report from checksum verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationReport {
    /// Total packages verified
    pub total: usize,
    /// Number of packages that passed verification
    pub passed: usize,
    /// Number of packages that failed verification
    pub failed: usize,
    /// Details of failures
    pub failures: Vec<VerificationFailure>,
}

impl VerificationReport {
    /// Check if all packages passed verification
    pub fn all_passed(&self) -> bool {
        self.failed == 0
    }

    /// Format as human-readable report
    pub fn to_string(&self) -> String {
        let mut report = format!(
            "Checksum Verification Report\n\
             Total: {}\n\
             Passed: {}\n\
             Failed: {}\n",
            self.total, self.passed, self.failed
        );

        if !self.failures.is_empty() {
            report.push_str("\nFailures:\n");
            for failure in &self.failures {
                report.push_str(&format!("  - {}: {}\n", failure.filename, failure.reason));
            }
        }

        report
    }
}

impl std::fmt::Display for VerificationReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// Details of a verification failure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationFailure {
    /// Filename that failed verification
    pub filename: String,
    /// Reason for failure
    pub reason: String,
}

/// Concrete implementation of ChecksumGenerator
#[derive(Debug, Clone)]
pub struct ChecksumGeneratorImpl {
    /// Output directory for checksum files
    output_dir: PathBuf,
}

impl ChecksumGeneratorImpl {
    /// Create a new checksum generator
    pub fn new(output_dir: impl AsRef<Path>) -> Self {
        ChecksumGeneratorImpl {
            output_dir: output_dir.as_ref().to_path_buf(),
        }
    }

    /// Get the path to the checksums file
    pub fn checksums_file_path(&self) -> PathBuf {
        self.output_dir.join("SHA256SUMS")
    }
}

impl ChecksumGenerator for ChecksumGeneratorImpl {
    fn generate_checksums(&self, packages: &[Package]) -> PackagingResult<ChecksumFile> {
        let mut entries = Vec::new();

        for package in packages {
            let hash = compute_file_hash(&package.path)?;
            entries.push(ChecksumEntry::new(hash, package.filename.clone()));
        }

        Ok(ChecksumFile::new(entries))
    }

    fn verify_checksums(
        &self,
        checksums: &ChecksumFile,
        packages: &[Package],
    ) -> PackagingResult<VerificationReport> {
        let mut passed = 0;
        let mut failed = 0;
        let mut failures = Vec::new();

        // Create a map of filenames to packages for quick lookup
        let package_map: std::collections::HashMap<_, _> =
            packages.iter().map(|p| (p.filename.clone(), p)).collect();

        for entry in &checksums.entries {
            match package_map.get(&entry.filename) {
                Some(package) => {
                    match compute_file_hash(&package.path) {
                        Ok(computed_hash) => {
                            if computed_hash == entry.hash {
                                passed += 1;
                            } else {
                                failed += 1;
                                failures.push(VerificationFailure {
                                    filename: entry.filename.clone(),
                                    reason: format!(
                                        "Hash mismatch: expected {}, got {}",
                                        entry.hash, computed_hash
                                    ),
                                });
                            }
                        }
                        Err(e) => {
                            failed += 1;
                            failures.push(VerificationFailure {
                                filename: entry.filename.clone(),
                                reason: format!("Failed to compute hash: {}", e),
                            });
                        }
                    }
                }
                None => {
                    failed += 1;
                    failures.push(VerificationFailure {
                        filename: entry.filename.clone(),
                        reason: "Package file not found".to_string(),
                    });
                }
            }
        }

        Ok(VerificationReport {
            total: checksums.entries.len(),
            passed,
            failed,
            failures,
        })
    }
}

/// Compute SHA256 hash of a file
pub fn compute_file_hash(path: &Path) -> PackagingResult<String> {
    let mut file = fs::File::open(path).map_err(|e| {
        super::error::PackagingError::checksum(format!(
            "Failed to open file {}: {}",
            path.display(),
            e
        ))
    })?;

    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).map_err(|e| {
        super::error::PackagingError::checksum(format!(
            "Failed to read file {}: {}",
            path.display(),
            e
        ))
    })?;

    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::{NamedTempFile, TempDir};
    use std::io::Write;

    #[test]
    fn test_checksum_entry_creation() {
        let entry = ChecksumEntry::new(
            "abc123".to_string(),
            "file.tar.gz".to_string(),
        );

        assert_eq!(entry.hash, "abc123");
        assert_eq!(entry.filename, "file.tar.gz");
        assert_eq!(entry.algorithm, "SHA256");
    }

    #[test]
    fn test_checksum_entry_to_line() {
        let entry = ChecksumEntry::new(
            "abc123".to_string(),
            "file.tar.gz".to_string(),
        );

        let line = entry.to_checksum_line();
        assert_eq!(line, "abc123  file.tar.gz");
    }

    #[test]
    fn test_checksum_entry_from_line() {
        let line = "abc123  file.tar.gz";
        let entry = ChecksumEntry::from_checksum_line(line).unwrap();

        assert_eq!(entry.hash, "abc123");
        assert_eq!(entry.filename, "file.tar.gz");
    }

    #[test]
    fn test_checksum_file_creation() {
        let entries = vec![
            ChecksumEntry::new("hash1".to_string(), "file1.tar.gz".to_string()),
            ChecksumEntry::new("hash2".to_string(), "file2.tar.gz".to_string()),
        ];

        let checksum_file = ChecksumFile::new(entries);
        assert_eq!(checksum_file.entries.len(), 2);
    }

    #[test]
    fn test_checksum_file_to_string() {
        let entries = vec![
            ChecksumEntry::new("hash1".to_string(), "file1.tar.gz".to_string()),
            ChecksumEntry::new("hash2".to_string(), "file2.tar.gz".to_string()),
        ];

        let checksum_file = ChecksumFile::new(entries);
        let content = checksum_file.to_string();

        assert!(content.contains("hash1  file1.tar.gz"));
        assert!(content.contains("hash2  file2.tar.gz"));
    }

    #[test]
    fn test_checksum_file_from_string() {
        let content = "hash1  file1.tar.gz\nhash2  file2.tar.gz\n";
        let checksum_file = ChecksumFile::from_string(content).unwrap();

        assert_eq!(checksum_file.entries.len(), 2);
        assert_eq!(checksum_file.entries[0].hash, "hash1");
        assert_eq!(checksum_file.entries[1].hash, "hash2");
    }

    #[test]
    fn test_checksum_file_from_string_with_comments() {
        let content = "# Comment\nhash1  file1.tar.gz\n# Another comment\nhash2  file2.tar.gz\n";
        let checksum_file = ChecksumFile::from_string(content).unwrap();

        assert_eq!(checksum_file.entries.len(), 2);
    }

    #[test]
    fn test_verification_report_all_passed() {
        let report = VerificationReport {
            total: 2,
            passed: 2,
            failed: 0,
            failures: vec![],
        };

        assert!(report.all_passed());
    }

    #[test]
    fn test_verification_report_with_failures() {
        let report = VerificationReport {
            total: 2,
            passed: 1,
            failed: 1,
            failures: vec![VerificationFailure {
                filename: "file.tar.gz".to_string(),
                reason: "Hash mismatch".to_string(),
            }],
        };

        assert!(!report.all_passed());
    }

    #[test]
    fn test_compute_file_hash() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();
        temp_file.flush().unwrap();

        let hash = compute_file_hash(temp_file.path()).unwrap();
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 64); // SHA256 produces 64 hex characters
    }

    #[test]
    fn test_compute_file_hash_nonexistent() {
        let result = compute_file_hash(Path::new("/nonexistent/file.txt"));
        assert!(result.is_err());
    }

    #[test]
    fn test_checksum_generator_creation() {
        let temp_dir = TempDir::new().unwrap();
        let generator = ChecksumGeneratorImpl::new(temp_dir.path());
        assert_eq!(
            generator.checksums_file_path(),
            temp_dir.path().join("SHA256SUMS")
        );
    }

    #[test]
    fn test_generate_checksums() {
        let temp_dir = TempDir::new().unwrap();
        let generator = ChecksumGeneratorImpl::new(temp_dir.path());

        // Create test packages
        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
        fs::write(&pkg1_path, "content1").unwrap();
        fs::write(&pkg2_path, "content2").unwrap();

        let packages = vec![
            Package::new(
                super::super::models::Platform::LinuxX86_64,
                "pkg1.tar.gz".to_string(),
                pkg1_path,
                8,
            ),
            Package::new(
                super::super::models::Platform::LinuxAarch64,
                "pkg2.tar.gz".to_string(),
                pkg2_path,
                8,
            ),
        ];

        let checksum_file = generator.generate_checksums(&packages).unwrap();
        assert_eq!(checksum_file.entries.len(), 2);
        assert_eq!(checksum_file.entries[0].filename, "pkg1.tar.gz");
        assert_eq!(checksum_file.entries[1].filename, "pkg2.tar.gz");
    }

    #[test]
    fn test_verify_checksums_all_valid() {
        let temp_dir = TempDir::new().unwrap();
        let generator = ChecksumGeneratorImpl::new(temp_dir.path());

        // Create test packages
        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
        fs::write(&pkg1_path, "content1").unwrap();
        fs::write(&pkg2_path, "content2").unwrap();

        let packages = vec![
            Package::new(
                super::super::models::Platform::LinuxX86_64,
                "pkg1.tar.gz".to_string(),
                pkg1_path,
                8,
            ),
            Package::new(
                super::super::models::Platform::LinuxAarch64,
                "pkg2.tar.gz".to_string(),
                pkg2_path,
                8,
            ),
        ];

        // Generate checksums
        let checksum_file = generator.generate_checksums(&packages).unwrap();

        // Verify checksums
        let report = generator
            .verify_checksums(&checksum_file, &packages)
            .unwrap();

        assert!(report.all_passed());
        assert_eq!(report.total, 2);
        assert_eq!(report.passed, 2);
        assert_eq!(report.failed, 0);
    }

    #[test]
    fn test_verify_checksums_with_mismatch() {
        let temp_dir = TempDir::new().unwrap();
        let generator = ChecksumGeneratorImpl::new(temp_dir.path());

        // Create test packages
        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        let pkg2_path = temp_dir.path().join("pkg2.tar.gz");
        fs::write(&pkg1_path, "content1").unwrap();
        fs::write(&pkg2_path, "content2").unwrap();

        let packages = vec![
            Package::new(
                super::super::models::Platform::LinuxX86_64,
                "pkg1.tar.gz".to_string(),
                pkg1_path.clone(),
                8,
            ),
            Package::new(
                super::super::models::Platform::LinuxAarch64,
                "pkg2.tar.gz".to_string(),
                pkg2_path,
                8,
            ),
        ];

        // Generate checksums
        let checksum_file = generator.generate_checksums(&packages).unwrap();

        // Modify one package
        fs::write(&pkg1_path, "modified content").unwrap();

        // Verify checksums - should fail for pkg1
        let report = generator
            .verify_checksums(&checksum_file, &packages)
            .unwrap();

        assert!(!report.all_passed());
        assert_eq!(report.total, 2);
        assert_eq!(report.passed, 1);
        assert_eq!(report.failed, 1);
        assert_eq!(report.failures.len(), 1);
        assert_eq!(report.failures[0].filename, "pkg1.tar.gz");
    }

    #[test]
    fn test_verify_checksums_missing_package() {
        let temp_dir = TempDir::new().unwrap();
        let generator = ChecksumGeneratorImpl::new(temp_dir.path());

        // Create test packages
        let pkg1_path = temp_dir.path().join("pkg1.tar.gz");
        fs::write(&pkg1_path, "content1").unwrap();

        let packages = vec![Package::new(
            super::super::models::Platform::LinuxX86_64,
            "pkg1.tar.gz".to_string(),
            pkg1_path,
            8,
        )];

        // Generate checksums
        let checksum_file = generator.generate_checksums(&packages).unwrap();

        // Verify with empty package list
        let report = generator.verify_checksums(&checksum_file, &[]).unwrap();

        assert!(!report.all_passed());
        assert_eq!(report.total, 1);
        assert_eq!(report.passed, 0);
        assert_eq!(report.failed, 1);
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use tempfile::TempDir;

    // **Feature: f26-packaging, Property 1: Checksum Round-Trip Consistency**
    // **Validates: Requirements F26-3**
    proptest! {
        #[test]
        fn prop_checksum_round_trip_consistency(
            contents in prop::collection::vec(0u8..255, 1..1000)
        ) {
            let temp_dir = TempDir::new().unwrap();
            let generator = ChecksumGeneratorImpl::new(temp_dir.path());

            // Create test package with random content
            let pkg_path = temp_dir.path().join("test.tar.gz");
            fs::write(&pkg_path, &contents).unwrap();

            let package = Package::new(
                super::super::models::Platform::LinuxX86_64,
                "test.tar.gz".to_string(),
                pkg_path,
                contents.len() as u64,
            );

            // Generate checksums
            let checksum_file = generator.generate_checksums(&[package.clone()]).unwrap();

            // Verify checksums against same packages
            let report = generator
                .verify_checksums(&checksum_file, &[package])
                .unwrap();

            // All packages should pass verification
            prop_assert!(report.all_passed());
            prop_assert_eq!(report.total, 1);
            prop_assert_eq!(report.passed, 1);
            prop_assert_eq!(report.failed, 0);
        }
    }

    // **Feature: f26-packaging, Property 1: Checksum Round-Trip Consistency (Multiple Packages)**
    // **Validates: Requirements F26-3**
    proptest! {
        #[test]
        fn prop_checksum_round_trip_multiple_packages(
            num_packages in 1usize..10,
            seed in 0u64..1000,
        ) {
            let temp_dir = TempDir::new().unwrap();
            let generator = ChecksumGeneratorImpl::new(temp_dir.path());

            // Create multiple test packages with deterministic content
            let mut packages = Vec::new();
            for i in 0..num_packages {
                let content = format!("package_{}_seed_{}", i, seed).into_bytes();
                let pkg_path = temp_dir.path().join(format!("pkg{}.tar.gz", i));
                fs::write(&pkg_path, &content).unwrap();

                packages.push(Package::new(
                    super::super::models::Platform::LinuxX86_64,
                    format!("pkg{}.tar.gz", i),
                    pkg_path,
                    content.len() as u64,
                ));
            }

            // Generate checksums
            let checksum_file = generator.generate_checksums(&packages).unwrap();

            // Verify checksums against same packages
            let report = generator
                .verify_checksums(&checksum_file, &packages)
                .unwrap();

            // All packages should pass verification
            prop_assert!(report.all_passed());
            prop_assert_eq!(report.total, num_packages);
            prop_assert_eq!(report.passed, num_packages);
            prop_assert_eq!(report.failed, 0);
        }
    }
}
