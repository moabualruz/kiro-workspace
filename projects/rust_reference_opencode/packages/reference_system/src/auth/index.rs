//! Auth module - Authentication configuration and storage
//!
//! Translated from: packages/opencode/src/auth/index.ts

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::fs;

// use crate::global::Global;

/// OAuth authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthAuth {
    pub refresh: String,
    pub access: String,
    pub expires: u64,
    #[serde(default)]
    pub enterprise_url: Option<String>,
}

/// API key authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiAuth {
    pub key: String,
}

/// Well-known authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WellKnownAuth {
    pub key: String,
    pub token: String,
}

/// Authentication information discriminated union
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AuthInfo {
    #[serde(rename = "oauth")]
    OAuth(OAuthAuth),
    #[serde(rename = "api")]
    Api(ApiAuth),
    #[serde(rename = "wellknown")]
    WellKnown(WellKnownAuth),
}

/// Auth namespace - manages authentication configurations
pub mod auth {
    use super::*;

    /// Get the filepath for auth storage
    fn filepath() -> PathBuf {
        // Global::path_data().join("auth.json")
        PathBuf::from("./data/auth.json") // Placeholder
    }

    /// Get authentication info for a provider
    pub async fn get(provider_id: &str) -> Result<Option<AuthInfo>, Box<dyn std::error::Error + Send + Sync>> {
        let auth_data = all().await?;
        Ok(auth_data.get(provider_id).cloned())
    }

    /// Get all authentication configurations
    pub async fn all() -> Result<HashMap<String, AuthInfo>, Box<dyn std::error::Error + Send + Sync>> {
        let path = filepath();
        if !path.exists() {
            return Ok(HashMap::new());
        }

        let content = fs::read_to_string(&path)?;
        let data: HashMap<String, serde_json::Value> = serde_json::from_str(&content)?;

        let mut result = HashMap::new();
        for (key, value) in data {
            if let Ok(info) = serde_json::from_value::<AuthInfo>(value) {
                result.insert(key, info);
            }
        }

        Ok(result)
    }

    /// Set authentication info for a provider
    pub async fn set(key: String, info: AuthInfo) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut data = all().await?;
        data.insert(key, info);

        let content = serde_json::to_string_pretty(&data)?;
        fs::write(&filepath(), &content)?;

        // Set file permissions to 0o600 (owner read/write only)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&filepath())?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&filepath(), perms)?;
        }

        Ok(())
    }

    /// Remove authentication info for a provider
    pub async fn remove(key: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut data = all().await?;
        data.remove(key);

        let content = serde_json::to_string_pretty(&data)?;
        fs::write(&filepath(), &content)?;

        // Set file permissions to 0o600 (owner read/write only)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&filepath())?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&filepath(), perms)?;
        }

        Ok(())
    }
}

// Re-export main types and functions
pub use auth::*;