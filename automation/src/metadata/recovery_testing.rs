//! Recovery testing system
//!
//! Handles automated recovery testing and validation.

use crate::metadata::error::{MetadataError, MetadataResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// Recovery test configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryTestConfig {
    /// Enable automated recovery testing
    pub enabled: bool,

    /// Test schedule (cron expression)
    pub test_schedule: String,

    /// Test frequency (days)
    pub test_frequency_days: u32,

    /// Test environment location
    pub test_environment_location: String,

    /// Cleanup test environment after test
    pub cleanup_after_test: bool,

    /// Validate restored data
    pub validate_restored_data: bool,

    /// Test all recovery types
    pub test_all_recovery_types: bool,

    /// Test timeout (seconds)
    pub test_timeout_seconds: u64,

    /// Maximum concurrent tests
    pub max_concurrent_tests: usize,
}

/// Recovery test
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryTest {
    /// Test ID
    pub id: String,

    /// Test name
    pub name: String,

    /// Recovery type being tested
    pub recovery_type: String,

    /// Backup ID being tested
    pub backup_id: String,

    /// Test status
    pub status: TestStatus,

    /// Scheduled for
    pub scheduled_for: DateTime<Utc>,

    /// Started at
    pub started_at: Option<DateTime<Utc>>,

    /// Completed at
    pub completed_at: Option<DateTime<Utc>>,

    /// Test environment location
    pub test_environment_location: String,

    /// Enabled
    pub enabled: bool,
}

/// Test status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestStatus {
    /// Test scheduled
    Scheduled,
    /// Test in progress
    InProgress,
    /// Test passed
    Passed,
    /// Test failed
    Failed,
    /// Test cancelled
    Cancelled,
}

/// Recovery test result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryTestResult {
    /// Result ID
    pub id: String,

    /// Test ID
    pub test_id: String,

    /// Test status
    pub status: TestStatus,

    /// Test timestamp
    pub tested_at: DateTime<Utc>,

    /// Recovery type tested
    pub recovery_type: String,

    /// Backup ID tested
    pub backup_id: String,

    /// Files restored
    pub files_restored: usize,

    /// Files failed
    pub files_failed: usize,

    /// Data validation passed
    pub data_validation_passed: bool,

    /// Metadata validation passed
    pub metadata_validation_passed: bool,

    /// Consistency validation passed
    pub consistency_validation_passed: bool,

    /// Test duration (seconds)
    pub duration_seconds: u64,

    /// Issues found
    pub issues: Vec<TestIssue>,

    /// Recommendations
    pub recommendations: Vec<String>,

    /// Test environment cleaned up
    pub environment_cleaned_up: bool,
}

/// Test issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestIssue {
    /// Issue type
    pub issue_type: TestIssueType,

    /// Severity
    pub severity: IssueSeverity,

    /// Description
    pub description: String,

    /// Remediation
    pub remediation: Option<String>,
}

/// Test issue type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestIssueType {
    /// File restore failed
    FileRestoreFailed,
    /// Data validation failed
    DataValidationFailed,
    /// Metadata validation failed
    MetadataValidationFailed,
    /// Consistency check failed
    ConsistencyCheckFailed,
    /// Performance issue
    PerformanceIssue,
    /// Timeout
    Timeout,
}

/// Issue severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueSeverity {
    /// Critical
    Critical,
    /// Warning
    Warning,
    /// Info
    Info,
}

/// Recovery test manager
#[derive(Debug, Clone)]
pub struct RecoveryTestManager {
    /// Configuration
    config: RecoveryTestConfig,

    /// Tests: test_id -> test
    tests: HashMap<String, RecoveryTest>,

    /// Results: result_id -> result
    results: HashMap<String, RecoveryTestResult>,

    /// Active tests
    active_tests: Vec<String>,

    /// Last test schedule
    last_test_schedule: Option<DateTime<Utc>>,
}

impl RecoveryTestManager {
    /// Create a new recovery test manager
    pub fn new(config: RecoveryTestConfig) -> Self {
        RecoveryTestManager {
            config,
            tests: HashMap::new(),
            results: HashMap::new(),
            active_tests: Vec::new(),
            last_test_schedule: None,
        }
    }

