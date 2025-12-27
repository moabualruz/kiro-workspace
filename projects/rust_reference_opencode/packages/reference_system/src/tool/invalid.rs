use serde::{Deserialize, Serialize};
use crate::tool::tool::*;

#[derive(Deserialize, Serialize)]
pub struct InvalidParameters {
    pub tool: String,
    pub error: String,
}

pub struct InvalidTool;

impl ToolInfo for InvalidTool {
    type Parameters = InvalidParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "invalid"
    }

    async fn init(&self, _ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "tool": {"type": "string"},
                "error": {"type": "string"}
            },
            "required": ["tool", "error"]
        });

        Ok(ToolDefinition {
            name: "invalid".to_string(),
            description: "Do not use".to_string(),
            parameters_schema,
            execute: Box::new(|params, _ctx| Box::pin(async move {
                Ok(ToolResult {
                    title: "Invalid Tool".to_string(),
                    metadata: serde_json::json!({}),
                    output: format!("The arguments provided to the tool are invalid: {}", params.error),
                    attachments: None,
                })
            })),
        })
    }
}
