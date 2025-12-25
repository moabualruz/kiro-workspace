# Ricecoder Team Collaboration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 3)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder/wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder/wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Team Collaboration module provides team-level standards, shared configurations, and collaborative workflows for development teams. It enables teams to share code review rules, templates, steering documents, and compliance requirements across organization, team, and project levels with inheritance and override capabilities. The module integrates with ricecoder-storage for configuration management, ricecoder-learning for rule promotion and analytics, and ricecoder-permissions for access control and audit logging.

**Key Capabilities**:
- Store and distribute team standards (code review rules, templates, steering docs, compliance requirements)
- Hierarchical standards inheritance (Organization → Team → Project) with project-level overrides
- Rule promotion workflow with validation and approval
- Hot-reload support for configuration changes without restart
- Role-based access control (Admin, Member, Viewer)
- Comprehensive audit logging for all permission changes
- Rule adoption and effectiveness metrics tracking
- Team member management with role assignment

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                      Team Manager                                 │
│  (Central coordinator for team operations)                        │
├──────────────────────────────────────────────────────────────────┤
│                                                                    │
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐│
│  │  Team Config     │  │  Shared Rules    │  │  Standards       ││
│  │  Manager         │  │  Manager         │  │  Enforcer        ││
│  │                  │  │                  │  │                  ││
│  │ • Create teams   │  │ • Promote rules  │  │ • Validate rules ││
│  │ • Store config   │  │ • Track metrics  │  │ • Apply standards││
│  │ • Manage members │  │ • Version rules  │  │ • Enforce policy ││
│  └──────────────────┘  └──────────────────┘  └──────────────────┘│
│                                                                    │
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐│
│  │  Sync Service    │  │  Access Control  │  │  Analytics       ││
│  │                  │  │  Manager         │  │  Dashboard       ││
│  │ • Hot-reload     │  │                  │  │                  ││
│  │ • Sync configs   │  │ • Role-based     │  │ • Track adoption ││
│  │ • Notify members │  │   access         │  │ • Measure impact ││
│  │                  │  │ • Audit logging  │  │ • Report metrics ││
│  └──────────────────┘  └──────────────────┘  └──────────────────┘│
│                                                                    │
├──────────────────────────────────────────────────────────────────┤
│                    Storage Layer                                   │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  ricecoder-storage: Configuration management                 ││
│  │  • PathResolver for path resolution                          ││
│  │  • ConfigLoader for YAML/JSON loading                        ││
│  │  • ConfigMerger for hierarchy (Org → Team → Project)         ││
│  │  • Hot-reload support                                        ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                    │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  ricecoder-learning: Rule management                         ││
│  │  • RulePromoter for rule promotion                           ││
│  │  • RuleValidator for validation                              ││
│  │  • AnalyticsEngine for metrics                               ││
│  │  • PromotionHistoryEntry for versioning                      ││
│  └──────────────────────────────────────────────────────────────┘│
│                                                                    │
│  ┌──────────────────────────────────────────────────────────────┐│
│  │  ricecoder-permissions: Access control                       ││
│  │  • PermissionManager for role-based access                   ││
│  │  • AuditLogger for audit trails                              ││
│  │  • PermissionPrompt for approval workflows                   ││
│  └──────────────────────────────────────────────────────────────┘│
└──────────────────────────────────────────────────────────────────┘
```

## Configuration Storage and Standards Distribution

Team standards are stored using ricecoder-storage configuration system in YAML format with the following hierarchy:

```
Organization Level: org-standards.yaml
├── Code review rules
├── Templates and boilerplates
├── Steering documents
└── Compliance requirements

Team Level: team-standards.yaml
├── Code review rules (inherits from org)
├── Templates (inherits from org)
├── Steering documents (inherits from org)
└── Compliance requirements (inherits from org)

