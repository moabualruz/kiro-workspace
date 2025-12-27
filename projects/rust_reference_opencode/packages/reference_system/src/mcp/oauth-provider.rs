//! MCP OAuth Provider module - OAuth client provider implementation for MCP authentication
//!
//! Translated from: packages/opencode/src/mcp/oauth-provider.ts

use serde::{Deserialize, Serialize};
use std::error::Error;
use url::Url;

// use crate::util::log::Log;

const OAUTH_CALLBACK_PORT: u16 = 19876;
const OAUTH_CALLBACK_PATH: &str = "/mcp/oauth/callback";

/// OAuth client metadata for registration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthClientMetadata {
    pub redirect_uris: Vec<String>,
    pub client_name: String,
    pub client_uri: String,
    pub grant_types: Vec<String>,
    pub response_types: Vec<String>,
    pub token_endpoint_auth_method: String,
}

/// OAuth tokens structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthTokens {
    pub access_token: String,
    pub token_type: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_in: Option<i64>,
    #[serde(default)]
    pub scope: Option<String>,
}

/// OAuth client information (basic)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthClientInformation {
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
}

/// OAuth client information (full, after registration)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthClientInformationFull {
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
    #[serde(default)]
    pub client_id_issued_at: Option<i64>,
    #[serde(default)]
    pub client_secret_expires_at: Option<i64>,
}

/// OAuth client provider trait (simplified for MCP)
#[async_trait::async_trait]
pub trait OAuthClientProvider: Send + Sync {
    fn redirect_url(&self) -> String;
    fn client_metadata(&self) -> OAuthClientMetadata;
    async fn client_information(&self) -> Result<Option<OAuthClientInformation>, Box<dyn Error + Send + Sync>>;
    async fn save_client_information(&self, info: OAuthClientInformationFull) -> Result<(), Box<dyn Error + Send + Sync>>;
    async fn tokens(&self) -> Result<Option<OAuthTokens>, Box<dyn Error + Send + Sync>>;
    async fn save_tokens(&self, tokens: OAuthTokens) -> Result<(), Box<dyn Error + Send + Sync>>;
    async fn redirect_to_authorization(&self, authorization_url: Url) -> Result<(), Box<dyn Error + Send + Sync>>;
    async fn save_code_verifier(&self, code_verifier: String) -> Result<(), Box<dyn Error + Send + Sync>>;
    async fn code_verifier(&self) -> Result<String, Box<dyn Error + Send + Sync>>;
    async fn save_state(&self, state: String) -> Result<(), Box<dyn Error + Send + Sync>>;
    async fn state(&self) -> Result<String, Box<dyn Error + Send + Sync>>;
}

/// MCP OAuth configuration
#[derive(Debug, Clone)]
pub struct McpOAuthConfig {
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub scope: Option<String>,
}

/// MCP OAuth callbacks
#[derive(Debug, Clone)]
pub struct McpOAuthCallbacks {
    pub on_redirect: Box<dyn Fn(Url) -> Result<(), Box<dyn Error + Send + Sync>> + Send + Sync>,
}

/// MCP OAuth Provider implementation
pub struct McpOAuthProvider {
    mcp_name: String,
    server_url: String,
    config: McpOAuthConfig,
    callbacks: McpOAuthCallbacks,
}

impl McpOAuthProvider {
    pub fn new(
        mcp_name: String,
        server_url: String,
        config: McpOAuthConfig,
        callbacks: McpOAuthCallbacks,
    ) -> Self {
        Self {
            mcp_name,
            server_url,
            config,
            callbacks,
        }
    }
}

#[async_trait::async_trait]
impl OAuthClientProvider for McpOAuthProvider {
    fn redirect_url(&self) -> String {
        format!("http://127.0.0.1:{}{}", OAUTH_CALLBACK_PORT, OAUTH_CALLBACK_PATH)
    }

    fn client_metadata(&self) -> OAuthClientMetadata {
        OAuthClientMetadata {
            redirect_uris: vec![self.redirect_url()],
            client_name: "OpenCode".to_string(),
            client_uri: "https://opencode.ai".to_string(),
            grant_types: vec!["authorization_code".to_string(), "refresh_token".to_string()],
            response_types: vec!["code".to_string()],
            token_endpoint_auth_method: if self.config.client_secret.is_some() {
                "client_secret_post".to_string()
            } else {
                "none".to_string()
            },
        }
    }

