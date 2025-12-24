# M5-2: Snapshot Testing Phase 3 — Design Document

## Overview

Snapshot Testing Phase 3 extends the Phase 2 regression detection system with advanced snapshot management capabilities. This design adds snapshot versioning for historical tracking, custom comparison rules for flexible matching, comprehensive audit logging for compliance, and CI/CD pipeline integration for automated testing workflows.

The system builds on three Phase 2 pillars with three new capabilities:

1. **Snapshot Versioning**: Track and manage snapshot history across time
2. **Custom Comparison Rules**: Define flexible matching logic for domain-specific comparisons
3. **Audit Logging**: Record all snapshot modifications with full accountability
4. **CI/CD Integration**: Automate snapshot testing in build pipelines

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
        ┌────────────┼────────────┬──────────────────┬──────────────┐
        │            │            │                  │              │
        ▼            ▼            ▼                  ▼              ▼
   ┌─────────┐  ┌─────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐
   │Snapshot │  │Snapshot │  │Normalization │  │Approval      │  │Version       │
   │Creator  │  │Comparator│  │Engine        │  │Workflow      │  │Manager       │
   └────┬────┘  └────┬────┘  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘
        │            │              │                  │                  │
        └────────────┼──────────────┴──────────────────┴──────────────────┘
                     │
        ┌────────────┼────────────┬──────────────────┬──────────────┐
        │            │            │                  │              │
        ▼            ▼            ▼                  ▼              ▼
   ┌─────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐
   │Snapshot     │  │Comparison    │  │Audit Logger  │  │CI/CD         │
   │Store        │  │Rule Engine   │  │              │  │Integrator    │
   └─────────────┘  └──────────────┘  └──────────────┘  └──────────────┘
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
    ├─→ [Version Manager]
    │       │
    │       ├─→ Create Version Entry
    │       ├─→ Link to Previous Version
    │       └─→ Store Version Metadata
    │
    ├─→ [Snapshot Comparator]
    │       │
    │       ├─→ Load Stored Snapshot
    │       ├─→ Apply Comparison Rules
    │       ├─→ Compare Outputs
    │       └─→ Generate Difference Report
    │
    ├─→ [Normalization Engine]
    │       │
    │       ├─→ Apply Default Rules
    │       ├─→ Apply Custom Rules
    │       └─→ Preserve Original for Audit
    │
    ├─→ [Approval Workflow]
    │       │
    │       ├─→ Present Differences
    │       ├─→ Record Approval Decision
    │       └─→ Update Snapshot Store
    │
    ├─→ [Audit Logger]
    │       │
    │       ├─→ Record Modification Event
    │       ├─→ Store Approver Information
    │       ├─→ Capture Change Reason
    │       └─→ Maintain Immutable Log
    │
    └─→ [CI/CD Integrator]
            │
            ├─→ Report Test Results
            ├─→ Block on Failures
            ├─→ Provide Approval Links
            └─→ Generate Build Artifacts
```

## Components and Interfaces

### 1. Version Manager

**Purpose**: Track and manage snapshot history across time

**Key Responsibilities**:

- Create version entries for each snapshot modification
- Link versions to form a complete history chain
- Store version metadata (timestamp, creator, reason)
- Support version comparison and rollback
- Provide version statistics and analytics

**Interface**:

```rust
pub struct VersionManager {
    store: Arc<SnapshotStore>,
}

pub struct SnapshotVersion {
    pub version_id: String,
    pub snapshot_path: PathBuf,
    pub timestamp: DateTime<Utc>,
    pub creator: String,
    pub content_hash: String,
    pub parent_version: Option<String>,
    pub metadata: VersionMetadata,
}

pub struct VersionMetadata {
    pub reason: Option<String>,
    pub change_type: ChangeType,
    pub size_bytes: u64,
    pub line_count: usize,
}

pub enum ChangeType {
    Created,
    Updated,
    Reverted,
    Merged,
}

pub struct VersionHistory {
    pub snapshot_path: PathBuf,
    pub versions: Vec<SnapshotVersion>,
    pub total_versions: usize,
}

