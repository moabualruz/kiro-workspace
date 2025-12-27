//! MCP module - Model Context Protocol client integration
//!
//! Provides MCP server management, tool execution, and OAuth authentication.
//!
//! Translated from: packages/opencode/src/mcp/index.ts

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::oneshot;
use url::Url;

// use crate::bus::{Bus, BusEvent};
// use crate::config::Config;
// use crate::installation::Installation;
// use crate::project::instance::Instance;
// use crate::util::log::Log;
// use crate::util::timeout::with_timeout;

use super::auth::mcp_auth;
use super::oauth_callback::mcp_oauth_callback;
use super::oauth_provider::{McpOAuthProvider, McpOAuthConfig, McpOAuthCallbacks, OAuthClientProvider};

/// Tool definition (simplified for MCP)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub description: String,
    pub input_schema: Value,
    pub execute: Box<dyn Fn(Value) -> Result<Value, Box<dyn Error + Send + Sync>> + Send + Sync>,
}

/// MCP Client interface (simplified)
#[async_trait::async_trait]
pub trait McpClient: Send + Sync {
    async fn list_tools(&self) -> Result<McpToolList, Box<dyn Error + Send + Sync>>;
    async fn call_tool(&self, request: McpToolCall) -> Result<Value, Box<dyn Error + Send + Sync>>;
    async fn close(&self) -> Result<(), Box<dyn Error + Send + Sync>>;
}

/// MCP Tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolDef {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub input_schema: Value,
}

/// MCP Tool list response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolList {
    pub tools: Vec<McpToolDef>,
}

/// MCP Tool call request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolCall {
    pub name: String,
    pub arguments: Value,
}

/// MCP Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(rename = "type")]
    pub server_type: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub command: Option<Vec<String>>,
    #[serde(default)]
    pub environment: Option<HashMap<String, String>>,
    #[serde(default)]
    pub headers: Option<HashMap<String, String>>,
    #[serde(default)]
    pub oauth: Option<Value>, // Can be boolean or object
    #[serde(default)]
    pub timeout: Option<u64>,
}

/// MCP Status discriminated union
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum McpStatus {
    #[serde(rename = "connected")]
    Connected,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "failed")]
    Failed { error: String },
    #[serde(rename = "needs_auth")]
    NeedsAuth,
    #[serde(rename = "needs_client_registration")]
    NeedsClientRegistration { error: String },
}

/// MCP Failed error
#[derive(Debug)]
pub struct McpFailedError {
    pub name: String,
}

impl std::fmt::Display for McpFailedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MCP failed for server: {}", self.name)
    }
}

impl Error for McpFailedError {}

/// Auth status enum
#[derive(Debug, Clone, PartialEq)]
pub enum AuthStatus {
    Authenticated,
    Expired,
    NotAuthenticated,
}

/// MCP namespace - main module for MCP functionality
pub mod mcp {
    use super::*;

    // const LOG: Log = Log::create("mcp");

    /// Event definitions
    pub mod event {
        pub const TOOLS_CHANGED: &str = "mcp.tools.changed";
    }

    /// Tools changed event payload
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ToolsChangedEvent {
        pub server: String,
    }

    /// MCP State - manages all MCP clients and servers
    pub struct State {
        pub status: HashMap<String, McpStatus>,
        pub clients: HashMap<String, Box<dyn McpClient>>,
    }

    impl State {
        pub fn new() -> Self {
            Self {
                status: HashMap::new(),
                clients: HashMap::new(),
            }
        }
    }

    impl Default for State {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Global state holder
    static STATE: Mutex<Option<State>> = Mutex::new(None);

    /// Initialize MCP state
    pub async fn init() -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut state_guard = STATE.lock().map_err(|e| format!("Lock error: {}", e))?;
        if state_guard.is_some() {
            return Ok(());
        }

        *state_guard = Some(State::new());
        Ok(())
    }