    async fn client_information(&self) -> Result<Option<OAuthClientInformation>, Box<dyn Error + Send + Sync>> {
        // Check config first (pre-registered client)
        if let Some(client_id) = &self.config.client_id {
            return Ok(Some(OAuthClientInformation {
                client_id: client_id.clone(),
                client_secret: self.config.client_secret.clone(),
            }));
        }

        // Check stored client info (from dynamic registration)
        // Use get_for_url to validate credentials are for the current server URL
        let entry = super::mcp_auth::get_for_url(&self.mcp_name, &self.server_url).await?;
        if let Some(entry) = entry {
            if let Some(client_info) = entry.client_info {
                // Check if client secret has expired
                if let Some(expires_at) = client_info.client_secret_expires_at {
                    if expires_at < chrono::Utc::now().timestamp() {
                        // log.info("client secret expired, need to re-register", { mcpName: self.mcp_name });
                        return Ok(None);
                    }
                }
                return Ok(Some(OAuthClientInformation {
                    client_id: client_info.client_id,
                    client_secret: client_info.client_secret,
                }));
            }
        }

        // No client info or URL changed - will trigger dynamic registration
        Ok(None)
    }

    async fn save_client_information(&self, info: OAuthClientInformationFull) -> Result<(), Box<dyn Error + Send + Sync>> {
        super::mcp_auth::update_client_info(
            &self.mcp_name,
            super::mcp_auth::ClientInfo {
                client_id: info.client_id.clone(),
                client_secret: info.client_secret,
                client_id_issued_at: info.client_id_issued_at,
                client_secret_expires_at: info.client_secret_expires_at,
            },
            Some(&self.server_url),
        ).await?;

        // log.info("saved dynamically registered client", { mcpName: self.mcp_name, clientId: info.client_id });
        Ok(())
    }

    async fn tokens(&self) -> Result<Option<OAuthTokens>, Box<dyn Error + Send + Sync>> {
        // Use get_for_url to validate tokens are for the current server URL
        let entry = super::mcp_auth::get_for_url(&self.mcp_name, &self.server_url).await?;
        if let Some(entry) = entry {
            if let Some(tokens) = entry.tokens {
                let expires_in = if let Some(expires_at) = tokens.expires_at {
                    let now = chrono::Utc::now().timestamp();
                    Some(std::cmp::max(0, expires_at - now))
                } else {
                    None
                };

                return Ok(Some(OAuthTokens {
                    access_token: tokens.access_token,
                    token_type: "Bearer".to_string(),
                    refresh_token: tokens.refresh_token,
                    expires_in,
                    scope: tokens.scope,
                }));
            }
        }
        Ok(None)
    }

    async fn save_tokens(&self, tokens: OAuthTokens) -> Result<(), Box<dyn Error + Send + Sync>> {
        let expires_at = tokens.expires_in
            .map(|expires_in| chrono::Utc::now().timestamp() + expires_in);

        super::mcp_auth::update_tokens(
            &self.mcp_name,
            super::mcp_auth::Tokens {
                access_token: tokens.access_token,
                refresh_token: tokens.refresh_token,
                expires_at,
                scope: tokens.scope,
            },
            Some(&self.server_url),
        ).await?;

        // log.info("saved oauth tokens", { mcpName: self.mcp_name });
        Ok(())
    }

    async fn redirect_to_authorization(&self, authorization_url: Url) -> Result<(), Box<dyn Error + Send + Sync>> {
        // log.info("redirecting to authorization", { mcpName: self.mcp_name, url: authorization_url.to_string() });
        (self.callbacks.on_redirect)(authorization_url)?;
        Ok(())
    }

    async fn save_code_verifier(&self, code_verifier: String) -> Result<(), Box<dyn Error + Send + Sync>> {
        super::mcp_auth::update_code_verifier(&self.mcp_name, code_verifier).await
    }

    async fn code_verifier(&self) -> Result<String, Box<dyn Error + Send + Sync>> {
        let entry = super::mcp_auth::get(&self.mcp_name).await?;
        if let Some(entry) = entry {
            if let Some(code_verifier) = entry.code_verifier {
                return Ok(code_verifier);
            }
        }
        Err(format!("No code verifier saved for MCP server: {}", self.mcp_name).into())
    }

    async fn save_state(&self, state: String) -> Result<(), Box<dyn Error + Send + Sync>> {
        super::mcp_auth::update_oauth_state(&self.mcp_name, state).await
    }

    async fn state(&self) -> Result<String, Box<dyn Error + Send + Sync>> {
        let entry = super::mcp_auth::get(&self.mcp_name).await?;
        if let Some(entry) = entry {
            if let Some(oauth_state) = entry.oauth_state {
                return Ok(oauth_state);
            }
        }
        Err(format!("No OAuth state saved for MCP server: {}", self.mcp_name).into())
    }
}

// Re-export constants
pub const MCP_OAUTH_CALLBACK_PORT: u16 = OAUTH_CALLBACK_PORT;
pub const MCP_OAUTH_CALLBACK_PATH: &str = OAUTH_CALLBACK_PATH;