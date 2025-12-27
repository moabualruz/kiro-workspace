// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/openai-config.ts
// OpenAI configuration types

use std::collections::HashMap;
use std::sync::Arc;

use crate::util::http::FetchFunction;

/// Configuration for OpenAI API
#[derive(Clone)]
pub struct OpenAIConfig {
    /// Provider name
    pub provider: String,
    
    /// Headers function that returns headers for requests
    pub headers: Arc<dyn Fn() -> HashMap<String, String> + Send + Sync>,
    
    /// URL builder function
    pub url: Arc<dyn Fn(UrlParams) -> String + Send + Sync>,
    
    /// Custom fetch implementation
    pub fetch: Option<Arc<dyn FetchFunction>>,
    
    /// File ID prefixes for the provider
    pub file_id_prefixes: Option<Vec<String>>,
    
    /// Custom ID generator
    pub generate_id: Option<Arc<dyn Fn() -> String + Send + Sync>>,
}

/// Parameters for URL builder
#[derive(Debug, Clone)]
pub struct UrlParams {
    pub path: String,
    pub model_id: Option<String>,
}

impl OpenAIConfig {
    /// Create a new config with default settings
    pub fn new(provider: String, base_url: String) -> Self {
        let url_base = base_url.clone();
        
        Self {
            provider,
            headers: Arc::new(|| HashMap::new()),
            url: Arc::new(move |params: UrlParams| {
                format!("{}{}", url_base, params.path)
            }),
            fetch: None,
            file_id_prefixes: None,
            generate_id: None,
        }
    }
    
    /// Set custom headers function
    pub fn with_headers<F>(mut self, headers_fn: F) -> Self
    where
        F: Fn() -> HashMap<String, String> + Send + Sync + 'static,
    {
        self.headers = Arc::new(headers_fn);
        self
    }
    
    /// Set custom URL builder
    pub fn with_url<F>(mut self, url_fn: F) -> Self
    where
        F: Fn(UrlParams) -> String + Send + Sync + 'static,
    {
        self.url = Arc::new(url_fn);
        self
    }
    
    /// Set custom fetch implementation
    pub fn with_fetch<F: FetchFunction + 'static>(mut self, fetch: F) -> Self {
        self.fetch = Some(Arc::new(fetch));
        self
    }
}
