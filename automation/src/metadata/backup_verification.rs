//! Backup verification system
//!
//! Handles verification of backup integrity and recoverability.

use crate::metadata::error::MetadataResult;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Backup verification configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationConfig {
    /// Enable automatic verification
    pub enabled: bool,

    /// Verification algorithm (SHA256, MD5, etc.)
    pub algorithm: VerificationAlgorithm,

    /// Verify on backup completion
    pub verify_on_completion: bool,

    /// Periodic verification interval (days)
    pub periodic_verification_days: u32,

    /// Test restore on verification
    pub test_restore: bool,

    /// Test restore location
    pub test_restore_location: Option<String>,

    /// Verify metadata consistency
    pub verify_metadata: bool,

    /// Verify file count
    pub verify_file_count: bool,

    /// Verify file sizes
    pub verify_file_sizes: bool,
}

/// Verification algorithm
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationAlgorithm {
    /// SHA-256 hash
    SHA256,
    /// MD5 hash
    MD5,
    /// CRC32 checksum
    CRC32,
}

/// Backup verification result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    /// Verification ID
    pub id: String,

    /// Backup ID being verified
    pub backup_id: String,

    /// Verification timestamp
    pub verified_at: DateTime<Utc>,

    /// Overall status
    pub status: VerificationStatus,

    /// Checksum verification
    pub checksum_verification: ChecksumVerification,

    /// Metadata verification
    pub metadata_verification: Option<MetadataVerification>,

    /// File count verification
    pub file_count_verification: Option<FileCountVerification>,

    /// File size verification
    pub file_size_verification: Option<FileSizeVerification>,

    /// Test restore result
    pub test_restore_result: Option<TestRestoreResult>,

    /// Issues found
    pub issues: Vec<VerificationIssue>,

    /// Duration (seconds)
    pub duration_seconds: u64,
}

/// Verification status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationStatus {
    /// Verification passed
    Passed,
    /// Verification passed with warnings
    PassedWithWarnings,
    /// Verification failed
    Failed,
    /// Verification in progress
    InProgress,
    /// Verification pending
    Pending,
}

/// Checksum verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChecksumVerification {
    /// Algorithm used
    pub algorithm: VerificationAlgorithm,

    /// Expected checksum
    pub expected_checksum: String,

    /// Actual checksum
    pub actual_checksum: String,

    /// Match status
    pub matches: bool,

    /// Verification time
    pub verified_at: DateTime<Utc>,
}

/// Metadata verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataVerification {
    /// Metadata files checked
    pub files_checked: usize,

    /// Metadata files valid
    pub files_valid: usize,

    /// Metadata files invalid
    pub files_invalid: usize,

    /// Consistency issues
    pub consistency_issues: Vec<String>,

    /// Overall valid
    pub valid: bool,
}

/// File count verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCountVerification {
    /// Expected file count
    pub expected_count: usize,

    /// Actual file count
    pub actual_count: usize,

    /// Match status
    pub matches: bool,

    /// Missing files
    pub missing_files: Vec<String>,

    /// Extra files
    pub extra_files: Vec<String>,
}

/// File size verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSizeVerification {
    /// Expected total size (bytes)
    pub expected_size: u64,

    /// Actual total size (bytes)
    pub actual_size: u64,

    /// Match status
    pub matches: bool,

    /// Size discrepancies
    pub discrepancies: Vec<SizeDiscrepancy>,
}

/// Size discrepancy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SizeDiscrepancy {
    /// File path
    pub file_path: String,

    /// Expected size
    pub expected_size: u64,

    /// Actual size
    pub actual_size: u64,
}

/// Test restore result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestRestoreResult {
    /// Restore status
    pub status: RestoreStatus,

    /// Files restored
    pub files_restored: usize,

    /// Files failed
    pub files_failed: usize,

    /// Restore location
    pub restore_location: String,

    /// Restore duration (seconds)
    pub duration_seconds: u64,

    /// Errors
    pub errors: Vec<String>,

    /// Warnings
    pub warnings: Vec<String>,
}

/// Restore status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestoreStatus {
    /// Restore successful
    Successful,
    /// Restore successful with warnings
    SuccessfulWithWarnings,
    /// Restore failed
    Failed,
}

/// Verification issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationIssue {
    /// Issue type
    pub issue_type: IssueType,

    /// Severity
    pub severity: IssueSeverity,

    /// Description
    pub description: String,

    /// Remediation steps
    pub remediation: Option<String>,
}