Project Level: project-standards.yaml
├── Code review rules (inherits from team, can override)
├── Templates (inherits from team, can override)
├── Steering documents (inherits from team, can override)
└── Compliance requirements (inherits from team, can override)
```

**Standards Distribution**:
- All standards are accessible to team members through ricecoder-storage PathResolver
- Configuration files are loaded and merged using ricecoder-storage ConfigMerger
- Standards changes are tracked with timestamps and version identifiers
- Hot-reload support enables configuration changes without application restart
- All team members are notified of standards changes through notification system

## Components and Interfaces

### TeamManager

Central coordinator for all team operations. Orchestrates interactions between other components.

```rust
pub struct TeamManager {
    config_manager: Arc<TeamConfigManager>,
    rules_manager: Arc<SharedRulesManager>,
    access_control: Arc<AccessControlManager>,
    sync_service: Arc<SyncService>,
    analytics: Arc<AnalyticsDashboard>,
}

impl TeamManager {
    pub async fn create_team(&self, name: &str, members: Vec<TeamMember>) -> Result<Team>;
    pub async fn add_member(&self, team_id: &str, member: TeamMember) -> Result<()>;
    pub async fn remove_member(&self, team_id: &str, member_id: &str) -> Result<()>;
    pub async fn get_team(&self, team_id: &str) -> Result<Team>;
}
```

### TeamConfigManager

Manages team-level configuration storage and inheritance.

```rust
pub struct TeamConfigManager {
    storage: Arc<StorageManager>,
    config_loader: Arc<ConfigLoader>,
    config_merger: Arc<ConfigMerger>,
}

impl TeamConfigManager {
    pub async fn store_standards(&self, team_id: &str, standards: TeamStandards) -> Result<()>;
    pub async fn get_standards(&self, team_id: &str) -> Result<TeamStandards>;
    pub async fn apply_hierarchy(&self, org_id: &str, team_id: &str, project_id: &str) -> Result<MergedStandards>;
    pub async fn override_standards(&self, project_id: &str, overrides: StandardsOverride) -> Result<()>;
}
```

### SharedRulesManager

Manages rule promotion, validation, versioning, and approval workflows. Supports promotion from Project → Team → Organization with validation and approval requirements.

**Rule Promotion Workflow**:
1. Rule is identified as valuable at project level
2. Promotion request is submitted with rule details
3. Rule is validated using ricecoder-learning RuleValidator
4. Approval is required from authorized team leads using ricecoder-permissions access control
5. Upon approval, rule is promoted to team/organization level
6. All team members are notified of the promotion
7. Adoption and effectiveness metrics are tracked using ricecoder-learning AnalyticsEngine
8. Complete version history is maintained with timestamps and promotion metadata
9. Rollback to previous versions is supported if issues arise

```rust
pub struct SharedRulesManager {
    rule_promoter: Arc<RulePromoter>,
    rule_validator: Arc<RuleValidator>,
    analytics_engine: Arc<AnalyticsEngine>,
}

impl SharedRulesManager {
    pub async fn promote_rule(&self, rule: Rule, from_scope: RuleScope, to_scope: RuleScope) -> Result<()>;
    pub async fn validate_rule(&self, rule: &Rule) -> Result<ValidationReport>;
    pub async fn get_rule_history(&self, rule_id: &str) -> Result<Vec<PromotionHistoryEntry>>;
    pub async fn rollback_rule(&self, rule_id: &str, version: u32) -> Result<()>;
    pub async fn track_adoption(&self, rule_id: &str) -> Result<AdoptionMetrics>;
    pub async fn track_effectiveness(&self, rule_id: &str) -> Result<EffectivenessMetrics>;
}
```

### AccessControlManager

Manages team member roles and permissions using ricecoder-permissions PermissionManager. Enforces role-based access control and maintains comprehensive audit logs.

**Role-Based Permissions**:
- **Admin**: Create, modify, and delete team standards; manage team members; approve rule promotions
- **Member**: View and apply team standards; propose rule promotions
- **Viewer**: Read-only access to view team standards

**Access Control Enforcement**:
- All actions on team resources are checked against member's role
- Unauthorized actions are denied and logged
- Permission checks use ricecoder-permissions PermissionManager
- All permission changes are audited with timestamps and user identifiers

```rust
pub struct AccessControlManager {
    permission_manager: Arc<PermissionManager>,
    audit_logger: Arc<AuditLogger>,
}

