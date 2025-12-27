use serde_json::Value;
use std::env;
use std::process::Command;
use tokio::time::{Duration, timeout};
use reqwest::Client;

#[derive(Debug, Clone)]
pub struct Script {
    channel: String,
    version: String,
    preview: bool,
}

impl Script {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        // Read package.json
        let root_pkg_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("package.json");

        let package_json: Value = serde_json::from_str(
            &std::fs::read_to_string(root_pkg_path)?
        )?;

        // Check Rust version (instead of Bun)
        let rust_version = env!("CARGO_PKG_RUST_VERSION");
        println!("Using Rust version: {}", rust_version);

        let env_vars = ScriptEnv::from_env();

        let channel = Self::determine_channel(&env_vars).await?;
        let is_preview = channel != "latest";
        let version = Self::determine_version(&env_vars, is_preview, &channel).await?;

        Ok(Self {
            channel,
            version,
            preview: is_preview,
        })
    }

    async fn determine_channel(env: &ScriptEnv) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(channel) = &env.opencod_channel {
            return Ok(channel.clone());
        }
        if env.opencod_bump.is_some() {
            return Ok("latest".to_string());
        }
        if let Some(version) = &env.opencod_version {
            if !version.starts_with("0.0.0-") {
                return Ok("latest".to_string());
            }
        }

        // Get current git branch
        let output = Command::new("git")
            .args(["branch", "--show-current"])
            .output()?;

        if output.status.success() {
            Ok(String::from_utf8(output.stdout)?.trim().to_string())
        } else {
            Ok("main".to_string())
        }
    }

    async fn determine_version(
        env: &ScriptEnv,
        is_preview: bool,
        channel: &str
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(version) = &env.opencod_version {
            return Ok(version.clone());
        }

        if is_preview {
            let now = chrono::Utc::now();
            let timestamp = now.format("%Y%m%d%H%M").to_string();
            return Ok(format!("0.0.0-{}-{}", channel, timestamp));
        }

        // Fetch latest version from crates.io (instead of npm)
        let client = Client::new();
        let response = timeout(
            Duration::from_secs(10),
            client.get("https://crates.io/api/v1/crates/opencode")
                .send()
        ).await??;

        if !response.status().is_success() {
            return Err(format!("Failed to fetch version: {}", response.status()).into());
        }

        let data: Value = response.json().await?;
        let latest_version = data["crate"]["max_version"]
            .as_str()
            .ok_or("No version found")?;

        let parts: Vec<&str> = latest_version.split('.').collect();
        let major: u32 = parts.get(0).unwrap_or(&"0").parse().unwrap_or(0);
        let minor: u32 = parts.get(1).unwrap_or(&"0").parse().unwrap_or(0);
        let patch: u32 = parts.get(2).unwrap_or(&"0").parse().unwrap_or(0);

        let bump_type = env.opencod_bump.as_ref()
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        match bump_type.as_str() {
            "major" => Ok(format!("{}.0.0", major + 1)),
            "minor" => Ok(format!("{}.{}.0", major, minor + 1)),
            _ => Ok(format!("{}.{}.{}", major, minor, patch + 1)),
        }
    }

    pub fn channel(&self) -> &str {
        &self.channel
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn preview(&self) -> bool {
        self.preview
    }
}

#[derive(Debug, Clone)]
struct ScriptEnv {
    opencod_channel: Option<String>,
    opencod_bump: Option<String>,
    opencod_version: Option<String>,
}

impl ScriptEnv {
    fn from_env() -> Self {
        Self {
            opencod_channel: env::var("OPENCODE_CHANNEL").ok(),
            opencod_bump: env::var("OPENCODE_BUMP").ok(),
            opencod_version: env::var("OPENCODE_VERSION").ok(),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let script = Script::new().await?;
    println!("opencode script");
    println!("{{");
    println!("  \"channel\": \"{}\",", script.channel());
    println!("  \"version\": \"{}\",", script.version());
    println!("  \"preview\": {}", script.preview());
    println!("}}");
    Ok(())
}
