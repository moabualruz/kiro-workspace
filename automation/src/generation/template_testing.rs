/// Template Testing Framework
/// 
/// Provides comprehensive testing infrastructure for templates and boilerplates,
/// including sandbox environments, validation, and activation workflows.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Sandbox environment for isolated template testing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxEnvironment {
    /// Unique identifier for this sandbox
    pub id: String,
    /// Path to sandbox root directory
    pub path: PathBuf,
    /// When sandbox was created
    pub created_at: SystemTime,
    /// Sandbox lifecycle state
    pub state: SandboxState,
    /// Configuration for this sandbox
    pub config: SandboxConfig,
}

/// Sandbox lifecycle states
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SandboxState {
    /// Sandbox created and ready for use
    Created,
    /// Sandbox is currently in use
    InUse,
    /// Sandbox is being cleaned up
    Cleaning,
    /// Sandbox has been cleaned up
    Cleaned,
}

/// Configuration for sandbox environment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxConfig {
    /// Maximum lifetime of sandbox (default 24 hours)
    pub max_lifetime: Duration,
    /// Whether to auto-cleanup on timeout
    pub auto_cleanup: bool,
    /// Temporary directory base path
    pub temp_base: PathBuf,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            max_lifetime: Duration::from_secs(24 * 60 * 60),
            auto_cleanup: true,
            temp_base: PathBuf::from("/tmp"),
        }
    }
}

impl SandboxEnvironment {
    /// Create a new sandbox environment
    pub fn create(config: SandboxConfig) -> Result<Self, String> {
        let id = Uuid::new_v4().to_string();
        let path = config.temp_base.join(format!("sandbox-{}", id));
        
        // Create sandbox directory
        fs::create_dir_all(&path)
            .map_err(|e| format!("Failed to create sandbox directory: {}", e))?;
        
        Ok(Self {
            id,
            path,
            created_at: SystemTime::now(),
            state: SandboxState::Created,
            config,
        })
    }
    
    /// Check if sandbox has exceeded its lifetime
    pub fn is_expired(&self) -> bool {
        match self.created_at.elapsed() {
            Ok(elapsed) => elapsed > self.config.max_lifetime,
            Err(_) => false,
        }
    }
    
    /// Mark sandbox as in use
    pub fn mark_in_use(&mut self) {
        self.state = SandboxState::InUse;
    }
    
    /// Clean up sandbox resources
    pub fn cleanup(&mut self) -> Result<(), String> {
        self.state = SandboxState::Cleaning;
        
        if self.path.exists() {
            fs::remove_dir_all(&self.path)
                .map_err(|e| format!("Failed to cleanup sandbox: {}", e))?;
        }
        
        self.state = SandboxState::Cleaned;
        Ok(())
    }
}

/// Template validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Whether validation passed
    pub passed: bool,
    /// Syntax validation result
    pub syntax: ValidationCheck,
    /// Semantic validation result
    pub semantic: ValidationCheck,
    /// Generation validation result
    pub generation: ValidationCheck,
    /// Code quality validation result
    pub quality: ValidationCheck,
    /// Overall validation status
    pub status: ValidationStatus,
}

/// Individual validation check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationCheck {
    /// Whether check passed
    pub passed: bool,
    /// Errors found
    pub errors: Vec<String>,
    /// Warnings found
    pub warnings: Vec<String>,
}

/// Overall validation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationStatus {
    /// All validations passed
    Passed,
    /// Validation passed with warnings
    PassedWithWarnings,
    /// Validation failed
    Failed,
}

impl ValidationResult {
    /// Create a new validation result
    pub fn new() -> Self {
        Self {
            passed: true,
            syntax: ValidationCheck {
                passed: true,
                errors: Vec::new(),
                warnings: Vec::new(),
            },
            semantic: ValidationCheck {
                passed: true,
                errors: Vec::new(),
                warnings: Vec::new(),
            },
            generation: ValidationCheck {
                passed: true,
                errors: Vec::new(),
                warnings: Vec::new(),
            },
            quality: ValidationCheck {
                passed: true,
                errors: Vec::new(),
                warnings: Vec::new(),
            },
            status: ValidationStatus::Passed,
        }
    }
    
