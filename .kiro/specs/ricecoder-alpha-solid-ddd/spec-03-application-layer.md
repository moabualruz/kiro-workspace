# Section 3: Application Layer

**Version**: 1.1.0  
**Last Updated**: 2025-12-24

> **Navigation**: [Previous: Domain Layer](spec-02-domain-layer.md) | [Index](spec.md) | [Next: Infrastructure Layer](spec-04-infrastructure-layer.md) | [Appendix](spec-appendix.md)

---

## 3. Application Layer

### 3.0 Overview

The Application Layer implements **use cases** by orchestrating domain aggregates and domain services.

**Responsibilities**:
- Orchestrate multi-step use cases (application workflows)
- Enforce application-level invariants (e.g., request validation, idempotency)
- Define ports for persistence and integrations (repository abstractions)
- Manage transaction boundaries for use cases that require atomicity
- Map domain outcomes into application-facing DTOs and errors
- Publish application events for significant user-visible operations

**Non-goals**:
- Implementing domain rules (belongs in the Domain Layer)
- Performing IO directly (belongs behind ports / Infrastructure Layer)

**Cross-references**:
- Domain rules, aggregates, repositories, and domain errors: `spec-02-domain-layer.md`
- Concrete persistence, event delivery, and transactions: `spec-04-infrastructure-layer.md`

---

### 3.1 Project Service

#### 3.1.1 Requirements

**User Story**: As an application user, I want project operations orchestrated through a service that coordinates domain logic and persistence consistently.

**Acceptance Criteria**:

- **AC-3.1.1**: `ProjectService` SHALL be stateless and reusable across requests  
  → Design: §3.1.2 "Service Structure" (Lines TBD)

- **AC-3.1.2**: `ProjectService` SHALL depend only on repository abstractions (no concrete persistence implementations)  
  → Design: §3.1.2 "Dependencies and Ports" (Lines TBD)

- **AC-3.1.3**: `ProjectService` SHALL define transaction boundaries for multi-step operations that require atomicity  
  → Design: §3.1.2 "Transaction Boundary" (Lines TBD)

- **AC-3.1.4**: `ProjectService` SHALL emit application events for significant operations (e.g., project created, analysis completed)  
  → Design: §3.1.2 "Event Publication" (Lines TBD)

- **AC-3.1.5**: WHEN creating a project, `ProjectService` SHALL validate name uniqueness via repository before persisting  
  → Design: §3.1.2 "Create Project (Use Case)" (Lines TBD)

- **AC-3.1.6**: WHEN analyzing a project, `ProjectService` SHALL coordinate domain services and persistence to update the aggregate state  
  → Design: §3.1.2 "Analyze Project (Use Case)" (Lines TBD)

- **AC-3.1.7**: `ProjectService` SHALL map domain errors into application errors with context suitable for API/UI consumption  
  → Design: §3.1.2 "Error Mapping" (Lines TBD)

#### 3.1.2 Design

##### Service Structure

- Stateless: `ProjectService` does not store request-specific state; all state flows through parameters and repositories.
- Constructor injection: all dependencies are provided at creation time.

```rust
// crates/ricecoder-application/src/services/project_service.rs

use std::sync::Arc;

use crate::dto::{AnalysisResultDto, CreateProjectCommand, ProjectSummaryDto};
use crate::errors::ApplicationError;
use crate::events::{ApplicationEvent, EventPublisher};
use crate::ports::UnitOfWork;

use ricecoder_domain::aggregates::Project;
use ricecoder_domain::repositories::ProjectRepository;
use ricecoder_domain::services::{AnalysisService, ValidationService};

/// Project Application Service
///
/// Orchestrates project-related use cases using domain aggregates and services.
///
/// Stateless: all mutable state is persisted via repositories.
pub struct ProjectService {
    repository: Arc<dyn ProjectRepository>,
    validation: Arc<dyn ValidationService>,
    analysis: Arc<dyn AnalysisService>,
    uow: Arc<dyn UnitOfWork>,
    events: Arc<dyn EventPublisher>,
}

impl ProjectService {
    pub fn new(
        repository: Arc<dyn ProjectRepository>,
        validation: Arc<dyn ValidationService>,
        analysis: Arc<dyn AnalysisService>,
        uow: Arc<dyn UnitOfWork>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            repository,
            validation,
            analysis,
            uow,
            events,
        }
    }

    /// Create new project use case.
    pub async fn create_project(
        &self,
        cmd: CreateProjectCommand,
    ) -> Result<String, ApplicationError> {
        self.uow
            .run(|| async {
                // 1) Application-level validation
                let name = cmd.name.trim();
                if name.is_empty() {
                    return Err(ApplicationError::ValidationFailed("name is required".into()));
                }

                // 2) Business rule: uniqueness check via repository
                if self.repository.find_by_name(name).await.map_err(ApplicationError::from)?
                    .is_some()
                {
                    return Err(ApplicationError::ProjectAlreadyExists(name.into()));
                }

                // 3) Domain-level structural validation
                self.validation
                    .validate_project_structure(&cmd.path)
                    .map_err(ApplicationError::from)?;

                // 4) Create aggregate (domain decides invariants + domain events)
                let (project, domain_events) =
                    Project::create(name.into(), cmd.path.into()).map_err(ApplicationError::from)?;

                // 5) Persist (within transaction boundary)
                self.repository
                    .save(&project)
                    .await
                    .map_err(ApplicationError::from)?;

                // 6) Publish events (domain first, then application)
                for event in domain_events {
                    self.events.publish_domain_event(event);
                }
                self.events.publish_application_event(ApplicationEvent::ProjectCreated {
                    project_id: project.id().to_string(),
                    name: project.name().to_string(),
                });

                Ok(project.id().to_string())
            })
            .await
    }

    /// Analyze project use case.
    pub async fn analyze_project(&self, project_id: String) -> Result<AnalysisResultDto, ApplicationError> {
        self.uow
            .run(|| async {
                // 1) Load aggregate
                let mut project = self
                    .repository
                    .find_by_id(&project_id)
                    .await
                    .map_err(ApplicationError::from)?
                    .ok_or_else(|| ApplicationError::ProjectNotFound(project_id.clone()))?;

                // 2) Execute domain operation (may yield domain events)
                let domain_events = project
                    .analyze(self.analysis.as_ref())
                    .map_err(ApplicationError::from)?;

                // 3) Persist updated state
                self.repository
                    .save(&project)
                    .await
                    .map_err(ApplicationError::from)?;

                // 4) Publish events
                for event in domain_events {
                    self.events.publish_domain_event(event);
                }
                self.events.publish_application_event(ApplicationEvent::ProjectAnalysisCompleted {
                    project_id: project.id().to_string(),
                });

                // 5) Map to DTO
                Ok(AnalysisResultDto::from_domain(&project))
            })
            .await
    }

    /// List all projects use case.
    pub async fn list_projects(&self) -> Result<Vec<ProjectSummaryDto>, ApplicationError> {
        let projects = self
            .repository
            .list_all()
            .await
            .map_err(ApplicationError::from)?;

        Ok(projects
            .into_iter()
            .map(ProjectSummaryDto::from_domain)
            .collect())
    }
}
```

