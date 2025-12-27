# Domain Layer Refactoring Plan
**Spec**: ricecoder-alpha-solid-ddd  
**Phase**: 1 - DDD Layers  
**Task**: 1.1 - Domain Layer Foundation  
**Created**: 2025-12-24

---

## Executive Summary

**Goal**: Transform existing `ricecoder-domain` crate into full DDD/SOLID/DI compliance per spec requirements.

**Status**: Existing crate has good foundation but requires significant refactoring for:
- Proper DDD aggregates with domain events (REQ-DOMAIN-001, 002, 003)
- SRP compliance (entities.rs: 1525 lines → max 500/module)
- Missing Specification aggregate (REQ-DOMAIN-003)
- Domain events infrastructure (REQ-DOMAIN-001.5, 002.5, 003.5)
- Property-based testing (REQ-TEST-001.8)

---

## Gap Analysis

### ✅ What's Already Compliant

1. **Zero Infrastructure Dependencies** (REQ-DOMAIN-000)
   - Only: serde, uuid, chrono, thiserror, regex, url, mime_guess, async-trait
   - ✅ No database, HTTP, file system dependencies

2. **Repository Trait Pattern** (REQ-PORTS-001, 002, 003)
   - `src/repositories.rs`: Proper async trait interfaces
   - ProjectRepository, SessionRepository traits defined
   - ✅ Dependency inversion correctly applied

3. **Domain Services as Traits** (REQ-SERVICES-001, 002, 003)
   - `src/services.rs`: Trait-based service definitions
   - ProjectService, SessionService, SpecificationService
   - ✅ Interface pattern correct

4. **Basic Domain Errors** (REQ-DOMAIN-000.9)
   - `src/errors.rs`: DomainError with thiserror
   - ✅ Good error types, needs expansion for events

### ❌ What Needs Refactoring

1. **SRP Violations** (REQ-SOLID-001)
   - `src/entities.rs`: **1525 lines** (limit: 500)
   - Session entity: 20+ responsibilities (security, GDPR, SOC2, performance, etc.)
   - **Action**: Split into aggregates + extract value objects

2. **Missing Specification Aggregate** (REQ-DOMAIN-003)
   - Not implemented at all
   - **Action**: Create `aggregates/specification.rs` with full DDD pattern

3. **Not Proper DDD Aggregates** (REQ-DOMAIN-001, 002, 003)
   - Current entities lack:
     - Aggregate root pattern (boundary enforcement)
     - Domain events (state change tracking)
     - Strong invariant enforcement (validation scattered)
     - Proper encapsulation (too many public fields)
   - **Action**: Refactor each into proper aggregate with:
     - Private fields + builder pattern
     - Domain events on all state changes
     - Invariant enforcement in constructors/methods
     - Clear aggregate boundaries

4. **Missing Domain Events Infrastructure** (REQ-DOMAIN-001.5, 002.5, 003.5)
   - No `DomainEvent` trait
   - No event types defined
   - No event handlers
   - **Action**: Create full events infrastructure

5. **Missing Property-Based Tests** (REQ-TEST-001.8)
   - Only traditional unit tests exist
   - **Action**: Add proptest for all value objects + aggregates

6. **Compile Error** (Quality Gate)
   - `entities.rs:1438`: Borrow after move in `add_breach()`
   - **Action**: Fix by cloning breach before severity check

---

## Refactoring Strategy

### Phase A: Infrastructure & Events (Task 1.1.1 - 1.1.3)

**Goal**: Create foundation for DDD aggregates without breaking existing code.

#### Step A1: Domain Events Infrastructure (Task 1.1.2)
**REQ**: REQ-DOMAIN-000.8, 001.5, 002.5, 003.5

Create `src/events/mod.rs`:
```rust
// Base trait for all domain events
pub trait DomainEvent: Send + Sync {
    fn event_id(&self) -> Uuid;
    fn aggregate_id(&self) -> Uuid;
    fn occurred_at(&self) -> DateTime<Utc>;
    fn event_type(&self) -> &str;
}

// Event metadata
pub struct EventMetadata {
    pub event_id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub causation_id: Option<Uuid>,
    pub correlation_id: Option<Uuid>,
}
```

Create event types:
- `src/events/project.rs` - ProjectCreated, ProjectUpdated, ProjectArchived, etc.
- `src/events/session.rs` - SessionStarted, MessageAdded, SessionCompleted, etc.
- `src/events/specification.rs` - RequirementAdded, TaskCompleted, SpecificationValidated, etc.

**Files Created**:
```
src/events/
  mod.rs           (base traits + metadata)
  project.rs       (Project domain events)
  session.rs       (Session domain events)
  specification.rs (Specification domain events)
```

**Tests**: `tests/events_tests.rs` - verify event creation, serialization, trait implementation

---

#### Step A2: Value Object Extraction (Task 1.1.3)
**REQ**: REQ-DOMAIN-000.2, 000.3

Extract from `entities.rs` into `src/value_objects/`:

**From Project Entity**:
- `ProjectName` - validated name (1-200 chars, spec-02 requirements)
- `ProjectDescription` - optional description
- `ProjectStatus` - enum (Active, Archived, Deleted) with validation
- `ProjectMetadata` - timestamps, version info

