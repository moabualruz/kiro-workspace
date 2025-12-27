// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/tool/file-search.ts
// File search tool types

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// File search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSearchResult {
    pub attributes: HashMap<String, serde_json::Value>,
    pub file_id: String,
    pub filename: String,
    pub score: f64,
    pub text: String,
}

/// File search output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSearchOutput {
    pub queries: Vec<String>,
    pub results: Option<Vec<FileSearchResult>>,
}
