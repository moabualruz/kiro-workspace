use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use reqwest::Client;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVNamespacePutOptions {
    pub expiration: Option<u64>,
    pub expiration_ttl: Option<u64>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVNamespaceListOptions {
    pub prefix: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVKey {
    pub name: String,
    pub expiration: Option<u64>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVNamespaceListResult<T, M> {
    pub keys: Vec<KVKey>,
    pub list_complete: bool,
    pub cache_status: Option<String>,
}

pub async fn wait_until<F, T>(future: F) -> T
where
    F: std::future::Future<Output = T>,
{
    future.await
}

#[derive(Debug)]
pub struct CloudflareKV {
    client: Client,
    namespace_id: String,
    account_id: String,
}

impl CloudflareKV {
    pub fn new(api_token: &str, namespace_id: &str, account_id: &str) -> Self {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            "Authorization",
            format!("Bearer {}", api_token).parse().unwrap(),
        );
        headers.insert("Content-Type", "application/json".parse().unwrap());

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .unwrap();

        Self {
            client,
            namespace_id: namespace_id.to_string(),
            account_id: account_id.to_string(),
        }
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!(
            "https://api.cloudflare.com/client/v4/accounts/{}/storage/kv/namespaces/{}/values/{}",
            self.account_id, self.namespace_id, key
        );

        let response = self.client.get(&url).send().await?;

        if response.status() == 404 {
            return Ok(None);
        }

        if !response.status().is_success() {
            return Err(format!("KV get failed: {}", response.status()).into());
        }

        Ok(Some(response.text().await?))
    }

    pub async fn get_multi(&self, keys: &[String]) -> Result<HashMap<String, String>, Box<dyn std::error::Error + Send + Sync>> {
        let mut results = HashMap::new();

        for key in keys {
            if let Some(value) = self.get(key).await? {
                results.insert(key.clone(), value);
            }
        }

        Ok(results)
    }

    pub async fn put(&self, key: &str, value: &str, options: Option<KVNamespacePutOptions>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let url = format!(
            "https://api.cloudflare.com/client/v4/accounts/{}/storage/kv/namespaces/{}/values/{}",
            self.account_id, self.namespace_id, key
        );

        let mut request = self.client.put(&url).body(value.to_string());

        if let Some(opts) = options {
            if let Some(expiration) = opts.expiration {
                request = request.query(&[("expiration", expiration.to_string())]);
            }
            if let Some(expiration_ttl) = opts.expiration_ttl {
                request = request.query(&[("expiration_ttl", expiration_ttl.to_string())]);
            }
            if let Some(metadata) = opts.metadata {
                request = request.json(&metadata);
            }
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            return Err(format!("KV put failed: {}", response.status()).into());
        }

        Ok(())
    }

    pub async fn delete(&self, key: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let url = format!(
            "https://api.cloudflare.com/client/v4/accounts/{}/storage/kv/namespaces/{}/values/{}",
            self.account_id, self.namespace_id, key
        );

        let response = self.client.delete(&url).send().await?;

        if !response.status().is_success() {
            return Err(format!("KV delete failed: {}", response.status()).into());
        }

        Ok(())
    }

    pub async fn list(&self, options: Option<KVNamespaceListOptions>) -> Result<KVNamespaceListResult<serde_json::Value, String>, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!(
            "https://api.cloudflare.com/client/v4/accounts/{}/storage/kv/namespaces/{}/keys",
            self.account_id, self.namespace_id
        );

        let mut request = self.client.get(&url);

        if let Some(opts) = options {
            if let Some(prefix) = opts.prefix {
                request = request.query(&[("prefix", prefix)]);
            }
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            return Err(format!("KV list failed: {}", response.status()).into());
        }

        let data: serde_json::Value = response.json().await?;
        let keys = data["result"]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .map(|key| KVKey {
                name: key["name"].as_str().unwrap_or("").to_string(),
                expiration: key["expiration"].as_u64(),
                metadata: key["metadata"].clone(),
            })
            .collect();

        Ok(KVNamespaceListResult {
            keys,
            list_complete: true,
            cache_status: None,
        })
    }
}

pub struct Resource;

impl Resource {
    pub fn get_cloudflare_kv(api_token: &str, namespace_id: &str, account_id: &str) -> CloudflareKV {
        CloudflareKV::new(api_token, namespace_id, account_id)
    }
}