**From Session Entity**:
- `SessionId` - UUID wrapper with validation
- `SessionTitle` - validated title
- `ConversationId` - UUID for conversation tracking
- `SessionSecurity` - encryption config, compliance flags
- `SessionMetrics` - performance tracking data
- `ComplianceFlags` - GDPR, SOC2 flags

**New for Specification Aggregate**:
- `RequirementId` - unique requirement identifier
- `TaskId` - unique task identifier
- `SpecificationVersion` - semantic version wrapper
- `AcceptanceCriteria` - validated criteria collection

**Files Modified/Created**:
```
src/value_objects.rs  → src/value_objects/mod.rs (organize exports)
  project.rs          (Project value objects)
  session.rs          (Session value objects)
  specification.rs    (Specification value objects)
  common.rs           (shared value objects like Timestamp, Metadata)
```

**Validation Rules** (per value object):
- Constructor validation with DomainError results
- Immutability (no setters, only factory methods)
- Equality based on value, not identity
- Serialization support (serde)

**Tests**: `tests/value_objects_tests.rs` - traditional + property-based (proptest)

---

### Phase B: Aggregate Refactoring (Task 1.1.4 - 1.1.6)

**Goal**: Transform entities into proper DDD aggregates with events.

#### Step B1: Project Aggregate (Task 1.1.4)
**REQ**: REQ-DOMAIN-001, 001.1-001.6

**File**: `src/aggregates/project.rs`

**Pattern**:
```rust
pub struct Project {
    // Aggregate root ID
    id: ProjectId,
    
    // Value objects (private)
    name: ProjectName,
    description: Option<ProjectDescription>,
    status: ProjectStatus,
    metadata: ProjectMetadata,
    
    // Child entities (if any)
    // ... (owned by aggregate root)
    
    // Uncommitted events
    events: Vec<Box<dyn DomainEvent>>,
}

impl Project {
    // Factory methods (enforce invariants)
    pub fn create(name: ProjectName, description: Option<ProjectDescription>) 
        -> Result<Self, DomainError> {
        let project = Self {
            id: ProjectId::new(),
            name,
            description,
            status: ProjectStatus::Active,
            metadata: ProjectMetadata::now(),
            events: vec![],
        };
        
        // Emit domain event
        project.record_event(ProjectCreated { ... });
        
        Ok(project)
    }
    
    // Command methods (state changes)
    pub fn update_name(&mut self, name: ProjectName) -> Result<(), DomainError> {
        // Validate invariants
        if self.status == ProjectStatus::Deleted {
            return Err(DomainError::InvalidOperation("Cannot update deleted project"));
        }
        
        self.name = name.clone();
        self.record_event(ProjectUpdated { ... });
        Ok(())
    }
    
    pub fn archive(&mut self) -> Result<(), DomainError> {
        // Invariant: can only archive active projects
        if self.status != ProjectStatus::Active {
            return Err(DomainError::InvalidOperation("Only active projects can be archived"));
        }
        
        self.status = ProjectStatus::Archived;
        self.record_event(ProjectArchived { ... });
        Ok(())
    }
    
    // Event management
    fn record_event(&mut self, event: impl DomainEvent + 'static) {
        self.events.push(Box::new(event));
    }
    
    pub fn take_events(&mut self) -> Vec<Box<dyn DomainEvent>> {
        std::mem::take(&mut self.events)
    }
    
    // Query methods (no state change)
    pub fn id(&self) -> &ProjectId { &self.id }
    pub fn name(&self) -> &ProjectName { &self.name }
    pub fn status(&self) -> &ProjectStatus { &self.status }
    // ... other getters
}
```

**Invariants to Enforce**:
- Project name cannot be empty (enforced by ProjectName value object)
- Cannot modify deleted projects
- Cannot delete already deleted projects
- Status transitions: Active → Archived → Deleted (one-way)

**Domain Events**:
- `ProjectCreated` - when created via factory
- `ProjectUpdated` - when name/description changes
- `ProjectArchived` - when archived
- `ProjectDeleted` - when deleted
- `ProjectRestored` - if we add restore functionality

**Tests**: `tests/aggregates/project_tests.rs`
- Unit tests for all command methods
- Invariant violation tests
- Event emission tests
- Property-based tests (proptest): state transition sequences

**Migration Path**:
1. Create new `aggregates/project.rs` alongside existing `entities.rs`
2. Implement with full DDD pattern
3. Update repositories to use new aggregate
4. Deprecate old Project entity
5. Remove old code once all references migrated

---

#### Step B2: Session Aggregate (Task 1.1.5)
**REQ**: REQ-DOMAIN-002, 002.1-002.6

**File**: `src/aggregates/session.rs`

**Challenge**: Current Session entity has 20+ responsibilities. Must extract into:

**Core Session Aggregate** (manages conversation state):
- `id: SessionId`
- `title: SessionTitle`
- `conversation_id: ConversationId`
- `messages: Vec<Message>` (child entity)
- `status: SessionStatus` (Active, Paused, Completed)
- `metadata: SessionMetadata`

**Separate Concerns** (move to domain services or separate aggregates):
- **Security**: → SessionSecurityService (domain service)
- **Compliance**: → ComplianceService (domain service)
- **Performance Metrics**: → MetricsCollector (infrastructure, not domain)
- **GDPR/SOC2**: → ComplianceFlags (value object referenced by Session)