impl VersionManager {
    pub fn create_version(&self, snapshot: &Snapshot, reason: Option<String>) -> Result<SnapshotVersion>;
    pub fn get_version(&self, version_id: &str) -> Result<SnapshotVersion>;
    pub fn get_history(&self, snapshot_path: &Path) -> Result<VersionHistory>;
    pub fn compare_versions(&self, v1: &str, v2: &str) -> Result<DifferenceReport>;
    pub fn rollback(&self, snapshot_path: &Path, version_id: &str) -> Result<()>;
    pub fn list_versions(&self, snapshot_path: &Path) -> Result<Vec<SnapshotVersion>>;
}
```

**Key Methods**:

- `create_version()`: Create new version entry
- `get_version()`: Retrieve specific version
- `get_history()`: Get complete version history
- `compare_versions()`: Compare two versions
- `rollback()`: Restore previous version
- `list_versions()`: List all versions for a snapshot

### 2. Comparison Rule Engine

**Purpose**: Define and apply custom comparison logic

**Key Responsibilities**:

- Store and manage comparison rules
- Apply rules during snapshot comparison
- Support rule composition and inheritance
- Validate rule syntax and semantics
- Provide rule statistics and debugging

**Interface**:

```rust
pub struct ComparisonRuleEngine {
    rules: HashMap<String, ComparisonRule>,
}

pub struct ComparisonRule {
    pub rule_id: String,
    pub name: String,
    pub description: String,
    pub pattern: String,
    pub matcher: RuleMatcher,
    pub scope: RuleScope,
    pub priority: u32,
}

pub enum RuleMatcher {
    Exact,
    Regex(Regex),
    Fuzzy { threshold: f32 },
    Custom(Box<dyn Fn(&str, &str) -> bool>),
}

pub enum RuleScope {
    Global,
    PerSnapshot(PathBuf),
    PerModule(String),
}

pub struct ComparisonResult {
    pub matches: bool,
    pub rules_applied: Vec<String>,
    pub confidence: f32,
    pub details: String,
}

impl ComparisonRuleEngine {
    pub fn new() -> Self;
    pub fn add_rule(&mut self, rule: ComparisonRule) -> Result<()>;
    pub fn remove_rule(&mut self, rule_id: &str) -> Result<()>;
    pub fn apply_rules(&self, expected: &str, actual: &str, scope: &RuleScope) -> Result<ComparisonResult>;
    pub fn get_rules(&self, scope: &RuleScope) -> Vec<&ComparisonRule>;
    pub fn validate_rule(&self, rule: &ComparisonRule) -> Result<()>;
}
```

**Key Methods**:

- `add_rule()`: Register new comparison rule
- `remove_rule()`: Unregister comparison rule
- `apply_rules()`: Apply rules to comparison
- `get_rules()`: Retrieve rules for scope
- `validate_rule()`: Validate rule syntax

### 3. Audit Logger

**Purpose**: Record all snapshot modifications with full accountability

**Key Responsibilities**:

- Log all snapshot modifications (create, update, approve, reject)
- Record approver identity and timestamp
- Capture change reason and context
- Maintain immutable audit trail
- Support audit log queries and exports

**Interface**:

```rust
pub struct AuditLogger {
    log_path: PathBuf,
}

pub struct AuditLogEntry {
    pub entry_id: String,
    pub timestamp: DateTime<Utc>,
    pub event_type: AuditEventType,
    pub snapshot_path: PathBuf,
    pub actor: String,
    pub action: String,
    pub reason: Option<String>,
    pub metadata: AuditMetadata,
}

pub enum AuditEventType {
    SnapshotCreated,
    SnapshotUpdated,
    SnapshotApproved,
    SnapshotRejected,
    SnapshotRolledBack,
    RuleAdded,
    RuleModified,
    RuleRemoved,
}

pub struct AuditMetadata {
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub session_id: Option<String>,
    pub additional_context: HashMap<String, String>,
}

pub struct AuditQuery {
    pub snapshot_path: Option<PathBuf>,
    pub actor: Option<String>,
    pub event_type: Option<AuditEventType>,
    pub date_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
}

impl AuditLogger {
    pub fn log_event(&self, entry: &AuditLogEntry) -> Result<()>;
    pub fn query(&self, query: &AuditQuery) -> Result<Vec<AuditLogEntry>>;
    pub fn export(&self, format: ExportFormat, query: &AuditQuery) -> Result<Vec<u8>>;
    pub fn get_history(&self, snapshot_path: &Path) -> Result<Vec<AuditLogEntry>>;
    pub fn verify_integrity(&self) -> Result<bool>;
}

pub enum ExportFormat {
    Json,
    Csv,
    Xml,
}
```

**Key Methods**:

- `log_event()`: Record audit event
- `query()`: Search audit logs
- `export()`: Export logs in various formats
- `get_history()`: Get history for specific snapshot
- `verify_integrity()`: Verify audit trail integrity

### 4. CI/CD Integrator

**Purpose**: Integrate snapshot testing into CI/CD pipelines

**Key Responsibilities**:

- Detect CI/CD environment and configuration
- Run snapshot tests in pipeline context
- Report results to CI/CD system
- Block pipeline on failures
- Provide approval workflow links
- Generate build artifacts

**Interface**:

```rust
pub struct CICDIntegrator {
    config: CICDConfig,
}

