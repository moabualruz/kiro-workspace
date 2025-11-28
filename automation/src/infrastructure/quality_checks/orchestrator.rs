//! Quality check orchestration and coordination
//!
//! This module provides the orchestrator that coordinates execution of all quality checks.

use crate::infrastructure::quality_checks::error::Result;
use crate::infrastructure::quality_checks::types::{CheckResult, CheckType, QualityCheckResult};
use async_trait::async_trait;

/// Trait for orchestrating quality checks
#[async_trait]
pub trait QualityCheckOrchestrator: Send + Sync {
    /// Run all quality checks
    async fn run_all_checks(&self) -> Result<QualityCheckResult>;

    /// Run a specific quality check
    async fn run_check(&self, check_type: CheckType) -> Result<CheckResult>;
}

/// Default implementation of quality check orchestrator
pub struct DefaultQualityCheckOrchestrator;

impl DefaultQualityCheckOrchestrator {
    /// Create a new default orchestrator
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultQualityCheckOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QualityCheckOrchestrator for DefaultQualityCheckOrchestrator {
    async fn run_all_checks(&self) -> Result<QualityCheckResult> {
        // Run all checks in parallel
        let (formatting, linting, compilation, security) = tokio::join!(
            self.run_check(CheckType::Formatting),
            self.run_check(CheckType::Linting),
            self.run_check(CheckType::Compilation),
            self.run_check(CheckType::Security),
        );

        Ok(QualityCheckResult::new(
            formatting?,
            linting?,
            compilation?,
            security?,
        ))
    }

    async fn run_check(&self, check_type: CheckType) -> Result<CheckResult> {
        use crate::infrastructure::quality_checks::checks::{
            CompilationCheck, FormattingCheck, LintingCheck, SecurityAudit,
        };

        match check_type {
            CheckType::Formatting => {
                let check = FormattingCheck::new();
                check.run().await
            }
            CheckType::Linting => {
                let check = LintingCheck::new();
                check.run().await
            }
            CheckType::Compilation => {
                let check = CompilationCheck::new();
                check.run().await
            }
            CheckType::Security => {
                let audit = SecurityAudit::new();
                audit.run().await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_orchestrator_creation() {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        assert_eq!(
            std::mem::size_of_val(&orchestrator),
            0,
            "Orchestrator should be zero-sized"
        );
    }

    #[tokio::test]
    async fn test_run_single_check() {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        let result = orchestrator.run_check(CheckType::Formatting).await;

        assert!(result.is_ok());
        let check_result = result.unwrap();
        assert_eq!(check_result.check_type, CheckType::Formatting);
    }

    #[tokio::test]
    async fn test_run_all_checks() {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        let result = orchestrator.run_all_checks().await;

        assert!(result.is_ok());
        let quality_result = result.unwrap();
        assert!(quality_result.all_passed());
    }
}
