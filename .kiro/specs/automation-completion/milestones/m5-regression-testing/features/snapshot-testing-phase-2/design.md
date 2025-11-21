# M5-1: Snapshot Testing Phase 2 — Design Document

## Overview

Snapshot Testing Phase 2 provides the core infrastructure for regression detection through automated snapshot creation, comparison, normalization, and approval workflows. This design enables developers to capture expected outputs and automatically detect when code changes produce unintended differences, reducing manual testing effort and catching regressions early.

The system is built on three core pillars:

1. **Snapshot Capture**: Automatically create and store baseline snapshots of generated outputs
2. **Intelligent Comparison**: Compare current outputs against stored snapshots with detailed difference reporting
3. **Smart Normalization**: Remove noise from differences to eliminate false positives while preserving audit trails

## Architecture

### System-Level Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    Code Generation                              │
└────────────────────┬────────────────────────────────────────────┘
                     │
        ┌────────────▼────────────┐
        │  Snapshot Manager       │
        │  (Orchestrator)         │
        └────────────┬────────────┘
                     │
        ┌────────────┼────────────┬──────────────────┐
        │            │            │                  │
        ▼            ▼            ▼                  ▼
   ┌─────────┐  ┌─────────┐  ┌──────────────┐  ┌──────────────┐
   │Snapshot │  │Snapshot │  │Normalization │  │Approval      │
   │Creator  │  │Comparator│  │Engine        │  │Workflow      │
   └────┬────┘  └────┬────┘  └──────┬───────┘  └──────┬───────┘
        │            │              │                  │
        └────────────┼──────────────┴──────────────────┘
                     │
        ┌────────────▼────────────┐
        │  Snapshot Store         │
        │  (File System)          │
        └─────────────────────────┘
```

### Component Interaction Flow

```
Generated Output
    │
    ├─→ [Snapshot Creator]
    │       │
    │       ├─→ Generate Metadata (timestamp, version, hash)
    │       ├─→ Serialize Output
    │       └─→ Store in Snapshot Store
    │
    ├─→ [Snapshot Comparator]
    │       │
    │       ├─→ Load Stored Snapshot
    │       ├─→ Compare Outputs
    │       └─→ Generate Difference Report
    │
    ├─→ [Normalization Engine]
    │       │
    │       ├─→ Apply Default Rules (timestamps, UUIDs, paths)
    │       ├─→ Apply Custom Rules
    │       └─→ Preserve Original for Audit
    │
    └─→ [Approval Workflow]
            │
            ├─→ Present Differences to Developer
            ├─→ Record Approval Decision
            └─→ Update Snapshot Store
```

## Components and Interfaces

### 1. Snapshot Creator

**Purpose**: Create and store baseline snapshots of generated outputs

**Key Responsibilities**:

- Serialize generated output to snapshot format
- Generate metadata (timestamp, generator version, content hash)
- Store snapshot in Snapshot Store with proper organization
- Handle first-time snapshot creation
- Preserve existing snapshots when re-running

**Interface**:

```rust
pub struct SnapshotCreator {
    store: Arc<SnapshotStore>,
}

pub struct SnapshotMetadata {
    pub timestamp: DateTime<Utc>,
    pub generator_version: String,
    pub content_hash: String,
    pub output_type: OutputType,
}

pub enum OutputType {
    Text,
    Json,
    Binary,
    Directory,
}

pub struct Snapshot {
    pub id: String,
    pub metadata: SnapshotMetadata,
    pub content: Vec<u8>,
}

impl SnapshotCreator {
    pub fn create(&self, output: &[u8], output_type: OutputType) -> Result<Snapshot>;
    pub fn store(&self, snapshot: &Snapshot, path: &Path) -> Result<()>;
    pub fn exists(&self, path: &Path) -> bool;
}
```

**Key Methods**:

- `create()`: Create a new snapshot with metadata
- `store()`: Persist snapshot to file system
- `exists()`: Check if snapshot already exists

### 2. Snapshot Comparator

**Purpose**: Compare current outputs against stored snapshots

**Key Responsibilities**:

- Load stored snapshot from Snapshot Store
- Compare current output with stored snapshot
- Generate detailed difference report
- Classify differences (added, removed, modified)
- Indicate severity (formatting vs. structural)

**Interface**:

```rust
pub struct SnapshotComparator {
    store: Arc<SnapshotStore>,
}

pub struct DifferenceReport {
    pub matches: bool,
    pub differences: Vec<Difference>,
    pub severity: DifferenceSeverity,
    pub summary: String,
}

pub struct Difference {
    pub kind: DifferenceKind,
    pub location: String,
    pub expected: String,
    pub actual: String,
}

pub enum DifferenceKind {
    Added,
    Removed,
    Modified,
}

