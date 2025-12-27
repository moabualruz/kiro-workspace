//! State module - Instance state management
//!
//! Translated from: packages/opencode/src/project/state.ts

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::any::{Any, TypeId};
use std::marker::PhantomData;

// use crate::util::log::Log;

/// State entry with disposal function
struct StateEntry {
    state: Box<dyn Any + Send + Sync>,
    dispose: Option<Box<dyn Fn(Box<dyn Any + Send + Sync>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> + Send + Sync>>,
}

/// State namespace - manages state for different instances
pub mod state {
    use super::*;

    // const LOG: Log = Log::create("state");

    lazy_static::lazy_static! {
        static ref RECORDS_BY_KEY: Mutex<HashMap<String, HashMap<TypeId, StateEntry>>> = Mutex::new(HashMap::new());
    }

    /// Create a state factory for a given root key and initialization function
    pub fn create<S, F, D>(
        root: F,
        init: impl Fn() -> S + Send + Sync + 'static,
        dispose: Option<D>,
    ) -> impl Fn() -> S + Send + Sync + 'static
    where
        S: Send + Sync + 'static,
        F: Fn() -> String + Send + Sync + 'static,
        D: Fn(S) -> Result<(), Box<dyn std::error::Error + Send + Sync>> + Send + Sync + 'static,
    {
        let type_id = TypeId::of::<S>();
        let dispose_fn = dispose.map(|d| {
            Box::new(move |state: Box<dyn Any + Send + Sync>| {
                let state = state.downcast::<S>()
                    .map_err(|_| "Invalid state type")?;
                d(*state)
            }) as Box<dyn Fn(Box<dyn Any + Send + Sync>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> + Send + Sync>
        });

        move || {
            let key = root();
            let mut records = RECORDS_BY_KEY.lock().unwrap();

            let entries = records.entry(key).or_insert_with(HashMap::new);

            if let Some(entry) = entries.get(&type_id) {
                // Return existing state
                return entry.state.downcast_ref::<S>().unwrap().clone();
            }

            // Create new state
            let state = init();
            let state_box = Box::new(state.clone()) as Box<dyn Any + Send + Sync>;

            entries.insert(type_id, StateEntry {
                state: state_box,
                dispose: dispose_fn.clone(),
            });

            state
        }
    }

    /// Dispose all state for a given key
    pub async fn dispose(key: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let entries = {
            let mut records = RECORDS_BY_KEY.lock().unwrap();
            records.remove(key)
        };

        if let Some(entries) = entries {
            // log.info("waiting for state disposal to complete", { key });

            let mut tasks = Vec::new();

            for (_type_id, entry) in entries {
                if let Some(dispose_fn) = entry.dispose {
                    let state = entry.state;
                    let task = tokio::spawn(async move {
                        if let Err(e) = dispose_fn(state) {
                            // log.error("Error while disposing state:", { error: e, key });
                        }
                    });
                    tasks.push(task);
                }
            }

            // Wait for all disposal tasks to complete
            for task in tasks {
                let _ = task.await;
            }

            // log.info("state disposal completed", { key });
        }

        Ok(())
    }
}

// Re-export main types and functions
pub use state::*;