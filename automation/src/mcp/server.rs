use anyhow::Result;
use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

use super::tools;
use crate::utils::*;

#[derive(Debug, Serialize, Deserialize)]
struct McpRequest {
    method: String,
    params: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpResponse {
    result: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ToolInfo {
    name: String,
    description: String,
    input_schema: serde_json::Value,
}

pub async fn run(host: String, port: u16) -> Result<()> {
    header("MCP Server");
    
    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
    
    info(&format!("Starting MCP server on {}", addr));
    info("Available tools:");
    info("  - scaffold: Scaffold a new project from boilerplate");
    info("  - generate: Generate code from template");
    info("  - test: Run tests across projects");
    info("  - lint: Run linters across projects");
    info("  - validate_schemas: Validate shared schemas");
    info("  - discover_projects: Discover all projects in workspace");
    info("  - list_boilerplates: List available boilerplates");
    info("  - list_templates: List available templates");
    info("");
    
    let app = Router::new()
        .route("/", get(root))
        .route("/tools/list", get(list_tools))
        .route("/tools/call", post(call_tool))
        .layer(CorsLayer::permissive());

    success(&format!("✓ MCP server listening on http://{}", addr));
    info("Press Ctrl+C to stop\n");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> impl IntoResponse {
    Json(serde_json::json!({
        "name": "workspace-tools",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "Cross-platform automation tools for multi-project workspaces",
        "protocol": "mcp",
        "capabilities": {
            "tools": true
        }
    }))
}

async fn list_tools() -> impl IntoResponse {
    let tools = vec![
        ToolInfo {
            name: "scaffold".to_string(),
            description: "Scaffold a new project from a boilerplate".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "description": "Project name (kebab-case recommended)"
                    },
                    "technology": {
                        "type": "string",
                        "description": "Technology/boilerplate to use"
                    },
                    "location": {
                        "type": "string",
                        "description": "Target location relative to workspace root"
                    },
                    "skip_deps": {
                        "type": "boolean",
                        "description": "Skip dependency installation",
                        "default": false
                    },
                    "skip_tests": {
                        "type": "boolean",
                        "description": "Skip initial tests",
                        "default": false
                    }
                }
            }),
        },
        ToolInfo {
            name: "generate".to_string(),
            description: "Generate code from a template".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "template": {
                        "type": "string",
                        "description": "Template type (e.g., 'domain/entity')"
                    },
                    "language": {
                        "type": "string",
                        "description": "Target language"
                    },
                    "name": {
                        "type": "string",
                        "description": "Name for the generated code"
                    },
                    "output": {
                        "type": "string",
                        "description": "Output file path"
                    }
                }
            }),
        },
        ToolInfo {
            name: "test".to_string(),
            description: "Run tests across all projects".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "filter": {
                        "type": "string",
                        "description": "Filter projects by name"
                    },
                    "verbose": {
                        "type": "boolean",
                        "description": "Show verbose output",
                        "default": false
                    },
                    "stop_on_failure": {
                        "type": "boolean",
                        "description": "Stop on first failure",
                        "default": false
                    }
                }
            }),
        },
        ToolInfo {
            name: "lint".to_string(),
            description: "Run linters across all projects".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "filter": {
                        "type": "string",
                        "description": "Filter projects by name"
                    },
                    "fix": {
                        "type": "boolean",
                        "description": "Enable auto-fix mode",
                        "default": false
                    },
                    "verbose": {
                        "type": "boolean",
                        "description": "Show verbose output",
                        "default": false
                    },
                    "stop_on_failure": {
                        "type": "boolean",
                        "description": "Stop on first failure",
                        "default": false
                    }
                }
            }),
        },
        ToolInfo {
            name: "validate_schemas".to_string(),
            description: "Validate shared schemas".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Path to schemas (default: shared/)"
                    },
                    "check_breaking": {
                        "type": "boolean",
                        "description": "Check for breaking changes",
                        "default": false
                    },
                    "generate_sdk": {
                        "type": "boolean",
                        "description": "Generate SDK from schemas",
                        "default": false
                    },
                    "verbose": {
                        "type": "boolean",
                        "description": "Show verbose output",
                        "default": false
                    }
                }
            }),
        },
        ToolInfo {
            name: "discover_projects".to_string(),
            description: "Discover all projects in the workspace".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "filter": {
                        "type": "string",
                        "description": "Filter projects by name"
                    }
                }
            }),
        },
        ToolInfo {
            name: "list_boilerplates".to_string(),
            description: "List all available boilerplates".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {}
            }),
        },
        ToolInfo {
            name: "list_templates".to_string(),
            description: "List all available templates".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "category": {
                        "type": "string",
                        "description": "Filter by category (e.g., 'domain', 'application')"
                    }
                }
            }),
        },
    ];

    Json(serde_json::json!({
        "tools": tools
    }))
}

async fn call_tool(Json(request): Json<McpRequest>) -> impl IntoResponse {
    match tools::execute(&request.method, request.params).await {
        Ok(result) => (
            StatusCode::OK,
            Json(McpResponse {
                result,
                error: None,
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(McpResponse {
                result: serde_json::json!(null),
                error: Some(e.to_string()),
            }),
        ),
    }
}