impl AccessControlManager {
    pub async fn assign_role(&self, team_id: &str, member_id: &str, role: TeamRole) -> Result<()>;
    pub async fn check_permission(&self, member_id: &str, action: &str, resource: &str) -> Result<bool>;
    pub async fn revoke_access(&self, team_id: &str, member_id: &str) -> Result<()>;
    pub async fn get_audit_log(&self, team_id: &str) -> Result<Vec<AuditLogEntry>>;
}
```

### SyncService

Synchronizes team standards and supports hot-reload without requiring application restart. Monitors configuration changes and notifies team members.

**Hot-Reload Behavior**:
- Monitors team standards storage for configuration changes
- Detects changes within 5 seconds
- Automatically reloads configuration without restart
- Notifies all team members of changes
- Maintains consistency across all team members

```rust
pub struct SyncService {
    storage: Arc<StorageManager>,
    notification_service: Arc<NotificationService>,
}

impl SyncService {
    pub async fn sync_standards(&self, team_id: &str) -> Result<()>;
    pub async fn watch_for_changes(&self, team_id: &str) -> Result<()>;
    pub async fn notify_members(&self, team_id: &str, message: &str) -> Result<()>;
}
```

### AnalyticsDashboard

Tracks rule adoption and effectiveness metrics.

```rust
pub struct AnalyticsDashboard {
    analytics_engine: Arc<AnalyticsEngine>,
}

impl AnalyticsDashboard {
    pub async fn get_adoption_metrics(&self, rule_id: &str) -> Result<AdoptionMetrics>;
    pub async fn get_effectiveness_metrics(&self, rule_id: &str) -> Result<EffectivenessMetrics>;
    pub async fn generate_report(&self, team_id: &str) -> Result<TeamAnalyticsReport>;
}
```

## Data Models

```rust
pub struct Team {
    pub id: String,
    pub name: String,
    pub organization_id: Option<String>,
    pub members: Vec<TeamMember>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct TeamMember {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: TeamRole,
    pub joined_at: DateTime<Utc>,
}

pub enum TeamRole {
    Admin,
    Member,
    Viewer,
}

pub struct TeamStandards {
    pub id: String,
    pub team_id: String,
    pub code_review_rules: Vec<CodeReviewRule>,
    pub templates: Vec<Template>,
    pub steering_docs: Vec<SteeringDoc>,
    pub compliance_requirements: Vec<ComplianceRequirement>,
    pub version: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct SharedRule {
    pub id: String,
    pub rule: Rule,
    pub scope: RuleScope,
    pub enforced: bool,
    pub promoted_by: String,
    pub promoted_at: DateTime<Utc>,
    pub version: u32,
}

pub enum RuleScope {
    Project,
    Team,
    Organization,
}

pub struct AdoptionMetrics {
    pub rule_id: String,
    pub total_members: u32,
    pub adopting_members: u32,
    pub adoption_percentage: f64,
    pub adoption_trend: Vec<(DateTime<Utc>, f64)>,
}

pub struct EffectivenessMetrics {
    pub rule_id: String,
    pub positive_outcomes: u32,
    pub negative_outcomes: u32,
    pub effectiveness_score: f64,
    pub impact_trend: Vec<(DateTime<Utc>, f64)>,
}
```

## Error Handling

All operations return explicit error types:

```rust
#[derive(Debug, thiserror::Error)]
pub enum TeamError {
    #[error("Team not found: {0}")]
    TeamNotFound(String),

    #[error("Member not found: {0}")]
    MemberNotFound(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Rule validation failed: {0}")]
    RuleValidationFailed(String),

    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),

