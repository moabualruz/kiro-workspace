# Section 2: Domain Layer

**Version**: 1.0.0  
**Last Updated**: 2025-12-24

> **Navigation**: [Previous: Architectural Foundation](spec-01-architectural-foundation.md) | [Index](spec.md) | [Next: Application Layer](spec-03-application-layer.md) | [Appendix](spec-appendix.md)

---

## 2. Domain Layer

### 2.1 Project Aggregate

#### Requirements

**User Story**: As a domain expert, I want a Project aggregate that encapsulates all project-related business logic and invariants.

**Acceptance Criteria**:

1. THE Project_Aggregate SHALL be the root entity for project-related operations
2. THE Project SHALL enforce name uniqueness constraint at creation
3. THE Project SHALL enforce valid file path constraint at creation
4. THE Project SHALL prevent direct external access to internal entities
5. WHEN Project state changes, THE Project SHALL emit corresponding domain events
6. THE Project SHALL maintain consistency of all internal entities
7. EACH Project SHALL have exactly ONE ProjectId that never changes
8. THE Project SHALL support analysis operations through domain services

#### Design

**Aggregate Structure**:

```rust
// crates/ricecoder-domain/src/aggregates/project.rs

use crate::value_objects::{ProjectId, ProjectName, ProjectPath};
use crate::entities::ProjectMetadata;
use crate::events::DomainEvent;
use crate::errors::DomainError;

/// Project Aggregate Root
/// 
/// Represents a codebase under RiceCoder management with full invariant enforcement.
/// All project operations must go through this aggregate to maintain consistency.
pub struct Project {
    // Identity (immutable)
    id: ProjectId,
    
    // Value Objects
    name: ProjectName,
    path: ProjectPath,
    
    // Entities
    metadata: ProjectMetadata,
    analysis: Option<AnalysisResult>,
    
    // Lifecycle
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl Project {
    /// Create new project with invariant enforcement
    ///
    /// # Invariants
    /// - Name must be non-empty and unique (checked via repository)
    /// - Path must exist and be accessible
    /// - Metadata must be initialized
    pub fn create(
        name: ProjectName,
        path: ProjectPath,
        metadata: ProjectMetadata,
    ) -> Result<(Self, Vec<DomainEvent>), DomainError> {
        // Validate value objects (validation in constructors)
        let id = ProjectId::new();
        let now = Timestamp::now();
        
        let project = Self {
            id,
            name,
            path,
            metadata,
            analysis: None,
            created_at: now,
            updated_at: now,
        };
        
        // Emit creation event
        let event = DomainEvent::ProjectCreated {
            id: project.id.clone(),
            name: project.name.clone(),
            timestamp: now,
        };
        
        Ok((project, vec![event]))
    }
    
    /// Rename project with validation
    pub fn rename(&mut self, new_name: ProjectName) -> Result<Vec<DomainEvent>, DomainError> {
        // Business rule: Name must be different
        if self.name == new_name {
            return Err(DomainError::InvalidOperation("Name unchanged".into()));
        }
        
        let old_name = self.name.clone();
        self.name = new_name.clone();
        self.updated_at = Timestamp::now();
        
        let event = DomainEvent::ProjectRenamed {
            id: self.id.clone(),
            old_name,
            new_name,
            timestamp: self.updated_at,
        };
        
        Ok(vec![event])
    }
    
    /// Perform analysis through domain service
    pub fn analyze(
        &mut self,
        analyzer: &dyn AnalysisService,
    ) -> Result<Vec<DomainEvent>, DomainError> {
        // Delegate complex logic to domain service
        let result = analyzer.analyze(self)?;
        
        self.analysis = Some(result.clone());
        self.updated_at = Timestamp::now();
        
        let event = DomainEvent::ProjectAnalyzed {
            id: self.id.clone(),
            result,
            timestamp: self.updated_at,
        };
        
        Ok(vec![event])
    }
    
    // Accessors (read-only)
    pub fn id(&self) -> &ProjectId { &self.id }
    pub fn name(&self) -> &ProjectName { &self.name }
    pub fn path(&self) -> &ProjectPath { &self.path }
    pub fn metadata(&self) -> &ProjectMetadata { &self.metadata }
    pub fn analysis(&self) -> Option<&AnalysisResult> { self.analysis.as_ref() }
}
```

**Value Objects**:

```rust
// crates/ricecoder-domain/src/value_objects/project_id.rs

use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProjectId(Uuid);

impl ProjectId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
    
    pub fn from_string(s: &str) -> Result<Self, DomainError> {
        Uuid::parse_str(s)
            .map(Self)
            .map_err(|_| DomainError::InvalidProjectId(s.to_string()))
    }
    
    pub fn as_str(&self) -> String {
        self.0.to_string()
    }
}

// crates/ricecoder-domain/src/value_objects/project_name.rs

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectName(String);

impl ProjectName {
    pub fn new(name: String) -> Result<Self, DomainError> {
        // Invariant: Name must be non-empty
        if name.trim().is_empty() {
            return Err(DomainError::Validation(
                "Project name cannot be empty".into()
            ));
        }
        
        // Invariant: Name must not exceed 255 characters
        if name.len() > 255 {
            return Err(DomainError::Validation(
                "Project name too long (max 255 chars)".into()
            ));
        }
        
        // Invariant: Name must contain only valid characters
        if !name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == ' ') {
            return Err(DomainError::Validation(
                "Project name contains invalid characters".into()
            ));
        }
        
        Ok(Self(name))
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// crates/ricecoder-domain/src/value_objects/project_path.rs

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPath(PathBuf);

impl ProjectPath {
    pub fn new(path: String) -> Result<Self, DomainError> {
        let path_buf = PathBuf::from(path);
        
        // Invariant: Path must exist
        if !path_buf.exists() {
            return Err(DomainError::Validation(
                format!("Path does not exist: {}", path_buf.display())
            ));
        }
        
        // Invariant: Path must be a directory
        if !path_buf.is_dir() {
            return Err(DomainError::Validation(
                format!("Path is not a directory: {}", path_buf.display())
            ));
        }
        
        Ok(Self(path_buf))
    }
    
    pub fn as_path(&self) -> &PathBuf {
        &self.0
    }
}
```

**Repository Interface** (defined in domain, implemented in infrastructure):

```rust
// crates/ricecoder-domain/src/repositories/project_repository.rs

use async_trait::async_trait;
use crate::aggregates::Project;
use crate::value_objects::{ProjectId, ProjectName};
use crate::errors::RepositoryError;

#[async_trait]
pub trait ProjectRepository: Send + Sync {
    /// Save project aggregate
    /// 
    /// Postcondition: find_by_id(project.id()) returns Some(project)
    async fn save(&self, project: &Project) -> Result<(), RepositoryError>;
    
    /// Find project by ID
    /// 
    /// Returns None if not found, never errors for missing projects
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError>;
    
    /// Find project by name
    /// 
    /// Used for uniqueness validation
    async fn find_by_name(&self, name: &ProjectName) -> Result<Option<Project>, RepositoryError>;
    
    /// Delete project
    async fn delete(&self, id: &ProjectId) -> Result<(), RepositoryError>;
    
    /// List all projects
    async fn list_all(&self) -> Result<Vec<Project>, RepositoryError>;
}
```

**Domain Events**:

```rust
// crates/ricecoder-domain/src/events.rs

use crate::value_objects::{ProjectId, ProjectName, Timestamp};
use crate::entities::AnalysisResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DomainEvent {
    ProjectCreated {
        id: ProjectId,
        name: ProjectName,
        timestamp: Timestamp,
    },
    
    ProjectRenamed {
        id: ProjectId,
        old_name: ProjectName,
        new_name: ProjectName,
        timestamp: Timestamp,
    },
    
    ProjectAnalyzed {
        id: ProjectId,
        result: AnalysisResult,
        timestamp: Timestamp,
    },
    
    ProjectDeleted {
        id: ProjectId,
        timestamp: Timestamp,
    },
}

pub trait DomainEventHandler: Send + Sync {
    fn handle(&self, event: DomainEvent);
}
```

---

### 2.2 Session Aggregate

#### Requirements

**User Story**: As a user, I want sessions that maintain conversation context and history across interactions.

**Acceptance Criteria**:

1. THE Session_Aggregate SHALL be the root entity for conversation management
2. EACH Session SHALL have exactly ONE immutable SessionId
3. THE Session SHALL maintain ordered message history
4. THE Session SHALL reference its parent Project via ProjectId
5. WHEN a message is added, THE Session SHALL update timestamp
6. WHEN a message is added, THE Session SHALL emit MessageAdded event
7. THE Session SHALL enforce maximum message count limit (configurable)
8. THE Session SHALL support context serialization for AI providers