pub struct CICDConfig {
    pub enabled: bool,
    pub provider: CICDProvider,
    pub fail_on_mismatch: bool,
    pub require_approval: bool,
    pub approval_timeout: Duration,
    pub report_format: ReportFormat,
}

pub enum CICDProvider {
    GitHub,
    GitLab,
    Jenkins,
    CircleCI,
    Generic,
}

pub enum ReportFormat {
    JUnit,
    TAP,
    JSON,
    Markdown,
}

pub struct PipelineTestResult {
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub total: usize,
    pub duration: Duration,
    pub report: String,
}

pub struct ApprovalLink {
    pub url: String,
    pub expires_at: DateTime<Utc>,
    pub approval_token: String,
}

impl CICDIntegrator {
    pub fn detect_environment() -> Result<CICDConfig>;
    pub fn run_tests(&self, snapshots: &[SnapshotPath]) -> Result<PipelineTestResult>;
    pub fn report_results(&self, result: &PipelineTestResult) -> Result<()>;
    pub fn generate_approval_link(&self, snapshot_path: &Path) -> Result<ApprovalLink>;
    pub fn block_on_failure(&self, result: &PipelineTestResult) -> Result<()>;
    pub fn generate_artifacts(&self, result: &PipelineTestResult) -> Result<Vec<PathBuf>>;
}
```

**Key Methods**:

- `detect_environment()`: Auto-detect CI/CD provider
- `run_tests()`: Execute snapshot tests
- `report_results()`: Report to CI/CD system
- `generate_approval_link()`: Create approval workflow link
- `block_on_failure()`: Fail pipeline if needed
- `generate_artifacts()`: Create build artifacts

### 5. Enhanced Snapshot Store

**Purpose**: Extended storage with versioning and rule support

**Key Responsibilities**:

- Store snapshots with version history
- Maintain comparison rules per snapshot
- Support efficient version queries
- Organize by version and timestamp
- Provide version statistics

**Interface**:

```rust
pub struct EnhancedSnapshotStore {
    root_path: PathBuf,
    version_manager: Arc<VersionManager>,
    rule_engine: Arc<ComparisonRuleEngine>,
}

pub struct SnapshotWithVersions {
    pub current: Snapshot,
    pub versions: Vec<SnapshotVersion>,
    pub rules: Vec<ComparisonRule>,
}

