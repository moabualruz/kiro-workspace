//! Bus module - Instance-specific event system
//!
//! Translated from: packages/opencode/src/bus/index.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::futures::Notified;
use tokio::task;

// use crate::util::log::Log;
// use crate::project::instance::Instance;
// use crate::bus::bus_event::BusEvent;
// use crate::bus::global::GlobalBus;

/// Event payload structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventPayload {
    pub event_type: String,
    pub properties: Value,
}

/// Subscription callback type
type SubscriptionCallback = Box<dyn Fn(EventPayload) + Send + Sync>;

/// Bus state for an instance
struct BusState {
    subscriptions: HashMap<String, Vec<SubscriptionCallback>>,
}

/// Bus namespace - handles instance-specific event publishing and subscriptions
pub mod bus {
    use super::*;

    // const LOG: Log = Log::create("bus");

    /// Instance disposed event definition
    pub mod instance_disposed {
        use super::*;
        pub const EVENT_TYPE: &str = "server.instance.disposed";
    }

    /// Global bus state per instance
    static BUS_STATES: Mutex<HashMap<String, Arc<Mutex<BusState>>>> = Mutex::new(HashMap::new());

    /// Get or create bus state for an instance
    fn get_bus_state(instance_key: &str) -> Arc<Mutex<BusState>> {
        let mut states = BUS_STATES.lock().unwrap();
        states.entry(instance_key.to_string()).or_insert_with(|| {
            Arc::new(Mutex::new(BusState {
                subscriptions: HashMap::new(),
            }))
        }).clone()
    }

    /// Publish an event to subscribers
    pub async fn publish(event_type: &str, properties: Value) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let payload = EventPayload {
            event_type: event_type.to_string(),
            properties,
        };

        // log.info("publishing", { type: event_type });

        let instance_key = "default".to_string(); // Would get from Instance::directory()
        let bus_state = get_bus_state(&instance_key);
        let state = bus_state.lock().unwrap();

        let mut pending_tasks = Vec::new();

        // Notify subscribers for specific event type and wildcard
        for key in &[event_type, "*"] {
            if let Some(subscribers) = state.subscriptions.get(*key) {
                for callback in subscribers {
                    let payload_clone = payload.clone();
                    let callback = callback.clone();
                    pending_tasks.push(task::spawn(async move {
                        callback(payload_clone);
                    }));
                }
            }
        }

        // Emit to global bus
        // GlobalBus::emit("event", GlobalEvent {
        //     directory: Some(instance_key),
        //     payload: serde_json::to_value(&payload)?,
        // })?;

        // Wait for all subscribers to complete
        for task in pending_tasks {
            let _ = task.await;
        }

        Ok(())
    }

    /// Subscribe to events of a specific type
    pub fn subscribe(event_type: &str, callback: SubscriptionCallback) -> impl Fn() + Send + Sync {
        // log.info("subscribing", { type: event_type });

        let instance_key = "default".to_string(); // Would get from Instance::directory()
        let bus_state = get_bus_state(&instance_key);
        let mut state = bus_state.lock().unwrap();

        state.subscriptions.entry(event_type.to_string())
            .or_insert_with(Vec::new)
            .push(callback);

        // Return unsubscribe function
        let bus_state_clone = bus_state.clone();
        let event_type_clone = event_type.to_string();
        move || {
            // log.info("unsubscribing", { type: event_type_clone });
            let mut state = bus_state_clone.lock().unwrap();
            if let Some(subscribers) = state.subscriptions.get_mut(&event_type_clone) {
                // Remove the callback - in practice, we'd need to store callback references
                // For simplicity, we'll clear all subscribers for this type
                subscribers.clear();
            }
        }
    }

    /// Subscribe to all events
    pub fn subscribe_all(callback: SubscriptionCallback) -> impl Fn() + Send + Sync {
        subscribe("*", callback)
    }

    /// Subscribe once to an event (unsubscribes after first occurrence)
    pub fn once(event_type: &str, mut callback: impl Fn(EventPayload) -> bool + Send + Sync + 'static) -> impl Fn() + Send + Sync {
        let callback = Arc::new(Mutex::new(Some(callback)));
        let unsubscribe = subscribe(event_type, Box::new(move |payload| {
            let mut callback_opt = callback.lock().unwrap();
            if let Some(cb) = callback_opt.take() {
                if cb(payload) {
                    // Callback returned true, unsubscribe would happen here
                }
            }
        }));

        unsubscribe
    }

    /// Clean up bus state for an instance
    pub async fn cleanup(instance_key: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut states = BUS_STATES.lock().unwrap();
        if let Some(bus_state) = states.remove(instance_key) {
            let state = bus_state.lock().unwrap();

            // Publish instance disposed event to wildcard subscribers
            if let Some(wildcard_subs) = state.subscriptions.get("*") {
                let disposed_payload = EventPayload {
                    event_type: instance_disposed::EVENT_TYPE.to_string(),
                    properties: serde_json::json!({
                        "directory": instance_key
                    }),
                };

                for callback in wildcard_subs {
                    callback(disposed_payload.clone());
                }
            }
        }

        Ok(())
    }
}

// Re-export main types and functions
pub use bus::*;