**Aggregate Structure**:
```rust
pub struct Session {
    id: SessionId,
    title: SessionTitle,
    conversation_id: ConversationId,
    messages: Vec<Message>, // Child entity
    status: SessionStatus,
    compliance: ComplianceFlags, // Value object
    metadata: SessionMetadata,
    events: Vec<Box<dyn DomainEvent>>,
}

impl Session {
    pub fn start(title: SessionTitle, provider: ProviderId) 
        -> Result<Self, DomainError> {
        // Create with invariants
        let session = Self { ... };
        session.record_event(SessionStarted { ... });
        Ok(session)
    }
    
    pub fn add_message(&mut self, role: MessageRole, content: String) 
        -> Result<(), DomainError> {
        // Invariant: cannot add messages to completed sessions
        if self.status == SessionStatus::Completed {
            return Err(DomainError::InvalidOperation("Session completed"));
        }
        
        let message = Message::new(role, content)?;
        self.messages.push(message);
        self.record_event(MessageAdded { ... });
        Ok(())
    }
    
    pub fn complete(&mut self) -> Result<(), DomainError> {
        // Invariant: must have at least one message
        if self.messages.is_empty() {
            return Err(DomainError::InvalidOperation("Cannot complete empty session"));
        }
        
        self.status = SessionStatus::Completed;
        self.record_event(SessionCompleted { ... });
        Ok(())
    }
}

// Child entity (part of Session aggregate)
pub struct Message {
    id: MessageId,
    role: MessageRole,
    content: String,
    timestamp: DateTime<Utc>,
}
```

**Invariants**:
- Session must have title
- Cannot modify completed sessions
- Messages cannot be deleted (audit trail)
- Cannot complete empty session
- Message content cannot be empty

**Domain Events**:
- `SessionStarted`
- `MessageAdded`
- `SessionPaused`
- `SessionResumed`
- `SessionCompleted`
- `SessionArchived`

**Tests**: `tests/aggregates/session_tests.rs`
- Command method tests
- Invariant tests (especially message adding to completed session)
- Event emission tests
- Property-based: message sequence validation

**Line Count Reduction**:
- Current: ~800 lines in entities.rs for Session
- Target: ~300 lines for Session aggregate + ~150 for extracted value objects

---

#### Step B3: Specification Aggregate (Task 1.1.6) - NEW
**REQ**: REQ-DOMAIN-003, 003.1-003.6

**File**: `src/aggregates/specification.rs`

**Purpose**: Track specification lifecycle, requirements, tasks, validation status.

**Aggregate Structure**:
```rust
pub struct Specification {
    id: SpecificationId,
    project_id: ProjectId, // Reference to Project aggregate
    version: SpecificationVersion,
    requirements: Vec<Requirement>, // Child entities
    tasks: Vec<Task>, // Child entities
    status: SpecificationStatus, // Draft, Review, Approved, Implemented
    metadata: SpecificationMetadata,
    events: Vec<Box<dyn DomainEvent>>,
}

// Child entity
pub struct Requirement {
    id: RequirementId,
    title: String,
    description: String,
    acceptance_criteria: AcceptanceCriteria, // Value object
    priority: RequirementPriority, // Value object
    status: RequirementStatus, // Defined, Approved, Implemented, Verified
}

// Child entity
pub struct Task {
    id: TaskId,
    requirement_id: RequirementId, // Link to parent requirement
    title: String,
    description: String,
    status: TaskStatus, // Pending, InProgress, Complete
    dependencies: Vec<TaskId>,
}

impl Specification {
    pub fn create(project_id: ProjectId, version: SpecificationVersion) 
        -> Result<Self, DomainError> {
        let spec = Self { ... };
        spec.record_event(SpecificationCreated { ... });
        Ok(spec)
    }
    
    pub fn add_requirement(&mut self, req: Requirement) 
        -> Result<(), DomainError> {
        // Invariant: cannot modify approved specs
        if self.status == SpecificationStatus::Approved {
            return Err(DomainError::InvalidOperation("Cannot modify approved spec"));
        }
        
        // Invariant: requirement IDs must be unique
        if self.requirements.iter().any(|r| r.id == req.id) {
            return Err(DomainError::DuplicateRequirement);
        }
        
        self.requirements.push(req);
        self.record_event(RequirementAdded { ... });
        Ok(())
    }
    
    pub fn add_task(&mut self, task: Task) -> Result<(), DomainError> {
        // Invariant: referenced requirement must exist
        if !self.requirements.iter().any(|r| r.id == task.requirement_id) {
            return Err(DomainError::RequirementNotFound);
        }
        
        // Invariant: task dependencies must exist
        for dep_id in &task.dependencies {
            if !self.tasks.iter().any(|t| t.id == *dep_id) {
                return Err(DomainError::TaskDependencyNotFound);
            }
        }
        
        self.tasks.push(task);
        self.record_event(TaskAdded { ... });
        Ok(())
    }
    
    pub fn complete_task(&mut self, task_id: TaskId) 
        -> Result<(), DomainError> {
        let task = self.tasks.iter_mut()
            .find(|t| t.id == task_id)
            .ok_or(DomainError::TaskNotFound)?;
        
        // Invariant: all dependencies must be complete
        for dep_id in &task.dependencies {
            let dep = self.tasks.iter()
                .find(|t| t.id == *dep_id)
                .ok_or(DomainError::TaskDependencyNotFound)?;
            
            if dep.status != TaskStatus::Complete {
                return Err(DomainError::DependencyNotComplete);
            }
        }
        
        task.status = TaskStatus::Complete;
        self.record_event(TaskCompleted { task_id });
        Ok(())
    }
    
    pub fn approve(&mut self) -> Result<(), DomainError> {
        // Invariant: all requirements must be approved
        if self.requirements.iter().any(|r| r.status != RequirementStatus::Approved) {
            return Err(DomainError::UnapprovedRequirements);
        }
        
        self.status = SpecificationStatus::Approved;
        self.record_event(SpecificationApproved { ... });
        Ok(())
    }
}
```

