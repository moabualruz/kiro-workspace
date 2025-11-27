//! Integration domain events
//!
//! Events representing external system interactions such as API calls,
//! webhooks, and third-party service integrations.

use super::DomainEvent;
use chrono::{DateTime, Utc};

/// Event fired when an external API is called
#[derive(Debug, Clone)]
pub struct ExternalApiCalledEvent {
    pub integration_id: String,
    pub api_name: String,
    pub endpoint: String,
    pub method: String,
    pub status_code: u16,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for ExternalApiCalledEvent {
    fn event_type(&self) -> &'static str {
        "ExternalApiCalled"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.integration_id
    }

    fn description(&self) -> String {
        format!(
            "External API called: {} {} {} (status: {}) at {}",
            self.api_name, self.method, self.endpoint, self.status_code, self.timestamp
        )
    }
}

/// Event fired when a webhook is received
#[derive(Debug, Clone)]
pub struct WebhookReceivedEvent {
    pub integration_id: String,
    pub webhook_name: String,
    pub source: String,
    pub event_type: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for WebhookReceivedEvent {
    fn event_type(&self) -> &'static str {
        "WebhookReceived"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.integration_id
    }

    fn description(&self) -> String {
        format!(
            "Webhook received: {} from {} (event: {}) at {}",
            self.webhook_name, self.source, self.event_type, self.timestamp
        )
    }
}

/// Event fired when an integration fails
#[derive(Debug, Clone)]
pub struct IntegrationFailedEvent {
    pub integration_id: String,
    pub service_name: String,
    pub error_message: String,
    pub retry_count: u32,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for IntegrationFailedEvent {
    fn event_type(&self) -> &'static str {
        "IntegrationFailed"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.integration_id
    }

    fn description(&self) -> String {
        format!(
            "Integration failed: {} - {} (retry: {}) at {}",
            self.service_name, self.error_message, self.retry_count, self.timestamp
        )
    }
}

/// Event fired when an integration succeeds
#[derive(Debug, Clone)]
pub struct IntegrationSucceededEvent {
    pub integration_id: String,
    pub service_name: String,
    pub result_summary: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for IntegrationSucceededEvent {
    fn event_type(&self) -> &'static str {
        "IntegrationSucceeded"
    }

    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    fn aggregate_id(&self) -> &str {
        &self.integration_id
    }

    fn description(&self) -> String {
        format!(
            "Integration succeeded: {} - {} at {}",
            self.service_name, self.result_summary, self.timestamp
        )
    }
}