    /// Create default configuration
    pub fn default_config() -> RecoveryTestConfig {
        RecoveryTestConfig {
            enabled: true,
            test_schedule: "0 3 * * 0".to_string(), // Weekly at 3 AM Sunday
            test_frequency_days: 7,
            test_environment_location: "/tmp/recovery_test".to_string(),
            cleanup_after_test: true,
            validate_restored_data: true,
            test_all_recovery_types: true,
            test_timeout_seconds: 1800,
            max_concurrent_tests: 1,
        }
    }

    /// Schedule recovery test
    pub fn schedule_test(
        &mut self,
        name: String,
        recovery_type: String,
        backup_id: String,
    ) -> MetadataResult<RecoveryTest> {
        let test_id = format!("test_{}", Utc::now().format("%Y%m%d_%H%M%S"));

        let test = RecoveryTest {
            id: test_id.clone(),
            name,
            recovery_type,
            backup_id,
            status: TestStatus::Scheduled,
            scheduled_for: Utc::now(),
            started_at: None,
            completed_at: None,
            test_environment_location: self.config.test_environment_location.clone(),
            enabled: true,
        };

        self.tests.insert(test_id, test.clone());
        Ok(test)
    }

    /// Get test by ID
    pub fn get_test(&self, test_id: &str) -> Option<&RecoveryTest> {
        self.tests.get(test_id)
    }

    /// Get all tests
    pub fn get_all_tests(&self) -> Vec<&RecoveryTest> {
        self.tests.values().collect()
    }

    /// Get scheduled tests
    pub fn get_scheduled_tests(&self) -> Vec<&RecoveryTest> {
        self.tests
            .values()
            .filter(|t| t.status == TestStatus::Scheduled)
            .collect()
    }

    /// Start test
    pub fn start_test(&mut self, test_id: &str) -> MetadataResult<()> {
        if self.active_tests.len() >= self.config.max_concurrent_tests {
            return Err(MetadataError::invalid(
                "Maximum concurrent tests reached".to_string(),
            ));
        }

        let test = self
            .tests
            .get_mut(test_id)
            .ok_or_else(|| MetadataError::not_found(format!("Test not found: {}", test_id)))?;

        test.status = TestStatus::InProgress;
        test.started_at = Some(Utc::now());
        self.active_tests.push(test_id.to_string());
        Ok(())
    }

    /// Complete test
    pub fn complete_test(
        &mut self,
        test_id: &str,
        status: TestStatus,
    ) -> MetadataResult<()> {
        let test = self
            .tests
            .get_mut(test_id)
            .ok_or_else(|| MetadataError::not_found(format!("Test not found: {}", test_id)))?;

        test.status = status;
        test.completed_at = Some(Utc::now());
        self.active_tests.retain(|id| id != test_id);
        Ok(())
    }

    /// Record test result
    pub fn record_result(
        &mut self,
        test_id: &str,
        status: TestStatus,
        files_restored: usize,
        files_failed: usize,
        data_validation_passed: bool,
        metadata_validation_passed: bool,
        consistency_validation_passed: bool,
        duration_seconds: u64,
        issues: Vec<TestIssue>,
        recommendations: Vec<String>,
    ) -> MetadataResult<RecoveryTestResult> {
        let test = self
            .get_test(test_id)
            .ok_or_else(|| MetadataError::not_found(format!("Test not found: {}", test_id)))?
            .clone();

        let result = RecoveryTestResult {
            id: format!("result_{}", Utc::now().format("%Y%m%d_%H%M%S")),
            test_id: test_id.to_string(),
            status,
            tested_at: Utc::now(),
            recovery_type: test.recovery_type,
            backup_id: test.backup_id,
            files_restored,
            files_failed,
            data_validation_passed,
            metadata_validation_passed,
            consistency_validation_passed,
            duration_seconds,
            issues,
            recommendations,
            environment_cleaned_up: false,
        };

        self.results.insert(result.id.clone(), result.clone());
        Ok(result)
    }

    /// Get result by ID
    pub fn get_result(&self, result_id: &str) -> Option<&RecoveryTestResult> {
        self.results.get(result_id)
    }

    /// Get all results
    pub fn get_all_results(&self) -> Vec<&RecoveryTestResult> {
        self.results.values().collect()
    }

    /// Get results for test
    pub fn get_results_for_test(&self, test_id: &str) -> Vec<&RecoveryTestResult> {
        self.results
            .values()
            .filter(|r| r.test_id == test_id)
            .collect()
    }