**Invariants**:
- Specification must belong to a project
- Cannot modify approved specifications
- Requirement IDs must be unique within spec
- Tasks must reference existing requirements
- Task dependencies must reference existing tasks
- Cannot complete task with incomplete dependencies
- Cannot approve spec with unapproved requirements

**Domain Events**:
- `SpecificationCreated`
- `RequirementAdded`
- `RequirementUpdated`
- `RequirementApproved`
- `TaskAdded`
- `TaskStarted`
- `TaskCompleted`
- `SpecificationApproved`
- `SpecificationImplemented`

**Tests**: `tests/aggregates/specification_tests.rs`
- Requirement management tests
- Task management tests
- Dependency validation tests
- Approval workflow tests
- Property-based: task dependency graphs (no cycles)

**Estimated Size**: ~400 lines (aggregate) + ~150 lines (child entities/value objects)

---

### Phase C: Module Reorganization (Task 1.1.7)

**Goal**: Restructure `src/` to match spec-02-domain-layer.md architecture.

**Current Structure**:
```
src/
  lib.rs
  entities.rs      (1525 lines - DELETE after migration)
  value_objects.rs (363 lines - REORGANIZE)
  repositories.rs  (170 lines - KEEP)
  services.rs      (275 lines - KEEP)
  errors.rs        (38 lines - EXPAND)
```

**Target Structure** (per spec-02):
```
src/
  aggregates/
    mod.rs
    project.rs           (Project aggregate - ~300 lines)
    session.rs           (Session aggregate - ~300 lines)
    specification.rs     (Specification aggregate - ~400 lines)
  
  value_objects/
    mod.rs               (re-exports all VOs)
    project.rs           (Project VOs - ProjectName, ProjectStatus, etc.)
    session.rs           (Session VOs - SessionId, SessionTitle, etc.)
    specification.rs     (Spec VOs - RequirementId, TaskId, etc.)
    common.rs            (Shared VOs - Timestamp, Metadata, etc.)
  
  repositories/
    mod.rs               (re-exports all repository traits)
    project.rs           (ProjectRepository trait)
    session.rs           (SessionRepository trait)
    specification.rs     (SpecificationRepository trait)
  
  services/
    mod.rs               (re-exports all service traits)
    project.rs           (ProjectService trait)
    session.rs           (SessionService trait)
    specification.rs     (SpecificationService trait)
    security.rs          (SessionSecurityService - extracted from Session)
    compliance.rs        (ComplianceService - extracted from Session)
  
  events/
    mod.rs               (DomainEvent trait + EventMetadata)
    project.rs           (Project events)
    session.rs           (Session events)
    specification.rs     (Specification events)
  
  errors.rs              (Expand with event-related errors)
  lib.rs                 (Update exports)
```

