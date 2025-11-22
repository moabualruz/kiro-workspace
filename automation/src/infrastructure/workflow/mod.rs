//! Workflow Engine Module
//!
//! Implements the multi-stage development workflow orchestration system.
//! Manages the 7-phase workflow: Request → Analysis → Clarification → Refinement → Generation → Validation → Business Logic
//!
//! Implements Requirements:
//! - Requirement 3: Multi-Stage Development Workflow
//! - Requirement 20: Multi-Step AI-Automation Collaboration
//! - Requirement 56: Workflow Reproducibility and Consistency
//! - Requirement 70: Extensibility and Customization

pub mod alerting_system;
pub mod analysis_phase;
pub mod approval;
pub mod approval_expiration;
pub mod automatic_rollback;
pub mod clarification_phase;
pub mod collaboration;
pub mod conflict_detector;
pub mod conflict_resolver;
pub mod connectivity_monitor;
pub mod context;
pub mod context_applier;
pub mod context_loader;
pub mod context_validator;
pub mod correction_propagation;
pub mod disagreement_resolution;
pub mod domain_discovery;
pub mod domain_discovery_session;
pub mod engine;
pub mod entity_proposal_generator;
pub mod error;
pub mod event_proposal_generator;
pub mod fallback_manager;
pub mod glossary_extractor;
pub mod health_check;
pub mod health_dashboard;
pub mod hybrid_mode;
pub mod integrity;
pub mod issue_tracking;
pub mod manual_rollback;
pub mod message_protocol;
pub mod metadata_consistency_monitor;
pub mod migration_dashboard;
pub mod migration_orchestrator;
pub mod migration_rollback;
pub mod mode_indicator;
pub mod operation_queue;
pub mod persistence;
pub mod phase;
pub mod recovery;
pub mod refinement_phase;
pub mod regeneration;
pub mod rule_conflict_detector;
pub mod safe_regeneration;
pub mod snapshot_rollback;
pub mod snapshot_storage;
pub mod snapshot_validation;
pub mod source_identification;
pub mod state;
pub mod sync_engine;
pub mod template_integrity_monitor;
pub mod transaction_log;
pub mod validation;
pub mod validation_engine;
pub mod validation_phase;

pub use analysis_phase::{DomainEntity, DomainLogic, EntityAttribute, EntityRelationship};
pub use collaboration::{ApprovalGate, CollaborationMessage};
pub use disagreement_resolution::{
    Disagreement, DisagreementApprovalRequest, DisagreementDetector, DisagreementLogger,
    DisagreementResolver,
};
pub use error::{WorkflowError, WorkflowResult};
pub use message_protocol::{AIPayload, ProtocolMessage};
pub use persistence::{WorkflowPersistence, WorkflowSnapshot};
pub use phase::{PhaseContext, PhaseHandler, PhaseOutput, WorkflowPhase};
pub use state::{PhaseTransition, WorkflowState, WorkflowStatus};
pub use validation::{
    CorrectionSuggestion, Location, Severity, SuggestionCategory, ValidationCategory,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Unique identifier for a workflow instance
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkflowId(String);

impl WorkflowId {
    /// Create a new workflow ID
    pub fn new(id: String) -> Self {
        WorkflowId(id)
    }

    /// Generate a new unique workflow ID
    pub fn generate() -> Self {
        WorkflowId(uuid::Uuid::new_v4().to_string())
    }
}

impl std::fmt::Display for WorkflowId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Workflow context containing all information needed for workflow execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowContext {
    /// Unique workflow identifier
    pub workflow_id: WorkflowId,

    /// Project name
    pub project_name: String,

    /// Developer input or request
    pub developer_input: String,

    /// Business documents and context
    pub business_documents: HashMap<String, String>,

    /// Current workflow phase
    pub current_phase: WorkflowPhase,

    /// Phase history
    pub phase_history: Vec<PhaseTransition>,

    /// Workflow metadata
    pub metadata: HashMap<String, serde_json::Value>,

    /// Timestamp when workflow was created
    pub created_at: DateTime<Utc>,

    /// Timestamp when workflow was last updated
    pub updated_at: DateTime<Utc>,

    /// Developer who initiated the workflow
    pub initiated_by: String,
}

impl WorkflowContext {
    /// Create a new workflow context
    pub fn new(project_name: String, developer_input: String, initiated_by: String) -> Self {
        let now = Utc::now();
        WorkflowContext {
            workflow_id: WorkflowId::generate(),
            project_name,
            developer_input,
            business_documents: HashMap::new(),
            current_phase: WorkflowPhase::Request,
            phase_history: Vec::new(),
            metadata: HashMap::new(),
            created_at: now,
            updated_at: now,
            initiated_by,
        }
    }

    /// Add a business document to the context
    pub fn add_document(&mut self, name: String, content: String) {
        self.business_documents.insert(name, content);
    }

    /// Set metadata value
    pub fn set_metadata(&mut self, key: String, value: serde_json::Value) {
        self.metadata.insert(key, value);
    }

    /// Get metadata value
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }

    /// Update timestamp
    pub fn update_timestamp(&mut self) {
        self.updated_at = Utc::now();
    }
}
