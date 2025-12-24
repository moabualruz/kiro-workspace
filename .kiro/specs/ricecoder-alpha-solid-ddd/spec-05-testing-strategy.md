# Section 5: Testing Strategy

**Version**: 1.0.0  
**Last Updated**: 2025-12-24

> **Navigation**: [Previous: Infrastructure Layer](spec-04-infrastructure-layer.md) | [Index](spec.md) | [Next: Success Criteria](spec-06-success-criteria.md) | [Appendix](spec-appendix.md)

---

## 5. Testing Strategy

### 5.1 Testability Requirements

#### Requirements

**User Story**: As a developer, I want 100% testable code through DI and clean architecture.

**Acceptance Criteria**:

1. ALL Services SHALL be mockable via trait objects
2. UNIT Tests SHALL NOT require database or network access
3. INTEGRATION Tests SHALL use test doubles from DI container
4. THE System SHALL achieve >= 85% code coverage for domain and application layers
5. ALL Public APIs SHALL have integration tests
6. ALL Domain invariants SHALL have property-based tests
7. THE Test suite SHALL complete in < 5 minutes

#### Design

**Unit Testing (Domain Layer)**:

```rust
// crates/ricecoder-domain/src/aggregates/project.rs

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    
    #[test]
    fn test_project_creation_with_valid_data() {
        let name = ProjectName::new("test-project".to_string()).unwrap();
        let path = ProjectPath::new("/tmp/test".to_string()).unwrap();
        let metadata = ProjectMetadata::default();
        
        let (project, events) = Project::create(name.clone(), path, metadata).unwrap();
        
        assert_eq!(project.name(), &name);
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], DomainEvent::ProjectCreated { .. }));
    }
    
    #[test]
    fn test_project_rename_with_same_name_fails() {
        let name = ProjectName::new("test".to_string()).unwrap();
        let path = ProjectPath::new("/tmp/test".to_string()).unwrap();
        let (mut project, _) = Project::create(name.clone(), path, ProjectMetadata::default()).unwrap();
        
        let result = project.rename(name);
        assert!(result.is_err());
    }
    
    // Property-based tests
    proptest! {
        #[test]
        fn test_project_id_roundtrip(uuid in any::<Uuid>()) {
            let id = ProjectId::from_uuid(uuid);
            let serialized = id.as_str();
            let deserialized = ProjectId::from_string(&serialized).unwrap();
            prop_assert_eq!(id, deserialized);
        }
        
        #[test]
        fn test_project_name_rejects_invalid_chars(
            s in "[^a-zA-Z0-9\\-_ ]{1,100}"
        ) {
            let result = ProjectName::new(s);
            prop_assert!(result.is_err());
        }
    }
}
```

**Integration Testing (Application Layer)**:

```rust
// crates/ricecoder-application/tests/integration_tests.rs

use ricecoder_application::services::ProjectService;
use ricecoder_application::dto::CreateProjectCommand;
use ricecoder_domain::repositories::ProjectRepository;
use ricecoder_persistence::repositories::InMemoryProjectRepository;

#[tokio::test]
async fn test_create_project_workflow() {
    // Arrange: Setup DI container with test doubles
    let mut container = ServiceContainer::new();
    
    // Use in-memory SurrealDB (no disk persistence required)
    let db = Surreal::new::<surrealdb::engine::local::Mem>(()).await.unwrap();
    db.use_ns("test").use_db("test").await.unwrap();
    
    container.register_singleton(
        Arc::new(SurrealProjectRepository::new_with_db(db)) 
            as Arc<dyn ProjectRepository>
    );
    
    container.register_singleton(
        Arc::new(MockValidationService::new()) as Arc<dyn ValidationService>
    );
    
    container.register_singleton(
        Arc::new(MockAnalysisService::new()) as Arc<dyn AnalysisService>
    );
    
    container.register_singleton(
        Arc::new(MockEventPublisher::new()) as Arc<dyn EventPublisher>
    );
    
    let service = container.resolve::<ProjectService>().unwrap();
    
    // Act
    let cmd = CreateProjectCommand {
        name: "integration-test".to_string(),
        path: "/tmp/test".to_string(),
    };
    
    let result = service.create_project(cmd).await;
    
    // Assert
    assert!(result.is_ok());
    let project_id = result.unwrap();
    
    // Verify project was persisted
    let projects = service.list_projects().await.unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].id, project_id.as_str());
}
```

**Mock Implementations**:

```rust
// crates/ricecoder-domain/src/repositories/mocks.rs

#[cfg(test)]
pub struct MockProjectRepository {
    projects: Arc<RwLock<HashMap<ProjectId, Project>>>,
}

#[cfg(test)]
impl MockProjectRepository {
    pub fn new() -> Self {
        Self {
            projects: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[cfg(test)]
#[async_trait]
impl ProjectRepository for MockProjectRepository {
    async fn save(&self, project: &Project) -> Result<(), RepositoryError> {
        let mut projects = self.projects.write().await;
        projects.insert(project.id().clone(), project.clone());
        Ok(())
    }
    
    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, RepositoryError> {
        let projects = self.projects.read().await;
        Ok(projects.get(id).cloned())
    }
    
    // ... other methods
}
```

---

> **Navigation**: [Previous: Infrastructure Layer](spec-04-infrastructure-layer.md) | [Index](spec.md) | [Next: Success Criteria](spec-06-success-criteria.md) | [Appendix](spec-appendix.md)
