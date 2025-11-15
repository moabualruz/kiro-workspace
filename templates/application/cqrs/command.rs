use crate::domain::entities::{{entity_name}}::{{EntityName}};
use crate::domain::repositories::{{repository_name}}::{{RepositoryName}};
use crate::domain::value_objects::{{id_type}}::{{IdType}};
use crate::domain::events::DomainEvent;
use std::sync::Arc;

/// {{CommandName}} command
/// 
/// Represents the intent to {{command_name}}.
/// Commands are immutable and represent user intentions.
#[derive(Debug, Clone)]
pub struct {{CommandName}}Command {
    pub {{field_1}}: String,
    pub {{field_2}}: String,
    // Add more command fields as needed
}

/// Event bus trait
#[async_trait::async_trait]
pub trait EventBus: Send + Sync {
    async fn publish(&self, event: Box<dyn DomainEvent>) -> Result<(), EventBusError>;
}

/// {{CommandName}} command handler
/// 
/// Executes the {{command_name}} command by coordinating domain entities and repositories.
pub struct {{CommandName}}CommandHandler {
    {{repository_name}}: Arc<dyn {{RepositoryName}}>,
    event_bus: Arc<dyn EventBus>,
    // Inject additional repositories or domain services here
}

impl {{CommandName}}CommandHandler {
    pub fn new(
        {{repository_name}}: Arc<dyn {{RepositoryName}}>,
        event_bus: Arc<dyn EventBus>,
    ) -> Self {
        Self {
            {{repository_name}},
            event_bus,
        }
    }

    /// Handles the {{command_name}} command
    pub async fn handle(&self, command: {{CommandName}}Command) -> Result<(), CommandError> {
        // 1. Validate command
        self.validate(&command)?;

        // 2. Check business rules
        self.check_business_rules(&command).await?;

        // 3. Create or retrieve domain entity
        let mut {{entity_name}} = self.create_or_retrieve_{{entity_name}}(&command).await?;

        // 4. Execute business logic (in entity)
        // {{entity_name}}.some_business_method()?;

        // 5. Persist entity
        self.{{repository_name}}.save(&{{entity_name}}).await
            .map_err(|e| CommandError::RepositoryError(e.to_string()))?;

        // 6. Publish domain events
        self.publish_domain_events(&mut {{entity_name}}).await?;

        Ok(())
    }

    fn validate(&self, command: &{{CommandName}}Command) -> Result<(), CommandError> {
        if command.{{field_1}}.trim().is_empty() {
            return Err(CommandError::ValidationError("{{Field1}} is required".to_string()));
        }
        if command.{{field_2}}.trim().is_empty() {
            return Err(CommandError::ValidationError("{{Field2}} is required".to_string()));
        }
        Ok(())
    }

    async fn check_business_rules(&self, command: &{{CommandName}}Command) -> Result<(), CommandError> {
        // Example: Check if entity already exists
        // let existing = self.{{repository_name}}.find_by_{{field_1}}(&command.{{field_1}}).await
        //     .map_err(|e| CommandError::RepositoryError(e.to_string()))?;
        // if existing.is_some() {
        //     return Err(CommandError::ConflictError("{{EntityName}} with this {{field_1}} already exists".to_string()));
        // }
        Ok(())
    }

    async fn create_or_retrieve_{{entity_name}}(&self, command: &{{CommandName}}Command) -> Result<{{EntityName}}, CommandError> {
        // Example: Create new entity
        let {{entity_name}} = {{EntityName}}::new(
            {{IdType}}::generate(),
            command.{{field_1}}.clone(),
            command.{{field_2}}.clone(),
        ).map_err(|e| CommandError::DomainError(e.to_string()))?;

        Ok({{entity_name}})
    }

    async fn publish_domain_events(&self, {{entity_name}}: &mut {{EntityName}}) -> Result<(), CommandError> {
        let events = {{entity_name}}.get_domain_events();
        for event in events {
            self.event_bus.publish(event).await
                .map_err(|e| CommandError::EventPublishError(e.to_string()))?;
        }
        {{entity_name}}.clear_domain_events();
        Ok(())
    }
}

/// Command error type
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Conflict error: {0}")]
    ConflictError(String),

    #[error("Not found error: {0}")]
    NotFoundError(String),

    #[error("Domain error: {0}")]
    DomainError(String),

    #[error("Repository error: {0}")]
    RepositoryError(String),

    #[error("Event publish error: {0}")]
    EventPublishError(String),
}

/// Event bus error type
#[derive(Debug, thiserror::Error)]
#[error("Event bus error: {0}")]
pub struct EventBusError(pub String);
