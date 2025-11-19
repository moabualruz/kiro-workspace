//! Learning System Public API
//!
//! This module provides the public interface for the M3 Learning System,
//! enabling integration with code generation workflows and external systems.
//!
//! The API provides three main capabilities:
//! 1. Pattern Extraction - Extract patterns from generated code
//! 2. Proposal Generation - Generate improvement proposals from patterns
//! 3. Approval Workflow - Manage administrator approval and application of improvements

use crate::learning::pattern_extraction::PatternExtractionAPI;
use crate::learning::improvement_proposals::{
    PatternAnalyzer, ProposalGenerator, ApprovalWorkflow, ImprovementApplicator,
    AuditLogger, ImprovementProposal, AuditLogEntry,
};
use crate::learning::error::{LearningError, LearningResult};
use anyhow::Result;
use std::sync::Arc;
use chrono::{DateTime, Utc};

/// Configuration for the Learning System
#[derive(Debug, Clone)]
pub struct LearningSystemConfig {
    /// Enable pattern extraction
    pub enable_extraction: bool,
    /// Enable proposal generation
    pub enable_proposals: bool,
    /// Enable automatic improvement application
    pub enable_auto_apply: bool,
    /// Minimum confidence threshold for proposals (0.0-1.0)
    pub min_confidence: f64,
    /// Minimum frequency threshold for proposals
    pub min_frequency: usize,
    /// Maximum number of proposals to generate per cycle
    pub max_proposals_per_cycle: usize,
    /// Enable audit logging
    pub enable_audit_logging: bool,
}

impl Default for LearningSystemConfig {
    fn default() -> Self {
        LearningSystemConfig {
            enable_extraction: true,
            enable_proposals: true,
            enable_auto_apply: false,
            min_confidence: 0.8,
            min_frequency: 3,
            max_proposals_per_cycle: 10,
            enable_audit_logging: true,
        }
    }
}

/// Result of a learning system operation
#[derive(Debug, Clone)]
pub struct LearningOperationResult {
    /// Whether the operation succeeded
    pub success: bool,
    /// Number of patterns extracted/processed
    pub patterns_processed: usize,
    /// Number of proposals generated
    pub proposals_generated: usize,
    /// Number of proposals approved
    pub proposals_approved: usize,
    /// Number of improvements applied
    pub improvements_applied: usize,
    /// Timestamp of the operation
    pub timestamp: DateTime<Utc>,
    /// Error message if operation failed
    pub error: Option<String>,
}

/// Public API for the Learning System
///
/// This struct provides a unified interface for pattern extraction, proposal generation,
/// and approval workflow management.
pub struct LearningSystemAPI {
    config: LearningSystemConfig,
    pattern_extraction_api: Arc<PatternExtractionAPI>,
    pattern_analyzer: Arc<dyn PatternAnalyzer>,
    proposal_generator: Arc<dyn ProposalGenerator>,
    approval_workflow: Arc<dyn ApprovalWorkflow>,
    improvement_applicator: Arc<dyn ImprovementApplicator>,
    audit_logger: Arc<dyn AuditLogger>,
}

impl LearningSystemAPI {
    /// Create a new Learning System API
    pub fn new(
        config: LearningSystemConfig,
        pattern_extraction_api: Arc<PatternExtractionAPI>,
        pattern_analyzer: Arc<dyn PatternAnalyzer>,
        proposal_generator: Arc<dyn ProposalGenerator>,
        approval_workflow: Arc<dyn ApprovalWorkflow>,
        improvement_applicator: Arc<dyn ImprovementApplicator>,
        audit_logger: Arc<dyn AuditLogger>,
    ) -> Self {
        LearningSystemAPI {
            config,
            pattern_extraction_api,
            pattern_analyzer,
            proposal_generator,
            approval_workflow,
            improvement_applicator,
            audit_logger,
        }
    }

    /// Extract patterns from generated code
    ///
    /// # Arguments
    ///
    /// * `code` - The source code to analyze
    /// * `language` - The programming language
    /// * `source_file` - The path to the source file
    ///
    /// # Returns
    ///
    /// A result containing the number of patterns extracted
    pub async fn extract_patterns(
        &self,
        code: &str,
        language: &str,
        source_file: &str,
    ) -> LearningResult<usize> {
        if !self.config.enable_extraction {
            return Ok(0);
        }

        let patterns = self.pattern_extraction_api
            .extract_from_file(code, language, source_file)
            .await
            .map_err(|e| LearningError::pattern_extraction_failed(e.to_string()))?;

        Ok(patterns.len())
    }

