//! Instance module - Project instance context and state management
//!
//! Translated from: packages/opencode/src/project/instance.ts

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

// use crate::util::log::Log;
// use crate::util::context::Context;
// use crate::project::project::Project;
// use crate::project::state::State;
// use crate::util::iife::iife;
// use crate::bus::global::GlobalBus;

/// Instance context structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceContext {
    pub directory: String,
    pub worktree: String,
    pub project: super::project::ProjectInfo,
}

/// Input for providing instance context
pub struct ProvideInput<F> {
    pub directory: String,
    pub init: Option<Box<dyn FnOnce() -> Result<(), Box<dyn std::error::Error + Send + Sync>> + Send + Sync>>,
    pub function: F,
}

/// Instance namespace - manages project instance contexts
pub mod instance {
    use super::*;

    lazy_static::lazy_static! {
        static ref CONTEXT: Arc<Mutex<Option<InstanceContext>>> = Arc::new(Mutex::new(None));
        static ref CACHE: Mutex<HashMap<String, tokio::sync::oneshot::Receiver<InstanceContext>>> = Mutex::new(HashMap::new());
    }

    /// Provide instance context for a directory
    pub async fn provide<F, R>(input: ProvideInput<F>) -> Result<R, Box<dyn std::error::Error + Send + Sync>>
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        let mut cache = CACHE.lock().await;
        let existing = cache.get(&input.directory);

        let ctx = if let Some(rx) = existing {
            rx.await.map_err(|e| format!("Channel error: {}", e))?
        } else {
            // Log::default().info("creating instance", serde_json::json!({
            //     "directory": &input.directory
            // }));

            let (tx, rx) = tokio::sync::oneshot::channel();

            let directory = input.directory.clone();
            tokio::spawn(async move {
                // let project = Project::from_directory(&directory).await?;
                let project = super::project::ProjectInfo {
                    id: "placeholder".to_string(),
                    worktree: directory.clone(),
                    vcs: Some("git".to_string()),
                    name: None,
                    icon: None,
                    time: super::project::ProjectTime {
                        created: chrono::Utc::now().timestamp(),
                        updated: chrono::Utc::now().timestamp(),
                        initialized: None,
                    },
                };

                let ctx = InstanceContext {
                    directory: directory.clone(),
                    worktree: project.worktree.clone(),
                    project,
                };

                if let Some(init_fn) = input.init {
                    init_fn()?;
                }

                let _ = tx.send(ctx);
                Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
            });

            cache.insert(input.directory.clone(), rx);
            rx.await.map_err(|e| format!("Channel error: {}", e))?
        };

        // Set current context
        {
            let mut current_ctx = CONTEXT.lock().await;
            *current_ctx = Some(ctx);
        }

        // Execute the function with context
        Ok(input.function())
    }

    /// Get current directory
    pub async fn directory() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let ctx = CONTEXT.lock().await;
        ctx.as_ref()
            .ok_or("No instance context available".into())
            .map(|c| c.directory.clone())
    }

    /// Get current worktree
    pub async fn worktree() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let ctx = CONTEXT.lock().await;
        ctx.as_ref()
            .ok_or("No instance context available".into())
            .map(|c| c.worktree.clone())
    }

    /// Get current project
    pub async fn project() -> Result<super::project::ProjectInfo, Box<dyn std::error::Error + Send + Sync>> {
        let ctx = CONTEXT.lock().await;
        ctx.as_ref()
            .ok_or("No instance context available".into())
            .map(|c| c.project.clone())
    }

    /// Create a state for this instance
    pub fn state<S, F, D>(init: F, dispose: Option<D>) -> impl Fn() -> S
    where
        F: Fn() -> S + Send + Sync + 'static,
        D: Fn(S) -> Result<(), Box<dyn std::error::Error + Send + Sync>> + Send + Sync + 'static,
        S: Send + Sync + 'static,
    {
        // Simplified - would integrate with State module
        move || init()
    }

    /// Dispose this instance
    pub async fn dispose() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let directory = directory().await?;
        // Log::default().info("disposing instance", serde_json::json!({
        //     "directory": &directory
        // }));

        // State::dispose(&directory).await?;
        {
            let mut cache = CACHE.lock().await;
            cache.remove(&directory);
        }

        // GlobalBus::emit("event", serde_json::json!({
        //     "directory": &directory,
        //     "payload": {
        //         "type": "server.instance.disposed",
        //         "properties": {
        //             "directory": &directory
        //         }
        //     }
        // }));

        Ok(())
    }

    /// Dispose all instances
    pub async fn dispose_all() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Log::default().info("disposing all instances");

        let directories: Vec<String> = {
            let cache = CACHE.lock().await;
            cache.keys().cloned().collect()
        };

        for directory in directories {
            // Simplified disposal
            {
                let mut cache = CACHE.lock().await;
                cache.remove(&directory);
            }
        }

        Ok(())
    }
}

// Re-export main types and functions
pub use instance::*;