    /// Get current state (initializes if needed)
    fn get_state() -> Result<std::sync::MutexGuard<'static, Option<State>>, Box<dyn Error + Send + Sync>> {
        let mut state = STATE.lock().map_err(|e| format!("Lock error: {}", e))?;
        if state.is_none() {
            *state = Some(State::new());
        }
        Ok(state)
    }

    /// Add or update an MCP server
    pub async fn add(name: &str, config: McpServerConfig) -> Result<HashMap<String, McpStatus>, Box<dyn Error + Send + Sync>> {
        let result = create_client(name, &config).await?;
        let mut state = get_state()?;

        if let Some(state) = state.as_mut() {
            state.status.insert(name.to_string(), result.status.clone());

            if let Some(client) = result.client {
                state.clients.insert(name.to_string(), client);
            }
        }

        let status_map = if let Some(state) = state.as_ref() {
            state.status.clone()
        } else {
            HashMap::new()
        };

        Ok(status_map)
    }

    /// Create MCP client for a server configuration
    async fn create_client(name: &str, config: &McpServerConfig) -> Result<CreateResult, Box<dyn Error + Send + Sync>> {
        if config.enabled.unwrap_or(true) == false {
            // log.info("mcp server disabled", { key: name });
            return Ok(CreateResult {
                client: None,
                status: McpStatus::Disabled,
            });
        }

        // log.info("found", { key: name, type: config.server_type });

        match config.server_type.as_str() {
            "remote" => create_remote_client(name, config).await,
            "local" => create_local_client(name, config).await,
            _ => Err(format!("Unknown MCP server type: {}", config.server_type).into()),
        }
    }

    /// Create remote MCP client (with OAuth support)
    async fn create_remote_client(name: &str, config: &McpServerConfig) -> Result<CreateResult, Box<dyn Error + Send + Sync>> {
        // OAuth is enabled by default for remote servers unless explicitly disabled
        let oauth_disabled = matches!(config.oauth, Some(Value::Bool(false)));
        let oauth_config = if let Some(Value::Object(obj)) = &config.oauth {
            Some(McpOAuthConfig {
                client_id: obj.get("clientId").and_then(|v| v.as_str()).map(|s| s.to_string()),
                client_secret: obj.get("clientSecret").and_then(|v| v.as_str()).map(|s| s.to_string()),
                scope: obj.get("scope").and_then(|v| v.as_str()).map(|s| s.to_string()),
            })
        } else {
            None
        };

        let server_url = config.url.as_ref()
            .ok_or("Remote MCP server requires URL")?;

        let mut auth_provider: Option<Box<dyn OAuthClientProvider>> = None;

        if !oauth_disabled {
            let config = oauth_config.unwrap_or_default();
            let callbacks = McpOAuthCallbacks {
                on_redirect: Box::new(|url| {
                    // log.info("oauth redirect requested", { key: name, url: url.to_string() });
                    // Store the URL - actual browser opening is handled by startAuth
                    Ok(())
                }),
            };

            auth_provider = Some(Box::new(McpOAuthProvider::new(
                name.to_string(),
                server_url.clone(),
                config,
                callbacks,
            )));
        }

        // Try different transport types
        let transports = vec!["StreamableHTTP", "SSE"];

        let mut last_error: Option<Box<dyn Error + Send + Sync>> = None;

        for transport_name in transports {
            match try_transport(name, server_url, transport_name, auth_provider.as_deref()).await {
                Ok(client) => {
                    // Register notification handlers would go here
                    // log.info("connected", { key: name, transport: transport_name });
                    return Ok(CreateResult {
                        client: Some(client),
                        status: McpStatus::Connected,
                    });
                }
                Err(e) => {
                    last_error = Some(e);
                    // log.debug("transport connection failed", { key: name, transport: transport_name, url: server_url, error: last_error.message });
                }
            }
        }

        // Handle OAuth-specific errors
        if let Some(err) = last_error {
            if err.to_string().contains("registration") || err.to_string().contains("client_id") {
                return Ok(CreateResult {
                    client: None,
                    status: McpStatus::NeedsClientRegistration {
                        error: "Server does not support dynamic client registration. Please provide clientId in config.".to_string(),
                    },
                });
            } else {
                // Store transport for later finishAuth call
                return Ok(CreateResult {
                    client: None,
                    status: McpStatus::NeedsAuth,
                });
            }
        }

        Ok(CreateResult {
            client: None,
            status: McpStatus::Failed {
                error: "Unknown error".to_string(),
            },
        })
    }

    /// Try to connect using a specific transport
    async fn try_transport(
        name: &str,
        server_url: &str,
        transport_name: &str,
        auth_provider: Option<&dyn OAuthClientProvider>,
    ) -> Result<Box<dyn McpClient>, Box<dyn Error + Send + Sync>> {
        // Simplified - in real implementation would create actual HTTP/SSE clients
        // For now, return a mock client that always fails
        Err(format!("Transport {} not implemented", transport_name).into())
    }

    /// Create local MCP client (stdio transport)
    async fn create_local_client(name: &str, config: &McpServerConfig) -> Result<CreateResult, Box<dyn Error + Send + Sync>> {
        let command = config.command.as_ref()
            .ok_or("Local MCP server requires command")?;

        if command.is_empty() {
            return Err("Local MCP server command cannot be empty".into());
        }

        let mut cmd = Command::new(&command[0]);
        cmd.args(&command[1..]);

        // Set environment variables
        if let Some(env) = &config.environment {
            for (key, value) in env {
                cmd.env(key, value);
            }
        }

        // Special handling for opencode command
        if command[0] == "opencode" {
            cmd.env("BUN_BE_BUN", "1");
        }

        cmd.stdout(Stdio::piped())
            .stderr(Stdio::null())
            .stdin(Stdio::piped());

        // Simplified - would spawn process and create stdio client
        Err("Local MCP client not implemented".into())
    }

    /// Result of client creation
    struct CreateResult {
        client: Option<Box<dyn McpClient>>,
        status: McpStatus,
    }

    /// Get MCP server status
    pub async fn status() -> Result<HashMap<String, McpStatus>, Box<dyn Error + Send + Sync>> {
        let state = get_state()?;
        if let Some(state) = state.as_ref() {
            Ok(state.status.clone())
        } else {
            Ok(HashMap::new())
        }
    }

    /// Get MCP clients
    pub async fn clients() -> Result<HashMap<String, Box<dyn McpClient>>, Box<dyn Error + Send + Sync>> {
        let state = get_state()?;
        if let Some(state) = state.as_ref() {
            Ok(state.clients.clone())
        } else {
            Ok(HashMap::new())
        }
    }

    /// Connect to an MCP server
    pub async fn connect(name: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        // Would load config and call add()
        Err("connect() not implemented".into())
    }

    /// Disconnect from an MCP server
    pub async fn disconnect(name: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut state = get_state()?;
        if let Some(state) = state.as_mut() {
            if let Some(client) = state.clients.remove(name) {
                client.close().await?;
            }
            state.status.insert(name.to_string(), McpStatus::Disabled);
        }
        Ok(())
    }

    /// Get all available tools from all MCP servers
    pub async fn tools() -> Result<HashMap<String, Tool>, Box<dyn Error + Send + Sync>> {
        let mut result = HashMap::new();
        let state = get_state()?;
        let clients = if let Some(state) = state.as_ref() {
            state.clients.clone()
        } else {
            HashMap::new()
        };

        for (client_name, client) in clients {
            // Only include tools from connected MCPs
            if let Some(McpStatus::Connected) = state.as_ref().unwrap().status.get(&client_name) {
                match client.list_tools().await {
                    Ok(tool_list) => {
                        for tool_def in tool_list.tools {
                            let sanitized_name = format!("{}_{}",
                                client_name.replace(|c: char| !c.is_alphanumeric() && c != '_' && c != '-', "_"),
                                tool_def.name.replace(|c: char| !c.is_alphanumeric() && c != '_' && c != '-', "_")
                            );

                            let tool = Tool {
                                description: tool_def.description.unwrap_or_default(),
                                input_schema: tool_def.input_schema,
                                execute: Box::new(move |args| {
                                    // Would call client.call_tool()
                                    Ok(Value::Null)
                                }),
                            };

                            result.insert(sanitized_name, tool);
                        }
                    }
                    Err(e) => {
                        // log.error("failed to get tools", { clientName, error: e.message });
                        // Update status to failed
                        if let Some(state) = state.as_mut() {
                            state.status.insert(client_name.clone(), McpStatus::Failed {
                                error: format!("{}", e),
                            });
                            state.clients.remove(&client_name);
                        }
                    }
                }
            }
        }

        Ok(result)
    }

    /// Start OAuth authentication flow
    pub async fn start_auth(mcp_name: &str) -> Result<String, Box<dyn Error + Send + Sync>> {
        // Ensure callback server is running
        mcp_oauth_callback::ensure_running().await?;

        // Generate and store OAuth state
        let oauth_state = (0..32)
            .map(|_| format!("{:02x}", rand::random::<u8>()))
            .collect::<String>();
        mcp_auth::update_oauth_state(mcp_name, oauth_state.clone()).await?;

        // Create auth provider and try to start flow
        // This is simplified - would create actual provider and attempt connection
        Err("start_auth() not fully implemented".into())
    }

    /// Complete OAuth authentication
    pub async fn authenticate(mcp_name: &str) -> Result<McpStatus, Box<dyn Error + Send + Sync>> {
        let authorization_url = start_auth(mcp_name).await?;

        if authorization_url.is_empty() {
            // Already authenticated
            let state = get_state()?;
            if let Some(state) = state.as_ref() {
                return Ok(state.status.get(mcp_name).cloned().unwrap_or(McpStatus::Connected));
            }
        }

        // Get stored state and wait for callback
        let oauth_state = mcp_auth::get_oauth_state(mcp_name).await?
            .ok_or("OAuth state not found")?;

        // Open browser (simplified)
        // open(authorization_url)

        // Wait for callback
        let code = mcp_oauth_callback::wait_for_callback(&oauth_state).await?;

        // Validate state
        let stored_state = mcp_auth::get_oauth_state(mcp_name).await?;
        if stored_state.as_ref() != Some(&oauth_state) {
            mcp_auth::clear_oauth_state(mcp_name).await?;
            return Err("OAuth state mismatch".into());
        }

        mcp_auth::clear_oauth_state(mcp_name).await?;

        // Finish auth
        finish_auth(mcp_name, &code).await
    }

    /// Finish OAuth authentication with authorization code
    pub async fn finish_auth(mcp_name: &str, authorization_code: &str) -> Result<McpStatus, Box<dyn Error + Send + Sync>> {
        // Simplified - would call transport.finishAuth()
        mcp_auth::clear_code_verifier(mcp_name).await?;

        // Re-add the MCP server
        // const result = await add(mcpName, mcpConfig)
        Err("finish_auth() not fully implemented".into())
    }

    /// Remove OAuth credentials
    pub async fn remove_auth(mcp_name: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        mcp_auth::remove(mcp_name).await?;
        mcp_oauth_callback::cancel_pending(mcp_name);
        mcp_auth::clear_oauth_state(mcp_name).await?;
        // log.info("removed oauth credentials", { mcpName });
        Ok(())
    }

    /// Check if server supports OAuth
    pub async fn supports_oauth(mcp_name: &str) -> Result<bool, Box<dyn Error + Send + Sync>> {
        // Would check config
        Ok(false)
    }

    /// Check if server has stored tokens
    pub async fn has_stored_tokens(mcp_name: &str) -> Result<bool, Box<dyn Error + Send + Sync>> {
        let entry = mcp_auth::get(mcp_name).await?;
        Ok(entry.map(|e| e.tokens.is_some()).unwrap_or(false))
    }

    /// Get authentication status
    pub async fn get_auth_status(mcp_name: &str) -> Result<AuthStatus, Box<dyn Error + Send + Sync>> {
        let has_tokens = has_stored_tokens(mcp_name).await?;
        if !has_tokens {
            return Ok(AuthStatus::NotAuthenticated);
        }

        let expired = mcp_auth::is_token_expired(mcp_name).await?;
        Ok(match expired {
            Some(true) => AuthStatus::Expired,
            _ => AuthStatus::Authenticated,
        })
    }
}

// Re-export main types and functions
pub use mcp::*;