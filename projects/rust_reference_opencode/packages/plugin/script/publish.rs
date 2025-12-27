use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use serde_json::{Value, json};
use tokio::process::Command as TokioCommand;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Change to parent directory
    let dir = env::current_dir()?.parent().unwrap().to_path_buf();
    env::set_current_dir(&dir)?;

    // Build the project
    let status = Command::new("cargo")
        .args(["build", "--release"])
        .status()?;

    if !status.success() {
        return Err("Cargo build failed".into());
    }

    // Read and modify Cargo.toml for publishing
    let cargo_toml_path = "Cargo.toml";
    let mut cargo_toml: Value = serde_json::from_str(&fs::read_to_string(cargo_toml_path)?)?;

    // Store original
    let original = cargo_toml.clone();

    // Modify version for pre-release if needed
    if let Some(channel) = env::var("OPENCODE_CHANNEL").ok() {
        if channel != "latest" {
            if let Some(version) = cargo_toml.get_mut("package").and_then(|p| p.get_mut("version")) {
                if let Some(version_str) = version.as_str() {
                    let new_version = format!("{}-{}", version_str, channel);
                    *version = json!(new_version);
                }
            }
        }
    }

    // Write modified Cargo.toml
    fs::write(cargo_toml_path, serde_json::to_string_pretty(&cargo_toml)?)?;

    // Publish to crates.io
    let publish_status = TokioCommand::new("cargo")
        .args(["publish", "--allow-dirty"])
        .status()
        .await?;

    // Restore original Cargo.toml
    fs::write(cargo_toml_path, serde_json::to_string_pretty(&original)?)?;

    if publish_status.success() {
        println!("Package published successfully");
        Ok(())
    } else {
        Err("Cargo publish failed".into())
    }
}
