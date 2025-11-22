//! CSRF (Cross-Site Request Forgery) protection module
//!
//! Provides CSRF token generation, validation, and management to prevent
//! unauthorized cross-site requests.

use chrono::{DateTime, Duration, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// CSRF token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsrfToken {
    /// Token value
    pub token: String,

    /// Session identifier
    pub session_id: String,

    /// When the token was created
    pub created_at: DateTime<Utc>,

    /// When the token expires
    pub expires_at: DateTime<Utc>,

    /// Whether the token has been used
    pub used: bool,

    /// Associated user identifier
    pub user_id: Option<String>,

    /// Associated request identifier
    pub request_id: Option<String>,
}

impl CsrfToken {
    /// Check if token is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Check if token is valid (not expired and not used)
    pub fn is_valid(&self) -> bool {
        !self.is_expired() && !self.used
    }
}

/// CSRF protection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsrfConfig {
    /// Token expiration time in seconds
    pub token_expiration_seconds: i64,

    /// Whether to use double-submit cookies
    pub use_double_submit: bool,

    /// Whether to use SameSite cookie attribute
    pub use_same_site: bool,

    /// Whether to require HTTPS
    pub require_https: bool,

    /// Allowed origins for CSRF validation
    pub allowed_origins: Vec<String>,

    /// Whether CSRF protection is enabled
    pub enabled: bool,
}

impl Default for CsrfConfig {
    fn default() -> Self {
        Self {
            token_expiration_seconds: 3600, // 1 hour
            use_double_submit: true,
            use_same_site: true,
            require_https: true,
            allowed_origins: vec![],
            enabled: true,
        }
    }
}

/// CSRF validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsrfValidationResult {
    /// Whether validation passed
    pub valid: bool,

    /// Validation error message
    pub error: Option<String>,

    /// Token used for validation
    pub token: Option<String>,

    /// Session ID
    pub session_id: Option<String>,
}

/// CSRF protection manager
pub struct CsrfProtection {
    /// Configuration
    config: CsrfConfig,

    /// Active tokens
    tokens: Arc<RwLock<HashMap<String, CsrfToken>>>,

    /// Session tokens mapping
    session_tokens: Arc<RwLock<HashMap<String, Vec<String>>>>,
}

