//! Bus Event module - Event definition and schema validation system
//!
//! Translated from: packages/opencode/src/bus/bus-event.ts

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;

// use crate::util::log::Log;

/// Event definition structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventDefinition {
    pub event_type: String,
    pub properties_schema: Value, // JSON schema for properties validation
}

/// Bus Event namespace - manages event definitions and schemas
pub mod bus_event {
    use super::*;

    // const LOG: Log = Log::create("event");

    lazy_static::lazy_static! {
        static ref REGISTRY: Mutex<HashMap<String, EventDefinition>> = Mutex::new(HashMap::new());
    }

    /// Define a new event type with its properties schema
    pub fn define(event_type: &str, properties_schema: Value) -> EventDefinition {
        let definition = EventDefinition {
            event_type: event_type.to_string(),
            properties_schema,
        };

        REGISTRY.lock().unwrap().insert(event_type.to_string(), definition.clone());
        definition
    }

    /// Get all event payloads as a discriminated union schema
    pub fn payloads() -> Value {
        let registry = REGISTRY.lock().unwrap();

        let variants: Vec<Value> = registry.iter().map(|(event_type, def)| {
            json!({
                "type": event_type,
                "properties": def.properties_schema
            })
        }).collect();

        json!({
            "type": "discriminated_union",
            "discriminator": "type",
            "variants": variants
        })
    }

    /// Get a specific event definition
    pub fn get(event_type: &str) -> Option<EventDefinition> {
        REGISTRY.lock().unwrap().get(event_type).cloned()
    }

    /// Check if an event type is registered
    pub fn is_registered(event_type: &str) -> bool {
        REGISTRY.lock().unwrap().contains_key(event_type)
    }
}

// Re-export main types and functions
pub use bus_event::*;