    /// Extract patterns from multiple files
    ///
    /// # Arguments
    ///
    /// * `files` - A vector of tuples containing (code, language, source_file)
    ///
    /// # Returns
    ///
    /// A result containing the number of patterns extracted
    pub async fn extract_patterns_batch(
        &self,
        files: Vec<(String, String, String)>,
    ) -> LearningResult<usize> {
        if !self.config.enable_extraction {
            return Ok(0);
        }

        let patterns = self.pattern_extraction_api
            .extract_from_files(files)
            .await
            .map_err(|e| LearningError::pattern_extraction_failed(e.to_string()))?;

        Ok(patterns.len())
    }

    /// Generate improvement proposals from extracted patterns
    ///
    /// # Returns
    ///
    /// A result containing the generated proposals
    pub async fn generate_proposals(&self) -> LearningResult<Vec<ImprovementProposal>> {
        if !self.config.enable_proposals {
            return Ok(Vec::new());
        }

        // Get high-confidence patterns
        let patterns = self.pattern_extraction_api
            .get_high_confidence_patterns()
            .await
            .map_err(|e| LearningError::analysis_failed(e.to_string()))?;

        // Filter by frequency threshold
        let filtered_patterns: Vec<_> = patterns
            .iter()
            .filter(|p| p.frequency >= self.config.min_frequency)
            .collect();

        // Generate proposals
        let mut proposals = Vec::new();
        for pattern in filtered_patterns.iter().take(self.config.max_proposals_per_cycle) {
            // Generate rationale and impact from pattern
            let rationale = self.proposal_generator.generate_rationale(
                &pattern.id,
                &pattern.description,
                pattern.confidence,
                pattern.frequency,
            );
            
            let impact = self.proposal_generator.estimate_impact(
                pattern.frequency,
                pattern.confidence,
            );

            // Generate proposal
            match self.proposal_generator.generate_proposal(
                &pattern.id,
                &pattern.description,
                &rationale,
                &pattern.source_file,
                crate::learning::improvement_proposals::ResourceType::Template,
                "Apply pattern to template",
                &impact,
                pattern.confidence,
                pattern.frequency,
            ) {
                Ok(proposal) => proposals.push(proposal),
                Err(e) => {
                    // Log error but continue with other patterns
                    eprintln!("Failed to generate proposal for pattern: {}", e);
                }
            }
        }

        Ok(proposals)
    }

    /// Present proposals for administrator approval
    ///
    /// # Arguments
    ///
    /// * `proposals` - The proposals to present
    ///
    /// # Returns
    ///
    /// A result containing the number of proposals presented
    pub fn present_proposals_for_approval(
        &self,
        proposals: Vec<ImprovementProposal>,
    ) -> LearningResult<usize> {
        let mut presented_count = 0;

        for proposal in proposals {
            match self.approval_workflow.present_for_approval(&proposal.id) {
                Ok(_) => {
                    presented_count += 1;
                }
                Err(e) => {
                    eprintln!("Failed to present proposal for approval: {}", e);
                }
            }
        }

        Ok(presented_count)
    }

