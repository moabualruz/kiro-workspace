// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/tool/code-interpreter.ts
// Code interpreter tool types

use serde::{Deserialize, Serialize};

/// Code interpreter input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeInterpreterInput {
    pub code: Option<String>,
    pub container_id: String,
}

/// Code interpreter output type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum CodeInterpreterOutputItem {
    #[serde(rename = "logs")]
    Logs { logs: String },
    #[serde(rename = "image")]
    Image { url: String },
}

/// Code interpreter output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeInterpreterOutput {
    pub outputs: Option<Vec<CodeInterpreterOutputItem>>,
}
