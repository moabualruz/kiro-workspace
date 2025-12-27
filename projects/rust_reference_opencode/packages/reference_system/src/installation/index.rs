//! Installation module - Version management and upgrade handling
//!
//! Translated from: packages/opencode/src/installation/index.ts

use serde::{Deserialize, Serialize};
use std::process::Command;

// use crate::bus::bus_event::BusEvent;
// use crate::util::log::Log;
// use crate::flag::flag;

/// Installation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallationInfo {
    pub version: String,
    pub latest: String,
}

/// Installation method types
#[derive(Debug, Clone, PartialEq)]
pub enum InstallationMethod {
    Curl,
    Npm,
    Pnpm,
    Bun,
    Brew,
    Unknown,
}

/// Upgrade failed error
#[derive(Debug)]
pub struct UpgradeFailedError {
    pub stderr: String,
}

impl std::fmt::Display for UpgradeFailedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Upgrade failed: {}", self.stderr)
    }
}

impl std::error::Error for UpgradeFailedError {}

/// Installation namespace - manages version info and upgrades
pub mod installation {
    use super::*;

    /// Current version
    pub const VERSION: &str = env!("CARGO_PKG_VERSION");

    /// Current channel
    pub const CHANNEL: &str = "latest"; // TODO: Make this configurable

    /// Get user agent string
    pub fn user_agent() -> String {
        format!("opencode/{}/{}/{}", CHANNEL, VERSION, "client") // flag::opencode_client()
    }

    /// Get installation information
    pub async fn info() -> Result<InstallationInfo, Box<dyn std::error::Error + Send + Sync>> {
        Ok(InstallationInfo {
            version: VERSION.to_string(),
            latest: latest(None).await?,
        })
    }

    /// Check if this is a preview version
    pub fn is_preview() -> bool {
        CHANNEL != "latest"
    }

    /// Check if this is a local development version
    pub fn is_local() -> bool {
        CHANNEL == "local"
    }

    /// Detect installation method
    pub async fn method() -> Result<InstallationMethod, Box<dyn std::error::Error + Send + Sync>> {
        // Check if running from .opencode or .local bin directories
        if let Ok(exec_path) = std::env::current_exe() {
            let path_str = exec_path.to_string_lossy();
            if path_str.contains(".opencode/bin") || path_str.contains(".local/bin") {
                return Ok(InstallationMethod::Curl);
            }
        }

        // Check package managers
        let checks = vec![
            ("npm", "npm list -g --depth=0", "opencode-ai"),
            ("yarn", "yarn global list", "opencode-ai"),
            ("pnpm", "pnpm list -g --depth=0", "opencode-ai"),
            ("bun", "bun pm ls -g", "opencode-ai"),
            ("brew", "brew list --formula opencode", "opencode"),
        ];

        for (method_name, command, package_name) in checks {
            if let Ok(output) = Command::new("sh").arg("-c").arg(command).output() {
                if output.status.success() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    if stdout.contains(package_name) {
                        return Ok(match method_name {
                            "npm" => InstallationMethod::Npm,
                            "pnpm" => InstallationMethod::Pnpm,
                            "bun" => InstallationMethod::Bun,
                            "brew" => InstallationMethod::Brew,
                            _ => InstallationMethod::Unknown,
                        });
                    }
                }
            }
        }

