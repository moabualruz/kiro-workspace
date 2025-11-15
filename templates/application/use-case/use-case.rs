use crate::domain::entities::{{entity_name}}::{{EntityName}};
use crate::domain::repositories::{{repository_name}}::{{RepositoryName}};
use crate::domain::value_objects::{{id_type}}::{{IdType}};
use chrono::{DateTime, Utc};
use std::sync::Arc;

/// Input DTO for {{UseCaseName}} use case
#[derive(Debug, Clone)]
pub struct {{UseCaseName}}Input {
    pub {{input_field_1}}: String,
    pub {{input_field_2}}: String,
    // Add more input fields as needed
}

/// Output DTO for {{UseCaseName}} use case
#[derive(Debug, Clone)]
pub struct {{UseCaseName}}Output {
    pub {{output_field_1}}: String,
    pub {{output_field_2}}: String,
    pub created_at: DateTime<Utc>,
    // Add more output fields as needed
}

/// {{UseCaseName}} use case
/// 
/// Orchestrates the {{use_case_name}} operation by coordinating domain entities and repositories.
pub struct {{UseCaseName}}UseCase {
    {{repository_name}}: Arc<dyn {{RepositoryName}}>,
    // Inject additional repositories or domain services here
}

impl {{UseCaseName}}UseCase {
    /// Creates a new instance of {{UseCaseName}}UseCase
    pub fn new({{repository_name}}: Arc<dyn {{RepositoryName}}>) -> Self {
        Self {
            {{repository_name}},
        }
    }

    /// Executes the {{use_case_name}} operation
    /// 
    /// # Arguments
    /// 
    /// * `input` - The input data for the operation
    /// 
    /// # Returns
    /// 
    /// The result of the operation
    /// 
    /// # Errors
    /// 
    /// Returns `UseCaseError` if:
    /// - Input validation fails
    /// - Entity already exists (conflict)
    /// - Required entity is not found
    /// - Repository operation fails
    pub async fn execute(&self, input: {{UseCaseName}}Input) -> Result<{{UseCaseName}}Output, UseCaseError> {
        // 1. Validate input (basic validation, domain validation in entity)
        self.validate_input(&input)?;

        // 2. Check business rules (e.g., uniqueness, existence)
        self.check_business_rules(&input).await?;

        // 3. Create or retrieve domain entity
        let mut {{entity_name}} = self.create_or_retrieve_{{entity_name}}(&input).await?;

        // 4. Execute business logic (in entity)
        // {{entity_name}}.some_business_method()?;

        // 5. Persist entity
        self.{{repository_name}}.save(&{{entity_name}}).await
            .map_err(|e| UseCaseError::RepositoryError(e.to_string()))?;

        // 6. Publish domain events
        self.publish_domain_events(&mut {{entity_name}}).await?;

        // 7. Return output DTO
        Ok(self.to_output(&{{entity_name}}))
    }

    /// Validates the input data
    fn validate_input(&self, input: &{{UseCaseName}}Input) -> Result<(), UseCaseError> {
        if input.{{input_field_1}}.trim().is_empty() {
            return Err(UseCaseError::ValidationError("{{InputField1}} is required".to_string()));
        }

        if input.{{input_field_2}}.trim().is_empty() {
            return Err(UseCaseError::ValidationError("{{InputField2}} is required".to_string()));
        }

        // Add more validation rules here

        Ok(())
    }

    /// Checks business rules before creating/updating entity
    async fn check_business_rules(&self, input: &{{UseCaseName}}Input) -> Result<(), UseCaseError> {
        // Example: Check if entity already exists
        // let existing = self.{{repository_name}}.find_by_{{input_field_1}}(&input.{{input_field_1}}).await
        //     .map_err(|e| UseCaseError::RepositoryError(e.to_string()))?;
        // if existing.is_some() {
        //     return Err(UseCaseError::ConflictError("{{EntityName}} with this {{input_field_1}} already exists".to_string()));
        // }

        // Add more business rule checks here

        Ok(())
    }

    /// Creates or retrieves the domain entity
    async fn create_or_retrieve_{{entity_name}}(&self, input: &{{UseCaseName}}Input) -> Result<{{EntityName}}, UseCaseError> {
        // Example: Create new entity
        let {{entity_name}} = {{EntityName}}::new(
            {{IdType}}::generate(),
            input.{{input_field_1}}.clone(),
            input.{{input_field_2}}.clone(),
        ).map_err(|e| UseCaseError::DomainError(e.to_string()))?;

        // Example: Retrieve existing entity
        // let {{entity_name}} = self.{{repository_name}}.find_by_id(&input.id).await
        //     .map_err(|e| UseCaseError::RepositoryError(e.to_string()))?
        //     .ok_or_else(|| UseCaseError::NotFoundError(format!("{{EntityName}} {} not found", input.id)))?;

        Ok({{entity_name}})
    }

    /// Publishes domain events from the entity
    async fn publish_domain_events(&self, {{entity_name}}: &mut {{EntityName}}) -> Result<(), UseCaseError> {
        let events = {{entity_name}}.get_domain_events();
        
        for event in events {
            // Publish event to event bus
            // self.event_publisher.publish(event).await
            //     .map_err(|e| UseCaseError::EventPublishError(e.to_string()))?;
            println!("Domain event: {:?}", event);
        }
        
        {{entity_name}}.clear_domain_events();

        Ok(())
    }

    /// Converts domain entity to output DTO
    fn to_output(&self, {{entity_name}}: &{{EntityName}}) -> {{UseCaseName}}Output {
        {{UseCaseName}}Output {
            {{output_field_1}}: {{entity_name}}.id().value().to_string(),
            {{output_field_2}}: {{entity_name}}.{{input_field_1}}().clone(),
            created_at: {{entity_name}}.created_at(),
            // Map more fields as needed
        }
    }
}

/// Custom error type for use case operations
#[derive(Debug, thiserror::Error)]
pub enum UseCaseError {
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
