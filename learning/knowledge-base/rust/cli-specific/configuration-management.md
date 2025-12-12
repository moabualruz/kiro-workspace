# Configuration Management

## Overview

Configuration management handles how CLI applications are configured through files, environment variables, and command-line arguments.

## Key Concepts

- **Configuration Files**: TOML, YAML, JSON
- **Environment Variables**: Configuration via env vars
- **Command-Line Arguments**: Direct configuration
- **Defaults**: Default configuration values
- **Precedence**: Priority order for configuration sources

## Configuration Files

### TOML Configuration

```rust
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize)]
struct Config {
    host: String,
    port: u16,
    debug: bool,
}

impl Config {
    fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }
}
```

## Environment Variables

### Reading Environment Variables

```rust
use std::env;

fn get_config() -> Config {
    Config {
        host: env::var("APP_HOST").unwrap_or_else(|_| "localhost".to_string()),
        port: env::var("APP_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080),
        debug: env::var("APP_DEBUG").is_ok(),
    }
}
```

## Configuration Precedence

### Merging Configuration

```rust
fn load_config() -> Result<Config, Box<dyn std::error::Error>> {
    // 1. Load defaults
    let mut config = Config::default();
    
    // 2. Load from file if it exists
    if let Ok(file_config) = Config::load("config.toml") {
        config.merge(file_config);
    }
    
    // 3. Override with environment variables
    if let Ok(host) = std::env::var("APP_HOST") {
        config.host = host;
    }
    
    // 4. Override with command-line arguments
    let cli = Cli::parse();
    if let Some(host) = cli.host {
        config.host = host;
    }
    
    Ok(config)
}
```

## Best Practices

1. **Use configuration files** - Allow users to configure behavior
2. **Support environment variables** - Useful for deployment
3. **Provide defaults** - Sensible defaults reduce configuration
4. **Document configuration** - Explain all options
5. **Validate configuration** - Check for invalid values
6. **Use precedence** - Clear priority order

## Related Topics

- [CLI Architecture](./cli-architecture.md) - Overall CLI design
- [Command Dispatch](./command-dispatch.md) - Routing commands
- [Shell Integration](./shell-integration.md) - Shell completion
