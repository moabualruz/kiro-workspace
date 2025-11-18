//! Event Proposal Generator
//!
//! Generates event proposals from domain analysis.
//! Implements interactive event discovery with trigger and consequence management.

use super::domain_discovery::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Event proposal generator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventProposalGenerator {
    /// Proposed events
    pub events: HashMap<String, ProposedEvent>,
    /// Event dependencies
    pub dependencies: Vec<EventDependency>,
    /// Generation statistics
    pub statistics: EventGenerationStatistics,
}

/// Event dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventDependency {
    /// Source event
    pub source_event: String,
    /// Target event
    pub target_event: String,
    /// Dependency type
    pub dependency_type: DependencyType,
}

/// Dependency type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DependencyType {
    /// Target event is triggered by source event
    TriggeredBy,
    /// Target event is a consequence of source event
    ConsequenceOf,
    /// Events are related
    Related,
}

impl std::fmt::Display for DependencyType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DependencyType::TriggeredBy => write!(f, "triggered_by"),
            DependencyType::ConsequenceOf => write!(f, "consequence_of"),
            DependencyType::Related => write!(f, "related"),
        }
    }
}

/// Event generation statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventGenerationStatistics {
    /// Number of events proposed
    pub events_proposed: usize,
    /// Number of dependencies identified
    pub dependencies_identified: usize,
    /// Average confidence
    pub average_confidence: f64,
}

impl EventProposalGenerator {
    /// Create a new event proposal generator
    pub fn new() -> Self {
        EventProposalGenerator {
            events: HashMap::new(),
            dependencies: Vec::new(),
            statistics: EventGenerationStatistics {
                events_proposed: 0,
                dependencies_identified: 0,
                average_confidence: 0.0,
            },
        }
    }

    /// Propose an event
    pub fn propose_event(&mut self, event: ProposedEvent) -> DomainDiscoveryResult<()> {
        if event.name.is_empty() {
            return Err(DomainDiscoveryError::InvalidTerm(
                "Event name cannot be empty".to_string(),
            ));
        }

        self.events.insert(event.name.clone(), event);
        self.statistics.events_proposed += 1;
        self.update_average_confidence();
        Ok(())
    }

    /// Get a proposed event
    pub fn get_event(&self, name: &str) -> Option<&ProposedEvent> {
        self.events.get(name)
    }

    /// Update a proposed event
    pub fn update_event(&mut self, event: ProposedEvent) -> DomainDiscoveryResult<()> {
        if !self.events.contains_key(&event.name) {
            return Err(DomainDiscoveryError::EventNotFound(event.name.clone()));
        }

        self.events.insert(event.name.clone(), event);
        self.update_average_confidence();
        Ok(())
    }

    /// Add payload field to event
    pub fn add_payload_field(
        &mut self,
        event_name: &str,
        field: EventPayloadField,
    ) -> DomainDiscoveryResult<()> {
        if let Some(event) = self.events.get_mut(event_name) {
            event.add_payload_field(field);
            Ok(())
        } else {
            Err(DomainDiscoveryError::EventNotFound(event_name.to_string()))
        }
    }

    /// Add trigger to event
    pub fn add_trigger(&mut self, event_name: &str, trigger: String) -> DomainDiscoveryResult<()> {
        if let Some(event) = self.events.get_mut(event_name) {
            event.add_trigger(trigger);
            Ok(())
        } else {
            Err(DomainDiscoveryError::EventNotFound(event_name.to_string()))
        }
    }

    /// Add consequence to event
    pub fn add_consequence(
        &mut self,
        event_name: &str,
        consequence: String,
    ) -> DomainDiscoveryResult<()> {
        if let Some(event) = self.events.get_mut(event_name) {
            event.add_consequence(consequence);
            Ok(())
        } else {
            Err(DomainDiscoveryError::EventNotFound(event_name.to_string()))
        }
    }

