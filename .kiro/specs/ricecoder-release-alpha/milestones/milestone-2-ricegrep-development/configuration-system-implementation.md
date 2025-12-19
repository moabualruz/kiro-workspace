# RiceGrep Implementation - Phase 1: Configuration System

## Overview
Begin implementation with the Configuration System - the foundation that enables all other features. This establishes centralized configuration management with cascading sources.

## Step 1: Add Dependencies

**File**: `projects/ricecoder/crates/ricegrep/Cargo.toml`

Add the figment dependency:

```toml
[dependencies]
# ... existing dependencies ...
figment = { version = "0.10", features = ["toml", "env"] }
```

**Verification**:
```bash
cargo check
```

## Step 2: Create Configuration Module

**File**: `src/config.rs` (new)

```rust
//! Configuration management for RiceGrep

use figment::{Figment, providers::{Format, Toml, Env, Serialized}};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main configuration structure for RiceGrep
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RiceGrepConfig {
    // Core search settings
    pub ai_enabled: bool,
    pub fuzzy_distance: usize,
    pub max_search_results: Option<usize>,

    // Watch mode settings
    pub watch_enabled: bool,
    pub watch_timeout_seconds: Option<u64>,
    pub watch_clear_screen: bool,
    pub watch_poll_interval_ms: Option<u64>,

    // Output settings
    pub output_format: OutputFormat,
    pub pretty_json: bool,
    pub show_line_numbers: bool,

    // AI settings
    pub ai_model_path: Option<PathBuf>,
    pub ai_timeout_seconds: u64,
    pub ai_memory_limit_mb: usize,

    // Spelling correction settings
    pub spelling_enabled: bool,
    pub spelling_max_distance: usize,
    pub spelling_min_score: f64,

    // Language detection settings
    pub language_detection_enabled: bool,

    // Index settings
    pub index_dir: PathBuf,
    pub max_file_size_mb: usize,

    // MCP server settings
    pub mcp_enabled: bool,
    pub mcp_port: Option<u16>,

    // Plugin settings
    pub plugin_dirs: Vec<PathBuf>,
    pub plugin_enabled: Vec<String>,

    // Store settings
    pub store_enabled: bool,
    pub store_path: PathBuf,
}

/// Output format options
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub enum OutputFormat {
    Text,
    Json,
}

/// Color output options
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub enum ColorChoice {
    Auto,
    Always,
    Never,
}

impl Default for RiceGrepConfig {
    fn default() -> Self {
        Self {
            ai_enabled: false,
            fuzzy_distance: 2,
            max_search_results: Some(1000),

            watch_enabled: false,
            watch_timeout_seconds: None,
            watch_clear_screen: false,
            watch_poll_interval_ms: None,

            output_format: OutputFormat::Text,
            pretty_json: false,
            show_line_numbers: true,

            ai_model_path: None,
            ai_timeout_seconds: 30,
            ai_memory_limit_mb: 1024,

            spelling_enabled: true,
            spelling_max_distance: 2,
            spelling_min_score: 0.8,

            language_detection_enabled: true,

            index_dir: PathBuf::from(".ricegrep"),
            max_file_size_mb: 10,

            mcp_enabled: false,
            mcp_port: None,

            plugin_dirs: vec![PathBuf::from(".ricegrep/plugins")],
            plugin_enabled: vec![],

            store_enabled: true,
            store_path: PathBuf::from(".ricegrep/store"),
        }
    }
}

impl RiceGrepConfig {
    /// Load configuration from all sources with cascading priority
    pub fn load() -> Result<Self, figment::Error> {
        Figment::new()
            // Start with defaults
            .merge(Serialized::defaults(Self::default()))
            // Global configuration file
            .merge(Toml::file(expand_path("~/.ricegrep.toml")).nested())
            // Local project configuration
            .merge(Toml::file(".ricegrep.toml").nested())
            // Environment variables (RICEGREP_*)
            .merge(Env::prefixed("RICEGREP_").global())
            // Extract final configuration
            .extract()
    }

    /// Save configuration to local file
    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let toml_string = toml::to_string_pretty(self)?;
        std::fs::create_dir_all(".ricegrep")?;
        std::fs::write(".ricegrep.toml", toml_string)?;
        Ok(())
    }
}

/// Expand tilde in path
fn expand_path(path: &str) -> PathBuf {
    if path.starts_with('~') {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(path.replacen('~', &home.to_string_lossy(), 1));
        }
    }
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = RiceGrepConfig::default();
        assert!(!config.ai_enabled);
        assert_eq!(config.fuzzy_distance, 2);
        assert_eq!(config.output_format, OutputFormat::Text);
    }

    #[test]
    fn test_config_save_load() {
        let config = RiceGrepConfig::default();

        // Save config
        config.save().expect("Failed to save config");

        // Load config
        let loaded = RiceGrepConfig::load().expect("Failed to load config");

        assert_eq!(config.ai_enabled, loaded.ai_enabled);
        assert_eq!(config.fuzzy_distance, loaded.fuzzy_distance);
    }
}
```