    /// Update overall validation status
    pub fn update_status(&mut self) {
        let has_errors = self.syntax.errors.len() > 0
            || self.semantic.errors.len() > 0
            || self.generation.errors.len() > 0
            || self.quality.errors.len() > 0;
        
        let has_warnings = self.syntax.warnings.len() > 0
            || self.semantic.warnings.len() > 0
            || self.generation.warnings.len() > 0
            || self.quality.warnings.len() > 0;
        
        if has_errors {
            self.passed = false;
            self.status = ValidationStatus::Failed;
        } else if has_warnings {
            self.passed = true;
            self.status = ValidationStatus::PassedWithWarnings;
        } else {
            self.passed = true;
            self.status = ValidationStatus::Passed;
        }
    }
}

/// Sample project type for testing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SampleProjectType {
    /// Minimal project: 1 entity, basic CRUD
    Minimal,
    /// Small project: 3-5 entities, simple relationships
    Small,
    /// Medium project: 10-15 entities, complex relationships
    Medium,
    /// Large project: 30-50 entities, many relationships
    Large,
    /// Complex project: 50+ entities, highly interconnected
    Complex,
}

impl SampleProjectType {
    /// Get entity count for this project type
    pub fn entity_count(&self) -> usize {
        match self {
            Self::Minimal => 1,
            Self::Small => 5,
            Self::Medium => 15,
            Self::Large => 50,
            Self::Complex => 100,
        }
    }
    
    /// Get description for this project type
    pub fn description(&self) -> &'static str {
        match self {
            Self::Minimal => "Minimal project with single entity",
            Self::Small => "Small project with 3-5 entities",
            Self::Medium => "Medium project with 10-15 entities",
            Self::Large => "Large project with 30-50 entities",
            Self::Complex => "Complex project with 50+ entities",
        }
    }
}

/// Test execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    /// Project type tested
    pub project_type: SampleProjectType,
    /// Whether test passed
    pub passed: bool,
    /// Test execution time in milliseconds
    pub execution_time_ms: u64,
    /// Generated files count
    pub files_generated: usize,
    /// Errors encountered
    pub errors: Vec<String>,
    /// Warnings encountered
    pub warnings: Vec<String>,
}

/// Test coverage metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageMetrics {
    /// Line coverage percentage (0-100)
    pub line_coverage: f64,
    /// Branch coverage percentage (0-100)
    pub branch_coverage: f64,
    /// Function coverage percentage (0-100)
    pub function_coverage: f64,
    /// Entity coverage percentage (0-100)
    pub entity_coverage: f64,
    /// Pattern coverage percentage (0-100)
    pub pattern_coverage: f64,
    /// Overall coverage percentage (0-100)
    pub overall_coverage: f64,
}

impl CoverageMetrics {
    /// Check if coverage meets minimum threshold (80%)
    pub fn meets_minimum_threshold(&self) -> bool {
        self.overall_coverage >= 80.0
    }
    
    /// Check if coverage meets target threshold (90%)
    pub fn meets_target_threshold(&self) -> bool {
        self.overall_coverage >= 90.0
    }
}

/// Template test report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateTestReport {
    /// Template name
    pub template_name: String,
    /// Template version
    pub template_version: String,
    /// When test was run
    pub test_timestamp: SystemTime,
    /// Validation results
    pub validation: ValidationResult,
    /// Test results for each sample project type
    pub test_results: Vec<TestResult>,
    /// Coverage metrics
    pub coverage: CoverageMetrics,
    /// Activation readiness
    pub activation_ready: bool,
    /// Activation readiness reasons
    pub readiness_reasons: Vec<String>,
}

impl TemplateTestReport {
    /// Create a new test report
    pub fn new(template_name: String, template_version: String) -> Self {
        Self {
            template_name,
            template_version,
            test_timestamp: SystemTime::now(),
            validation: ValidationResult::new(),
            test_results: Vec::new(),
            coverage: CoverageMetrics {
                line_coverage: 0.0,
                branch_coverage: 0.0,
                function_coverage: 0.0,
                entity_coverage: 0.0,
                pattern_coverage: 0.0,
                overall_coverage: 0.0,
            },
            activation_ready: false,
            readiness_reasons: Vec::new(),
        }
    }
    
