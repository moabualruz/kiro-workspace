use serde::{Deserialize, Serialize};
use std::future::Future;
use std::pin::Pin;
use tokio::sync::oneshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolContext {
    pub session_id: String,
    pub message_id: String,
    pub agent: String,
    pub abort: tokio_util::sync::CancellationToken,
}

pub trait Tool: Send + Sync {
    fn description(&self) -> &str;
    fn execute(
        &self,
        args: serde_json::Value,
        context: ToolContext,
    ) -> Pin<Box<dyn Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>>;
}

pub struct ToolDefinition<T: Validate + for<'de> Deserialize<'de> + Serialize + Send + Sync + 'static> {
    description: String,
    execute_fn: fn(T, ToolContext) -> Pin<Box<dyn Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>>,
}

impl<T: Validate + for<'de> Deserialize<'de> + Serialize + Send + Sync + 'static> ToolDefinition<T> {
    pub fn new<F, Fut>(
        description: String,
        execute_fn: fn(T, ToolContext) -> Fut,
    ) -> Self
    where
        F: Fn(T, ToolContext) -> Fut,
        Fut: Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send + 'static,
    {
        Self {
            description,
            execute_fn: unsafe { std::mem::transmute(execute_fn) },
        }
    }
}

impl<T: Validate + for<'de> Deserialize<'de> + Serialize + Send + Sync + 'static> Tool for ToolDefinition<T> {
    fn description(&self) -> &str {
        &self.description
    }

    fn execute(
        &self,
        args: serde_json::Value,
        context: ToolContext,
    ) -> Pin<Box<dyn Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> {
        let parsed_args: T = serde_json::from_value(args)?;
        (self.execute_fn)(parsed_args, context)
    }
}

pub fn tool<T, F, Fut>(
    description: String,
    execute_fn: F,
) -> ToolDefinition<T>
where
    T: Validate + for<'de> Deserialize<'de> + Serialize + Send + Sync + 'static,
    F: Fn(T, ToolContext) -> Fut,
    Fut: Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send + 'static,
{
    ToolDefinition::new(description, execute_fn)
}