## Step 3: Update Library Exports

**File**: `src/lib.rs`

Add configuration module to exports:

```rust
pub mod config;
pub use config::{RiceGrepConfig, OutputFormat, ColorChoice};
```

## Step 4: Integrate with Args

**File**: `src/args.rs`

Update Args to use configuration:

```rust
use crate::config::RiceGrepConfig;

impl Args {
    pub fn parse() -> Result<Self, RiceGrepError> {
        let matches = Self::command().get_matches();

        // Parse basic arguments first
        let pattern = matches.get_one::<String>("pattern")
            .cloned()
            .unwrap_or_default();

        let paths = matches.get_many::<String>("path")
            .unwrap_or_default()
            .map(PathBuf::from)
            .collect();

        // Load configuration
        let config = RiceGrepConfig::load().unwrap_or_default();

        // Use configuration values with CLI overrides
        let ai_enhanced = matches.get_flag("ai-enhanced") ||
                         (config.ai_enabled && !matches.get_flag("no-ai"));

        let watch = matches.get_flag("watch") ||
                   (config.watch_enabled && !matches.get_flag("no-watch"));

        let watch_timeout = matches.get_one::<String>("watch-timeout")
            .and_then(|s| s.parse().ok())
            .or(config.watch_timeout_seconds);

        let watch_clear = matches.get_flag("watch-clear") ||
                         config.watch_clear_screen;

        let fuzzy = matches.get_one::<String>("fuzzy")
            .and_then(|s| s.parse().ok())
            .unwrap_or(config.fuzzy_distance);

        let format = if matches.get_flag("json") {
            OutputFormat::Json
        } else {
            config.output_format
        };

        // ... rest of parsing using config defaults ...

        Ok(Self {
            pattern,
            paths,
            ai_enhanced,
            watch,
            watch_timeout,
            watch_clear,
            fuzzy: Some(fuzzy),
            format,
            // ... other fields ...
        })
    }
}
```

## Step 5: Update Clap Command

**File**: `src/args.rs`

Add configuration-aware CLI options:

```rust
impl Args {
    fn command() -> Command {
        Command::new("ricegrep")
            .version(env!("CARGO_PKG_VERSION"))
            .about("AI-enhanced code search tool")
            .arg(
                Arg::new("pattern")
                    .help("Search pattern (regex or literal)")
                    .required_unless_present("help")
                    .index(1)
            )
            .arg(
                Arg::new("path")
                    .help("Files or directories to search")
                    .index(2)
                    .action(ArgAction::SetMultiple)
                    .value_name("PATH")
            )
            // AI options
            .arg(
                Arg::new("ai-enhanced")
                    .long("ai")
                    .help("Enable AI-enhanced search")
                    .action(ArgAction::SetTrue)
            )
            .arg(
                Arg::new("no-ai")
                    .long("no-ai")
                    .help("Disable AI features")
                    .action(ArgAction::SetTrue)
            )
            // Watch mode options
            .arg(
                Arg::new("watch")
                    .long("watch")
                    .help("Watch for file changes and automatically update search results")
                    .action(ArgAction::SetTrue)
            )
            .arg(
                Arg::new("no-watch")
                    .long("no-watch")
                    .help("Disable watch mode")
                    .action(ArgAction::SetTrue)
            )
            .arg(
                Arg::new("watch-timeout")
                    .long("watch-timeout")
                    .value_name("SECONDS")
                    .help("Timeout for watch mode in seconds")
                    .value_parser(value_parser!(u64))
            )
            .arg(
                Arg::new("watch-clear")
                    .long("watch-clear")
                    .help("Clear screen between watch mode updates")
                    .action(ArgAction::SetTrue)
            )
            // Output options
            .arg(
                Arg::new("json")
                    .long("json")
                    .help("Output results in JSON format")
                    .action(ArgAction::SetTrue)
            )
            .arg(
                Arg::new("pretty")
                    .long("pretty")
                    .help("Pretty-print JSON output")
                    .action(ArgAction::SetTrue)
            )
            // Fuzzy search
            .arg(
                Arg::new("fuzzy")
                    .long("fuzzy")
                    .value_name("DISTANCE")
                    .help("Enable fuzzy search with maximum edit distance")
                    .value_parser(value_parser!(usize))
            )
            // ... existing arguments ...
    }
}
```

## Step 6: Create Configuration Files

**File**: `.ricegrep.toml` (example configuration)