pub enum DifferenceSeverity {
    Minor,      // Formatting, whitespace
    Moderate,   // Content changes
    Critical,   // Structural changes
}

impl SnapshotComparator {
    pub fn compare(&self, current: &[u8], snapshot_path: &Path) -> Result<DifferenceReport>;
    pub fn load_snapshot(&self, path: &Path) -> Result<Snapshot>;
}
```

**Key Methods**:

- `compare()`: Compare current output with stored snapshot
- `load_snapshot()`: Load snapshot from file system

### 3. Normalization Engine

**Purpose**: Remove noise from differences to eliminate false positives

**Key Responsibilities**:

- Apply default normalization rules (timestamps, UUIDs, paths, whitespace)
- Support custom normalization rules
- Preserve original differences for audit purposes
- Track which rules were applied
- Provide normalization statistics

**Interface**:

```rust
pub struct NormalizationEngine {
    rules: Vec<NormalizationRule>,
}

pub struct NormalizationRule {
    pub pattern: Regex,
    pub replacement: String,
    pub description: String,
    pub category: RuleCategory,
}

pub enum RuleCategory {
    Timestamp,
    Identifier,
    Path,
    Whitespace,
    Custom,
}

pub struct NormalizationResult {
    pub original: String,
    pub normalized: String,
    pub rules_applied: Vec<String>,
    pub changes_made: usize,
}

impl NormalizationEngine {
    pub fn new() -> Self;
    pub fn add_rule(&mut self, rule: NormalizationRule) -> Result<()>;
    pub fn normalize(&self, text: &str) -> NormalizationResult;
    pub fn get_default_rules() -> Vec<NormalizationRule>;
}
```

**Default Rules**:

- ISO 8601 timestamps → `[timestamp]`
- UUIDs (v4) → `[uuid]`
- Unix home paths → `[home]`
- Windows home paths → `[home]`
- Temp directories → `[temp]`
- Multiple whitespace → single space
- Trailing whitespace → removed

**Key Methods**:

- `add_rule()`: Add custom normalization rule
- `normalize()`: Apply all rules to text
- `get_default_rules()`: Get built-in rules

### 4. Approval Workflow

**Purpose**: Enable developers to review and approve snapshot differences

**Key Responsibilities**:

- Present differences to developer in readable format
- Record approval decision (approve, reject, skip)
- Update snapshot store on approval
- Maintain approval history
- Support batch operations

**Interface**:

```rust
pub struct ApprovalWorkflow {
    store: Arc<SnapshotStore>,
    history: Arc<ApprovalHistory>,
}

pub struct ApprovalRequest {
    pub snapshot_path: PathBuf,
    pub difference_report: DifferenceReport,
    pub normalized_report: DifferenceReport,
}

pub enum ApprovalDecision {
    Approve,
    Reject,
    Skip,
}

pub struct ApprovalRecord {
    pub snapshot_path: PathBuf,
    pub decision: ApprovalDecision,
    pub timestamp: DateTime<Utc>,
    pub approver: String,
    pub reason: Option<String>,
}

impl ApprovalWorkflow {
    pub fn present(&self, request: &ApprovalRequest) -> Result<ApprovalDecision>;
    pub fn approve(&self, request: &ApprovalRequest, new_snapshot: &Snapshot) -> Result<()>;
    pub fn reject(&self, request: &ApprovalRequest) -> Result<()>;
    pub fn get_history(&self, path: &Path) -> Result<Vec<ApprovalRecord>>;
}
```

**Key Methods**:

- `present()`: Show differences to developer
- `approve()`: Accept differences and update snapshot
- `reject()`: Reject differences and preserve original
- `get_history()`: Retrieve approval history

### 5. Snapshot Store

**Purpose**: Persistent storage for snapshots and metadata

**Key Responsibilities**:

- Organize snapshots by test/module
- Store snapshot files with proper naming
- Maintain metadata alongside snapshots
- Support snapshot versioning
- Provide efficient lookup and retrieval

**Interface**:

```rust
pub struct SnapshotStore {
    root_path: PathBuf,
}

pub struct SnapshotPath {
    pub module: String,
    pub test_name: String,
    pub snapshot_name: String,
}