    /// Get recent results
    pub fn get_recent_results(&self, limit: usize) -> Vec<&RecoveryTestResult> {
        let mut results: Vec<_> = self.results.values().collect();
        results.sort_by(|a, b| b.tested_at.cmp(&a.tested_at));
        results.into_iter().take(limit).collect()
    }

    /// Get failed tests
    pub fn get_failed_tests(&self) -> Vec<&RecoveryTestResult> {
        self.results
            .values()
            .filter(|r| r.status == TestStatus::Failed)
            .collect()
    }

    /// Get test statistics
    pub fn get_statistics(&self) -> TestStatistics {
        let total_tests = self.results.len();
        let passed = self
            .results
            .values()
            .filter(|r| r.status == TestStatus::Passed)
            .count();
        let failed = self
            .results
            .values()
            .filter(|r| r.status == TestStatus::Failed)
            .count();

        let success_rate = if total_tests > 0 {
            (passed as f64 / total_tests as f64) * 100.0
        } else {
            0.0
        };

        let avg_duration = if !self.results.is_empty() {
            self.results
                .values()
                .map(|r| r.duration_seconds)
                .sum::<u64>()
                / self.results.len() as u64
        } else {
            0
        };

        let total_files_restored: usize = self
            .results
            .values()
            .map(|r| r.files_restored)
            .sum();

        TestStatistics {
            total_tests,
            passed,
            failed,
            success_rate,
            average_duration_seconds: avg_duration,
            total_files_restored,
            active_tests: self.active_tests.len(),
        }
    }

    /// Get configuration
    pub fn get_config(&self) -> &RecoveryTestConfig {
        &self.config
    }

    /// Update configuration
    pub fn update_config(&mut self, config: RecoveryTestConfig) {
        self.config = config;
    }

    /// Get active tests
    pub fn get_active_tests(&self) -> &[String] {
        &self.active_tests
    }
}

/// Test statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestStatistics {
    /// Total tests
    pub total_tests: usize,

    /// Passed tests
    pub passed: usize,

    /// Failed tests
    pub failed: usize,

    /// Success rate (percentage)
    pub success_rate: f64,

    /// Average duration (seconds)
    pub average_duration_seconds: u64,

    /// Total files restored
    pub total_files_restored: usize,

    /// Active tests
    pub active_tests: usize,
}

impl Default for RecoveryTestManager {
    fn default() -> Self {
        RecoveryTestManager::new(RecoveryTestManager::default_config())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_manager() {
        let manager = RecoveryTestManager::default();
        assert!(manager.config.enabled);
    }

    #[test]
    fn test_schedule_test() {
        let mut manager = RecoveryTestManager::default();
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup1".to_string(),
            )
            .unwrap();

        assert_eq!(manager.tests.len(), 1);
        assert_eq!(test.status, TestStatus::Scheduled);
    }

    #[test]
    fn test_start_test() {
        let mut manager = RecoveryTestManager::default();
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup1".to_string(),
            )
            .unwrap();

        manager.start_test(&test.id).unwrap();
        let started_test = manager.get_test(&test.id).unwrap();
        assert_eq!(started_test.status, TestStatus::InProgress);
    }

    #[test]
    fn test_record_result() {
        let mut manager = RecoveryTestManager::default();
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup1".to_string(),
            )
            .unwrap();

        manager.start_test(&test.id).unwrap();
        let result = manager
            .record_result(
                &test.id,
                TestStatus::Passed,
                100,
                0,
                true,
                true,
                true,
                60,
                Vec::new(),
                Vec::new(),
            )
            .unwrap();

        assert_eq!(manager.results.len(), 1);
        assert_eq!(result.status, TestStatus::Passed);
    }

    #[test]
    fn test_test_statistics() {
        let mut manager = RecoveryTestManager::default();
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup1".to_string(),
            )
            .unwrap();

        manager.start_test(&test.id).unwrap();
        manager
            .record_result(
                &test.id,
                TestStatus::Passed,
                100,
                0,
                true,
                true,
                true,
                60,
                Vec::new(),
                Vec::new(),
            )
            .unwrap();

        let stats = manager.get_statistics();
        assert_eq!(stats.total_tests, 1);
        assert_eq!(stats.passed, 1);
    }
}
