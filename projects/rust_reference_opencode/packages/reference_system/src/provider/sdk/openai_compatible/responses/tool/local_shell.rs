// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/tool/local-shell.ts
// Local shell tool types

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Local shell action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalShellAction {
    #[serde(rename = "type")]
    pub action_type: String, // "exec"
    pub command: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub working_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<HashMap<String, String>>,
}

/// Local shell input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalShellInput {
    pub action: LocalShellAction,
}