    /// Add event dependency
    pub fn add_dependency(
        &mut self,
        source_event: String,
        target_event: String,
        dependency_type: DependencyType,
    ) -> DomainDiscoveryResult<()> {
        if !self.events.contains_key(&source_event) {
            return Err(DomainDiscoveryError::EventNotFound(source_event));
        }

        if !self.events.contains_key(&target_event) {
            return Err(DomainDiscoveryError::EventNotFound(target_event));
        }

        let dependency = EventDependency {
            source_event,
            target_event,
            dependency_type,
        };

        self.dependencies.push(dependency);
        self.statistics.dependencies_identified += 1;
        Ok(())
    }

    /// Validate event dependencies
    pub fn validate_dependencies(&self) -> Vec<EventValidationIssue> {
        let mut issues = Vec::new();

        for dep in &self.dependencies {
            // Check for circular dependencies
            if self.has_circular_dependency(&dep.source_event, &dep.target_event) {
                issues.push(EventValidationIssue {
                    event: dep.source_event.clone(),
                    issue_type: EventIssueType::CircularDependency,
                    message: format!(
                        "Circular dependency between '{}' and '{}'",
                        dep.source_event, dep.target_event
                    ),
                });
            }
        }

        issues
    }

    /// Check for circular dependencies
    fn has_circular_dependency(&self, source: &str, target: &str) -> bool {
        // Simple check: if target has a dependency back to source
        for dep in &self.dependencies {
            if dep.source_event == target && dep.target_event == source {
                return true;
            }
        }
        false
    }

    /// Get all proposed events
    pub fn get_all_events(&self) -> Vec<&ProposedEvent> {
        self.events.values().collect()
    }

    /// Get all dependencies
    pub fn get_all_dependencies(&self) -> &[EventDependency] {
        &self.dependencies
    }

    /// Get events for aggregate
    pub fn get_events_for_aggregate(&self, aggregate: &str) -> Vec<&ProposedEvent> {
        self.events
            .values()
            .filter(|e| e.aggregate == aggregate)
            .collect()
    }

    /// Generate event summary
    pub fn generate_summary(&self) -> EventGenerationSummary {
        EventGenerationSummary {
            total_events: self.events.len(),
            total_payload_fields: self.events.values().map(|e| e.payload.len()).sum(),
            total_triggers: self.events.values().map(|e| e.triggers.len()).sum(),
            total_consequences: self.events.values().map(|e| e.consequences.len()).sum(),
            total_dependencies: self.dependencies.len(),
            average_confidence: self.statistics.average_confidence,
            validation_issues: self.validate_dependencies().len(),
        }
    }

    /// Export events as YAML
    pub fn to_yaml(&self) -> DomainDiscoveryResult<String> {
        let events_data = serde_yaml::to_string(&self.events)
            .map_err(|e| DomainDiscoveryError::ParseError(e.to_string()))?;
        Ok(events_data)
    }

    /// Export events as Markdown
    pub fn to_markdown(&self) -> String {
        let mut markdown = String::from("# Proposed Events\n\n");

        for event in self.get_all_events() {
            markdown.push_str(&format!("## {}\n\n", event.name));
            markdown.push_str(&format!("**Description**: {}\n\n", event.description));
            markdown.push_str(&format!("**Aggregate**: {}\n\n", event.aggregate));
            markdown.push_str(&format!(
                "**Confidence**: {:.0}%\n\n",
                event.confidence * 100.0
            ));

            if !event.payload.is_empty() {
                markdown.push_str("### Payload\n\n");
                for field in &event.payload {
                    markdown.push_str(&format!("- **{}** ({})\n", field.name, field.field_type));
                    if let Some(desc) = &field.description {
                        markdown.push_str(&format!("  - {}\n", desc));
                    }
                }
                markdown.push_str("\n");
            }

            if !event.triggers.is_empty() {
                markdown.push_str("### Triggers\n\n");
                for trigger in &event.triggers {
                    markdown.push_str(&format!("- {}\n", trigger));
                }
                markdown.push_str("\n");
            }

            if !event.consequences.is_empty() {
                markdown.push_str("### Consequences\n\n");
                for consequence in &event.consequences {
                    markdown.push_str(&format!("- {}\n", consequence));
                }
                markdown.push_str("\n");
            }
        }

        markdown
    }

