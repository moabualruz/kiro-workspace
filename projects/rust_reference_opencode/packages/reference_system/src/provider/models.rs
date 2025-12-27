// Translated from TypeScript: src/provider/models.ts
// Models.dev API integration for model metadata

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::flag::Flag;
use crate::global::Global;
use crate::installation::Installation;
use crate::util::log::Log;

use super::models_macro;

/// Models.dev namespace - provides model metadata from models.dev API
pub mod models_dev {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("models.dev");
    }

    fn filepath() -> PathBuf {
        Global::path().cache.join("models.json")
    }

    /// Interleaved thinking field configuration
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "snake_case")]
    pub enum InterleavedField {
        ReasoningContent,
        ReasoningDetails,
    }

    /// Interleaved thinking configuration
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(untagged)]
    pub enum Interleaved {
        Enabled(bool),
        Config { field: InterleavedField },
    }

    /// Model modality types
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
    #[serde(rename_all = "lowercase")]
    pub enum Modality {
        Text,
        Audio,
        Image,
        Video,
        Pdf,
    }

    /// Model modalities configuration
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Modalities {
        pub input: Vec<Modality>,
        pub output: Vec<Modality>,
    }

    /// Model cost for context over 200k
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CostOver200k {
        pub input: f64,
        pub output: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub cache_read: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub cache_write: Option<f64>,
    }

    /// Model cost configuration
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Cost {
        pub input: f64,
        pub output: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub cache_read: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub cache_write: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub context_over_200k: Option<CostOver200k>,
    }

    /// Model limits
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Limit {
        pub context: i64,
        pub output: i64,
    }

    /// Model provider override
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ModelProvider {
        pub npm: String,
    }

    /// Model status
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "lowercase")]
    pub enum ModelStatus {
        Alpha,
        Beta,
        Deprecated,
    }

    /// Model definition from models.dev
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Model {
        pub id: String,
        pub name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub family: Option<String>,
        pub release_date: String,
        pub attachment: bool,
        pub reasoning: bool,
        pub temperature: bool,
        pub tool_call: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub interleaved: Option<Interleaved>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub cost: Option<Cost>,
        pub limit: Limit,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub modalities: Option<Modalities>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub experimental: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub status: Option<ModelStatus>,
        #[serde(default)]
        pub options: HashMap<String, JsonValue>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub headers: Option<HashMap<String, String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub provider: Option<ModelProvider>,
    }

    /// Provider definition from models.dev
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Provider {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub api: Option<String>,
        pub name: String,
        pub env: Vec<String>,
        pub id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub npm: Option<String>,
        pub models: HashMap<String, Model>,
    }

    /// Get models from cache or fetch from API
    pub async fn get() -> Result<HashMap<String, Provider>, Box<dyn std::error::Error + Send + Sync>> {
        // Start refresh in background (fire and forget)
        tokio::spawn(async {
            if let Err(e) = refresh().await {
                LOG.error("Background refresh failed", &serde_json::json!({ "error": e.to_string() }));
            }
        });

        let filepath = filepath();
        
        // Try to read from cache first
        if filepath.exists() {
            match tokio::fs::read_to_string(&filepath).await {
                Ok(content) => {
                    match serde_json::from_str::<HashMap<String, Provider>>(&content) {
                        Ok(result) => return Ok(result),
                        Err(e) => {
                            LOG.error("Failed to parse cached models", &serde_json::json!({ "error": e.to_string() }));
                        }
                    }
                }
                Err(e) => {
                    LOG.error("Failed to read cached models", &serde_json::json!({ "error": e.to_string() }));
                }
            }
        }

        // Fall back to macro-embedded data
        let json = models_macro::data().await?;
        let result: HashMap<String, Provider> = serde_json::from_str(&json)?;
        Ok(result)
    }

    /// Refresh models from models.dev API
    pub async fn refresh() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if Flag::opencode_disable_models_fetch() {
            return Ok(());
        }

        let filepath = filepath();
        LOG.info("refreshing", &serde_json::json!({ "file": filepath.display().to_string() }));

        let client = reqwest::Client::new();
        let response = client
            .get("https://models.dev/api.json")
            .header("User-Agent", Installation::user_agent())
            .timeout(std::time::Duration::from_secs(10))
            .send()
            .await;

        match response {
            Ok(resp) => {
                if resp.status().is_success() {
                    let text = resp.text().await?;
                    
                    // Ensure parent directory exists
                    if let Some(parent) = filepath.parent() {
                        tokio::fs::create_dir_all(parent).await?;
                    }
                    
                    tokio::fs::write(&filepath, &text).await?;
                }
            }
            Err(e) => {
                LOG.error("Failed to fetch models.dev", &serde_json::json!({ "error": e.to_string() }));
            }
        }

        Ok(())
    }

    /// Start periodic refresh (every hour)
    pub fn start_refresh_interval() {
        tokio::spawn(async {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(60 * 60));
            loop {
                interval.tick().await;
                if let Err(e) = refresh().await {
                    LOG.error("Periodic refresh failed", &serde_json::json!({ "error": e.to_string() }));
                }
            }
        });
    }
}

pub use models_dev::*;