        Ok(InstallationMethod::Unknown)
    }

    /// Upgrade installation
    pub async fn upgrade(method: InstallationMethod, target: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        match method {
            InstallationMethod::Curl => {
                // curl -fsSL https://opencode.ai/install | bash with VERSION env
                let output = Command::new("curl")
                    .args(&["-fsSL", "https://opencode.ai/install"])
                    .env("VERSION", target)
                    .output()?;

                if !output.status.success() {
                    return Err(Box::new(UpgradeFailedError {
                        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                    }));
                }
            }
            InstallationMethod::Npm => {
                let output = Command::new("npm")
                    .args(&["install", "-g", &format!("opencode-ai@{}", target)])
                    .output()?;

                if !output.status.success() {
                    return Err(Box::new(UpgradeFailedError {
                        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                    }));
                }
            }
            InstallationMethod::Pnpm => {
                let output = Command::new("pnpm")
                    .args(&["install", "-g", &format!("opencode-ai@{}", target)])
                    .output()?;

                if !output.status.success() {
                    return Err(Box::new(UpgradeFailedError {
                        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                    }));
                }
            }
            InstallationMethod::Bun => {
                let output = Command::new("bun")
                    .args(&["install", "-g", &format!("opencode-ai@{}", target)])
                    .output()?;

                if !output.status.success() {
                    return Err(Box::new(UpgradeFailedError {
                        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                    }));
                }
            }
            InstallationMethod::Brew => {
                let formula = get_brew_formula().await?;
                let output = Command::new("brew")
                    .args(&["install", &formula])
                    .env("HOMEBREW_NO_AUTO_UPDATE", "1")
                    .output()?;

                if !output.status.success() {
                    return Err(Box::new(UpgradeFailedError {
                        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                    }));
                }
            }
            InstallationMethod::Unknown => {
                return Err("Unknown installation method".into());
            }
        }

        Ok(())
    }

    /// Get latest version
    pub async fn latest(install_method: Option<InstallationMethod>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let method = install_method.unwrap_or_else(|| futures::executor::block_on(method()).unwrap_or(InstallationMethod::Unknown));

        match method {
            InstallationMethod::Brew => {
                let formula = get_brew_formula().await?;
                if formula == "opencode" {
                    // Fetch from Homebrew API
                    let client = reqwest::Client::new();
                    let response = client
                        .get("https://formulae.brew.sh/api/formula/opencode.json")
                        .send()
                        .await?;

                    if response.status().is_success() {
                        let data: serde_json::Value = response.json().await?;
                        if let Some(versions) = data.get("versions") {
                            if let Some(stable) = versions.get("stable") {
                                if let Some(version) = stable.as_str() {
                                    return Ok(version.to_string());
                                }
                            }
                        }
                    }
                }
            }
            InstallationMethod::Npm | InstallationMethod::Bun | InstallationMethod::Pnpm => {
                // Get npm registry
                let registry = if let Ok(output) = Command::new("npm")
                    .args(&["config", "get", "registry"])
                    .output()
                {
                    if output.status.success() {
                        let reg = String::from_utf8_lossy(&output.stdout).trim().to_string();
                        if reg.ends_with('/') {
                            reg[..reg.len()-1].to_string()
                        } else {
                            reg
                        }
                    } else {
                        "https://registry.npmjs.org".to_string()
                    }
                } else {
                    "https://registry.npmjs.org".to_string()
                };

                let client = reqwest::Client::new();
                let url = format!("{}/opencode-ai/{}", registry, CHANNEL);
                let response = client.get(&url).send().await?;

                if response.status().is_success() {
                    let data: serde_json::Value = response.json().await?;
                    if let Some(version) = data.get("version").and_then(|v| v.as_str()) {
                        return Ok(version.to_string());
                    }
                }
            }
            _ => {
                // Fallback to GitHub releases
                let client = reqwest::Client::new();
                let response = client
                    .get("https://api.github.com/repos/sst/opencode/releases/latest")
                    .send()
                    .await?;

                if response.status().is_success() {
                    let data: serde_json::Value = response.json().await?;
                    if let Some(tag_name) = data.get("tag_name").and_then(|t| t.as_str()) {
                        return Ok(tag_name.trim_start_matches('v').to_string());
                    }
                }
            }
        }

        // Fallback
        Ok(VERSION.to_string())
    }

    /// Get brew formula name
    async fn get_brew_formula() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Check for tap formula first
        if let Ok(output) = Command::new("brew")
            .args(&["list", "--formula", "sst/tap/opencode"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if stdout.contains("opencode") {
                    return Ok("sst/tap/opencode".to_string());
                }
            }
        }

        // Check for core formula
        if let Ok(output) = Command::new("brew")
            .args(&["list", "--formula", "opencode"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if stdout.contains("opencode") {
                    return Ok("opencode".to_string());
                }
            }
        }

        Ok("opencode".to_string())
    }
}

// Re-export main types and functions
pub use installation::*;