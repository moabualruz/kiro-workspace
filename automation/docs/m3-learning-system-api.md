# M3: Learning System — API Documentation

## Overview

The M3 Learning System provides a comprehensive API for pattern extraction, improvement proposal generation, and approval workflow management. This document describes all public interfaces and their usage.

## Table of Contents

1. [Core Interfaces](#core-interfaces)
2. [Pattern Extraction API](#pattern-extraction-api)
3. [Proposal Generation API](#proposal-generation-api)
4. [Approval Workflow API](#approval-workflow-api)
5. [Improvement Application API](#improvement-application-api)
6. [Audit Logging API](#audit-logging-api)
7. [Configuration](#configuration)
8. [Error Handling](#error-handling)

---

## Core Interfaces

### LearningSystemAPI

The main entry point for all learning system operations.

```rust
pub struct LearningSystemAPI {
    config: LearningSystemConfig,
    pattern_extraction_api: Arc<PatternExtractionAPI>,
    pattern_analyzer: Arc<dyn PatternAnalyzer>,
    proposal_generator: Arc<dyn ProposalGenerator>,
    approval_workflow: Arc<dyn ApprovalWorkflow>,
    improvement_applicator: Arc<dyn ImprovementApplicator>,
    audit_logger: Arc<dyn AuditLogger>,
}
```

**Responsibility**: Orchestrates pattern extraction, proposal generation, and improvement application.

**Key Methods**:

- `extract_patterns()` - Extract patterns from a single file
- `extract_patterns_batch()` - Extract patterns from multiple files
- `generate_proposals()` - Generate improvement proposals from patterns
- `approve_proposal()` - Approve a proposal for application
- `reject_proposal()` - Reject a proposal with reason
- `apply_improvement()` - Apply an approved improvement
- `get_audit_trail()` - Retrieve audit log entries

---

## Pattern Extraction API

### PatternExtractor Trait

Defines the interface for extracting patterns from code.

```rust
pub trait PatternExtractor {
    /// Extract patterns from source code
    async fn extract(&self, code: &str, language: &str, source_file: &str) 
        -> Result<Vec<ExtractedPattern>>;
    
    /// Extract patterns from multiple files
    async fn extract_batch(&self, files: Vec<(String, String, String)>) 
        -> Result<Vec<ExtractedPattern>>;
}
```

**Responsibility**: Analyzes code and identifies patterns.

**Pattern Types**:

1. **Naming Patterns** - Variable, function, class naming conventions
2. **Architectural Patterns** - Code organization, module structure, layer organization
3. **Domain Patterns** - Domain concepts, entity relationships, domain logic
4. **Code Style Patterns** - Formatting conventions, indentation, comment style

### ExtractedPattern Data Model

```rust
pub struct ExtractedPattern {
    pub id: String,                          // Unique identifier
    pub pattern_type: PatternType,           // Type of pattern
    pub description: String,                 // Human-readable description
    pub source_file: String,                 // File where pattern was found
    pub source_location: CodeLocation,       // Line/column information
    pub frequency: usize,                    // Number of occurrences
    pub confidence: f64,                     // Confidence score (0-1)
    pub metadata: serde_json::Value,         // Additional metadata
    pub extracted_at: DateTime<Utc>,         // Extraction timestamp
}

pub enum PatternType {
    Naming,                                  // Naming conventions
    Architectural,                           // Code organization
    Domain,                                  // Domain concepts
    CodeStyle,                               // Formatting and style
}
```

### Usage Example: Basic Pattern Extraction

```rust
use automation::learning::prelude::*;

// Create learning system
let config = LearningSystemConfig::default();
let api = LearningSystemAPI::new(config, ...);

// Extract patterns from a single file
let patterns_count = api.extract_patterns(
    r#"
    pub struct UserEntity {
        pub user_id: String,
        pub user_name: String,
    }
    "#,
    "rust",
    "src/entities/user.rs"
).await?;

println!("Extracted {} patterns", patterns_count);
```

### Usage Example: Batch Pattern Extraction

```rust
// Extract patterns from multiple files
let files = vec![
    (code1.to_string(), "rust".to_string(), "src/entities/user.rs".to_string()),
    (code2.to_string(), "rust".to_string(), "src/services/user.rs".to_string()),
    (code3.to_string(), "rust".to_string(), "src/repositories/user.rs".to_string()),
];

let total_patterns = api.extract_patterns_batch(files).await?;
println!("Extracted {} patterns from {} files", total_patterns, 3);
```

---

## Proposal Generation API

### ProposalGenerator Trait

Defines the interface for generating improvement proposals.

```rust
pub trait ProposalGenerator {
    /// Generate proposals from extracted patterns
    async fn generate(&self, patterns: Vec<ExtractedPattern>) 
        -> Result<Vec<ImprovementProposal>>;
    
    /// Generate proposals with filtering
    async fn generate_filtered(
        &self,
        patterns: Vec<ExtractedPattern>,
        min_confidence: f64,
        min_frequency: usize,
    ) -> Result<Vec<ImprovementProposal>>;
}
```

**Responsibility**: Analyzes patterns and creates improvement proposals.

### ImprovementProposal Data Model

```rust
pub struct ImprovementProposal {
    pub id: String,                          // Unique identifier
    pub pattern_id: String,                  // Source pattern ID
    pub description: String,                 // What is being proposed
    pub rationale: String,                   // Why this improvement matters
    pub affected_resource: String,           // Boilerplate/template/standard name
    pub resource_type: ResourceType,         // Type of resource
    pub proposed_changes: String,            // Detailed changes
    pub expected_impact: String,             // Expected benefits
    pub status: ProposalStatus,              // Current status
    pub created_at: DateTime<Utc>,           // Creation timestamp
}

pub enum ResourceType {
    Boilerplate,                             // Project template
    Template,                                // Code template
    Standard,                                // Workspace standard
}

pub enum ProposalStatus {
    Pending,                                 // Awaiting approval
    Approved,                                // Approved by admin
    Rejected,                                // Rejected by admin
    Applied,                                 // Successfully applied
    Failed,                                  // Application failed
}
```

### Usage Example: Proposal Generation

```rust
// Generate proposals from extracted patterns
let proposals = api.generate_proposals(
    patterns,
    0.8,  // min_confidence
    3,    // min_frequency
).await?;

for proposal in proposals {
    println!("Proposal: {}", proposal.description);
    println!("Rationale: {}", proposal.rationale);
    println!("Affected: {} ({})", proposal.affected_resource, proposal.resource_type);
    println!("Expected Impact: {}", proposal.expected_impact);
}
```

---

## Approval Workflow API

### ApprovalWorkflow Trait

Defines the interface for managing proposal approvals.

```rust
pub trait ApprovalWorkflow {
    /// Present proposal for approval
    async fn present_for_approval(&self, proposal: &ImprovementProposal) 
        -> Result<()>;
    
    /// Record approval decision
    async fn record_decision(
        &self,
        proposal_id: &str,
        decision: ApprovalDecision,
        approver_id: &str,
    ) -> Result<ApprovalRecord>;
    
    /// Get approval status
    async fn get_status(&self, proposal_id: &str) 
        -> Result<ProposalStatus>;
}

pub enum ApprovalDecision {
    Approved,                                // Approve the proposal
    Rejected { reason: String },             // Reject with reason
}

pub struct ApprovalRecord {
    pub proposal_id: String,
    pub decision: ApprovalDecision,
    pub approver_id: String,
    pub timestamp: DateTime<Utc>,
    pub notes: Option<String>,
}
```

**Responsibility**: Manages the approval process with human oversight.

### Usage Example: Approval Workflow

```rust
// Approve a proposal
let approval_record = api.approve_proposal(
    "proposal-123",
    "admin-user-1"
).await?;

println!("Proposal approved at: {}", approval_record.timestamp);

// Reject a proposal
let rejection_record = api.reject_proposal(
    "proposal-456",
    "admin-user-2",
    "Pattern confidence too low"
).await?;

println!("Proposal rejected: {}", rejection_record.reason);
```

---

## Improvement Application API

### ImprovementApplicator Trait

Defines the interface for applying approved improvements.

```rust
pub trait ImprovementApplicator {
    /// Validate proposed changes
    async fn validate(&self, proposal: &ImprovementProposal) 
        -> Result<ValidationResult>;
    
    /// Apply improvement to resource
    async fn apply(&self, proposal: &ImprovementProposal) 
        -> Result<ApplicationResult>;
    
    /// Rollback applied improvement
    async fn rollback(&self, proposal_id: &str) 
        -> Result<()>;
}

pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub struct ApplicationResult {
    pub success: bool,
    pub resource_path: String,
    pub changes_applied: usize,
    pub timestamp: DateTime<Utc>,
}
```

**Responsibility**: Validates and applies approved improvements to resources.

### Usage Example: Improvement Application

```rust
// Validate improvement before application
let validation = api.validate_improvement("proposal-123").await?;

if validation.valid {
    // Apply the improvement
    let result = api.apply_improvement("proposal-123").await?;
    println!("Applied {} changes to {}", result.changes_applied, result.resource_path);
} else {
    println!("Validation failed:");
    for error in validation.errors {
        println!("  - {}", error);
    }
}
```

---

## Audit Logging API

### AuditLogger Trait

Defines the interface for maintaining audit trails.

```rust
pub trait AuditLogger {
    /// Log an audit event
    async fn log(&self, entry: AuditLogEntry) 
        -> Result<()>;
    
    /// Retrieve audit entries
    async fn get_entries(&self, proposal_id: &str) 
        -> Result<Vec<AuditLogEntry>>;
    
    /// Verify audit trail integrity
    async fn verify_integrity(&self, proposal_id: &str) 
        -> Result<bool>;
}

pub struct AuditLogEntry {
    pub id: String,
    pub proposal_id: String,
    pub event_type: AuditEventType,
    pub actor_id: String,
    pub timestamp: DateTime<Utc>,
    pub details: serde_json::Value,
    pub immutable: bool,
}

pub enum AuditEventType {
    ProposalCreated,
    ProposalApproved,
    ProposalRejected,
    ImprovementApplied,
    ValidationFailed,
}
```

**Responsibility**: Maintains immutable audit trail of all decisions and actions.

### Usage Example: Audit Trail Review

```rust
// Retrieve audit trail for a proposal
let entries = api.get_audit_trail("proposal-123").await?;

for entry in entries {
    println!("{} - {}: {}", 
        entry.timestamp, 
        entry.event_type, 
        entry.actor_id
    );
    println!("  Details: {}", entry.details);
}

// Verify audit trail integrity
let is_valid = api.verify_audit_trail("proposal-123").await?;
println!("Audit trail integrity: {}", if is_valid { "Valid" } else { "Invalid" });
```

---

## Configuration

### LearningSystemConfig

Configuration options for the learning system.

```rust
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
```

### Configuration Example

```rust
let config = LearningSystemConfig {
    enable_extraction: true,
    enable_proposals: true,
    enable_auto_apply: false,  // Require manual approval
    min_confidence: 0.8,       // 80% confidence threshold
    min_frequency: 3,          // At least 3 occurrences
    max_proposals_per_cycle: 10,
    enable_audit_logging: true,
};

let api = LearningSystemAPI::new(config, ...);
```

### Configuration from Environment

```rust
use automation::learning::LearningSystemConfigLoader;

// Load from environment variables
let config = LearningSystemConfigLoader::from_env()?;
let api = LearningSystemAPI::new(config, ...);
```

### Configuration from File

```rust
use automation::learning::LearningSystemConfigLoader;

// Load from YAML/JSON file
let config = LearningSystemConfigLoader::from_file("learning-config.yaml")?;
let api = LearningSystemAPI::new(config, ...);
```

---

## Error Handling

### LearningError

All learning system operations return `LearningResult<T>` which is `Result<T, LearningError>`.

```rust
pub enum LearningError {
    PatternExtractionFailed(String),
    ProposalGenerationFailed(String),
    ApprovalWorkflowError(String),
    ImprovementApplicationFailed(String),
    AuditLoggingFailed(String),
    ValidationFailed(String),
    ResourceNotFound(String),
    UnauthorizedAccess(String),
    ConfigurationError(String),
}
```

### Error Handling Example

```rust
match api.extract_patterns(code, "rust", "src/main.rs").await {
    Ok(count) => println!("Extracted {} patterns", count),
    Err(LearningError::PatternExtractionFailed(msg)) => {
        eprintln!("Extraction failed: {}", msg);
    }
    Err(e) => {
        eprintln!("Unexpected error: {:?}", e);
    }
}
```

### Error Recovery

The learning system implements automatic error recovery:

1. **Extraction Errors**: Logged and skipped, processing continues
2. **Proposal Errors**: Logged, proposal not created
3. **Approval Errors**: Logged, decision not recorded
4. **Application Errors**: Logged, improvement not applied, rollback attempted
5. **Audit Errors**: Logged, prevents approval until resolved

---

## Summary

The M3 Learning System API provides:

- **Pattern Extraction**: Automatic identification of patterns in generated code
- **Proposal Generation**: Intelligent recommendations for improvements
- **Approval Workflow**: Human-in-the-loop decision making
- **Improvement Application**: Safe application of approved changes
- **Audit Logging**: Complete immutable audit trail

All operations are async, error-aware, and designed for production use.