/// Issue type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueType {
    /// Checksum mismatch
    ChecksumMismatch,
    /// Missing file
    MissingFile,
    /// Corrupted file
    CorruptedFile,
    /// Metadata inconsistency
    MetadataInconsistency,
    /// Size mismatch
    SizeMismatch,
    /// Restore failure
    RestoreFailure,
}

/// Issue severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueSeverity {
    /// Critical issue
    Critical,
    /// Warning
    Warning,
    /// Info
    Info,
}

/// Backup verifier
#[derive(Debug, Clone)]
pub struct BackupVerifier {
    /// Configuration
    config: VerificationConfig,

    /// Verification results: backup_id -> verification_result
    results: HashMap<String, VerificationResult>,

    /// Periodic verification schedule
    periodic_verifications: HashMap<String, DateTime<Utc>>,
}

impl BackupVerifier {
    /// Create a new backup verifier
    pub fn new(config: VerificationConfig) -> Self {
        BackupVerifier {
            config,
            results: HashMap::new(),
            periodic_verifications: HashMap::new(),
        }
    }

    /// Create default configuration
    pub fn default_config() -> VerificationConfig {
        VerificationConfig {
            enabled: true,
            algorithm: VerificationAlgorithm::SHA256,
            verify_on_completion: true,
            periodic_verification_days: 7,
            test_restore: true,
            test_restore_location: Some("/tmp/backup_test".to_string()),
            verify_metadata: true,
            verify_file_count: true,
            verify_file_sizes: true,
        }
    }

    /// Verify backup
    pub fn verify_backup(
        &mut self,
        backup_id: &str,
        expected_checksum: String,
        actual_checksum: String,
        expected_file_count: usize,
        actual_file_count: usize,
        expected_size: u64,
        actual_size: u64,
    ) -> MetadataResult<VerificationResult> {
        let mut issues = Vec::new();
        let mut status = VerificationStatus::Passed;

        // Checksum verification
        let checksum_matches = expected_checksum == actual_checksum;
        if !checksum_matches {
            issues.push(VerificationIssue {
                issue_type: IssueType::ChecksumMismatch,
                severity: IssueSeverity::Critical,
                description: "Backup checksum does not match expected value".to_string(),
                remediation: Some(
                    "Restore from previous backup or investigate corruption".to_string(),
                ),
            });
            status = VerificationStatus::Failed;
        }

        let checksum_verification = ChecksumVerification {
            algorithm: self.config.algorithm,
            expected_checksum,
            actual_checksum,
            matches: checksum_matches,
            verified_at: Utc::now(),
        };

        // File count verification
        let file_count_matches = expected_file_count == actual_file_count;
        let file_count_verification = if self.config.verify_file_count {
            if !file_count_matches {
                issues.push(VerificationIssue {
                    issue_type: IssueType::MissingFile,
                    severity: IssueSeverity::Warning,
                    description: format!(
                        "File count mismatch: expected {}, got {}",
                        expected_file_count, actual_file_count
                    ),
                    remediation: Some(
                        "Verify backup integrity and restore if necessary".to_string(),
                    ),
                });
                if status == VerificationStatus::Passed {
                    status = VerificationStatus::PassedWithWarnings;
                }
            }
            Some(FileCountVerification {
                expected_count: expected_file_count,
                actual_count: actual_file_count,
                matches: file_count_matches,
                missing_files: Vec::new(),
                extra_files: Vec::new(),
            })
        } else {
            None
        };

        // File size verification
        let size_matches = expected_size == actual_size;
        let file_size_verification = if self.config.verify_file_sizes {
            if !size_matches {
                issues.push(VerificationIssue {
                    issue_type: IssueType::SizeMismatch,
                    severity: IssueSeverity::Warning,
                    description: format!(
                        "Total size mismatch: expected {} bytes, got {} bytes",
                        expected_size, actual_size
                    ),
                    remediation: Some(
                        "Verify backup integrity and restore if necessary".to_string(),
                    ),
                });
                if status == VerificationStatus::Passed {
                    status = VerificationStatus::PassedWithWarnings;
                }
            }
            Some(FileSizeVerification {
                expected_size,
                actual_size,
                matches: size_matches,
                discrepancies: Vec::new(),
            })
        } else {
            None
        };

        let result = VerificationResult {
            id: format!("verify_{}", Utc::now().format("%Y%m%d_%H%M%S")),
            backup_id: backup_id.to_string(),
            verified_at: Utc::now(),
            status,
            checksum_verification,
            metadata_verification: None,
            file_count_verification,
            file_size_verification,
            test_restore_result: None,
            issues,
            duration_seconds: 0,
        };

        self.results.insert(backup_id.to_string(), result.clone());
        Ok(result)
    }

