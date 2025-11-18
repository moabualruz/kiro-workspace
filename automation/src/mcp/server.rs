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

use super::tool_definitions;
use super::tools;
use super::validation;
use crate::utils::*;

// JSON-RPC 2.0 Error Codes
const PARSE_ERROR: i32 = -32700;
const INVALID_REQUEST: i32 = -32600;
const METHOD_NOT_FOUND: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;
const INTERNAL_ERROR: i32 = -32603;
const SERVER_ERROR_START: i32 = -32000;

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    method: String,
    params: Option<serde_json::Value>,
    id: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcError {
    code: i32,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<serde_json::Value>,
}

// Legacy request format for backward compatibility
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
    info("MCP Protocol: JSON-RPC 2.0");
    info("Available endpoints:");
    info("  - GET  /                    - Server info and capabilities");
    info("  - GET  /tools/list          - List available tools (legacy)");
    info("  - POST /tools/call          - Execute tool (legacy)");
    info("  - POST /rpc                 - JSON-RPC 2.0 endpoint");
    info("");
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
        .route("/rpc", post(handle_jsonrpc))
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
        "protocolVersion": "2024-11-05",
        "capabilities": {
            "tools": true,
            "resources": false,
            "prompts": false,
            "sampling": false,
            "elicitation": false,
            "logging": true
        },
        "serverInfo": {
            "name": "AutoHelper MCP Server",
            "version": env!("CARGO_PKG_VERSION")
        },
        "endpoints": {
            "legacy": {
                "tools_list": "/tools/list",
                "tools_call": "/tools/call"
            },
            "jsonrpc": "/rpc"
        }
    }))
}

async fn list_tools() -> impl IntoResponse {
    Json(serde_json::json!({
        "tools": get_tool_definitions()
    }))
}

async fn handle_jsonrpc(Json(request): Json<JsonRpcRequest>) -> impl IntoResponse {
    // Validate JSON-RPC 2.0 format
    if request.jsonrpc != "2.0" {
        return (
            StatusCode::BAD_REQUEST,
            Json(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                result: None,
                error: Some(JsonRpcError {
                    code: INVALID_REQUEST,
                    message: "Invalid JSON-RPC version. Expected '2.0'".to_string(),
                    data: None,
                }),
                id: request.id,
            }),
        );
    }

    // Validate method is provided
    if request.method.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                result: None,
                error: Some(JsonRpcError {
                    code: INVALID_REQUEST,
                    message: "Method is required".to_string(),
                    data: None,
                }),
                id: request.id,
            }),
        );
    }

    // Handle special MCP methods
    match request.method.as_str() {
        "initialize" => {
            return (
                StatusCode::OK,
                Json(JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    result: Some(serde_json::json!({
                        "protocolVersion": "2024-11-05",
                        "capabilities": {
                            "tools": true,
                            "resources": false,
                            "prompts": false,
                            "logging": true
                        },
                        "serverInfo": {
                            "name": "AutoHelper MCP Server",
                            "version": env!("CARGO_PKG_VERSION")
                        }
                    })),
                    error: None,
                    id: request.id,
                }),
            );
        }
        "tools/list" => {
            return (
                StatusCode::OK,
                Json(JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    result: Some(serde_json::json!({
                        "tools": get_tool_definitions()
                    })),
                    error: None,
                    id: request.id,
                }),
            );
        }
        "tools/call" => {
            // Validate params
            let params = match request.params {
                Some(p) => p,
                None => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            result: None,
                            error: Some(JsonRpcError {
                                code: INVALID_PARAMS,
                                message: "Parameters are required for tools/call".to_string(),
                                data: None,
                            }),
                            id: request.id,
                        }),
                    );
                }
            };

            // Extract tool name and arguments
            let tool_name = match params.get("name").and_then(|v| v.as_str()) {
                Some(name) => name,
                None => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            result: None,
                            error: Some(JsonRpcError {
                                code: INVALID_PARAMS,
                                message: "Tool name is required in params.name".to_string(),
                                data: None,
                            }),
                            id: request.id,
                        }),
                    );
                }
            };

            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or(serde_json::json!({}));

            // Get tool definition and validate parameters
            let tool_def = match tool_definitions::get_tool(tool_name) {
                Some(def) => def,
                None => {
                    return (
                        StatusCode::NOT_FOUND,
                        Json(JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            result: None,
                            error: Some(JsonRpcError {
                                code: METHOD_NOT_FOUND,
                                message: format!("Tool '{}' not found", tool_name),
                                data: None,
                            }),
                            id: request.id,
                        }),
                    );
                }
            };

            // Validate parameters against tool schema
            if let Err(e) = validation::validate_parameters(&arguments, &tool_def.input_schema) {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        result: None,
                        error: Some(JsonRpcError {
                            code: INVALID_PARAMS,
                            message: format!("Invalid parameters for tool '{}': {}", tool_name, e),
                            data: Some(serde_json::json!({
                                "tool": tool_name,
                                "validation_error": e.to_string()
                            })),
                        }),
                        id: request.id,
                    }),
                );
            }

            // Execute tool
            match tools::execute(tool_name, arguments).await {
                Ok(result) => {
                    // Validate response against tool schema
                    if let Err(e) = validation::validate_response(&result, &tool_def.output_schema)
                    {
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(JsonRpcResponse {
                                jsonrpc: "2.0".to_string(),
                                result: None,
                                error: Some(JsonRpcError {
                                    code: INTERNAL_ERROR,
                                    message: format!(
                                        "Tool response validation failed for '{}': {}",
                                        tool_name, e
                                    ),
                                    data: Some(serde_json::json!({
                                        "tool": tool_name,
                                        "response_validation_error": e.to_string()
                                    })),
                                }),
                                id: request.id,
                            }),
                        );
                    }

                    (
                        StatusCode::OK,
                        Json(JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            result: Some(result),
                            error: None,
                            id: request.id,
                        }),
                    )
                }
                Err(e) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        result: None,
                        error: Some(JsonRpcError {
                            code: INTERNAL_ERROR,
                            message: format!("Tool execution failed: {}", e),
                            data: Some(serde_json::json!({
                                "tool": tool_name,
                                "error_details": e.to_string()
                            })),
                        }),
                        id: request.id,
                    }),
                ),
            }
        }
        _ => {
            // Unknown method
            (
                StatusCode::NOT_FOUND,
                Json(JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    result: None,
                    error: Some(JsonRpcError {
                        code: METHOD_NOT_FOUND,
                        message: format!("Method '{}' not found", request.method),
                        data: None,
                    }),
                    id: request.id,
                }),
            )
        }
    }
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

fn get_tool_definitions() -> Vec<ToolInfo> {
    tool_definitions::get_all_tools()
        .into_iter()
        .map(|tool| ToolInfo {
            name: tool.name,
            description: tool.description,
            input_schema: tool.input_schema,
        })
        .collect()
}
