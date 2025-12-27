pub mod gen;

pub use gen::types::*;
pub use gen::sdk::OpencodeClient;

use reqwest::{Client, Request};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct OpencodeClientConfig {
    pub base_url: Option<String>,
    pub headers: HashMap<String, String>,
    pub timeout: Option<Duration>,
    pub directory: Option<String>,
}

impl Default for OpencodeClientConfig {
    fn default() -> Self {
        Self {
            base_url: Some("http://localhost:3000".to_string()),
            headers: HashMap::new(),
            timeout: Some(Duration::from_secs(30)),
            directory: None,
        }
    }
}

pub fn create_opencode_client(config: OpencodeClientConfig) -> OpencodeClient {
    let mut headers = config.headers.clone();

    if let Some(directory) = config.directory {
        headers.insert("x-opencode-directory".to_string(), directory);
    }

    let client = Client::builder()
        .timeout(config.timeout.unwrap_or(Duration::from_secs(30)))
        .default_headers(headers.into_iter().collect())
        .build()
        .expect("Failed to create HTTP client");

    OpencodeClient::new(client, config.base_url.unwrap_or_default())
}