impl CsrfProtection {
    /// Create a new CSRF protection manager
    pub fn new(config: CsrfConfig) -> Self {
        Self {
            config,
            tokens: Arc::new(RwLock::new(HashMap::new())),
            session_tokens: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new CSRF protection manager with default configuration
    pub fn default_protection() -> Self {
        Self::new(CsrfConfig::default())
    }

    /// Generate a new CSRF token
    pub fn generate_token(&self, session_id: &str, user_id: Option<String>) -> CsrfToken {
        let token_value = self.create_token_value();
        let now = Utc::now();
        let expires_at = now + Duration::seconds(self.config.token_expiration_seconds);

        let token = CsrfToken {
            token: token_value.clone(),
            session_id: session_id.to_string(),
            created_at: now,
            expires_at,
            used: false,
            user_id,
            request_id: None,
        };

        // Store token
        let mut tokens = self.tokens.write();
        tokens.insert(token_value.clone(), token.clone());

        // Track token in session
        let mut session_tokens = self.session_tokens.write();
        session_tokens
            .entry(session_id.to_string())
            .or_insert_with(Vec::new)
            .push(token_value);

        token
    }

    /// Validate a CSRF token
    pub fn validate_token(
        &self,
        token: &str,
        session_id: &str,
        origin: Option<&str>,
    ) -> CsrfValidationResult {
        if !self.config.enabled {
            return CsrfValidationResult {
                valid: true,
                error: None,
                token: Some(token.to_string()),
                session_id: Some(session_id.to_string()),
            };
        }

        // Check origin if provided
        if let Some(origin) = origin {
            if !self.config.allowed_origins.is_empty()
                && !self.config.allowed_origins.contains(&origin.to_string())
            {
                return CsrfValidationResult {
                    valid: false,
                    error: Some("Origin not allowed".to_string()),
                    token: Some(token.to_string()),
                    session_id: Some(session_id.to_string()),
                };
            }
        }

        // Check if token exists
        let mut tokens = self.tokens.write();
        if let Some(stored_token) = tokens.get_mut(token) {
            // Check if token belongs to session
            if stored_token.session_id != session_id {
                return CsrfValidationResult {
                    valid: false,
                    error: Some("Token does not belong to session".to_string()),
                    token: Some(token.to_string()),
                    session_id: Some(session_id.to_string()),
                };
            }

            // Check if token is expired
            if stored_token.is_expired() {
                return CsrfValidationResult {
                    valid: false,
                    error: Some("Token has expired".to_string()),
                    token: Some(token.to_string()),
                    session_id: Some(session_id.to_string()),
                };
            }

            // Check if token has been used (for one-time use)
            if stored_token.used {
                return CsrfValidationResult {
                    valid: false,
                    error: Some("Token has already been used".to_string()),
                    token: Some(token.to_string()),
                    session_id: Some(session_id.to_string()),
                };
            }

            // Mark token as used
            stored_token.used = true;

            CsrfValidationResult {
                valid: true,
                error: None,
                token: Some(token.to_string()),
                session_id: Some(session_id.to_string()),
            }
        } else {
            CsrfValidationResult {
                valid: false,
                error: Some("Token not found".to_string()),
                token: Some(token.to_string()),
                session_id: Some(session_id.to_string()),
            }
        }
    }

    /// Validate token from request headers
    pub fn validate_from_headers(
        &self,
        headers: &HashMap<String, String>,
        session_id: &str,
    ) -> CsrfValidationResult {
        // Check for token in X-CSRF-Token header
        if let Some(token) = headers.get("X-CSRF-Token") {
            return self.validate_token(
                token,
                session_id,
                headers.get("Origin").map(|s| s.as_str()),
            );
        }

        // Check for token in X-XSRF-TOKEN header
        if let Some(token) = headers.get("X-XSRF-TOKEN") {
            return self.validate_token(
                token,
                session_id,
                headers.get("Origin").map(|s| s.as_str()),
            );
        }

        CsrfValidationResult {
            valid: false,
            error: Some("CSRF token not found in headers".to_string()),
            token: None,
            session_id: Some(session_id.to_string()),
        }
    }

    /// Invalidate a token
    pub fn invalidate_token(&self, token: &str) {
        let mut tokens = self.tokens.write();
        tokens.remove(token);
    }

    /// Invalidate all tokens for a session
    pub fn invalidate_session(&self, session_id: &str) {
        let mut session_tokens = self.session_tokens.write();
        if let Some(token_list) = session_tokens.remove(session_id) {
            let mut tokens = self.tokens.write();
            for token in token_list {
                tokens.remove(&token);
            }
        }
    }

    /// Clean up expired tokens
    pub fn cleanup_expired_tokens(&self) {
        let mut tokens = self.tokens.write();
        tokens.retain(|_, token| !token.is_expired());
    }

    /// Get token statistics
    pub fn get_stats(&self) -> CsrfStats {
        let tokens = self.tokens.read();
        let session_tokens = self.session_tokens.read();

        let total_tokens = tokens.len();
        let active_tokens = tokens.values().filter(|t| t.is_valid()).count();
        let expired_tokens = tokens.values().filter(|t| t.is_expired()).count();
        let used_tokens = tokens.values().filter(|t| t.used).count();
        let active_sessions = session_tokens.len();

        CsrfStats {
            total_tokens,
            active_tokens,
            expired_tokens,
            used_tokens,
            active_sessions,
        }
    }

    /// Update configuration
    pub fn update_config(&mut self, config: CsrfConfig) {
        self.config = config;
    }

    // Private helper methods

    /// Create a cryptographically secure token value
    fn create_token_value(&self) -> String {
        let uuid = Uuid::new_v4();
        let random_data = uuid.as_bytes();

        let mut hasher = Sha256::new();
        hasher.update(random_data);
        hasher.update(Utc::now().to_rfc3339().as_bytes());

        format!("{:x}", hasher.finalize())
    }
}

impl Default for CsrfProtection {
    fn default() -> Self {
        Self::default_protection()
    }
}

/// CSRF statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsrfStats {
    /// Total tokens created
    pub total_tokens: usize,

    /// Active (valid) tokens
    pub active_tokens: usize,

    /// Expired tokens
    pub expired_tokens: usize,

    /// Used tokens
    pub used_tokens: usize,

    /// Active sessions
    pub active_sessions: usize,
}
