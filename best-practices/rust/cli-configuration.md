# CLI Configuration Management

## Overview

Configuration management is essential for flexible CLI applications. This guide covers configuration file formats, environment variables, command-line overrides, configuration merging, and validation. The key principle is to support multiple configuration sources with clear precedence.

## Key Concepts

- **Configuration Sources**: Files, environment variables, command-line arguments
- **Precedence**: Priority order for conflicting values
- **Merging**: Combining configurations from multiple sources
- **Validation**: Ensuring configuration is valid
- **Defaults**: Sensible defaults for all options

## Configuration Precedence

Standard precedence order (highest to lowest):

1. Command-line arguments (highest priority)
2. Environment variables
3. Configuration files
4. Defaults (lowest priority)

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Server URL (or SERVER_URL env var, default: localhost)
    #[arg(short, long, env = "SERVER_URL", default_value = "http://localhost:8080")]
    server: String,
    
    /// API key (or API_KEY env var)
    #[arg(short, long, env = "API_KEY")]
    api_key: Option<String>,
}

fn main() {
    let args = Args::parse();
    
    // Priority:
    // 1. --server flag
    // 2. SERVER_URL env var
    // 3. default_value
    println!("Server: {}", args.server);
}
```

## Configuration Files

### TOML Format

TOML is human-readable and commonly used:

```toml
# config.toml
[server]
host = "localhost"
port = 8080
timeout = 30

[database]
url = "postgres://localhost/mydb"
pool_size = 10

[logging]
level = "info"
format = "json"
```

**Loading TOML Configuration**:

```rust
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize, Debug)]
struct ServerConfig {
    host: String,
    port: u16,
    timeout: u32,
}

#[derive(Serialize, Deserialize, Debug)]
struct DatabaseConfig {
    url: String,
    pool_size: u32,
}

#[derive(Serialize, Deserialize, Debug)]
struct LoggingConfig {
    level: String,
    format: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Config {
    server: ServerConfig,
    database: DatabaseConfig,
    logging: LoggingConfig,
}

impl Config {
    fn load(path: &str) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }
}

fn main() -> Result<()> {
    let config = Config::load("config.toml")?;
    println!("Config: {:?}", config);
    Ok(())
}
```

### YAML Format

YAML is more concise for complex structures:

```yaml
# config.yaml
server:
  host: localhost
  port: 8080
  timeout: 30

database:
  url: postgres://localhost/mydb
  pool_size: 10

logging:
  level: info
  format: json
```

**Loading YAML Configuration**:

```rust
use serde_yaml;

impl Config {
    fn load_yaml(path: &str) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        let config = serde_yaml::from_str(&content)?;
        Ok(config)
    }
}
```

## Merging Configurations

Combine configurations from multiple sources:

```rust
use config::{Config, ConfigError, Environment, File};

fn load_config() -> Result<Config, ConfigError> {
    let config = Config::builder()
        // Start with defaults
        .set_default("server.host", "localhost")?
        .set_default("server.port", 8080)?
        .set_default("logging.level", "info")?
        
        // Load from config file if it exists
        .add_source(File::with_name("config").required(false))
        
        // Override with environment variables
        .add_source(Environment::with_prefix("APP").try_parsing(true))
        
        .build()?;
    
    Ok(config)
}

fn main() -> Result<(), ConfigError> {
    let config = load_config()?;
    
    let host: String = config.get_string("server.host")?;
    let port: u16 = config.get_int("server.port")? as u16;
    
    println!("Server: {}:{}", host, port);
    Ok(())
}
```

## Environment Variables

Use environment variables for configuration:

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Server host (or APP_SERVER_HOST env var)
    #[arg(long, env = "APP_SERVER_HOST", default_value = "localhost")]
    server_host: String,
    
    /// Server port (or APP_SERVER_PORT env var)
    #[arg(long, env = "APP_SERVER_PORT", default_value = "8080")]
    server_port: u16,
    
    /// Log level (or APP_LOG_LEVEL env var)
    #[arg(long, env = "APP_LOG_LEVEL", default_value = "info")]
    log_level: String,
}

fn main() {
    let args = Args::parse();
    
    // Usage:
    // APP_SERVER_HOST=example.com APP_SERVER_PORT=9000 myapp
    println!("Server: {}:{}", args.server_host, args.server_port);
    println!("Log level: {}", args.log_level);
}
```

## Configuration Validation

Validate configuration after loading:

```rust
use anyhow::{anyhow, Result};

#[derive(Debug)]
struct Config {
    server_port: u16,
    database_url: String,
    max_connections: u32,
}

impl Config {
    fn validate(&self) -> Result<()> {
        if self.server_port == 0 {
            return Err(anyhow!("Server port cannot be 0"));
        }
        
        if self.database_url.is_empty() {
            return Err(anyhow!("Database URL is required"));
        }
        
        if self.max_connections == 0 {
            return Err(anyhow!("Max connections must be at least 1"));
        }
        
        if !self.database_url.starts_with("postgres://") && 
           !self.database_url.starts_with("mysql://") {
            return Err(anyhow!("Unsupported database URL scheme"));
        }
        
        Ok(())
    }
}

fn main() -> Result<()> {
    let config = Config {
        server_port: 8080,
        database_url: "postgres://localhost/mydb".to_string(),
        max_connections: 10,
    };
    
    config.validate()?;
    println!("Configuration is valid");
    Ok(())
}
```

## Configuration with Defaults

Provide sensible defaults:

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Config {
    #[serde(default = "default_host")]
    host: String,
    
    #[serde(default = "default_port")]
    port: u16,
    
    #[serde(default = "default_timeout")]
    timeout: u32,
}

fn default_host() -> String {
    "localhost".to_string()
}

fn default_port() -> u16 {
    8080
}

fn default_timeout() -> u32 {
    30
}

impl Default for Config {
    fn default() -> Self {
        Config {
            host: default_host(),
            port: default_port(),
            timeout: default_timeout(),
        }
    }
}

fn main() {
    let config = Config::default();
    println!("Config: {:?}", config);
}
```

## Configuration File Locations

Support multiple configuration file locations:

```rust
use std::path::{Path, PathBuf};

fn find_config_file() -> Option<PathBuf> {
    let locations = vec![
        // Current directory
        PathBuf::from("config.toml"),
        
        // Home directory
        dirs::home_dir()?.join(".myapp/config.toml"),
        
        // System-wide
        PathBuf::from("/etc/myapp/config.toml"),
        
        // Environment variable
        std::env::var("MYAPP_CONFIG")
            .ok()
            .map(PathBuf::from),
    ];
    
    for location in locations.into_iter().flatten() {
        if location.exists() {
            return Some(location);
        }
    }
    
    None
}

fn main() -> Result<()> {
    let config_path = find_config_file()
        .ok_or_else(|| anyhow::anyhow!("No configuration file found"))?;
    
    println!("Using config: {}", config_path.display());
    Ok(())
}
```

## Configuration with Clap and Config Crate

Combine clap and config crate:

```rust
use clap::Parser;
use config::Config;
use serde::{Deserialize, Serialize};

#[derive(Parser)]
struct Args {
    /// Configuration file path
    #[arg(short, long)]
    config: Option<String>,
    
    /// Server host
    #[arg(long)]
    host: Option<String>,
    
    /// Server port
    #[arg(long)]
    port: Option<u16>,
}

#[derive(Serialize, Deserialize, Debug)]
struct AppConfig {
    host: String,
    port: u16,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    // Load from config file
    let mut config = Config::builder()
        .set_default("host", "localhost")?
        .set_default("port", 8080)?;
    
    if let Some(config_path) = args.config {
        config = config.add_source(config::File::with_name(&config_path));
    }
    
    let mut config = config.build()?;
    
    // Override with command-line arguments
    if let Some(host) = args.host {
        config.set("host", host)?;
    }
    if let Some(port) = args.port {
        config.set("port", port)?;
    }
    
    let app_config: AppConfig = config.try_deserialize()?;
    println!("Config: {:?}", app_config);
    
    Ok(())
}
```

## Common Pitfalls

### ❌ No Defaults

```rust
// Wrong: User must always provide configuration
let config = Config::load("config.toml")?;
```

### ✅ Provide Defaults

```rust
// Right: Sensible defaults
let config = Config::builder()
    .set_default("host", "localhost")?
    .set_default("port", 8080)?
    .add_source(File::with_name("config").required(false))?
    .build()?;
```

### ❌ No Validation

```rust
// Wrong: Accept any configuration
let config: Config = toml::from_str(&content)?;
```

### ✅ Validate Configuration

```rust
// Right: Validate after loading
let config: Config = toml::from_str(&content)?;
config.validate()?;
```

### ❌ Unclear Precedence

```rust
// Wrong: User doesn't know which value wins
let value = env_var.or(config_value).or(default);
```

### ✅ Clear Precedence

```rust
// Right: Document precedence clearly
// Priority: CLI args > env vars > config file > defaults
let value = cli_arg
    .or_else(|| env::var("APP_VALUE").ok())
    .or_else(|| config.get("value"))
    .unwrap_or_else(|| "default".to_string());
```

## Related Topics

- [CLI Design](./cli-design.md) - Architecture patterns
- [CLI Argument Parsing](./cli-argument-parsing.md) - Clap v4 patterns
- [CLI Output Formatting](./cli-output-formatting.md) - Colors and formatting
- [CLI Error Messages](./cli-error-messages.md) - User-friendly errors
- [CLI Interactive](./cli-interactive.md) - Interactive prompts