#### Design

```rust
// crates/ricecoder-domain/src/aggregates/session.rs

use crate::value_objects::{SessionId, ProjectId, Timestamp, MessageContent};
use crate::entities::{Message, SessionContext};
use crate::events::DomainEvent;
use crate::errors::DomainError;

/// Session Aggregate Root
/// 
/// Manages AI conversation state, message history, and context for a project.
pub struct Session {
    // Identity
    id: SessionId,
    project_id: ProjectId,  // Reference to parent aggregate
    
    // Entities (owned by aggregate)
    messages: Vec<Message>,
    context: SessionContext,
    
    // State
    state: SessionState,
    max_messages: usize,
    
    // Lifecycle
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionState {
    Active,
    Paused,
    Completed,
    Archived,
}

impl Session {
    /// Create new session
    pub fn create(
        project_id: ProjectId,
        initial_context: SessionContext,
        max_messages: usize,
    ) -> Result<(Self, Vec<DomainEvent>), DomainError> {
        let id = SessionId::new();
        let now = Timestamp::now();
        
        let session = Self {
            id: id.clone(),
            project_id: project_id.clone(),
            messages: Vec::new(),
            context: initial_context,
            state: SessionState::Active,
            max_messages,
            created_at: now,
            updated_at: now,
        };
        
        let event = DomainEvent::SessionCreated {
            id,
            project_id,
            timestamp: now,
        };
        
        Ok((session, vec![event]))
    }
    
    /// Add message to session
    pub fn add_message(
        &mut self,
        content: MessageContent,
        role: MessageRole,
    ) -> Result<(MessageId, Vec<DomainEvent>), DomainError> {
        // Enforce business rule: active sessions only
        if self.state != SessionState::Active {
            return Err(DomainError::InvalidOperation(
                format!("Cannot add message to {:?} session", self.state)
            ));
        }
        
        // Enforce business rule: message limit
        if self.messages.len() >= self.max_messages {
            return Err(DomainError::BusinessRuleViolation(
                format!("Session message limit reached: {}", self.max_messages)
            ));
        }
        
        let message = Message::new(content, role);
        let message_id = message.id().clone();
        
        self.messages.push(message);
        self.updated_at = Timestamp::now();
        
        let event = DomainEvent::MessageAdded {
            session_id: self.id.clone(),
            message_id: message_id.clone(),
            timestamp: self.updated_at,
        };
        
        Ok((message_id, vec![event]))
    }
    
    /// Complete session
    pub fn complete(&mut self) -> Result<Vec<DomainEvent>, DomainError> {
        if self.state == SessionState::Completed {
            return Err(DomainError::InvalidOperation("Session already completed".into()));
        }
        
        self.state = SessionState::Completed;
        self.updated_at = Timestamp::now();
        
        let event = DomainEvent::SessionCompleted {
            id: self.id.clone(),
            message_count: self.messages.len(),
            timestamp: self.updated_at,
        };
        
        Ok(vec![event])
    }
    
    // Accessors
    pub fn id(&self) -> &SessionId { &self.id }
    pub fn project_id(&self) -> &ProjectId { &self.project_id }
    pub fn messages(&self) -> &[Message] { &self.messages }
    pub fn context(&self) -> &SessionContext { &self.context }
    pub fn state(&self) -> &SessionState { &self.state }
}
```

**Message Entity** (part of Session aggregate):

```rust
// crates/ricecoder-domain/src/entities/message.rs

use crate::value_objects::{MessageId, MessageContent, Timestamp};

#[derive(Debug, Clone)]
pub struct Message {
    id: MessageId,
    content: MessageContent,
    role: MessageRole,
    created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

impl Message {
    pub fn new(content: MessageContent, role: MessageRole) -> Self {
        Self {
            id: MessageId::new(),
            content,
            role,
            created_at: Timestamp::now(),
        }
    }
    
    pub fn id(&self) -> &MessageId { &self.id }
    pub fn content(&self) -> &MessageContent { &self.content }
    pub fn role(&self) -> &MessageRole { &self.role }
    pub fn created_at(&self) -> &Timestamp { &self.created_at }
}
```

---

### 2.3 Specification Aggregate

#### Requirements

**User Story**: As a specification author, I want specifications that enforce completeness and traceability.

**Acceptance Criteria**:

1. THE Specification_Aggregate SHALL be the root entity for feature specifications
2. EACH Specification SHALL contain requirements, design, and tasks
3. THE Specification SHALL enforce that all requirements have acceptance criteria
4. THE Specification SHALL enforce that all tasks trace to requirements
5. WHEN requirements are added, THE Specification SHALL validate completeness
6. THE Specification SHALL support hierarchical task breakdown
7. THE Specification SHALL track completion status across all tasks

#### Design

```rust
// crates/ricecoder-domain/src/aggregates/specification.rs

use crate::value_objects::{SpecId, RequirementId, TaskId};
use crate::entities::{Requirement, Task};
use crate::events::DomainEvent;
use crate::errors::DomainError;

/// Specification Aggregate Root
/// 
/// Manages feature specifications with full traceability from requirements to tasks.
pub struct Specification {
    id: SpecId,
    name: String,
    description: String,
    
    // Entities
    requirements: Vec<Requirement>,
    tasks: Vec<Task>,
    
    // State
    status: SpecStatus,
    
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecStatus {
    Draft,
    RequirementsComplete,
    DesignComplete,
    TasksPlanned,
    InProgress,
    Complete,
}

impl Specification {
    pub fn create(name: String, description: String) -> Result<(Self, Vec<DomainEvent>), DomainError> {
        let id = SpecId::new();
        let now = Timestamp::now();
        
        let spec = Self {
            id: id.clone(),
            name: name.clone(),
            description,
            requirements: Vec::new(),
            tasks: Vec::new(),
            status: SpecStatus::Draft,
            created_at: now,
            updated_at: now,
        };
        
        let event = DomainEvent::SpecificationCreated {
            id,
            name,
            timestamp: now,
        };
        
        Ok((spec, vec![event]))
    }
    
    /// Add requirement with validation
    pub fn add_requirement(
        &mut self,
        requirement: Requirement,
    ) -> Result<(RequirementId, Vec<DomainEvent>), DomainError> {
        // Business rule: Requirements can only be added in Draft or RequirementsComplete
        if self.status != SpecStatus::Draft && self.status != SpecStatus::RequirementsComplete {
            return Err(DomainError::InvalidOperation(
                format!("Cannot add requirements in {:?} state", self.status)
            ));
        }
        
        // Business rule: All requirements must have acceptance criteria
        if requirement.acceptance_criteria().is_empty() {
            return Err(DomainError::BusinessRuleViolation(
                "Requirement must have at least one acceptance criterion".into()
            ));
        }
        
        let req_id = requirement.id().clone();
        self.requirements.push(requirement);
        self.updated_at = Timestamp::now();
        
        let event = DomainEvent::RequirementAdded {
            spec_id: self.id.clone(),
            requirement_id: req_id.clone(),
            timestamp: self.updated_at,
        };
        
        Ok((req_id, vec![event]))
    }
    
    /// Add task with traceability validation
    pub fn add_task(
        &mut self,
        task: Task,
    ) -> Result<(TaskId, Vec<DomainEvent>), DomainError> {
        // Business rule: All tasks must trace to at least one requirement
        if task.requirement_refs().is_empty() {
            return Err(DomainError::BusinessRuleViolation(
                "Task must reference at least one requirement".into()
            ));
        }
        
        // Business rule: All referenced requirements must exist
        for req_ref in task.requirement_refs() {
            if !self.requirements.iter().any(|r| r.id() == req_ref) {
                return Err(DomainError::BusinessRuleViolation(
                    format!("Task references non-existent requirement: {:?}", req_ref)
                ));
            }
        }
        
        let task_id = task.id().clone();
        self.tasks.push(task);
        self.updated_at = Timestamp::now();
        
        let event = DomainEvent::TaskAdded {
            spec_id: self.id.clone(),
            task_id: task_id.clone(),
            timestamp: self.updated_at,
        };
        
        Ok((task_id, vec![event]))
    }
    
    /// Calculate overall completion percentage
    pub fn completion_percentage(&self) -> f32 {
        if self.tasks.is_empty() {
            return 0.0;
        }
        
        let completed = self.tasks.iter()
            .filter(|t| t.is_complete())
            .count();
            
        (completed as f32 / self.tasks.len() as f32) * 100.0
    }
}
```

---

> **Navigation**: [Previous: Architectural Foundation](spec-01-architectural-foundation.md) | [Index](spec.md) | [Next: Application Layer](spec-03-application-layer.md) | [Appendix](spec-appendix.md)