    /// Update average confidence
    fn update_average_confidence(&mut self) {
        if self.events.is_empty() {
            self.statistics.average_confidence = 0.0;
        } else {
            let total: f64 = self.events.values().map(|e| e.confidence).sum();
            self.statistics.average_confidence = total / self.events.len() as f64;
        }
    }

    /// Get statistics
    pub fn get_statistics(&self) -> &EventGenerationStatistics {
        &self.statistics
    }
}

/// Event validation issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventValidationIssue {
    /// Event with the issue
    pub event: String,
    /// Issue type
    pub issue_type: EventIssueType,
    /// Issue message
    pub message: String,
}

/// Event issue type
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EventIssueType {
    /// Circular dependency
    CircularDependency,
    /// Missing payload
    MissingPayload,
    /// Missing triggers
    MissingTriggers,
    /// Missing consequences
    MissingConsequences,
}

/// Event generation summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventGenerationSummary {
    /// Total events proposed
    pub total_events: usize,
    /// Total payload fields
    pub total_payload_fields: usize,
    /// Total triggers
    pub total_triggers: usize,
    /// Total consequences
    pub total_consequences: usize,
    /// Total dependencies
    pub total_dependencies: usize,
    /// Average confidence
    pub average_confidence: f64,
    /// Number of validation issues
    pub validation_issues: usize,
}

impl Default for EventProposalGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generator_creation() {
        let generator = EventProposalGenerator::new();
        assert_eq!(generator.events.len(), 0);
        assert_eq!(generator.dependencies.len(), 0);
    }

    #[test]
    fn test_propose_event() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );

        generator.propose_event(event).unwrap();
        assert_eq!(generator.events.len(), 1);
        assert_eq!(generator.statistics.events_proposed, 1);
    }

    #[test]
    fn test_add_payload_field() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        generator.propose_event(event).unwrap();

        let field = EventPayloadField::new("order_id".to_string(), "UUID".to_string());
        generator.add_payload_field("OrderCreated", field).unwrap();

        let updated = generator.get_event("OrderCreated").unwrap();
        assert_eq!(updated.payload.len(), 1);
    }

    #[test]
    fn test_add_trigger() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        generator.propose_event(event).unwrap();

        generator
            .add_trigger("OrderCreated", "Customer submits order".to_string())
            .unwrap();

        let updated = generator.get_event("OrderCreated").unwrap();
        assert_eq!(updated.triggers.len(), 1);
    }

    #[test]
    fn test_add_consequence() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        generator.propose_event(event).unwrap();

        generator
            .add_consequence("OrderCreated", "Order status set to PENDING".to_string())
            .unwrap();

        let updated = generator.get_event("OrderCreated").unwrap();
        assert_eq!(updated.consequences.len(), 1);
    }

    #[test]
    fn test_add_dependency() {
        let mut generator = EventProposalGenerator::new();
        let event1 = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        let event2 = ProposedEvent::new(
            "PaymentProcessed".to_string(),
            "Payment processed".to_string(),
            "Payment".to_string(),
        );

        generator.propose_event(event1).unwrap();
        generator.propose_event(event2).unwrap();

        generator
            .add_dependency(
                "OrderCreated".to_string(),
                "PaymentProcessed".to_string(),
                DependencyType::TriggeredBy,
            )
            .unwrap();

        assert_eq!(generator.dependencies.len(), 1);
    }

    #[test]
    fn test_to_markdown() {
        let mut generator = EventProposalGenerator::new();
        let mut event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        event.add_payload_field(EventPayloadField::new(
            "order_id".to_string(),
            "UUID".to_string(),
        ));

        generator.propose_event(event).unwrap();

        let markdown = generator.to_markdown();
        assert!(markdown.contains("# Proposed Events"));
        assert!(markdown.contains("## OrderCreated"));
        assert!(markdown.contains("### Payload"));
    }

    #[test]
    fn test_generate_summary() {
        let mut generator = EventProposalGenerator::new();
        let event = ProposedEvent::new(
            "OrderCreated".to_string(),
            "Order created".to_string(),
            "Order".to_string(),
        );
        generator.propose_event(event).unwrap();

        let summary = generator.generate_summary();
        assert_eq!(summary.total_events, 1);
    }
}
