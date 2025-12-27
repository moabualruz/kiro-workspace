use serde::{Deserialize, Serialize};
use crate::tool::tool::*;
use crate::session::todo::Todo;

#[derive(Deserialize, Serialize)]
pub struct TodoWriteParameters {
    pub todos: Vec<crate::session::todo::TodoInfo>,
}

#[derive(Deserialize, Serialize)]
pub struct TodoReadParameters {}

pub struct TodoWriteTool;

impl ToolInfo for TodoWriteTool {
    type Parameters = TodoWriteParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "todowrite"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("todowrite.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "todos": {
                    "type": "array",
                    "items": {
                        "$ref": "#/definitions/TodoInfo"
                    },
                    "description": "The updated todo list"
                }
            },
            "required": ["todos"]
        });

        let execute = Box::new(|params: TodoWriteParameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                Todo::update(&ctx.session_id, params.todos.clone()).await?;

                let active_count = params.todos.iter()
                    .filter(|t| t.status != "completed")
                    .count();

                Ok(ToolResult {
                    title: format!("{} todos", active_count),
                    output: serde_json::to_string_pretty(&params.todos)?,
                    metadata: serde_json::json!({
                        "todos": params.todos
                    }),
                    attachments: None,
                })
            }) as Pin<Box<dyn Future<Output = _> + Send>>
        });

        Ok(ToolDefinition {
            description: description.to_string(),
            parameters: parameters_schema,
            execute,
            format_validation_error: None,
        })
    }
}

pub struct TodoReadTool;

impl ToolInfo for TodoReadTool {
    type Parameters = TodoReadParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "todoread"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = "Use this tool to read your todo list";

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {}
        });

        let execute = Box::new(|_params: TodoReadParameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                let todos = Todo::get(&ctx.session_id).await?;

                let active_count = todos.iter()
                    .filter(|t| t.status != "completed")
                    .count();

                Ok(ToolResult {
                    title: format!("{} todos", active_count),
                    metadata: serde_json::json!({
                        "todos": todos
                    }),
                    output: serde_json::to_string_pretty(&todos)?,
                    attachments: None,
                })
            }) as Pin<Box<dyn Future<Output = _> + Send>>
        });

        Ok(ToolDefinition {
            description: description.to_string(),
            parameters: parameters_schema,
            execute,
            format_validation_error: None,
        })
    }
}
