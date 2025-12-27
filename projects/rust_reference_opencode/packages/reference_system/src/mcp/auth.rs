//! MCP Authentication module - OAuth token and client info storage
//!
//! Translated from: packages/opencode/src/mcp/auth.ts

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use tokio::fs as async_fs;

// use crate::global::Global;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub scope: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientInfo {
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
    #[serde(default)]
    pub client_id_issued_at: Option<i64>,
    #[serde(default)]
    pub client_secret_expires_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    #[serde(default)]
    pub tokens: Option<Tokens>,
    #[serde(default)]
    pub client_info: Option<ClientInfo>,
    #[serde(default)]
    pub code_verifier: Option<String>,
    #[serde(default)]
    pub oauth_state: Option<String>,
    #[serde(default)]
    pub server_url: Option<String>,
}

/// MCP Authentication namespace
pub mod mcp_auth {
    use super::*;

    // const FILEPATH: PathBuf = Global::Path::data().join("mcp-auth.json");

    /// Get auth entry for an MCP server
    pub async fn get(mcp_name: &str) -> Result<Option<Entry>, Box<dyn Error + Send + Sync>> {
        let data = all().await?;
        Ok(data.get(mcp_name).cloned())
    }

    /// Get auth entry and validate it's for the correct URL.
    /// Returns None if URL has changed (credentials are invalid).
    pub async fn get_for_url(mcp_name: &str, server_url: &str) -> Result<Option<Entry>, Box<dyn Error + Send + Sync>> {
        let entry = get(mcp_name).await?;
        if let Some(entry) = entry {
            // If no serverUrl is stored, this is from an old version - consider it invalid
            if entry.server_url.is_none() {
                return Ok(None);
            }

            // If URL has changed, credentials are invalid
            if entry.server_url.as_ref().unwrap() != server_url {
                return Ok(None);
            }

            return Ok(Some(entry));
        }
        Ok(None)
    }

    /// Get all auth entries
    pub async fn all() -> Result<HashMap<String, Entry>, Box<dyn Error + Send + Sync>> {
        let filepath = get_filepath();
        match async_fs::read_to_string(&filepath).await {
            Ok(content) => {
                let data: HashMap<String, Entry> = serde_json::from_str(&content)?;
                Ok(data)
            }
            Err(_) => Ok(HashMap::new()),
        }
    }

    /// Set auth entry for an MCP server
    pub async fn set(mcp_name: &str, mut entry: Entry, server_url: Option<&str>) -> Result<(), Box<dyn Error + Send + Sync>> {
        let filepath = get_filepath();
        let mut data = all().await?;

        // Always update serverUrl if provided
        if let Some(url) = server_url {
            entry.server_url = Some(url.to_string());
        }

        data.insert(mcp_name.to_string(), entry);

        let json = serde_json::to_string_pretty(&data)?;
        async_fs::write(&filepath, json).await?;

        // Set file permissions to 0o600 (owner read/write only)
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = async_fs::metadata(&filepath).await?.permissions();
            perms.set_mode(0o600);
            async_fs::set_permissions(&filepath, perms).await?;
        }

        Ok(())
    }

    /// Remove auth entry for an MCP server
    pub async fn remove(mcp_name: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        let filepath = get_filepath();
        let mut data = all().await?;
        data.remove(mcp_name);

        let json = serde_json::to_string_pretty(&data)?;
        async_fs::write(&filepath, json).await?;

        // Set file permissions to 0o600
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = async_fs::metadata(&filepath).await?.permissions();
            perms.set_mode(0o600);
            async_fs::set_permissions(&filepath, perms).await?;
        }

        Ok(())
    }

    /// Update tokens for an MCP server
    pub async fn update_tokens(mcp_name: &str, tokens: Tokens, server_url: Option<&str>) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut entry = get(mcp_name).await?.unwrap_or_default();
        entry.tokens = Some(tokens);
        set(mcp_name, entry, server_url).await
    }

    /// Update client info for an MCP server
    pub async fn update_client_info(mcp_name: &str, client_info: ClientInfo, server_url: Option<&str>) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut entry = get(mcp_name).await?.unwrap_or_default();
        entry.client_info = Some(client_info);
        set(mcp_name, entry, server_url).await
    }

    /// Update code verifier for an MCP server
    pub async fn update_code_verifier(mcp_name: &str, code_verifier: String) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut entry = get(mcp_name).await?.unwrap_or_default();
        entry.code_verifier = Some(code_verifier);
        set(mcp_name, entry, None).await
    }

    /// Clear code verifier for an MCP server
    pub async fn clear_code_verifier(mcp_name: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut entry = get(mcp_name).await?;
        if let Some(ref mut entry) = entry {
            entry.code_verifier = None;
            set(mcp_name, entry.clone(), None).await?;
        }
        Ok(())
    }

    /// Update OAuth state for an MCP server
    pub async fn update_oauth_state(mcp_name: &str, oauth_state: String) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut entry = get(mcp_name).await?.unwrap_or_default();
        entry.oauth_state = Some(oauth_state);
        set(mcp_name, entry, None).await
    }

    /// Get OAuth state for an MCP server
    pub async fn get_oauth_state(mcp_name: &str) -> Result<Option<String>, Box<dyn Error + Send + Sync>> {
        let entry = get(mcp_name).await?;
        Ok(entry.and_then(|e| e.oauth_state))
    }

    /// Clear OAuth state for an MCP server
    pub async fn clear_oauth_state(mcp_name: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut entry = get(mcp_name).await?;
        if let Some(ref mut entry) = entry {
            entry.oauth_state = None;
            set(mcp_name, entry.clone(), None).await?;
        }
        Ok(())
    }

    /// Check if stored tokens are expired.
    /// Returns None if no tokens exist, false if no expiry or not expired, true if expired.
    pub async fn is_token_expired(mcp_name: &str) -> Result<Option<bool>, Box<dyn Error + Send + Sync>> {
        let entry = get(mcp_name).await?;
        if let Some(entry) = entry {
            if let Some(ref tokens) = entry.tokens {
                if let Some(expires_at) = tokens.expires_at {
                    return Ok(Some(expires_at < chrono::Utc::now().timestamp()));
                }
                return Ok(Some(false));
            }
        }
        Ok(None)
    }

    /// Get the filepath for auth storage
    fn get_filepath() -> PathBuf {
        // For now, use a hardcoded path. In the real implementation, this would use Global::Path::data()
        PathBuf::from("./data/mcp-auth.json")
    }
}

// Re-export main types and functions
pub use mcp_auth::*;