impl EnhancedSnapshotStore {
    pub fn save_with_version(&self, snapshot: &Snapshot, reason: Option<String>) -> Result<SnapshotVersion>;
    pub fn load_with_history(&self, path: &SnapshotPath) -> Result<SnapshotWithVersions>;
    pub fn get_version(&self, version_id: &str) -> Result<Snapshot>;
    pub fn list_versions(&self, path: &SnapshotPath) -> Result<Vec<SnapshotVersion>>;
    pub fn add_rule(&self, path: &SnapshotPath, rule: &ComparisonRule) -> Result<()>;
    pub fn get_rules(&self, path: &SnapshotPath) -> Result<Vec<ComparisonRule>>;
}
```

**Directory Structure**:

```
.snapshots/
├── module_name/
│   ├── test_name/
│   │   ├── current/
│   │   │   ├── snapshot.snap
│   │   │   └── snapshot.meta
│   │   ├── versions/
│   │   │   ├── v1_2024-11-20T10:30:00Z/
│   │   │   │   ├── snapshot.snap
│   │   │   │   └── snapshot.meta
│   │   │   └── v2_2024-11-21T14:15:00Z/
│   │   │       ├── snapshot.snap
│   │   │       └── snapshot.meta
│   │   ├── rules/
│   │   │   ├── rule_1.json
│   │   │   └── rule_2.json
│   │   └── audit.log
│   └── ...
└── ...
```

## Data Models

### Version Entry Format

**File**: `.snapshots/module/test/versions/v1_timestamp/version.json`

```json
{
  "version_id": "v1_2024-11-20T10:30:00Z",
  "snapshot_path": "module/test/snapshot",
  "timestamp": "2024-11-20T10:30:00Z",
  "creator": "developer@example.com",
  "content_hash": "abc123def456",
  "parent_version": null,
  "change_type": "created",
  "reason": "Initial snapshot",
  "size_bytes": 1024,
  "line_count": 42
}
```

### Comparison Rule Format

**File**: `.snapshots/module/test/rules/rule_1.json`

```json
{
  "rule_id": "rule_1",
  "name": "Ignore Timestamps",
  "description": "Ignore ISO 8601 timestamps in output",
  "pattern": "\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z",
  "matcher": "regex",
  "scope": "per_snapshot",
  "priority": 10
}
```

### Audit Log Format

**File**: `.snapshots/module/test/audit.log`

```json
[
  {
    "entry_id": "audit_001",
    "timestamp": "2024-11-20T10:30:00Z",
    "event_type": "snapshot_created",
    "snapshot_path": "module/test/snapshot",
    "actor": "developer@example.com",
    "action": "create",
    "reason": "Initial snapshot",
    "metadata": {
      "ip_address": "192.168.1.1",
      "session_id": "sess_123"
    }
  },
  {
    "entry_id": "audit_002",
    "timestamp": "2024-11-21T14:15:00Z",
    "event_type": "snapshot_approved",
    "snapshot_path": "module/test/snapshot",
    "actor": "reviewer@example.com",
    "action": "approve",
    "reason": "Intentional formatting change",
    "metadata": {
      "ip_address": "192.168.1.2",
      "session_id": "sess_456"
    }
  }
]
```

## Error Handling

### Error Categories

**Version Not Found**:

- Occurs when requesting non-existent version
- Action: List available versions
- Message: "Version not found. Available versions: [list]"

**Invalid Comparison Rule**:

- Occurs when rule syntax is invalid
- Action: Validate and fix rule
- Message: "Invalid comparison rule: [error details]"

**Audit Log Integrity Violation**:

- Occurs when audit log is tampered with
- Action: Alert security team
- Message: "Audit log integrity violation detected"

**CI/CD Integration Failed**:

- Occurs when unable to report to CI/CD system
- Action: Retry or manual intervention
- Message: "Failed to report to CI/CD: [error]"

**Approval Timeout**:

- Occurs when approval not received within timeout
- Action: Fail pipeline or extend timeout
- Message: "Approval timeout exceeded"

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Version History Completeness

*For any* sequence of snapshot modifications, the version history SHALL contain an entry for each modification with timestamp and metadata.

**Validates: Requirements F5-2-1.1, F5-2-1.2**

**Rationale**: Every snapshot change must be tracked with complete metadata to enable history viewing and version comparison.

### Property 2: Version Chain Integrity

*For any* version in the history, the parent-child relationships SHALL form an unbroken chain traceable to the initial version.

**Validates: Requirements F5-2-1.2, F5-2-1.3**

**Rationale**: Version history must be logically consistent to support reliable version comparison and rollback operations.

### Property 3: Comparison Rule Consistency

*For any* comparison rule applied to a snapshot comparison, applying the rule twice SHALL produce identical results.

**Validates: Requirements F5-2-2.1, F5-2-2.2**

**Rationale**: Comparison rules must be deterministic to ensure reliable and reproducible snapshot comparisons.

### Property 4: Rule Validation Correctness

*For any* comparison rule, invalid rules SHALL be rejected with clear error messages, and valid rules SHALL be accepted.

**Validates: Requirements F5-2-2.3**

**Rationale**: Rule validation must distinguish between valid and invalid rules to prevent runtime failures during comparison.

### Property 5: Audit Log Immutability

*For any* audit log entry, once written, it SHALL NOT be modified or deleted, and SHALL remain accessible for querying.

**Validates: Requirements F5-2-3.1, F5-2-3.2**

**Rationale**: Audit logs must be immutable to maintain compliance and accountability for all snapshot modifications.

### Property 6: Audit Log Completeness

*For any* snapshot modification operation, an audit log entry SHALL be created with timestamp, actor, action, and reason.

**Validates: Requirements F5-2-3.1**

**Rationale**: Complete audit logging is essential for compliance and traceability of all snapshot changes.

### Property 7: Audit Export Correctness

*For any* audit log export in JSON or CSV format, the exported data SHALL be valid and contain all audit entries without loss.

**Validates: Requirements F5-2-3.3**

**Rationale**: Audit log exports must preserve all data in valid formats for compliance reporting and analysis.

### Property 8: CI/CD Pipeline Integration

*For any* CI/CD pipeline run with snapshot testing enabled, snapshot comparisons SHALL execute automatically and report results.

**Validates: Requirements F5-2-4.1**

**Rationale**: Snapshot testing must integrate seamlessly into CI/CD pipelines to enable automated regression detection.

### Property 9: CI/CD Failure Reporting

*For any* failing snapshot test in CI/CD, the failure report SHALL include difference information and approval workflow links.

**Validates: Requirements F5-2-4.2**

**Rationale**: Clear failure reports with actionable links enable developers to quickly review and approve snapshot changes.

### Property 10: CI/CD Pipeline Blocking

*For any* pipeline run with unapproved snapshot changes and approval required, the pipeline SHALL be blocked until explicit approval.

**Validates: Requirements F5-2-4.3**

**Rationale**: Pipeline blocking ensures that snapshot changes are intentional and approved before deployment.

## Testing Strategy

### Unit Testing

**Version Manager Tests**:

- Create version entries
- Link versions in chain
- Compare versions
- Rollback to previous version
- List version history

**Comparison Rule Engine Tests**:

- Add and remove rules
- Apply rules to comparisons
- Validate rule syntax
- Handle rule conflicts
- Support rule inheritance

**Audit Logger Tests**:

- Log events with metadata
- Query audit logs
- Export in various formats
- Verify audit trail integrity
- Handle concurrent logging

**CI/CD Integrator Tests**:

- Detect CI/CD environment
- Run tests in pipeline
- Report results
- Generate approval links
- Block on failures

### Property-Based Testing

**Property 1: Version Chain Integrity**

- *For any* sequence of snapshot modifications, the version chain should be unbroken and traceable
- **Validates: Requirements F5-2-1.1, F5-2-1.2**

**Property 2: Comparison Rule Consistency**

- *For any* comparison rule, applying it twice should produce the same result
- **Validates: Requirements F5-2-2.1, F5-2-2.2**

**Property 3: Audit Log Immutability**

- *For any* audit log entry, once written, it cannot be modified or deleted
- **Validates: Requirements F5-2-3.1, F5-2-3.2**

**Property 4: CI/CD Pipeline Atomicity**

- *For any* pipeline run, either all snapshots are tested or none are
- **Validates: Requirements F5-2-4.1, F5-2-4.2**

**Property 5: Version Rollback Correctness**

- *For any* version, rolling back and then forward should restore original state
- **Validates: Requirements F5-2-1.3**

### Integration Testing

- End-to-end version creation and comparison
- Comparison rules applied during pipeline runs
- Audit logging across all operations
- CI/CD pipeline integration with approval workflow
- Version history with multiple snapshots
- Rollback and recovery scenarios

## Competitive Differentiation

### Our Advantages

1. **Complete Version History**: Track all snapshot changes over time
2. **Flexible Comparison Rules**: Domain-specific matching logic
3. **Comprehensive Audit Trail**: Full accountability and compliance
4. **Seamless CI/CD Integration**: Automated testing in pipelines
5. **Approval Workflow Integration**: Approval links in CI/CD reports

### Addressing Competitor Gaps

- **Better Traceability**: Version history shows evolution
- **Compliance Ready**: Audit logs for regulatory requirements
- **Flexible Matching**: Custom rules reduce false positives
- **Pipeline Native**: First-class CI/CD support
- **Developer Experience**: Approval links in build reports

## Security Considerations

### Data Protection

- Version history stored in version control
- Audit logs immutable and tamper-evident
- Comparison rules validated before execution
- CI/CD tokens and credentials not logged
- Sensitive data redaction in audit logs

### Access Control

- Version history inherits snapshot permissions
- Audit log read-only for compliance
- Rule management restricted to authorized users
- CI/CD integration uses service accounts
- Approval workflow tracks all actors

### Compliance

- Audit logs support regulatory requirements (HIPAA, SOC2)
- Version history enables change tracking
- Immutable audit trail prevents tampering
- Export formats support compliance reporting
- Retention policies configurable

## Performance Considerations

### Optimization Strategies

- **Lazy Version Loading**: Load versions on demand
- **Version Compression**: Compress old versions
- **Rule Caching**: Cache compiled rules
- **Audit Log Rotation**: Archive old logs
- **Batch Operations**: Support batch version queries

### Scalability

- Version history organized by snapshot
- Audit logs indexed by timestamp and actor
- Comparison rules compiled and cached
- CI/CD integration asynchronous
- Version pruning for old entries

## Future Enhancements

### Beyond Phase 3

- Machine learning for rule suggestions
- Automated version cleanup policies
- Cross-project version sharing
- Advanced audit log analytics
- Real-time compliance monitoring
- Version diff visualization
- Snapshot compression and deduplication

---

**Last Updated**: November 20, 2025
