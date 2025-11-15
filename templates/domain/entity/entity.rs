use chrono::{DateTime, Utc};
use std::fmt;

use crate::domain::value_objects::{{IdType}};
use crate::domain::events::DomainEvent;

/// {{EntityName}} entity
/// 
/// Represents a {{EntityName}} in the domain with unique identity and business logic.
#[derive(Debug, Clone)]
pub struct {{EntityName}} {
    id: {{IdType}},
    {{property1}}: {{property1Type}},
    {{property2}}: {{property2Type}},
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    domain_events: Vec<Box<dyn DomainEvent>>,
}

impl {{EntityName}} {
    /// Creates a new {{EntityName}} entity
    pub fn new(
        id: {{IdType}},
        {{property1}}: {{property1Type}},
        {{property2}}: {{property2Type}},
    ) -> Result<Self, String> {
        let now = Utc::now();
        let entity = Self {
            id,
            {{property1}},
            {{property2}},
            created_at: now,
            updated_at: now,
            domain_events: Vec::new(),
        };
        
        entity.validate()?;
        Ok(entity)
    }

    /// Validates the entity's invariants
    fn validate(&self) -> Result<(), String> {
        if self.{{property1}}.is_empty() {
            return Err("{{Property1}} cannot be empty".to_string());
        }
        // Add more validation rules here
        Ok(())
    }

    /// Gets the entity ID
    pub fn id(&self) -> &{{IdType}} {
        &self.id
    }

    /// Gets {{property1}}
    pub fn {{property1}}(&self) -> &{{property1Type}} {
        &self.{{property1}}
    }

    /// Gets {{property2}}
    pub fn {{property2}}(&self) -> &{{property2Type}} {
        &self.{{property2}}
    }

    /// Gets created at timestamp
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    /// Gets updated at timestamp
    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    /// Example business logic method
    /// Updates {{property1}} and emits a domain event
    pub fn update_{{property1}}(&mut self, new_{{property1}}: {{property1Type}}) -> Result<(), String> {
        if new_{{property1}}.is_empty() {
            return Err("{{Property1}} cannot be empty".to_string());
        }

        self.{{property1}} = new_{{property1}}.clone();
        self.updated_at = Utc::now();

        // Emit domain event
        self.add_domain_event(Box::new({{EntityName}}{{Property1}}Updated {
            {{entity_name}}_id: self.id.clone(),
            new_{{property1}},
            occurred_at: self.updated_at,
        }));

        Ok(())
    }

    /// Example business logic method
    /// Updates {{property2}} and emits a domain event
    pub fn update_{{property2}}(&mut self, new_{{property2}}: {{property2Type}}) {
        self.{{property2}} = new_{{property2}}.clone();
        self.updated_at = Utc::now();

        // Emit domain event
        self.add_domain_event(Box::new({{EntityName}}{{Property2}}Updated {
            {{entity_name}}_id: self.id.clone(),
            new_{{property2}},
            occurred_at: self.updated_at,
        }));
    }

    /// Adds a domain event to the entity
    fn add_domain_event(&mut self, event: Box<dyn DomainEvent>) {
        self.domain_events.push(event);
    }

    /// Gets all domain events
    pub fn domain_events(&self) -> &[Box<dyn DomainEvent>] {
        &self.domain_events
    }

    /// Clears all domain events
    pub fn clear_domain_events(&mut self) {
        self.domain_events.clear();
    }
}

/// Equality is based on identity (ID), not attributes
impl PartialEq for {{EntityName}} {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for {{EntityName}} {}

impl fmt::Display for {{EntityName}} {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{{EntityName}}(id={:?}, {{property1}}={:?}, {{property2}}={:?})",
            self.id, self.{{property1}}, self.{{property2}}
        )
    }
}

// Domain Events
#[derive(Debug, Clone)]
pub struct {{EntityName}}{{Property1}}Updated {
    pub {{entity_name}}_id: {{IdType}},
    pub new_{{property1}}: {{property1Type}},
    pub occurred_at: DateTime<Utc>,
}

impl DomainEvent for {{EntityName}}{{Property1}}Updated {
    fn event_type(&self) -> &str {
        "{{EntityName}}{{Property1}}Updated"
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }
}

#[derive(Debug, Clone)]
pub struct {{EntityName}}{{Property2}}Updated {
    pub {{entity_name}}_id: {{IdType}},
    pub new_{{property2}}: {{property2Type}},
    pub occurred_at: DateTime<Utc>,
}

impl DomainEvent for {{EntityName}}{{Property2}}Updated {
    fn event_type(&self) -> &str {
        "{{EntityName}}{{Property2}}Updated"
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        self.occurred_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_{{entity_name}}() {
        let id = {{IdType}}::new();
        let {{property1}} = "test_{{property1}}".to_string();
        let {{property2}} = "test_{{property2}}".to_string();

        let {{entity_name}} = {{EntityName}}::new(id.clone(), {{property1}}.clone(), {{property2}}.clone());
        assert!({{entity_name}}.is_ok());

        let {{entity_name}} = {{entity_name}}.unwrap();
        assert_eq!({{entity_name}}.id(), &id);
        assert_eq!({{entity_name}}.{{property1}}(), &{{property1}});
        assert_eq!({{entity_name}}.{{property2}}(), &{{property2}});
    }

    #[test]
    fn test_update_{{property1}}() {
        let id = {{IdType}}::new();
        let mut {{entity_name}} = {{EntityName}}::new(
            id,
            "initial_{{property1}}".to_string(),
            "test_{{property2}}".to_string(),
        ).unwrap();

        let new_{{property1}} = "updated_{{property1}}".to_string();
        let result = {{entity_name}}.update_{{property1}}(new_{{property1}}.clone());
        assert!(result.is_ok());
        assert_eq!({{entity_name}}.{{property1}}(), &new_{{property1}});
        assert_eq!({{entity_name}}.domain_events().len(), 1);
    }

    #[test]
    fn test_equality_by_id() {
        let id = {{IdType}}::new();
        let {{entity_name}}1 = {{EntityName}}::new(
            id.clone(),
            "{{property1}}_1".to_string(),
            "{{property2}}_1".to_string(),
        ).unwrap();
        let {{entity_name}}2 = {{EntityName}}::new(
            id,
            "{{property1}}_2".to_string(),
            "{{property2}}_2".to_string(),
        ).unwrap();

        assert_eq!({{entity_name}}1, {{entity_name}}2);
    }
}