    /// Check if template is ready for activation
    pub fn check_activation_readiness(&mut self) {
        self.readiness_reasons.clear();
        
        // Check coverage threshold
        if !self.coverage.meets_minimum_threshold() {
            self.readiness_reasons.push(format!(
                "Coverage below 80% threshold: {:.1}%",
                self.coverage.overall_coverage
            ));
        }
        
        // Check for critical errors
        if self.validation.status == ValidationStatus::Failed {
            self.readiness_reasons.push("Validation failed with critical errors".to_string());
        }
        
        // Check test results
        let failed_tests: Vec<_> = self.test_results.iter()
            .filter(|r| !r.passed)
            .collect();
        
        if !failed_tests.is_empty() {
            self.readiness_reasons.push(format!(
                "{} test(s) failed",
                failed_tests.len()
            ));
        }
        
        // Template is ready if no issues found
        self.activation_ready = self.readiness_reasons.is_empty();
    }
}

/// Activation approval record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivationApproval {
    /// Unique approval ID
    pub id: String,
    /// Template name
    pub template_name: String,
    /// Approved by (user ID or role)
    pub approved_by: String,
    /// Approval timestamp
    pub approved_at: SystemTime,
    /// Approval decision
    pub decision: ApprovalDecision,
    /// Approval comments
    pub comments: String,
}

/// Approval decision
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalDecision {
    /// Template approved for activation
    Approved,
    /// Template rejected
    Rejected,
    /// Approval pending
    Pending,
}

impl ActivationApproval {
    /// Create a new approval record
    pub fn new(template_name: String, approved_by: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            template_name,
            approved_by,
            approved_at: SystemTime::now(),
            decision: ApprovalDecision::Pending,
            comments: String::new(),
        }
    }
}

/// Template activation record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateActivation {
    /// Template name
    pub template_name: String,
    /// Template version
    pub template_version: String,
    /// Activation timestamp
    pub activated_at: SystemTime,
    /// Activated by (user ID)
    pub activated_by: String,
    /// Test report used for activation
    pub test_report: TemplateTestReport,
    /// Approval record
    pub approval: ActivationApproval,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sandbox_creation() {
        let config = SandboxConfig::default();
        let sandbox = SandboxEnvironment::create(config);
        assert!(sandbox.is_ok());
        
        let sandbox = sandbox.unwrap();
        assert_eq!(sandbox.state, SandboxState::Created);
        assert!(sandbox.path.exists());
    }
    
    #[test]
    fn test_sandbox_expiration() {
        let mut config = SandboxConfig::default();
        config.max_lifetime = Duration::from_secs(0);
        
        let sandbox = SandboxEnvironment::create(config).unwrap();
        std::thread::sleep(Duration::from_millis(10));
        assert!(sandbox.is_expired());
    }
    
    #[test]
    fn test_validation_result() {
        let mut result = ValidationResult::new();
        assert_eq!(result.status, ValidationStatus::Passed);
        
        result.syntax.errors.push("Syntax error".to_string());
        result.update_status();
        assert_eq!(result.status, ValidationStatus::Failed);
    }
    
    #[test]
    fn test_coverage_metrics() {
        let metrics = CoverageMetrics {
            line_coverage: 85.0,
            branch_coverage: 80.0,
            function_coverage: 90.0,
            entity_coverage: 75.0,
            pattern_coverage: 88.0,
            overall_coverage: 83.6,
        };
        
        assert!(metrics.meets_minimum_threshold());
        assert!(!metrics.meets_target_threshold());
    }
    
    #[test]
    fn test_sample_project_types() {
        assert_eq!(SampleProjectType::Minimal.entity_count(), 1);
        assert_eq!(SampleProjectType::Small.entity_count(), 5);
        assert_eq!(SampleProjectType::Medium.entity_count(), 15);
        assert_eq!(SampleProjectType::Large.entity_count(), 50);
        assert_eq!(SampleProjectType::Complex.entity_count(), 100);
    }
}
