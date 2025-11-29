# M3-2: Improvement Proposals — Design Document

## Overview

This design document outlines the technical architecture for the Improvement Proposals feature, which enables workspace administrators to review, approve, and apply improvements to boilerplates, templates, and standards based on extracted patterns. The feature implements a human-in-the-loop workflow with complete audit trails and validation to ensure workspace standards continuously improve without degradation.

**Traceability**: Implements REQ-M3-2 (Improvement Proposals) from milestone-level requirements

**Parent Design**: See `../../design.md` for overall Learning System architecture

## Architecture

### Improvement Proposals Component Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                  Improvement Proposals System                    │
├─────────────────────────────────────────────────────────────────┤
│                                                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Pattern Analysis Engine                                  │   │
│  │ (Input: Extracted Patterns from M3-1)                   │   │
│  └────────────────────┬─────────────────────────────────────┘   │
│                       │                                           │
│                       ▼                                           │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Proposal Generation                                      │   │
│  │ ├─ Analyze pattern confidence & frequency               │   │
│  │ ├─ Identify affected boilerplate/template/standard      │   │
│  │ ├─ Generate rationale and expected impact               │   │
│  │ └─ Create proposal record                               │   │
│  └────────────────────┬─────────────────────────────────────┘   │
│                       │                                           │
│                       ▼                                           │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Proposal Presentation                                   │   │
│  │ ├─ Display to administrator                             │   │
│  │ ├─ Show description, rationale, impact                  │   │
│  │ └─ Provide approve/reject interface                     │   │
│  └────────────────────┬─────────────────────────────────────┘   │
│                       │                                           │
│        ┌──────────────┴──────────────┐                           │
│        │                             │                           │
│        ▼                             ▼                           │
│  ┌──────────────┐            ┌──────────────┐                   │
│  │ Approved     │            │ Rejected     │                   │
│  │ Proposal     │            │ Proposal     │                   │
│  └──────┬───────┘            └──────┬───────┘                   │
│         │                           │                           │
│         ▼                           ▼                           │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Audit Logging                                            │   │
│  │ ├─ Record decision (approve/reject)                      │   │
│  │ ├─ Timestamp and approver identity                       │   │
│  │ ├─ Rejection reason (if applicable)                      │   │
│  │ └─ Immutable audit trail                                 │   │
│  └────────────────────┬─────────────────────────────────────┘   │
│                       │                                           │
│                       ▼                                           │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Improvement Application (Approved Only)                  │   │
│  │ ├─ Load target boilerplate/template/standard            │   │
│  │ ├─ Apply proposed changes                                │   │
│  │ ├─ Validate syntax and schema                            │   │
│  │ ├─ Persist changes                                       │   │
│  │ └─ Record application in audit trail                     │   │
│  └────────────────────┬─────────────────────────────────────┘   │
│                       │                                           │
│                       ▼                                           │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ Future Code Generation                                   │   │
│  │ (Benefits from applied improvements)                     │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                   │
└─────────────────────────────────────────────────────────────────┘
```

### Execution Flow

```
1. Pattern Analysis Phase
   ├─ Receive extracted patterns from Pattern Extraction (M3-1)
   ├─ Filter patterns by confidence (≥ 0.8) and frequency (≥ 3)
   └─ Identify improvement opportunities

2. Proposal Generation Phase
   ├─ For each high-confidence pattern:
   │  ├─ Determine affected boilerplate/template/standard
   │  ├─ Generate description of proposed change
   │  ├─ Create rationale based on pattern analysis
   │  ├─ Estimate expected impact on future generations
   │  └─ Create proposal record with metadata
   └─ Store proposals in pending state

3. Administrator Review Phase
   ├─ Present proposals to workspace administrator
   ├─ Display all proposal details (description, rationale, impact)
   ├─ Provide approve/reject interface
   └─ Wait for administrator decision

4. Decision Recording Phase
   ├─ Record administrator decision (approve/reject)
   ├─ Capture timestamp and approver identity
   ├─ If rejected: capture rejection reason
   └─ Create immutable audit log entry

5. Improvement Application Phase (Approved Only)
   ├─ Load target boilerplate/template/standard
   ├─ Apply proposed changes
   ├─ Validate syntax (language-specific)
   ├─ Validate schema (if applicable)
   ├─ If validation fails: log error and skip
   ├─ If validation succeeds: persist changes
   └─ Record application in audit trail

