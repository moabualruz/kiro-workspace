use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::oneshot;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

pub mod tool {
    use super::*;

    pub type Metadata = HashMap<String, Value>;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct InitContext {
        pub agent: Option<crate::agent::agent::AgentInfo>,
    }

    #[derive(Debug, Clone)]
    pub struct Context<M = Metadata> {
        pub session_id: String,
        pub message_id: String,
        pub agent: String,
        pub abort: tokio::sync::watch::Receiver<bool>,
        pub call_id: Option<String>,
        pub extra: Option<HashMap<String, Value>>,
        pub metadata_sender: Option<tokio::sync::mpsc::UnboundedSender<(Option<String>, M)>>,
    }

    impl<M> Context<M> {
        pub fn metadata(&self, input: (Option<String>, M)) {
            if let Some(sender) = &self.metadata_sender {
                let _ = sender.send(input);
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct ToolResult<M = Metadata> {
        pub title: String,
        pub metadata: M,
        pub output: String,
        pub attachments: Option<Vec<crate::session::message_v2::FilePart>>,
    }

    pub trait ToolInfo {
        type Parameters: serde::de::DeserializeOwned + serde::Serialize;
        type MetadataType: Clone + Default;

        fn id(&self) -> &str;
        fn init<'a>(
            &'a self,
            ctx: Option<&'a InitContext>,
        ) -> Pin<Box<dyn Future<Output = Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>>> + Send + 'a>>;
    }

    #[derive(Debug)]
    pub struct ToolDefinition<P, M> {
        pub description: String,
        pub parameters: serde_json::Value, // Placeholder for schema
        pub execute: Box<dyn Fn(P, Context<M>) -> Pin<Box<dyn Future<Output = Result<ToolResult<M>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync>,
        pub format_validation_error: Option<Box<dyn Fn(&serde_json::Error) -> String + Send + Sync>>,
    }

    pub fn define<P, M>(
        id: String,
        init: impl Fn(Option<&InitContext>) -> Pin<Box<dyn Future<Output = Result<ToolDefinition<P, M>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync + 'static,
    ) -> impl ToolInfo<Parameters = P, MetadataType = M>
    where
        P: serde::de::DeserializeOwned + serde::Serialize + 'static,
        M: Clone + Default + 'static,
    {
        struct DefinedTool<P, M> {
            id: String,
            init_fn: Box<dyn Fn(Option<&InitContext>) -> Pin<Box<dyn Future<Output = Result<ToolDefinition<P, M>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync>,
        }

        impl<P, M> ToolInfo for DefinedTool<P, M>
        where
            P: serde::de::DeserializeOwned + serde::Serialize + 'static,
            M: Clone + Default + 'static,
        {
            type Parameters = P;
            type MetadataType = M;

            fn id(&self) -> &str {
                &self.id
            }

            fn init<'a>(
                &'a self,
                ctx: Option<&'a InitContext>,
            ) -> Pin<Box<dyn Future<Output = Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>>> + Send + 'a>> {
                (self.init_fn)(ctx)
            }
        }

        DefinedTool {
            id,
            init_fn: Box::new(init),
        }
    }
}
