use std::env;
use std::fs;
use reqwest::Client;

pub async fn data() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    if let Ok(path) = env::var("MODELS_DEV_API_JSON") {
        if std::path::Path::new(&path).exists() {
            return fs::read_to_string(&path);
        }
    }

    let client = Client::new();
    let response = client
        .get("https://models.dev/api.json")
        .send()
        .await?;

    let text = response.text().await?;
    Ok(text)
}
