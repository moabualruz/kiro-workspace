use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ACPSessionState {
    pub id: String,
    pub cwd: String,
    pub mcp_servers: Vec<serde_json::Value>, // Placeholder for McpServer
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub model: Option<ModelInfo>,
    pub mode_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub provider_id: String,
    pub model_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ACPConfig {
    pub sdk: serde_json::Value, // Placeholder for OpencodeClient
    pub default_model: Option<ModelInfo>,
}
