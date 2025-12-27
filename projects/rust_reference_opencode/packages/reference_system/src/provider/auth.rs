// Translated from TypeScript: src/provider/auth.ts
// Provider authentication management

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::auth::Auth;
use crate::plugin::Plugin;
use crate::project::instance::Instance;
use crate::util::error::NamedError;

/// Provider authentication module
pub mod provider_auth {
    use super::*;

    /// Authentication method type
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "lowercase")]
    pub enum MethodType {
        Oauth,
        Api,
    }

    /// Authentication method
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Method {
        #[serde(rename = "type")]
        pub method_type: MethodType,
        pub label: String,
    }

    /// OAuth authorization method
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    #[serde(rename_all = "lowercase")]
    pub enum AuthorizationMethod {
        Auto,
        Code,
    }

    /// Authorization result
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Authorization {
        pub url: String,
        pub method: AuthorizationMethod,
        pub instructions: String,
    }

    /// OAuth result from authorization callback
    #[derive(Debug, Clone)]
    pub struct AuthOauthResult {
        pub url: String,
        pub method: AuthorizationMethod,
        pub instructions: String,
        // callback is a closure that will be called with optional code
        // In Rust we represent this differently - see callback handling
    }

    /// Plugin auth configuration
    #[derive(Debug, Clone)]
    pub struct PluginAuth {
        pub provider: String,
        pub methods: Vec<PluginAuthMethod>,
    }

    /// Plugin auth method
    #[derive(Debug, Clone)]
    pub struct PluginAuthMethod {
        pub method_type: MethodType,
        pub label: String,
        // authorize and callback are closures - handled separately
    }

    /// Internal state for provider auth
    struct State {
        methods: HashMap<String, PluginAuth>,
        pending: HashMap<String, AuthOauthResult>,
    }

    lazy_static::lazy_static! {
        static ref STATE: Arc<RwLock<Option<State>>> = Arc::new(RwLock::new(None));
    }

    /// Initialize state from plugins
    async fn init_state() -> Result<State, Box<dyn std::error::Error + Send + Sync>> {
        let plugins = Plugin::list().await?;
        
        let methods: HashMap<String, PluginAuth> = plugins
            .into_iter()
            .filter_map(|plugin| {
                plugin.auth.as_ref().map(|auth| {
                    (auth.provider.clone(), auth.clone())
                })
            })
            .collect();

        Ok(State {
            methods,
            pending: HashMap::new(),
        })
    }

    /// Get or initialize state
    async fn state() -> Result<Arc<RwLock<State>>, Box<dyn std::error::Error + Send + Sync>> {
        let mut guard = STATE.write().await;
        if guard.is_none() {
            *guard = Some(init_state().await?);
        }
        // Return a reference - in practice this would be handled differently
        // This is a simplified translation
        Ok(Arc::new(RwLock::new(guard.take().unwrap())))
    }

    /// Get available authentication methods for all providers
    pub async fn methods() -> Result<HashMap<String, Vec<Method>>, Box<dyn std::error::Error + Send + Sync>> {
        let state = state().await?;
        let guard = state.read().await;
        
        let result: HashMap<String, Vec<Method>> = guard.methods
            .iter()
            .map(|(provider_id, auth)| {
                let methods: Vec<Method> = auth.methods
                    .iter()
                    .map(|m| Method {
                        method_type: m.method_type.clone(),
                        label: m.label.clone(),
                    })
                    .collect();
                (provider_id.clone(), methods)
            })
            .collect();

        Ok(result)
    }

    /// Authorize input parameters
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct AuthorizeInput {
        pub provider_id: String,
        pub method: usize,
    }

    /// Start authorization flow
    pub async fn authorize(
        input: AuthorizeInput,
    ) -> Result<Option<Authorization>, Box<dyn std::error::Error + Send + Sync>> {
        let state = state().await?;
        let mut guard = state.write().await;
        
        let auth = guard.methods.get(&input.provider_id)
            .ok_or_else(|| OauthMissing::new(input.provider_id.clone()))?;
        
        let method = auth.methods.get(input.method)
            .ok_or_else(|| OauthMissing::new(input.provider_id.clone()))?;

        if method.method_type == MethodType::Oauth {
            // In TypeScript this calls method.authorize()
            // Here we'd need the actual OAuth flow implementation
            // For translation purposes, we represent the structure
            let result = AuthOauthResult {
                url: String::new(), // Would come from method.authorize()
                method: AuthorizationMethod::Auto,
                instructions: String::new(),
            };
            
            let authorization = Authorization {
                url: result.url.clone(),
                method: result.method.clone(),
                instructions: result.instructions.clone(),
            };
            
            guard.pending.insert(input.provider_id, result);
            
            return Ok(Some(authorization));
        }

        Ok(None)
    }

    /// Callback input parameters
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CallbackInput {
        pub provider_id: String,
        pub method: usize,
        pub code: Option<String>,
    }

    /// OAuth success result with API key
    #[derive(Debug, Clone)]
    pub struct OauthSuccessApi {
        pub key: String,
    }

    /// OAuth success result with tokens
    #[derive(Debug, Clone)]
    pub struct OauthSuccessOauth {
        pub access: String,
        pub refresh: String,
        pub expires: i64,
    }

    /// OAuth callback result
    #[derive(Debug, Clone)]
    pub enum OauthCallbackResult {
        SuccessApi(OauthSuccessApi),
        SuccessOauth(OauthSuccessOauth),
        Failed,
    }

    /// Handle OAuth callback
    pub async fn callback(
        input: CallbackInput,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let state = state().await?;
        let guard = state.read().await;
        
        let pending_result = guard.pending.get(&input.provider_id)
            .ok_or_else(|| OauthMissing::new(input.provider_id.clone()))?
            .clone();
        drop(guard);

        let result: Option<OauthCallbackResult> = match pending_result.method {
            AuthorizationMethod::Code => {
                let code = input.code
                    .ok_or_else(|| OauthCodeMissing::new(input.provider_id.clone()))?;
                // In TypeScript: result = await match.callback(input.code)
                // Here we'd invoke the callback with the code
                Some(OauthCallbackResult::Failed) // Placeholder
            }
            AuthorizationMethod::Auto => {
                // In TypeScript: result = await match.callback()
                Some(OauthCallbackResult::Failed) // Placeholder
            }
        };

        if let Some(callback_result) = result {
            match callback_result {
                OauthCallbackResult::SuccessApi(api_result) => {
                    Auth::set(
                        &input.provider_id,
                        crate::auth::AuthValue::Api { key: api_result.key },
                    ).await?;
                    return Ok(());
                }
                OauthCallbackResult::SuccessOauth(oauth_result) => {
                    Auth::set(
                        &input.provider_id,
                        crate::auth::AuthValue::Oauth {
                            access: oauth_result.access,
                            refresh: oauth_result.refresh,
                            expires: oauth_result.expires,
                        },
                    ).await?;
                    return Ok(());
                }
                OauthCallbackResult::Failed => {
                    return Err(Box::new(OauthCallbackFailed::new()));
                }
            }
        }

        Err(Box::new(OauthCallbackFailed::new()))
    }

    /// API key input parameters
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ApiInput {
        pub provider_id: String,
        pub key: String,
    }

    /// Set API key for provider
    pub async fn api(input: ApiInput) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Auth::set(
            &input.provider_id,
            crate::auth::AuthValue::Api { key: input.key },
        ).await
    }

    // Error types

    /// OAuth pending state missing error
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct OauthMissing {
        pub provider_id: String,
    }

    impl OauthMissing {
        pub fn new(provider_id: String) -> Self {
            Self { provider_id }
        }
    }

    impl std::fmt::Display for OauthMissing {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "ProviderAuthOauthMissing: provider_id={}", self.provider_id)
        }
    }

    impl std::error::Error for OauthMissing {}

    impl NamedError for OauthMissing {
        fn name() -> &'static str {
            "ProviderAuthOauthMissing"
        }
    }

    /// OAuth code missing error
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct OauthCodeMissing {
        pub provider_id: String,
    }

    impl OauthCodeMissing {
        pub fn new(provider_id: String) -> Self {
            Self { provider_id }
        }
    }

    impl std::fmt::Display for OauthCodeMissing {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "ProviderAuthOauthCodeMissing: provider_id={}", self.provider_id)
        }
    }

    impl std::error::Error for OauthCodeMissing {}

    impl NamedError for OauthCodeMissing {
        fn name() -> &'static str {
            "ProviderAuthOauthCodeMissing"
        }
    }

    /// OAuth callback failed error
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct OauthCallbackFailed;

    impl OauthCallbackFailed {
        pub fn new() -> Self {
            Self
        }
    }

    impl Default for OauthCallbackFailed {
        fn default() -> Self {
            Self::new()
        }
    }

    impl std::fmt::Display for OauthCallbackFailed {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "ProviderAuthOauthCallbackFailed")
        }
    }

    impl std::error::Error for OauthCallbackFailed {}

    impl NamedError for OauthCallbackFailed {
        fn name() -> &'static str {
            "ProviderAuthOauthCallbackFailed"
        }
    }
}

pub use provider_auth::*;