    #[error("Learning error: {0}")]
    LearningError(#[from] LearningError),

    #[error("Permissions error: {0}")]
    PermissionsError(#[from] PermissionsError),
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Standards Inheritance Consistency

*For any* organization, team, and project, when standards are inherited through the hierarchy (Organization → Team → Project), the final applied standards SHALL be the result of merging in priority order with project-level overrides taking precedence.

**Validates: Requirements 1.6, 1.7**

### Property 2: Rule Promotion Atomicity

*For any* rule promotion from project to team level, the promotion SHALL either complete successfully with all team members notified, or fail completely with no partial state changes.

**Validates: Requirements 2.1, 2.2, 2.9**

### Property 3: Access Control Enforcement

*For any* team member attempting an action on team resources, the system SHALL check permissions using ricecoder-permissions PermissionManager and either allow or deny the action based on the member's role.

**Validates: Requirements 3.2, 3.3, 3.4, 3.5**

### Property 4: Audit Trail Completeness

*For any* permission change or team modification, the system SHALL record an audit log entry with timestamp, user identifier, action, and result using ricecoder-permissions AuditLogger.

**Validates: Requirements 3.7, 3.8**

### Property 5: Rule Version Consistency

*For any* rule, the version history SHALL be immutable and complete, with each version entry containing the rule state, timestamp, and promotion metadata.

**Validates: Requirements 2.7, 2.8**

### Property 6: Hot-Reload Correctness

*For any* configuration change in team standards storage, all team members SHALL receive the updated configuration within 5 seconds without requiring application restart.

**Validates: Requirements 1.9, 1.10**

## Testing Strategy

### Unit Testing

Unit tests verify individual component behavior:

- TeamConfigManager: Configuration storage, retrieval, merging, and override logic
- SharedRulesManager: Rule promotion, validation, versioning, and rollback
- AccessControlManager: Role assignment, permission checking, audit logging
- SyncService: Configuration synchronization and change detection
- AnalyticsDashboard: Metrics calculation and reporting

### Property-Based Testing

Property-based tests verify universal properties using `proptest`:

- **Property 1**: Standards inheritance with random organization/team/project hierarchies
- **Property 2**: Rule promotion atomicity with concurrent promotion attempts
- **Property 3**: Access control with random roles and actions
- **Property 4**: Audit trail completeness with random operations
- **Property 5**: Rule version consistency with random version sequences
- **Property 6**: Hot-reload correctness with random configuration changes

Each property test runs minimum 100 iterations with generated test data.

### Integration Testing

Integration tests verify component interactions:

- Team creation with member assignment and permission setup
- Rule promotion workflow with validation and approval
- Configuration inheritance and override scenarios
- Concurrent access and permission checking
- Audit logging across multiple operations

## Design Decisions and Rationales

### 1. Hierarchical Standards Inheritance

**Decision**: Implement Organization → Team → Project hierarchy with project-level overrides.

**Rationale**: 
- Enables consistent standards across organization while allowing project-specific customization
- Reduces duplication by inheriting common standards from higher levels
- Project-level overrides provide flexibility for special cases
- Aligns with common organizational structures

### 2. Configuration-Based Standards Storage

**Decision**: Store all standards in YAML configuration files using ricecoder-storage.

**Rationale**:
- YAML is human-readable and easy to version control
- ricecoder-storage provides abstraction for path resolution and configuration management
- Enables hot-reload without application restart
- Supports multi-level hierarchy through configuration merging
- Enables runtime customization without code changes

### 3. Explicit Approval Workflow for Rule Promotion

**Decision**: Require explicit approval from authorized team leads before promoting rules.

**Rationale**:
- Prevents accidental promotion of untested rules
- Ensures quality control through human review
- Maintains governance and compliance
- Provides audit trail for all promotions

### 4. Comprehensive Audit Logging

**Decision**: Log all permission changes and team modifications with timestamps and user identifiers.

**Rationale**:
- Enables compliance and security auditing
- Provides accountability for all actions
- Supports troubleshooting and debugging
- Maintains complete audit trail for governance

### 5. Metrics-Driven Rule Adoption

**Decision**: Track adoption and effectiveness metrics for all promoted rules.

**Rationale**:
- Enables data-driven decisions about rule effectiveness
- Identifies rules that need improvement or rollback
- Provides visibility into team adoption patterns
- Supports continuous improvement of standards

## Dependencies

- `ricecoder-storage` - Configuration storage and path resolution
- `ricecoder-learning` - Rule management and promotion
- `ricecoder-permissions` - Access control and audit logging
- `tokio` - Async runtime
- `serde` - Serialization/deserialization
- `thiserror` - Error handling
- `chrono` - DateTime handling
