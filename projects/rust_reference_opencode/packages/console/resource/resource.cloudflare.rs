use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json;

pub async fn wait_until<F, T>(future: F) -> T
where
    F: std::future::Future<Output = T>,
{
    future.await
}

#[derive(Debug)]
pub struct CloudflareResource {
    env: HashMap<String, String>,
}

impl CloudflareResource {
    pub fn new() -> Self {
        let env = std::env::vars().collect();
        Self { env }
    }

    pub fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<T, Box<dyn std::error::Error + Send + Sync>> {
        if key == "App" {
            if let Some(app_value) = self.env.get("SST_RESOURCE_App") {
                return Ok(serde_json::from_str(app_value)?);
            }
        }

        if let Some(value) = self.env.get(key) {
            // Try to parse as JSON first, fall back to string
            if let Ok(parsed) = serde_json::from_str::<T>(value) {
                Ok(parsed)
            } else {
                // If T is String, return the raw value
                if std::any::TypeId::of::<T>() == std::any::TypeId::of::<String>() {
                    Ok(unsafe { std::mem::transmute_copy(&value.clone()) })
                } else {
                    Err(format!("Cannot parse environment variable '{}' as requested type", key).into())
                }
            }
        } else {
            Err(format!("\"{}\" is not linked in your sst.config.ts (cloudflare)", key).into())
        }
    }

    pub fn get_string(&self, key: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        self.env.get(key)
            .cloned()
            .ok_or_else(|| format!("\"{}\" is not linked in your sst.config.ts (cloudflare)", key).into())
    }

    pub fn get_json<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<T, Box<dyn std::error::Error + Send + Sync>> {
        let value = self.get_string(key)?;
        Ok(serde_json::from_str(&value)?)
    }
}

pub static RESOURCE: once_cell::sync::Lazy<CloudflareResource> = once_cell::sync::Lazy::new(|| {
    CloudflareResource::new()
});
