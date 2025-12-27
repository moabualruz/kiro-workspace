// Translated from TypeScript: src/provider/sdk/openai-compatible/src/openai-compatible-provider.ts
// OpenAI-compatible provider factory

use std::collections::HashMap;
use std::sync::Arc;

use crate::util::http::FetchFunction;

/// Version constant
const VERSION: &str = "0.1.0";

/// OpenAI-compatible model ID type
pub type OpenaiCompatibleModelId = String;

/// Provider settings configuration
#[derive(Debug, Clone, Default)]
pub struct OpenaiCompatibleProviderSettings {
    /// API key for authenticating requests
    pub api_key: Option<String>,
    
    /// Base URL for the OpenAI Compatible API calls
    pub base_url: Option<String>,
    
    /// Name of the provider
    pub name: Option<String>,
    
    /// Custom headers to include in the requests
    pub headers: Option<HashMap<String, String>>,
    
    /// Custom fetch implementation (represented as trait object in Rust)
    pub fetch: Option<Arc<dyn FetchFunction>>,
}

/// Language model interface (simplified for translation)
pub trait LanguageModelV2: Send + Sync {
    fn model_id(&self) -> &str;
    fn provider(&self) -> &str;
}

/// OpenAI-compatible provider interface
pub trait OpenaiCompatibleProvider: Send + Sync {
    /// Get a chat model by ID
    fn chat(&self, model_id: &str) -> Box<dyn LanguageModelV2>;
    
    /// Get a responses model by ID  
    fn responses(&self, model_id: &str) -> Box<dyn LanguageModelV2>;
    
    /// Get a language model by ID (alias for chat)
    fn language_model(&self, model_id: &str) -> Box<dyn LanguageModelV2>;
}

/// OpenAI-compatible chat language model
pub struct OpenAICompatibleChatLanguageModel {
    pub model_id: String,
    provider_name: String,
    base_url: String,
    headers: HashMap<String, String>,
    fetch: Option<Arc<dyn FetchFunction>>,
}

impl OpenAICompatibleChatLanguageModel {
    pub fn new(
        model_id: String,
        provider: String,
        base_url: String,
        headers: HashMap<String, String>,
        fetch: Option<Arc<dyn FetchFunction>>,
    ) -> Self {
        Self {
            model_id,
            provider_name: provider,
            base_url,
            headers,
            fetch,
        }
    }
}

impl LanguageModelV2 for OpenAICompatibleChatLanguageModel {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn provider(&self) -> &str {
        &self.provider_name
    }
}

/// OpenAI responses language model (for GitHub Copilot compatibility)
pub struct OpenAIResponsesLanguageModel {
    pub model_id: String,
    provider_name: String,
    base_url: String,
    headers: HashMap<String, String>,
    fetch: Option<Arc<dyn FetchFunction>>,
}

impl OpenAIResponsesLanguageModel {
    pub fn new(
        model_id: String,
        provider: String,
        base_url: String,
        headers: HashMap<String, String>,
        fetch: Option<Arc<dyn FetchFunction>>,
    ) -> Self {
        Self {
            model_id,
            provider_name: provider,
            base_url,
            headers,
            fetch,
        }
    }
}

impl LanguageModelV2 for OpenAIResponsesLanguageModel {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn provider(&self) -> &str {
        &self.provider_name
    }
}

/// Concrete OpenAI-compatible provider implementation
pub struct OpenaiCompatibleProviderImpl {
    base_url: String,
    name: String,
    headers: HashMap<String, String>,
    fetch: Option<Arc<dyn FetchFunction>>,
}

impl OpenaiCompatibleProviderImpl {
    /// Create a new provider instance
    pub fn new(settings: OpenaiCompatibleProviderSettings) -> Self {
        let base_url = settings.base_url
            .unwrap_or_else(|| "https://api.openai.com/v1".to_string())
            .trim_end_matches('/')
            .to_string();

        let name = settings.name.unwrap_or_else(|| "openai-compatible".to_string());

        let mut headers = HashMap::new();
        
        // Add authorization header if API key is provided
        if let Some(api_key) = &settings.api_key {
            headers.insert("Authorization".to_string(), format!("Bearer {}", api_key));
        }
        
        // Merge user-provided headers
        if let Some(user_headers) = settings.headers {
            headers.extend(user_headers);
        }
        
        // Add user agent
        headers.insert(
            "User-Agent".to_string(),
            format!("ai-sdk/openai-compatible/{}", VERSION),
        );

        Self {
            base_url,
            name,
            headers,
            fetch: settings.fetch,
        }
    }

    fn get_headers(&self) -> HashMap<String, String> {
        self.headers.clone()
    }
}

impl OpenaiCompatibleProvider for OpenaiCompatibleProviderImpl {
    fn chat(&self, model_id: &str) -> Box<dyn LanguageModelV2> {
        Box::new(OpenAICompatibleChatLanguageModel::new(
            model_id.to_string(),
            format!("{}.chat", self.name),
            self.base_url.clone(),
            self.get_headers(),
            self.fetch.clone(),
        ))
    }

    fn responses(&self, model_id: &str) -> Box<dyn LanguageModelV2> {
        Box::new(OpenAIResponsesLanguageModel::new(
            model_id.to_string(),
            format!("{}.responses", self.name),
            self.base_url.clone(),
            self.get_headers(),
            self.fetch.clone(),
        ))
    }

    fn language_model(&self, model_id: &str) -> Box<dyn LanguageModelV2> {
        self.chat(model_id)
    }
}

/// Create an OpenAI Compatible provider instance
pub fn create_openai_compatible(settings: OpenaiCompatibleProviderSettings) -> impl OpenaiCompatibleProvider {
    OpenaiCompatibleProviderImpl::new(settings)
}

/// Default OpenAI Compatible provider instance
pub fn openai_compatible() -> impl OpenaiCompatibleProvider {
    create_openai_compatible(OpenaiCompatibleProviderSettings::default())
}