6. Future Generation Phase
   └─ All future code generations use updated boilerplates/templates/standards
```

## Components and Interfaces

### 1. Pattern Analysis Component

**Responsibility**: Analyze extracted patterns and identify improvement opportunities

**Interface**:

```rust
pub trait PatternAnalyzer {
    /// Analyze patterns and generate improvement proposals
    fn analyze_patterns(
        &self,
        patterns: Vec<ExtractedPattern>,
    ) -> Result<Vec<ImprovementProposal>, AnalysisError>;
    
    /// Filter patterns by confidence and frequency thresholds
    fn filter_high_confidence_patterns(
        &self,
        patterns: Vec<ExtractedPattern>,
        min_confidence: f64,
        min_frequency: usize,
    ) -> Vec<ExtractedPattern>;
}
```

**Key Methods**:

- `analyze_patterns()`: Main analysis entry point
- `filter_high_confidence_patterns()`: Filter patterns by thresholds
- `identify_affected_resources()`: Determine which boilerplate/template/standard is affected
- `generate_rationale()`: Create human-readable rationale
- `estimate_impact()`: Estimate expected impact on future generations

### 2. Proposal Generation Component

**Responsibility**: Create improvement proposals with complete metadata

**Interface**:

```rust
pub trait ProposalGenerator {
    /// Generate improvement proposal from pattern analysis
    fn generate_proposal(
        &self,
        pattern: &ExtractedPattern,
        affected_resource: &str,
        rationale: &str,
        impact: &str,
    ) -> Result<ImprovementProposal, GenerationError>;
    
    /// Store proposal in pending state
    fn store_proposal(
        &self,
        proposal: ImprovementProposal,
    ) -> Result<String, StorageError>;
}
```

**Key Methods**:

- `generate_proposal()`: Create proposal from pattern
- `store_proposal()`: Persist proposal to storage
- `list_pending_proposals()`: Retrieve proposals awaiting approval
- `get_proposal_details()`: Retrieve full proposal information

### 3. Approval Workflow Component

**Responsibility**: Manage administrator review and approval decisions

**Interface**:

```rust
pub trait ApprovalWorkflow {
    /// Present proposal to administrator for review
    fn present_for_approval(
        &self,
        proposal_id: &str,
    ) -> Result<ProposalPresentation, WorkflowError>;
    
    /// Record administrator approval decision
    fn approve_proposal(
        &self,
        proposal_id: &str,
        approver_id: &str,
    ) -> Result<ApprovalRecord, WorkflowError>;
    
    /// Record administrator rejection decision
    fn reject_proposal(
        &self,
        proposal_id: &str,
        approver_id: &str,
        reason: &str,
    ) -> Result<RejectionRecord, WorkflowError>;
}
```

**Key Methods**:

- `present_for_approval()`: Display proposal to administrator
- `approve_proposal()`: Record approval with timestamp and approver
- `reject_proposal()`: Record rejection with reason
- `get_approval_status()`: Check current approval status

### 4. Improvement Application Component

**Responsibility**: Apply approved improvements to boilerplates, templates, and standards

**Interface**:

```rust
pub trait ImprovementApplicator {
    /// Apply approved improvement to target resource
    fn apply_improvement(
        &self,
        proposal_id: &str,
        target_resource: &str,
        changes: &str,
    ) -> Result<ApplicationResult, ApplicationError>;
    
    /// Validate changes before application
    fn validate_changes(
        &self,
        resource_type: &str,
        changes: &str,
    ) -> Result<ValidationResult, ValidationError>;
}
```

**Key Methods**:

- `apply_improvement()`: Apply changes to target resource
- `validate_changes()`: Syntax and schema validation
- `rollback_improvement()`: Revert applied improvement if needed
- `verify_application()`: Confirm improvement was applied correctly

### 5. Audit Logging Component

**Responsibility**: Maintain immutable audit trail of all decisions and applications

**Interface**:

```rust
pub trait AuditLogger {
    /// Log proposal approval decision
    fn log_approval(
        &self,
        proposal_id: &str,
        approver_id: &str,
        timestamp: DateTime<Utc>,
    ) -> Result<(), LoggingError>;
    
    /// Log proposal rejection decision
    fn log_rejection(
        &self,
        proposal_id: &str,
        approver_id: &str,
        reason: &str,
        timestamp: DateTime<Utc>,
    ) -> Result<(), LoggingError>;
    
