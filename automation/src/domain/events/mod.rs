//! Domain events - Events representing significant business occurrences.
//!
//! This module contains domain events that represent significant business occurrences.
//! Domain events are used to communicate state changes and trigger side effects.
//!
//! # Principles
//!
//! - Domain events represent past occurrences (immutable)
//! - Domain events include metadata (timestamp, aggregate ID)
//! - Domain events are published by aggregates
//! - Domain events trigger application-level side effects

pub mod domain_event;
pub mod event_type_registry;
pub mod integration_events;
pub mod project_events;
pub mod system_events;
pub mod template_events;
pub mod workspace_events;

pub use domain_event::DomainEvent;
pub use event_type_registry::{EventSchema, EventTypeRegistry};
pub use integration_events::{
    ExternalApiCalledEvent, IntegrationFailedEvent, IntegrationSucceededEvent, WebhookReceivedEvent,
};
pub use project_events::{ProjectCreatedEvent, ProjectDeletedEvent, ProjectUpdatedEvent};
pub use system_events::{
    ConfigurationChangedEvent, HealthCheckEvent, SystemShutdownEvent, SystemStartedEvent,
};
pub use template_events::{TemplateCreatedEvent, TemplateDeletedEvent, TemplateUpdatedEvent};
pub use workspace_events::{WorkspaceCreatedEvent, WorkspaceDeletedEvent, WorkspaceUpdatedEvent};