##### Dependencies and Ports

- `ProjectRepository` is a **domain-defined port**; application services depend on the abstraction only.
- `UnitOfWork` is an **application port** that establishes transaction boundaries; Infrastructure provides the implementation.
- `EventPublisher` is an **application port**; Infrastructure routes events to in-process handlers, queues, telemetry, etc.

##### Transaction Boundary

For multi-step operations (e.g., uniqueness check + save), `ProjectService` MUST execute the workflow within `UnitOfWork::run` so Infrastructure can provide atomic commit/rollback.

```rust
// crates/ricecoder-application/src/ports.rs

use async_trait::async_trait;
use std::future::Future;

use crate::errors::ApplicationError;

#[async_trait]
pub trait UnitOfWork: Send + Sync {
    async fn run<T, F, Fut>(&self, f: F) -> Result<T, ApplicationError>
    where
        T: Send,
        F: Send + FnOnce() -> Fut,
        Fut: Send + Future<Output = Result<T, ApplicationError>>;
}
```

##### Data Transfer Objects (DTOs)

DTOs capture application-facing representations and SHOULD avoid leaking domain internals.

```rust
// crates/ricecoder-application/src/dto.rs

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectCommand {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResultDto {
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummaryDto {
    pub id: String,
    pub name: String,
    pub path: String,
}

impl ProjectSummaryDto {
    pub fn from_domain(project: ricecoder_domain::aggregates::Project) -> Self {
        Self {
            id: project.id().to_string(),
            name: project.name().to_string(),
            path: project.path().to_string(),
        }
    }
}

impl AnalysisResultDto {
    pub fn from_domain(project: &ricecoder_domain::aggregates::Project) -> Self {
        Self {
            summary: project.analysis_summary().unwrap_or_default().to_string(),
        }
    }
}
```

##### Application Events and Publication

Application events represent **use-case-level** facts (not internal domain state changes).

```rust
// crates/ricecoder-application/src/events.rs

#[derive(Debug, Clone)]
pub enum ApplicationEvent {
    ProjectCreated {
        project_id: String,
        name: String,
    },

    ProjectAnalysisCompleted {
        project_id: String,
    },
}

pub trait EventPublisher: Send + Sync {
    fn publish_domain_event(&self, event: ricecoder_domain::events::DomainEvent);
    fn publish_application_event(&self, event: ApplicationEvent);
}
```

##### Error Mapping

Application errors:
- Provide context for API/UI (e.g., which project id/name failed)
- Encapsulate domain errors without leaking internal details

```rust
// crates/ricecoder-application/src/errors.rs

#[derive(Debug, thiserror::Error)]
pub enum ApplicationError {
    #[error("validation failed: {0}")]
    ValidationFailed(String),

    #[error("project already exists: {0}")]
    ProjectAlreadyExists(String),

    #[error("project not found: {0}")]
    ProjectNotFound(String),

    #[error("domain error: {0}")]
    Domain(String),

    #[error("persistence error: {0}")]
    Persistence(String),
}

impl From<ricecoder_domain::errors::DomainError> for ApplicationError {
    fn from(err: ricecoder_domain::errors::DomainError) -> Self {
        ApplicationError::Domain(err.to_string())
    }
}

impl From<ricecoder_domain::errors::RepositoryError> for ApplicationError {
    fn from(err: ricecoder_domain::errors::RepositoryError) -> Self {
        ApplicationError::Persistence(err.to_string())
    }
}
```

---

> **Navigation**: [Previous: Domain Layer](spec-02-domain-layer.md) | [Index](spec.md) | [Next: Infrastructure Layer](spec-04-infrastructure-layer.md) | [Appendix](spec-appendix.md)