```toml
# RiceGrep Configuration Example
# Place this file in your home directory (~/.ricegrep.toml) for global settings
# or in project directory (.ricegrep.toml) for project-specific settings

# Core search settings
ai_enabled = false
fuzzy_distance = 2
max_search_results = 1000

# Watch mode settings
watch_enabled = false
watch_timeout_seconds = 300
watch_clear_screen = false
watch_poll_interval_ms = 1000

# Output settings
output_format = "Text"  # "Text" or "Json"
pretty_json = false
show_line_numbers = true

# AI settings
ai_model_path = "/path/to/models"
ai_timeout_seconds = 30
ai_memory_limit_mb = 1024

# Spelling correction settings
spelling_enabled = true
spelling_max_distance = 2
spelling_min_score = 0.8

# Language detection settings
language_detection_enabled = true

# Index settings
index_dir = ".ricegrep"
max_file_size_mb = 10

# MCP server settings
mcp_enabled = false
mcp_port = 8080

# Plugin settings
plugin_dirs = [".ricegrep/plugins"]
plugin_enabled = ["claude-code", "codex"]

# Store settings
store_enabled = true
store_path = ".ricegrep/store"
```

## Step 7: Add Tests

**File**: `src/config.rs` (add to existing tests)

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_default_config() {
        let config = RiceGrepConfig::default();
        assert!(!config.ai_enabled);
        assert_eq!(config.fuzzy_distance, 2);
        assert_eq!(config.output_format, OutputFormat::Text);
    }

    #[test]
    fn test_config_cascading() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join(".ricegrep.toml");

        // Create test config file
        let test_config = r#"
ai_enabled = true
fuzzy_distance = 3
output_format = "Json"
"#;
        fs::write(&config_path, test_config).unwrap();

        // Set environment variable
        std::env::set_var("RICEGREP_WATCH_ENABLED", "true");

        // Test loading with overrides
        let figment = Figment::new()
            .merge(Serialized::defaults(RiceGrepConfig::default()))
            .merge(Toml::file(config_path).nested())
            .merge(Env::prefixed("RICEGREP_").global());

        let config: RiceGrepConfig = figment.extract().unwrap();

        assert!(config.ai_enabled);  // From file
        assert_eq!(config.fuzzy_distance, 3);  // From file
        assert_eq!(config.output_format, OutputFormat::Json);  // From file
        assert!(config.watch_enabled);  // From environment

        // Clean up
        std::env::remove_var("RICEGREP_WATCH_ENABLED");
    }

    #[test]
    fn test_config_save_load() {
        let mut config = RiceGrepConfig::default();
        config.ai_enabled = true;
        config.fuzzy_distance = 5;

        // Save config
        config.save().expect("Failed to save config");

        // Load config
        let loaded = RiceGrepConfig::load().expect("Failed to load config");

        assert_eq!(config.ai_enabled, loaded.ai_enabled);
        assert_eq!(config.fuzzy_distance, loaded.fuzzy_distance);

        // Clean up
        let _ = fs::remove_file(".ricegrep.toml");
    }

    #[test]
    fn test_expand_path() {
        let home = std::env::var("HOME").unwrap_or_default();
        let expanded = expand_path("~/test");
        assert_eq!(expanded.to_string_lossy(), format!("{}/test", home));
    }
}
```

## Step 8: Update Main Application

**File**: `src/main.rs` (assuming it exists)

```rust
use ricegrep::{Args, RiceGrepConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration first
    let config = RiceGrepConfig::load().unwrap_or_default();
    println!("RiceGrep v{} - Configuration loaded", env!("CARGO_PKG_VERSION"));

    // Parse command line arguments (will use config defaults)
    let args = Args::parse()?;

    // Initialize search engine with configuration
    let mut engine = RegexSearchEngine::new();

    // Apply configuration to engine
    engine.set_config(&config);

    // Continue with existing logic...
    Ok(())
}
```

## Step 9: Verification

Run the following commands to verify the implementation:

```bash
# Build the project
cargo build

# Run tests
cargo test config

# Test configuration loading
cargo run -- --help | grep -A 5 -B 5 "ai\|watch\|json"

# Test with configuration file
echo 'ai_enabled = true' > .ricegrep.toml
cargo run -- "test" --ai
rm .ricegrep.toml
```

## Success Criteria

- [ ] `cargo build` succeeds without errors
- [ ] `cargo test config` passes all tests
- [ ] Configuration loads from defaults, file, and environment
- [ ] CLI arguments override configuration values
- [ ] Configuration file can be saved and loaded
- [ ] All existing functionality still works

## Next Steps

Once the Configuration System is complete:

1. **Update all existing code** to use the new configuration system
2. **Begin Watch Mode implementation** using the established patterns
3. **Extend configuration** as new features are added
4. **Add configuration validation** for complex settings

This establishes the foundation for all other features and demonstrates the implementation approach for the rest of the project.