    /// Log improvement application
    fn log_application(
        &self,
        proposal_id: &str,
        target_resource: &str,
        timestamp: DateTime<Utc>,
    ) -> Result<(), LoggingError>;
}
```

**Key Methods**:

- `log_approval()`: Record approval decision
- `log_rejection()`: Record rejection decision
- `log_application()`: Record improvement application
- `get_audit_trail()`: Retrieve complete audit history
- `verify_immutability()`: Ensure logs cannot be modified

## Data Models

### ImprovementProposal

```rust
pub struct ImprovementProposal {
    pub id: String,                          // Unique proposal ID
    pub pattern_id: String,                  // Reference to extracted pattern
    pub description: String,                 // Human-readable description
    pub rationale: String,                   // Reasoning and evidence
    pub affected_resource: String,           // Boilerplate/template/standard path
    pub resource_type: ResourceType,         // Type: Boilerplate, Template, Standard
    pub proposed_changes: String,            // The actual changes to apply
    pub expected_impact: String,             // Expected effect on future generations
    pub pattern_confidence: f64,              // Confidence score (0-1)
    pub pattern_frequency: usize,            // Number of occurrences
    pub status: ProposalStatus,              // Pending, Approved, Rejected, Applied
    pub created_at: DateTime<Utc>,
    pub created_by: String,                  // System or user ID
}

pub enum ProposalStatus {
    Pending,                                 // Awaiting administrator review
    Approved,                                // Administrator approved
    Rejected,                                // Administrator rejected
    Applied,                                 // Improvement applied to resource
    Failed,                                  // Application failed
}

pub enum ResourceType {
    Boilerplate,
    Template,
    Standard,
}
```

### ApprovalRecord

```rust
pub struct ApprovalRecord {
    pub proposal_id: String,
    pub approver_id: String,
    pub decision: ApprovalDecision,
    pub timestamp: DateTime<Utc>,
    pub rejection_reason: Option<String>,   // Only if rejected
}

pub enum ApprovalDecision {
    Approved,
    Rejected,
}
```

### AuditLogEntry

```rust
pub struct AuditLogEntry {
    pub id: String,
    pub proposal_id: String,
    pub event_type: AuditEventType,
    pub actor_id: String,
    pub timestamp: DateTime<Utc>,
    pub details: serde_json::Value,         // Event-specific details
    pub immutable: bool,                    // Always true after creation
}