impl SnapshotStore {
    pub fn new(root_path: PathBuf) -> Self;
    pub fn get_path(&self, snapshot_path: &SnapshotPath) -> PathBuf;
    pub fn save(&self, snapshot: &Snapshot, path: &SnapshotPath) -> Result<()>;
    pub fn load(&self, path: &SnapshotPath) -> Result<Snapshot>;
    pub fn exists(&self, path: &SnapshotPath) -> bool;
    pub fn list_all(&self) -> Result<Vec<SnapshotPath>>;
}
```

**Directory Structure**:

```
.snapshots/
├── module_name/
│   ├── test_name/
│   │   ├── snapshot_name.snap
│   │   ├── snapshot_name.meta
│   │   └── snapshot_name.history
│   └── ...
└── ...
```

**Key Methods**:

- `save()`: Store snapshot to file system
- `load()`: Retrieve snapshot from file system
- `exists()`: Check if snapshot exists
- `list_all()`: List all stored snapshots

## Data Models

### Snapshot Format

**File**: `.snapshots/module/test/snapshot.snap`

```yaml
---
metadata:
  timestamp: 2024-11-20T10:30:00Z
  generator_version: 1.0.0
  content_hash: abc123def456
  output_type: text
---
[snapshot content here]
```

### Metadata Format

**File**: `.snapshots/module/test/snapshot.meta`

```json
{
  "timestamp": "2024-11-20T10:30:00Z",
  "generator_version": "1.0.0",
  "content_hash": "abc123def456",
  "output_type": "text",
  "size_bytes": 1024,
  "line_count": 42
}
```

### Approval History Format

**File**: `.snapshots/module/test/snapshot.history`

```json
[
  {
    "timestamp": "2024-11-20T10:30:00Z",
    "decision": "approve",
    "approver": "developer@example.com",
    "reason": "Intentional formatting change"
  },
  {
    "timestamp": "2024-11-19T15:45:00Z",
    "decision": "reject",
    "approver": "developer@example.com",
    "reason": "Unexpected output change"
  }
]
```

## Error Handling

### Error Categories

**Snapshot Not Found**:

- Occurs when comparing against non-existent snapshot
- Action: Create new snapshot and request approval
- Message: "No snapshot found. Run with --approve to create."

**Snapshot Mismatch**:

- Occurs when current output differs from stored snapshot
- Action: Present differences and request approval
- Message: "Snapshot mismatch detected. Review differences and approve or reject."

**Invalid Snapshot Format**:

- Occurs when snapshot file is corrupted or malformed
- Action: Regenerate snapshot
- Message: "Snapshot file is corrupted. Regenerate with --force."

**Permission Denied**:

- Occurs when unable to write to snapshot store
- Action: Check file permissions
- Message: "Permission denied writing to snapshot store."

**Normalization Error**:

- Occurs when normalization rule regex is invalid
- Action: Fix normalization rule
- Message: "Invalid normalization rule: [pattern]"

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Snapshot Creation Idempotence

*For any* generated output, creating a snapshot twice should produce identical snapshots with the same metadata and content hash.

**Validates: Requirements F5-1-1.1, F5-1-1.3**

**Rationale**: Ensures that snapshot creation is deterministic and doesn't corrupt or modify snapshots on repeated invocations. This is critical for reliability in CI/CD environments where tests may be re-run.

### Property 2: Metadata Completeness

*For any* snapshot created, the snapshot SHALL contain all required metadata fields (timestamp, generator version, content hash) with non-empty values.

**Validates: Requirements F5-1-1.2**

**Rationale**: Ensures that every snapshot has complete metadata for audit trails, versioning, and integrity verification.

### Property 3: Snapshot Preservation

*For any* existing snapshot, attempting to create a new snapshot at the same path SHALL preserve the original snapshot unchanged.

**Validates: Requirements F5-1-1.3**

**Rationale**: Ensures that existing snapshots are never accidentally overwritten during comparison operations, maintaining data integrity.

### Property 4: Comparison Symmetry

*For any* two snapshots, if snapshot A matches snapshot B, then snapshot B matches snapshot A.

**Validates: Requirements F5-1-2.1, F5-1-2.2**

**Rationale**: Ensures that the comparison operation is symmetric and consistent, preventing false positives or negatives based on comparison order.

### Property 5: Difference Completeness

*For any* two different snapshots, the difference report SHALL include all three types of differences (added, removed, modified) where applicable.

**Validates: Requirements F5-1-2.3**

**Rationale**: Ensures that developers have complete visibility into all changes, not just a subset, enabling informed approval decisions.

### Property 6: Severity Classification Consistency

*For any* difference, the severity classification SHALL be consistent across multiple invocations with the same inputs.

**Validates: Requirements F5-1-2.4**

**Rationale**: Ensures that severity levels are deterministic and reliable for filtering and prioritization.

### Property 7: Normalization Idempotence

*For any* text, applying normalization rules twice SHALL produce the same result as applying them once.

**Validates: Requirements F5-1-3.1, F5-1-3.4**

**Rationale**: Ensures that normalization is stable and doesn't introduce cascading changes or infinite loops.

### Property 8: Audit Trail Preservation

*For any* normalized difference, the original difference SHALL be preserved in the audit trail and retrievable.

**Validates: Requirements F5-1-3.2**

**Rationale**: Ensures that normalization doesn't lose information, maintaining complete audit trails for compliance and debugging.

### Property 9: Custom Rule Application

*For any* custom normalization rule defined, the rule SHALL be applied in addition to default rules during normalization.

**Validates: Requirements F5-1-3.3**

**Rationale**: Ensures that custom rules extend rather than replace default rules, providing flexibility without losing baseline functionality.

### Property 10: Approval Atomicity

*For any* snapshot approval, either the snapshot is fully updated with new content and approval record is created, or neither change occurs.

**Validates: Requirements F5-1-4.2, F5-1-4.3**

**Rationale**: Ensures that approvals are atomic operations, preventing partial updates that could leave the system in an inconsistent state.

### Property 11: Approval History Completeness

*For any* approved snapshot, the approval history SHALL contain timestamp and approver information for every approval action.

**Validates: Requirements F5-1-4.3**

**Rationale**: Ensures that approval records are complete for accountability and audit purposes.

### Property 12: Rejection Preservation

*For any* rejected snapshot update, the original snapshot content SHALL remain unchanged after rejection.

**Validates: Requirements F5-1-4.4**

**Rationale**: Ensures that rejections don't accidentally modify snapshots, maintaining data integrity.

## Testing Strategy

### Unit Testing

**Snapshot Creator Tests**:

- Create snapshot with metadata
- Store snapshot to file system
- Verify snapshot file format
- Handle existing snapshots

**Snapshot Comparator Tests**:

- Compare identical outputs (should match)
- Compare different outputs (should report differences)
- Classify differences correctly
- Determine severity levels

**Normalization Engine Tests**:

- Apply default rules correctly
- Apply custom rules correctly
- Preserve original for audit
- Handle edge cases (empty strings, special characters)

**Approval Workflow Tests**:

- Record approval decisions
- Update snapshots on approval
- Maintain approval history
- Handle batch operations

### Property-Based Testing

**Property 1: Snapshot Creation Idempotence**

- *For any* output, creating a snapshot twice should produce identical snapshots
- **Validates: Requirements F5-1-1.1, F5-1-1.2**

**Property 2: Comparison Symmetry**

- *For any* two snapshots, if A matches B, then B matches A
- **Validates: Requirements F5-1-2.1, F5-1-2.2**

**Property 3: Normalization Consistency**

- *For any* text, normalizing it twice should produce the same result
- **Validates: Requirements F5-1-3.1, F5-1-3.4**

**Property 4: Approval Atomicity**

- *For any* approval decision, either the snapshot is fully updated or not at all
- **Validates: Requirements F5-1-4.1, F5-1-4.2**

**Property 5: Difference Preservation**

- *For any* normalized difference, the original difference is preserved in audit trail
- **Validates: Requirements F5-1-3.2**

### Integration Testing

- End-to-end snapshot creation and comparison workflow
- Approval workflow with multiple snapshots
- Normalization with mixed rules
- Snapshot store operations (save, load, list)
- Error handling and recovery

## Competitive Differentiation

### Our Advantages

1. **Intelligent Normalization**: Automatically removes noise while preserving audit trails
2. **Flexible Approval Workflow**: Supports individual and batch approvals with history tracking
3. **Severity Classification**: Distinguishes between formatting and structural changes
4. **Audit Trail**: Complete history of all approvals and changes
5. **Custom Rules**: Extensible normalization for domain-specific needs

### Addressing Competitor Gaps

- **Better Signal-to-Noise**: Normalization reduces false positives
- **Transparency**: Audit trail shows what changed and why
- **Flexibility**: Custom rules support various output formats
- **Developer Experience**: Clear difference reporting and approval workflow

## Security Considerations

### Data Protection

- Snapshots stored in version control (no sensitive data)
- Approval history includes approver information for accountability
- No credentials or secrets in snapshot content
- Normalization rules can redact sensitive patterns

### Access Control

- Snapshot store permissions inherited from file system
- Approval history immutable (append-only)
- Audit trail tracks all modifications

## Performance Considerations

### Optimization Strategies

- **Lazy Loading**: Load snapshots only when needed
- **Caching**: Cache frequently accessed snapshots
- **Incremental Comparison**: Only compare changed sections
- **Batch Operations**: Support batch approval for efficiency

### Scalability

- Snapshot store organized by module for efficient lookup
- Metadata indexed for quick retrieval
- History pruning for old approval records
- Compression for large snapshots

## Future Enhancements

### Phase 3 Features

- Snapshot versioning and history
- CI/CD pipeline integration
- Advanced filtering and search
- Snapshot diffing visualization
- Performance metrics and reporting

### Beyond Phase 3

- Machine learning for anomaly detection
- Automated approval for safe changes
- Cross-project snapshot sharing
- Snapshot compression and deduplication

---

**Last Updated**: November 20, 2025