**Migration Steps**:
1. Create new directory structure (keep old files during migration)
2. Move value_objects.rs content → value_objects/*.rs (organized)
3. Split repositories.rs → repositories/*.rs (one per aggregate)
4. Split services.rs → services/*.rs (one per aggregate + extracted services)
5. Update lib.rs to export from new structure
6. Update all internal imports
7. Update external crates that depend on ricecoder-domain
8. Verify tests pass with new structure
9. Delete old entities.rs (after full migration)

**Files to Update External to Domain Crate**:
- `ricecoder-application` (use cases depend on domain)
- `ricecoder-infrastructure` (repository implementations depend on domain)
- Any other crates importing from ricecoder-domain

**Line Count Targets** (SRP compliance):
- Each aggregate file: ≤500 lines (current targets: 300-400)
- Each value_objects file: ≤300 lines
- Each repository file: ≤200 lines
- Each service file: ≤200 lines
- Each events file: ≤300 lines

---

### Phase D: Testing Infrastructure (Task 1.1.8)

**Goal**: Comprehensive testing with property-based testing for all value objects + aggregates.

#### Step D1: Property-Based Testing Setup
**REQ**: REQ-TEST-001.8

**Dependencies** (add to Cargo.toml):
```toml
[dev-dependencies]
proptest = "1.4"
```

**Test Structure**:
```
tests/
  domain_tests.rs          (existing - update)
  value_objects_tests.rs   (traditional unit tests)
  value_objects_props.rs   (property-based tests)
  aggregates/
    project_tests.rs       (traditional)
    project_props.rs       (property-based)
    session_tests.rs       (traditional)
    session_props.rs       (property-based)
    specification_tests.rs (traditional)
    specification_props.rs (property-based)
  events_tests.rs          (event creation/serialization)
```

**Property-Based Test Examples**:

**Value Objects** (`tests/value_objects_props.rs`):
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn project_name_roundtrip(name in "[a-zA-Z0-9 ]{1,200}") {
        // Property: valid names can be created and retrieved
        let project_name = ProjectName::new(name.clone()).unwrap();
        assert_eq!(project_name.as_str(), name);
    }
    
    #[test]
    fn project_name_rejects_empty(name in "\\s*") {
        // Property: whitespace-only names are rejected
        assert!(ProjectName::new(name).is_err());
    }
    
    #[test]
    fn project_name_rejects_too_long(name in "[a-zA-Z]{201,300}") {
        // Property: names over 200 chars are rejected
        assert!(ProjectName::new(name).is_err());
    }
}
```

**Aggregates** (`tests/aggregates/project_props.rs`):
```rust
proptest! {
    #[test]
    fn cannot_modify_deleted_project(
        name in "[a-zA-Z]{1,50}",
        new_name in "[a-zA-Z]{1,50}"
    ) {
        // Property: deleted projects reject all modifications
        let mut project = Project::create(
            ProjectName::new(name).unwrap(),
            None
        ).unwrap();
        
        project.delete().unwrap();
        
        let result = project.update_name(ProjectName::new(new_name).unwrap());
        assert!(result.is_err());
    }
    
    #[test]
    fn events_emitted_for_all_state_changes(
        name in "[a-zA-Z]{1,50}"
    ) {
        // Property: every state change produces exactly one event
        let mut project = Project::create(
            ProjectName::new(name).unwrap(),
            None
        ).unwrap();
        
        let events = project.take_events();
        assert_eq!(events.len(), 1); // ProjectCreated
        
        project.archive().unwrap();
        let events = project.take_events();
        assert_eq!(events.len(), 1); // ProjectArchived
    }
}
```

**Specification Aggregate** (`tests/aggregates/specification_props.rs`):
```rust
proptest! {
    #[test]
    fn task_dependencies_acyclic(
        task_count in 1usize..20,
    ) {
        // Property: task dependency graphs must be acyclic
        // (generate random DAGs, verify no cycles allowed)
        // ... complex test for dependency validation
    }
}
```

#### Step D2: Traditional Unit Tests
**Files**: `tests/aggregates/*_tests.rs`

**Coverage Targets** (per REQ-TEST-001):
- All aggregate command methods (100%)
- All invariant validation paths (100%)
- All event emission scenarios (100%)
- All value object validation rules (100%)

**Test Categories**:
1. **Happy Path**: Valid operations succeed
2. **Invariant Violations**: Invalid operations fail with correct errors
3. **Event Emission**: Correct events emitted for state changes
4. **Edge Cases**: Boundary conditions, empty collections, etc.

---

### Phase E: Error Handling & Compile Fixes (Task 1.1.9)

#### Step E1: Fix Existing Compile Error
**Location**: `src/entities.rs:1438`

**Issue**: Borrow after move in `add_breach()`
```rust
// BROKEN
pub fn add_breach(&mut self, breach: SecurityBreach) -> Result<(), DomainError> {
    if breach.severity == BreachSeverity::Critical {
        //  ^^^^^^^ value moved here
        self.security_breaches.push(breach);
        //                          ^^^^^^ value used after move
    }
}
```

**Fix**:
```rust
pub fn add_breach(&mut self, breach: SecurityBreach) -> Result<(), DomainError> {
    if breach.severity == BreachSeverity::Critical {
        // Clone for comparison, move original to collection
        let severity = breach.severity.clone();
        self.security_breaches.push(breach);
        
        if severity == BreachSeverity::Critical {
            // ... critical breach handling
        }
    } else {
        self.security_breaches.push(breach);
    }
    Ok(())
}
```

**Alternative** (better - check before move):
```rust
pub fn add_breach(&mut self, breach: SecurityBreach) -> Result<(), DomainError> {
    let is_critical = breach.severity == BreachSeverity::Critical;
    self.security_breaches.push(breach);
    
    if is_critical {
        // ... critical breach handling
    }
    Ok(())
}
```

**Test**: Verify compile succeeds, add test for critical breach handling.

#### Step E2: Expand Domain Errors
**File**: `src/errors.rs`

**Current** (38 lines):
```rust
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    // ... basic errors
}
```

**Expand for**:
- Event-related errors (EventSerializationFailed, EventDeserializationFailed)
- Aggregate invariant violations (each aggregate's specific errors)
- Specification-specific errors (DuplicateRequirement, TaskDependencyNotFound, etc.)

**Target**: ~150 lines with comprehensive error types

---

## Implementation Order (Sequential)

Follow this exact sequence to avoid breaking changes:

### 1️⃣ **Events Infrastructure** (1-2 days)
   - [ ] Create `src/events/mod.rs` (DomainEvent trait, EventMetadata)
   - [ ] Create `src/events/project.rs` (6+ event types)
   - [ ] Create `src/events/session.rs` (6+ event types)
   - [ ] Create `src/events/specification.rs` (8+ event types)
   - [ ] Expand `src/errors.rs` (event errors)
   - [ ] Add tests: `tests/events_tests.rs`
   - [ ] **Verify**: All tests pass, zero warnings

### 2️⃣ **Value Objects Extraction** (2-3 days)
   - [ ] Create `src/value_objects/mod.rs` (re-exports)
   - [ ] Extract to `src/value_objects/project.rs` (ProjectName, etc.)
   - [ ] Extract to `src/value_objects/session.rs` (SessionId, etc.)
   - [ ] Create `src/value_objects/specification.rs` (NEW VOs)
   - [ ] Create `src/value_objects/common.rs` (shared VOs)
   - [ ] Update imports in existing entities.rs (parallel migration)
   - [ ] Add tests: `tests/value_objects_tests.rs` (traditional)
   - [ ] Add tests: `tests/value_objects_props.rs` (property-based)
   - [ ] **Verify**: All tests pass, zero warnings

### 3️⃣ **Project Aggregate** (2-3 days)
   - [ ] Create `src/aggregates/mod.rs`
   - [ ] Implement `src/aggregates/project.rs` (full DDD pattern)
   - [ ] Update `src/repositories/project.rs` (use new aggregate)
   - [ ] Update `src/services/project.rs` (use new aggregate)
   - [ ] Add tests: `tests/aggregates/project_tests.rs`
   - [ ] Add tests: `tests/aggregates/project_props.rs`
   - [ ] **Verify**: Project aggregate tests pass, old entity still works

### 4️⃣ **Session Aggregate** (3-4 days - complex)
   - [ ] Implement `src/aggregates/session.rs` (extract from 800-line entity)
   - [ ] Create `src/services/security.rs` (SessionSecurityService - extracted)
   - [ ] Create `src/services/compliance.rs` (ComplianceService - extracted)
   - [ ] Update `src/repositories/session.rs` (use new aggregate)
   - [ ] Update `src/services/session.rs` (use new aggregate)
   - [ ] Add tests: `tests/aggregates/session_tests.rs`
   - [ ] Add tests: `tests/aggregates/session_props.rs`
   - [ ] **Verify**: Session aggregate tests pass, old entity still works

### 5️⃣ **Specification Aggregate** (3-4 days - NEW)
   - [ ] Implement `src/aggregates/specification.rs` (full DDD from scratch)
   - [ ] Implement child entities (Requirement, Task)
   - [ ] Create `src/repositories/specification.rs` (NEW repository trait)
   - [ ] Create `src/services/specification.rs` (NEW service trait)
   - [ ] Add tests: `tests/aggregates/specification_tests.rs`
   - [ ] Add tests: `tests/aggregates/specification_props.rs`
   - [ ] **Verify**: All Specification tests pass

### 6️⃣ **Module Reorganization** (1-2 days)
   - [ ] Split `src/repositories.rs` → `src/repositories/*.rs`
   - [ ] Split `src/services.rs` → `src/services/*.rs`
   - [ ] Update `src/lib.rs` (new exports)
   - [ ] Update all internal imports
   - [ ] **Verify**: All tests pass with new structure

### 7️⃣ **External Crate Updates** (2-3 days)
   - [ ] Update `ricecoder-application` (use cases → new aggregates)
   - [ ] Update `ricecoder-infrastructure` (repository impls → new aggregates)
   - [ ] Update any other dependent crates
   - [ ] **Verify**: Full workspace build succeeds, all tests pass

### 8️⃣ **Cleanup & Final Migration** (1 day)
   - [ ] Remove old `src/entities.rs` (after all references migrated)
   - [ ] Remove any deprecated code
   - [ ] Fix compile error in old code (if still needed during transition)
   - [ ] **Verify**: Clean build, zero warnings, all tests pass

### 9️⃣ **Final Verification** (1 day)
   - [ ] Run full test suite (traditional + property-based)
   - [ ] Verify line count compliance (all files ≤500 lines)
   - [ ] Verify zero infrastructure dependencies
   - [ ] Code review against all REQ-DOMAIN-* requirements
   - [ ] Update spec `tasks.md` with completion marks
   - [ ] **Final Gate**: All acceptance criteria met

**Total Estimate**: 15-20 days (3-4 weeks)

---

## Verification Checklist (Task Completion Gates)

Before marking Task 1.1 as complete, verify ALL:

### Domain Layer Requirements (REQ-DOMAIN-*)
- [ ] REQ-DOMAIN-000: Zero infrastructure dependencies ✅ (already compliant)
- [ ] REQ-DOMAIN-001: Project aggregate with DDD pattern
- [ ] REQ-DOMAIN-002: Session aggregate with DDD pattern
- [ ] REQ-DOMAIN-003: Specification aggregate with DDD pattern ⚠️ (NEW)
- [ ] All aggregates: Private fields, builder pattern, invariant enforcement
- [ ] All aggregates: Domain events on all state changes
- [ ] All aggregates: Clear aggregate boundaries

### SOLID Principles (REQ-SOLID-*)
- [ ] REQ-SOLID-001: SRP - all modules ≤500 lines
- [ ] REQ-SOLID-002: OCP - aggregates extensible via events
- [ ] REQ-SOLID-003: LSP - repository/service interfaces substitutable
- [ ] REQ-SOLID-004: ISP - focused interfaces (one per aggregate)
- [ ] REQ-SOLID-005: DIP - domain depends only on abstractions

### Testing (REQ-TEST-*)
- [ ] REQ-TEST-001.8: Property-based tests for all value objects
- [ ] Property-based tests for all aggregates
- [ ] Traditional unit tests for all command methods
- [ ] Invariant violation tests (100% coverage)
- [ ] Event emission tests (100% coverage)
- [ ] All tests pass with zero warnings

### Code Quality
- [ ] No compile errors
- [ ] No clippy warnings (run `cargo clippy --all-targets`)
- [ ] No unused imports
- [ ] All public APIs documented
- [ ] Traceability comments (REQ-* IDs in code)

### Architecture (spec-02-domain-layer.md)
- [ ] Module structure matches spec
- [ ] Proper separation: aggregates, VOs, repositories, services, events
- [ ] Clean dependency graph (domain → nothing)
- [ ] Repository traits in domain, implementations in infrastructure

### Specification Traceability
- [ ] All REQ-DOMAIN-* requirements mapped to code
- [ ] All design decisions documented in design.md
- [ ] tasks.md updated with [x] completion marks
- [ ] Files modified documented in tasks.md

---

## Risk Assessment

### High Risk Areas

1. **Session Entity Complexity**
   - **Risk**: 20+ responsibilities, 800 lines, high coupling
   - **Mitigation**: Incremental extraction, parallel migration path, extensive tests
   - **Contingency**: Keep old entity temporarily if new aggregate incomplete

2. **External Crate Dependencies**
   - **Risk**: Application/Infrastructure layers depend on domain entities
   - **Mitigation**: Parallel migration (keep both old/new during transition)
   - **Contingency**: Feature flags to switch between old/new aggregates

3. **Property-Based Testing Learning Curve**
   - **Risk**: Team unfamiliar with proptest
   - **Mitigation**: Start with simple properties, build complexity gradually
   - **Contingency**: Accept traditional tests if proptest blocked, add later

### Medium Risk Areas

1. **Specification Aggregate Design**
   - **Risk**: New aggregate, no existing code to reference
   - **Mitigation**: Review requirements multiple times, start with minimal MVP
   - **Contingency**: Iterate on design based on usage patterns

2. **Event Infrastructure**
   - **Risk**: Domain events add complexity, team unfamiliar with event sourcing
   - **Mitigation**: Simple event model (just recording, not full event sourcing)
   - **Contingency**: Simplify to basic event logging if blocked

### Low Risk Areas

1. **Value Object Extraction**
   - **Risk**: Low - straightforward refactoring
   - **Mitigation**: Well-understood pattern, clear boundaries

2. **Module Reorganization**
   - **Risk**: Low - mostly file moving
   - **Mitigation**: IDE refactoring tools, incremental approach

---

## Success Criteria (How We Know We're Done)

### Technical Metrics
- ✅ Zero infrastructure dependencies in domain crate
- ✅ All modules ≤500 lines (SRP compliance)
- ✅ 3 proper DDD aggregates (Project, Session, Specification)
- ✅ Domain events infrastructure complete
- ✅ Property-based tests for all VOs + aggregates
- ✅ 100% test coverage for invariants
- ✅ Zero compile errors, zero warnings
- ✅ Clean build across full workspace

### Architectural Metrics
- ✅ Domain layer self-contained (no external dependencies except utilities)
- ✅ Repository traits in domain, implementations in infrastructure
- ✅ Service interfaces in domain, implementations in application
- ✅ Clear aggregate boundaries (no cross-aggregate field access)

### Process Metrics
- ✅ All REQ-DOMAIN-* requirements implemented and traced
- ✅ All design decisions documented in design.md
- ✅ All tasks marked [x] in tasks.md
- ✅ Steering created for learned patterns
- ✅ Learning docs updated for future work

### Acceptance Test
**Run this command sequence - ALL must pass:**
```bash
cd projects/ricecoder/crates/ricecoder-domain
cargo clean
cargo build --release
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps

# Line count verification
find src -name "*.rs" -exec wc -l {} + | awk '{if ($1 > 500) print "FAIL: " $2 " has " $1 " lines"}'

# Dependency verification
cargo tree | grep -E "(diesel|sqlx|tokio-postgres|reqwest|hyper)" && echo "FAIL: Infrastructure dependency found" || echo "PASS: Zero infrastructure dependencies"
```

**Expected output**:
- All tests pass ✅
- Zero clippy warnings ✅
- Zero lines >500 in any module ✅
- Zero infrastructure dependencies ✅
- Documentation builds successfully ✅

If ALL pass → Task 1.1 COMPLETE 🎉

---

## Appendix A: File Line Count Targets

| File | Current | Target | Status |
|------|---------|--------|--------|
| `src/entities.rs` | 1525 | 0 (DELETE) | ❌ Refactor |
| `src/aggregates/project.rs` | 0 | 300 | ⚠️ Create |
| `src/aggregates/session.rs` | 0 | 300 | ⚠️ Create |
| `src/aggregates/specification.rs` | 0 | 400 | ⚠️ Create |
| `src/value_objects.rs` | 363 | 0 (SPLIT) | ❌ Reorganize |
| `src/value_objects/project.rs` | 0 | 150 | ⚠️ Create |
| `src/value_objects/session.rs` | 0 | 150 | ⚠️ Create |
| `src/value_objects/specification.rs` | 0 | 150 | ⚠️ Create |
| `src/value_objects/common.rs` | 0 | 100 | ⚠️ Create |
| `src/repositories.rs` | 170 | 0 (SPLIT) | ❌ Reorganize |
| `src/repositories/*.rs` (3 files) | 0 | 200 each | ⚠️ Create |
| `src/services.rs` | 275 | 0 (SPLIT) | ❌ Reorganize |
| `src/services/*.rs` (5 files) | 0 | 150 each | ⚠️ Create |
| `src/events/*.rs` (4 files) | 0 | 200 each | ⚠️ Create |
| `src/errors.rs` | 38 | 150 | ⚠️ Expand |

**Total Lines**:
- Current: ~2,400 lines
- Target: ~4,000 lines (with proper structure, tests, events)
- Growth justified by: Events infrastructure, proper aggregates, comprehensive tests

---

## Appendix B: Requirement Traceability Matrix

| Requirement | Implementation | Files | Tests |
|-------------|----------------|-------|-------|
| REQ-DOMAIN-000 | Zero infrastructure deps | Cargo.toml | cargo tree check |
| REQ-DOMAIN-001 | Project aggregate | aggregates/project.rs | aggregates/project_tests.rs |
| REQ-DOMAIN-001.5 | Project events | events/project.rs | events_tests.rs |
| REQ-DOMAIN-002 | Session aggregate | aggregates/session.rs | aggregates/session_tests.rs |
| REQ-DOMAIN-002.5 | Session events | events/session.rs | events_tests.rs |
| REQ-DOMAIN-003 | Specification aggregate | aggregates/specification.rs | aggregates/specification_tests.rs |
| REQ-DOMAIN-003.5 | Specification events | events/specification.rs | events_tests.rs |
| REQ-PORTS-001 | ProjectRepository trait | repositories/project.rs | (impl tests in infra) |
| REQ-PORTS-002 | SessionRepository trait | repositories/session.rs | (impl tests in infra) |
| REQ-PORTS-003 | SpecificationRepository trait | repositories/specification.rs | (impl tests in infra) |
| REQ-SERVICES-001 | ProjectService trait | services/project.rs | (impl tests in app) |
| REQ-SERVICES-002 | SessionService trait | services/session.rs | (impl tests in app) |
| REQ-SERVICES-003 | SpecificationService trait | services/specification.rs | (impl tests in app) |
| REQ-SOLID-001 | SRP (≤500 lines) | All modules | line count check |
| REQ-SOLID-005 | DIP (traits) | repositories/, services/ | interface tests |
| REQ-TEST-001.8 | Property-based tests | tests/*_props.rs | cargo test |

---

## Appendix C: Domain Events Catalog

### Project Events
- `ProjectCreated` - when Project::create() called
- `ProjectUpdated` - when name/description changes
- `ProjectArchived` - when project archived
- `ProjectDeleted` - when project soft-deleted
- `ProjectRestored` - when deleted project restored (if implemented)

### Session Events
- `SessionStarted` - when Session::start() called
- `MessageAdded` - when message added to conversation
- `SessionPaused` - when session paused
- `SessionResumed` - when session resumed
- `SessionCompleted` - when session marked complete
- `SessionArchived` - when session archived

### Specification Events
- `SpecificationCreated` - when Specification::create() called
- `RequirementAdded` - when requirement added
- `RequirementUpdated` - when requirement modified
- `RequirementApproved` - when requirement approved
- `TaskAdded` - when task added
- `TaskStarted` - when task status → InProgress
- `TaskCompleted` - when task status → Complete
- `SpecificationApproved` - when all requirements approved
- `SpecificationImplemented` - when all tasks complete

**Event Payload Pattern**:
```rust
pub struct ProjectCreated {
    pub event_metadata: EventMetadata,
    pub project_id: ProjectId,
    pub name: ProjectName,
    pub created_at: DateTime<Utc>,
}
```

All events implement `DomainEvent` trait with:
- `event_id()` - unique event ID
- `aggregate_id()` - which aggregate emitted it
- `occurred_at()` - timestamp
- `event_type()` - type discriminator for serialization

---

## Appendix D: Learning & Steering Links

### Created During Refactoring
- `learning/knowledge-base/ddd/aggregate-pattern.md` - DDD aggregate pattern
- `learning/knowledge-base/ddd/domain-events.md` - Domain events pattern
- `learning/best-practices/rust/aggregate-implementation.md` - Rust-specific aggregate patterns
- `.ai/control-sack/grains/development-ddd-aggregates.md` - Aggregate implementation steering
- `.ai/control-sack/grains/quality-property-testing.md` - Property-based testing steering

### Referenced
- `learning/knowledge-base/specification-driven-development/` - SSD methodology (existing)
- `.ai/control-sack/grains/workspace-spec-completion-gates.md` - Completion workflow (existing)

---

## Next Steps After This Plan

1. **Review this plan** with team/stakeholders
2. **Load applicable steering** from `.ai/control-sack/grains/development-*.md`
3. **Begin Phase A1** (Events Infrastructure) - Task 1.1.2
4. **Update tasks.md** - mark subtasks [x] as completed
5. **Create learning docs** as patterns discovered
6. **Update steering** with project-specific rules

**Start Command**:
```bash
# Verify current state
cd projects/ricecoder/crates/ricecoder-domain
cargo test

# Start Phase A1
mkdir -p src/events
touch src/events/mod.rs src/events/project.rs src/events/session.rs src/events/specification.rs
```

---

**Plan Status**: ✅ COMPLETE - Ready for execution  
**Next Action**: Begin Phase A1 - Events Infrastructure (Task 1.1.2)  
**Estimated Completion**: 3-4 weeks from start