pub enum AuditEventType {
    ProposalCreated,
    ProposalApproved,
    ProposalRejected,
    ImprovementApplied,
    ValidationFailed,
}
```

## Error Handling

### Error Categories

1. **Analysis Errors**
   - Invalid pattern data
   - Insufficient pattern data for analysis
   - Pattern confidence below threshold

2. **Generation Errors**
   - Failed to generate proposal
   - Invalid affected resource
   - Storage failure

3. **Workflow Errors**
   - Proposal not found
   - Invalid state transition
   - Unauthorized approver

4. **Application Errors**
   - Target resource not found
   - Syntax validation failure
   - Schema validation failure
   - File write failure

5. **Audit Errors**
   - Logging failure
   - Immutability violation attempt

### Error Recovery

- **Validation Failures**: Log error, skip improvement, continue with next proposal
- **Application Failures**: Rollback changes, log error, mark proposal as failed
- **Logging Failures**: Alert administrator, prevent proposal approval until logging succeeds
- **Storage Failures**: Retry with exponential backoff, alert on persistent failure

## Testing Strategy

### Unit Testing

**Pattern Analysis Tests**:

- Test pattern filtering by confidence and frequency
- Test affected resource identification
- Test rationale generation
- Test impact estimation

**Proposal Generation Tests**:

- Test proposal creation with valid data
- Test proposal storage and retrieval
- Test proposal status transitions
- Test proposal metadata completeness

**Approval Workflow Tests**:

- Test approval decision recording
- Test rejection decision recording with reason
- Test timestamp and approver capture
- Test state transitions

**Improvement Application Tests**:

- Test syntax validation for different resource types
- Test schema validation
- Test successful application
- Test rollback on failure

**Audit Logging Tests**:

- Test immutability of audit logs
- Test complete audit trail recording
- Test audit log retrieval
- Test audit log integrity

### Property-Based Testing

**Property 1: Proposal Completeness**

- *For any* extracted pattern with sufficient confidence, the generated proposal SHALL include all required components (description, rationale, affected resource, impact)
- **Validates: Requirements F3-2-2.1**

**Property 2: Approval Decision Recording**

- *For any* administrator approval or rejection, the system SHALL record the decision with timestamp and approver identity
- **Validates: Requirements F3-2-3.2**

**Property 3: Improvement Application Validation**

- *For any* approved proposal, the system SHALL validate changes before application and prevent application if validation fails
- **Validates: Requirements F3-2-4.2**

**Property 4: Audit Trail Immutability**

- *For any* audit log entry, the entry SHALL be immutable after creation and cannot be modified or deleted
- **Validates: Requirements F3-2-5.3**

**Property 5: Proposal Status Consistency**

- *For any* proposal, the status SHALL transition only through valid state paths (Pending → Approved/Rejected, Approved → Applied/Failed)
- **Validates: Requirements F3-2-3.1, F3-2-4.1**

### Integration Testing

- Test end-to-end workflow from pattern analysis to improvement application
- Test interaction with Pattern Extraction component (M3-1)
- Test interaction with boilerplate/template/standard storage
- Test concurrent proposal approvals
- Test audit trail consistency across all operations

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Proposal Completeness

*For any* extracted pattern with confidence ≥ 0.8 and frequency ≥ 3, the generated improvement proposal SHALL include all four required components: description, rationale, affected resource, and expected impact.

**Validates: Requirements F3-2-2.1**

**Rationale**: This ensures administrators have complete information to make informed decisions about improvements.

### Property 2: Approval Decision Recording

*For any* administrator decision (approval or rejection), the system SHALL record the decision with timestamp, approver identity, and (if rejected) rejection reason.

**Validates: Requirements F3-2-3.2, F3-2-5.2**

**Rationale**: This creates an immutable audit trail for governance and accountability.

### Property 3: Improvement Application Validation

*For any* approved proposal, the system SHALL validate the proposed changes against syntax and schema rules before application. If validation fails, the improvement SHALL NOT be applied.

**Validates: Requirements F3-2-4.2**

**Rationale**: This prevents degradation of workspace standards through invalid changes.

### Property 4: Audit Trail Immutability

*For any* audit log entry created, the entry SHALL be immutable after creation. No modification or deletion of historical records SHALL be permitted.

**Validates: Requirements F3-2-5.3**

**Rationale**: This ensures compliance and enables rollback capability.

### Property 5: Proposal Status Consistency

*For any* proposal, the status SHALL transition only through valid state paths:

- Pending → Approved (via approval)
- Pending → Rejected (via rejection)
- Approved → Applied (via successful application)
- Approved → Failed (via failed application)

**Validates: Requirements F3-2-3.1, F3-2-4.1**

**Rationale**: This ensures proposals follow the correct workflow and prevents invalid state transitions.

### Property 6: Proposal Generation Threshold

*For any* extracted pattern, the system SHALL only generate improvement proposals for patterns with confidence ≥ 0.8 AND frequency ≥ 3.

**Validates: Requirements F3-2-1.1**

**Rationale**: This ensures proposals are based on reliable patterns, not anomalies.

## Security Considerations

### Access Control

- Only workspace administrators can approve/reject proposals
- Only system can generate proposals (no user-initiated proposals)
- Audit logs are read-only for all users

### Data Integrity

- Audit logs are immutable after creation
- Approved changes are validated before application
- All changes are tracked with approver identity

### Compliance

- Complete audit trail for all decisions
- Immutable records for compliance requirements
- Rejection reasons captured for governance

## Performance Considerations

### Proposal Generation

- Batch process patterns to reduce overhead
- Cache pattern analysis results
- Asynchronous proposal generation

### Approval Workflow

- Immediate decision recording (< 100ms)
- Asynchronous audit logging
- Concurrent proposal approvals supported

### Improvement Application

- Validate changes before application (< 500ms)
- Atomic application (all-or-nothing)
- Rollback capability for failed applications

## Deployment Considerations

### Backward Compatibility

- Proposals are additive (no breaking changes to existing resources)
- Rejected proposals don't affect existing resources
- Rollback capability for failed applications

### Monitoring

- Track proposal generation rate
- Monitor approval/rejection ratio
- Alert on validation failures
- Track improvement application success rate

---

**Last Updated**: November 19, 2025
**Status**: Design Document Complete