    /// Get verification result
    pub fn get_verification_result(&self, backup_id: &str) -> Option<&VerificationResult> {
        self.results.get(backup_id)
    }

    /// Get all verification results
    pub fn get_all_results(&self) -> Vec<&VerificationResult> {
        self.results.values().collect()
    }

    /// Get recent verification results
    pub fn get_recent_results(&self, limit: usize) -> Vec<&VerificationResult> {
        let mut results: Vec<_> = self.results.values().collect();
        results.sort_by(|a, b| b.verified_at.cmp(&a.verified_at));
        results.into_iter().take(limit).collect()
    }

    /// Get failed verifications
    pub fn get_failed_verifications(&self) -> Vec<&VerificationResult> {
        self.results
            .values()
            .filter(|r| r.status == VerificationStatus::Failed)
            .collect()
    }

    /// Get verification statistics
    pub fn get_statistics(&self) -> VerificationStatistics {
        let total_verifications = self.results.len();
        let passed = self
            .results
            .values()
            .filter(|r| r.status == VerificationStatus::Passed)
            .count();
        let passed_with_warnings = self
            .results
            .values()
            .filter(|r| r.status == VerificationStatus::PassedWithWarnings)
            .count();
        let failed = self
            .results
            .values()
            .filter(|r| r.status == VerificationStatus::Failed)
            .count();

        let success_rate = if total_verifications > 0 {
            ((passed + passed_with_warnings) as f64 / total_verifications as f64) * 100.0
        } else {
            0.0
        };

        VerificationStatistics {
            total_verifications,
            passed,
            passed_with_warnings,
            failed,
            success_rate,
        }
    }

    /// Get configuration
    pub fn get_config(&self) -> &VerificationConfig {
        &self.config
    }

    /// Update configuration
    pub fn update_config(&mut self, config: VerificationConfig) {
        self.config = config;
    }

    /// Schedule periodic verification
    pub fn schedule_periodic_verification(&mut self, backup_id: String) {
        let next_verification =
            Utc::now() + chrono::Duration::days(self.config.periodic_verification_days as i64);
        self.periodic_verifications
            .insert(backup_id, next_verification);
    }

    /// Get backups due for verification
    pub fn get_backups_due_for_verification(&self) -> Vec<String> {
        let now = Utc::now();
        self.periodic_verifications
            .iter()
            .filter(|(_, next_time)| **next_time <= now)
            .map(|(backup_id, _)| backup_id.clone())
            .collect()
    }
}

/// Verification statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationStatistics {
    /// Total verifications
    pub total_verifications: usize,

    /// Passed verifications
    pub passed: usize,

    /// Passed with warnings
    pub passed_with_warnings: usize,

    /// Failed verifications
    pub failed: usize,

    /// Success rate (percentage)
    pub success_rate: f64,
}

impl Default for BackupVerifier {
    fn default() -> Self {
        BackupVerifier::new(BackupVerifier::default_config())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_verifier() {
        let verifier = BackupVerifier::default();
        assert!(verifier.config.enabled);
    }

    #[test]
    fn test_verify_backup_success() {
        let mut verifier = BackupVerifier::default();
        let result = verifier
            .verify_backup(
                "backup1",
                "abc123".to_string(),
                "abc123".to_string(),
                100,
                100,
                1024000,
                1024000,
            )
            .unwrap();

        assert_eq!(result.status, VerificationStatus::Passed);
        assert!(result.checksum_verification.matches);
    }

    #[test]
    fn test_verify_backup_checksum_mismatch() {
        let mut verifier = BackupVerifier::default();
        let result = verifier
            .verify_backup(
                "backup1",
                "abc123".to_string(),
                "def456".to_string(),
                100,
                100,
                1024000,
                1024000,
            )
            .unwrap();

        assert_eq!(result.status, VerificationStatus::Failed);
        assert!(!result.checksum_verification.matches);
    }

    #[test]
    fn test_verify_backup_file_count_mismatch() {
        let mut verifier = BackupVerifier::default();
        let result = verifier
            .verify_backup(
                "backup1",
                "abc123".to_string(),
                "abc123".to_string(),
                100,
                95,
                1024000,
                1024000,
            )
            .unwrap();

        assert_eq!(result.status, VerificationStatus::PassedWithWarnings);
    }

    #[test]
    fn test_verification_statistics() {
        let mut verifier = BackupVerifier::default();
        verifier
            .verify_backup(
                "backup1",
                "abc123".to_string(),
                "abc123".to_string(),
                100,
                100,
                1024000,
                1024000,
            )
            .unwrap();

        let stats = verifier.get_statistics();
        assert_eq!(stats.total_verifications, 1);
        assert_eq!(stats.passed, 1);
    }
}