    /// Apply approved improvements
    ///
    /// # Arguments
    ///
    /// * `proposal_ids` - The IDs of proposals to apply
    ///
    /// # Returns
    ///
    /// A result containing the number of improvements applied
    pub fn apply_improvements(
        &self,
        proposal_ids: Vec<String>,
    ) -> LearningResult<usize> {
        let mut applied_count = 0;

        for proposal_id in proposal_ids {
            // Check if proposal is approved
            match self.approval_workflow.get_approval_status(&proposal_id) {
                Ok(status) => {
                    if status == crate::learning::improvement_proposals::ProposalStatus::Approved {
                        // Apply the improvement (using placeholder values for now)
                        match self.improvement_applicator.apply_improvement(&proposal_id, "target_resource", "changes") {
                            Ok(_) => {
                                applied_count += 1;
                                // Log the application
                                if self.config.enable_audit_logging {
                                    let _ = self.audit_logger.log_application(&proposal_id, "target_resource", Utc::now());
                                }
                            }
                            Err(e) => {
                                eprintln!("Failed to apply improvement: {}", e);
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Failed to check approval status: {}", e);
                }
            }
        }

        Ok(applied_count)
    }

    /// Run a complete learning cycle
    ///
    /// This method orchestrates the entire learning workflow:
    /// 1. Extract patterns from generated code
    /// 2. Generate proposals from patterns
    /// 3. Present proposals for approval
    /// 4. Apply approved improvements
    ///
    /// # Arguments
    ///
    /// * `files` - A vector of tuples containing (code, language, source_file)
    ///
    /// # Returns
    ///
    /// A result containing the operation result
    pub async fn run_learning_cycle(
        &self,
        files: Vec<(String, String, String)>,
    ) -> LearningResult<LearningOperationResult> {
        let start_time = Utc::now();

        // Step 1: Extract patterns
        let patterns_extracted = self.extract_patterns_batch(files).await.unwrap_or(0);

        // Step 2: Generate proposals
        let proposals = self.generate_proposals().await.unwrap_or_default();
        let proposals_generated = proposals.len();

        // Step 3: Present for approval
        let proposals_presented = self.present_proposals_for_approval(proposals).unwrap_or(0);

        // Step 4: Get approved proposals and apply improvements
        match self.approval_workflow.list_pending_proposals() {
            Ok(pending) => {
                let approved_ids: Vec<String> = pending
                    .iter()
                    .filter(|p| p.status == crate::learning::improvement_proposals::ProposalStatus::Approved)
                    .map(|p| p.id.clone())
                    .collect();
                
                let improvements_applied = self.apply_improvements(approved_ids).unwrap_or(0);

                Ok(LearningOperationResult {
                    success: true,
                    patterns_processed: patterns_extracted,
                    proposals_generated,
                    proposals_approved: proposals_presented,
                    improvements_applied,
                    timestamp: start_time,
                    error: None,
                })
            }
            Err(e) => {
                Ok(LearningOperationResult {
                    success: false,
                    patterns_processed: patterns_extracted,
                    proposals_generated,
                    proposals_approved: proposals_presented,
                    improvements_applied: 0,
                    timestamp: start_time,
                    error: Some(e.to_string()),
                })
            }
        }
    }

    /// Get the current configuration
    pub fn get_config(&self) -> &LearningSystemConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: LearningSystemConfig) {
        self.config = config;
    }

    /// Get audit log entries
    ///
    /// # Arguments
    ///
    /// * `_limit` - Maximum number of entries to return (currently unused)
    ///
    /// # Returns
    ///
    /// A result containing the audit log entries
    pub fn get_audit_log(&self, _limit: usize) -> LearningResult<Vec<AuditLogEntry>> {
        self.audit_logger
            .get_all_audit_logs(None, None)
            .map_err(|e| LearningError::internal(e.to_string()))
    }

    /// Clear the pattern extraction cache
    pub async fn clear_cache(&self) {
        self.pattern_extraction_api.clear_cache().await;
    }

    /// Get cache statistics
    pub async fn get_cache_stats(&self) -> (usize, usize) {
        self.pattern_extraction_api.get_cache_stats().await
    }
}

/// Builder for LearningSystemAPI
pub struct LearningSystemAPIBuilder {
    config: LearningSystemConfig,
    pattern_extraction_api: Option<Arc<PatternExtractionAPI>>,
    pattern_analyzer: Option<Arc<dyn PatternAnalyzer>>,
    proposal_generator: Option<Arc<dyn ProposalGenerator>>,
    approval_workflow: Option<Arc<dyn ApprovalWorkflow>>,
    improvement_applicator: Option<Arc<dyn ImprovementApplicator>>,
    audit_logger: Option<Arc<dyn AuditLogger>>,
}

impl LearningSystemAPIBuilder {
    /// Create a new builder with default configuration
    pub fn new() -> Self {
        LearningSystemAPIBuilder {
            config: LearningSystemConfig::default(),
            pattern_extraction_api: None,
            pattern_analyzer: None,
            proposal_generator: None,
            approval_workflow: None,
            improvement_applicator: None,
            audit_logger: None,
        }
    }

    /// Set the configuration
    pub fn with_config(mut self, config: LearningSystemConfig) -> Self {
        self.config = config;
        self
    }

    /// Set the pattern extraction API
    pub fn with_pattern_extraction_api(mut self, api: Arc<PatternExtractionAPI>) -> Self {
        self.pattern_extraction_api = Some(api);
        self
    }

    /// Set the pattern analyzer
    pub fn with_pattern_analyzer(mut self, analyzer: Arc<dyn PatternAnalyzer>) -> Self {
        self.pattern_analyzer = Some(analyzer);
        self
    }

    /// Set the proposal generator
    pub fn with_proposal_generator(mut self, generator: Arc<dyn ProposalGenerator>) -> Self {
        self.proposal_generator = Some(generator);
        self
    }

    /// Set the approval workflow
    pub fn with_approval_workflow(mut self, workflow: Arc<dyn ApprovalWorkflow>) -> Self {
        self.approval_workflow = Some(workflow);
        self
    }

    /// Set the improvement applicator
    pub fn with_improvement_applicator(mut self, applicator: Arc<dyn ImprovementApplicator>) -> Self {
        self.improvement_applicator = Some(applicator);
        self
    }

    /// Set the audit logger
    pub fn with_audit_logger(mut self, logger: Arc<dyn AuditLogger>) -> Self {
        self.audit_logger = Some(logger);
        self
    }

    /// Build the LearningSystemAPI
    pub fn build(self) -> Result<LearningSystemAPI> {
        let pattern_extraction_api = self.pattern_extraction_api
            .ok_or_else(|| anyhow::anyhow!("Pattern extraction API is required"))?;
        let pattern_analyzer = self.pattern_analyzer
            .ok_or_else(|| anyhow::anyhow!("Pattern analyzer is required"))?;
        let proposal_generator = self.proposal_generator
            .ok_or_else(|| anyhow::anyhow!("Proposal generator is required"))?;
        let approval_workflow = self.approval_workflow
            .ok_or_else(|| anyhow::anyhow!("Approval workflow is required"))?;
        let improvement_applicator = self.improvement_applicator
            .ok_or_else(|| anyhow::anyhow!("Improvement applicator is required"))?;
        let audit_logger = self.audit_logger
            .ok_or_else(|| anyhow::anyhow!("Audit logger is required"))?;

        Ok(LearningSystemAPI::new(
            self.config,
            pattern_extraction_api,
            pattern_analyzer,
            proposal_generator,
            approval_workflow,
            improvement_applicator,
            audit_logger,
        ))
    }
}

impl Default for LearningSystemAPIBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = LearningSystemConfig::default();
        assert!(config.enable_extraction);
        assert!(config.enable_proposals);
        assert!(!config.enable_auto_apply);
        assert_eq!(config.min_confidence, 0.8);
        assert_eq!(config.min_frequency, 3);
    }

    #[test]
    fn test_operation_result_creation() {
        let result = LearningOperationResult {
            success: true,
            patterns_processed: 10,
            proposals_generated: 5,
            proposals_approved: 3,
            improvements_applied: 2,
            timestamp: Utc::now(),
            error: None,
        };

        assert!(result.success);
        assert_eq!(result.patterns_processed, 10);
        assert_eq!(result.proposals_generated, 5);
    }

    #[test]
    fn test_builder_default() {
        let builder = LearningSystemAPIBuilder::new();
        assert_eq!(builder.config.min_confidence, 0.8);
        assert_eq!(builder.config.min_frequency, 3);
    }

    #[test]
    fn test_builder_with_config() {
        let config = LearningSystemConfig {
            enable_extraction: false,
            enable_proposals: false,
            enable_auto_apply: true,
            min_confidence: 0.9,
            min_frequency: 5,
            max_proposals_per_cycle: 20,
            enable_audit_logging: false,
        };

        let builder = LearningSystemAPIBuilder::new().with_config(config.clone());
        assert!(!builder.config.enable_extraction);
        assert_eq!(builder.config.min_confidence, 0.9);
    }
}
