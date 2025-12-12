// Template: Configuration Struct
// Use this template when defining application configuration
// Replace {{ConfigName}} with your config struct name

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {{ConfigName}} {
    /// Server configuration
    pub server: ServerConfig,

    /// Database configuration
    pub database: DatabaseConfig,

    /// Logging configuration
    pub logging: LoggingConfig,

    /// Feature flags
    #[serde(default)]
    pub features: FeaturesConfig,
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Server host
    #[serde(default = "default_host")]
    pub host: String,

    /// Server port
    #[serde(default = "default_port")]
    pub port: u16,

    /// Request timeout in seconds
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,

    /// Maximum concurrent connections
    #[serde(default = "default_max_connections")]
    pub max_connections: usize,
}

/// Database configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Database URL
    pub url: String,

    /// Connection pool size
    #[serde(default = "default_pool_size")]
    pub pool_size: u32,

    /// Enable SSL
    #[serde(default)]
    pub ssl: bool,

    /// Database timeout in seconds
    #[serde(default = "default_db_timeout")]
    pub timeout_secs: u64,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level (debug, info, warn, error)
    #[serde(default = "default_log_level")]
    pub level: String,

    /// Log format (json, text)
    #[serde(default = "default_log_format")]
    pub format: String,

    /// Log file path (optional)
    pub file: Option<PathBuf>,

    /// Enable console output
    #[serde(default = "default_console")]
    pub console: bool,
}

/// Feature flags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeaturesConfig {
    /// Enable caching
    #[serde(default)]
    pub caching: bool,

    /// Enable metrics
    #[serde(default)]
    pub metrics: bool,

    /// Enable tracing
    #[serde(default)]
    pub tracing: bool,
}

// Default value functions
fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    8080
}

fn default_timeout() -> u64 {
    30
}

fn default_max_connections() -> usize {
    100
}

fn default_pool_size() -> u32 {
    10
}

fn default_db_timeout() -> u64 {
    30
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_log_format() -> String {
    "text".to_string()
}

fn default_console() -> bool {
    true
}

impl {{ConfigName}} {
    /// Load configuration from TOML file
    pub fn from_file(path: &std::path::Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }

    /// Load configuration from environment variables
    pub fn from_env() -> anyhow::Result<Self> {
        let config = {{ConfigName}} {
            server: ServerConfig {
                host: std::env::var("SERVER_HOST").unwrap_or_else(|_| default_host()),
                port: std::env::var("SERVER_PORT")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or_else(default_port),
                timeout_secs: std::env::var("SERVER_TIMEOUT")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or_else(default_timeout),
                max_connections: std::env::var("SERVER_MAX_CONNECTIONS")
                    .ok()
                    .and_then(|m| m.parse().ok())
                    .unwrap_or_else(default_max_connections),
            },
            database: DatabaseConfig {
                url: std::env::var("DATABASE_URL")?,
                pool_size: std::env::var("DATABASE_POOL_SIZE")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or_else(default_pool_size),
                ssl: std::env::var("DATABASE_SSL")
                    .ok()
                    .map(|v| v.to_lowercase() == "true")
                    .unwrap_or(false),
                timeout_secs: std::env::var("DATABASE_TIMEOUT")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or_else(default_db_timeout),
            },
            logging: LoggingConfig {
                level: std::env::var("LOG_LEVEL").unwrap_or_else(|_| default_log_level()),
                format: std::env::var("LOG_FORMAT").unwrap_or_else(|_| default_log_format()),
                file: std::env::var("LOG_FILE").ok().map(PathBuf::from),
                console: std::env::var("LOG_CONSOLE")
                    .ok()
                    .map(|v| v.to_lowercase() == "true")
                    .unwrap_or_else(default_console),
            },
            features: FeaturesConfig {
                caching: std::env::var("FEATURE_CACHING")
                    .ok()
                    .map(|v| v.to_lowercase() == "true")
                    .unwrap_or(false),
                metrics: std::env::var("FEATURE_METRICS")
                    .ok()
                    .map(|v| v.to_lowercase() == "true")
                    .unwrap_or(false),
                tracing: std::env::var("FEATURE_TRACING")
                    .ok()
                    .map(|v| v.to_lowercase() == "true")
                    .unwrap_or(false),
            },
        };
        Ok(config)
    }

    /// Validate configuration
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.server.port == 0 {
            anyhow::bail!("Server port must be greater than 0");
        }

        if self.database.pool_size == 0 {
            anyhow::bail!("Database pool size must be greater than 0");
        }

        if self.database.url.is_empty() {
            anyhow::bail!("Database URL is required");
        }

        Ok(())
    }
}

impl Default for {{ConfigName}} {
    fn default() -> Self {
        {{ConfigName}} {
            server: ServerConfig {
                host: default_host(),
                port: default_port(),
                timeout_secs: default_timeout(),
                max_connections: default_max_connections(),
            },
            database: DatabaseConfig {
                url: "postgres://localhost/app".to_string(),
                pool_size: default_pool_size(),
                ssl: false,
                timeout_secs: default_db_timeout(),
            },
            logging: LoggingConfig {
                level: default_log_level(),
                format: default_log_format(),
                file: None,
                console: default_console(),
            },
            features: FeaturesConfig {
                caching: false,
                metrics: false,
                tracing: false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = {{ConfigName}}::default();
        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.logging.level, "info");
    }

    #[test]
    fn test_config_validation_valid() {
        let config = {{ConfigName}}::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validation_invalid_port() {
        let mut config = {{ConfigName}}::default();
        config.server.port = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_validation_invalid_pool_size() {
        let mut config = {{ConfigName}}::default();
        config.database.pool_size = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_serialization() {
        let config = {{ConfigName}}::default();
        let serialized = toml::to_string(&config);
        assert!(serialized.is_ok());
    }

    #[test]
    fn test_config_deserialization() {
        let toml_str = r#"
[server]
host = "0.0.0.0"
port = 3000

[database]
url = "postgres://localhost/test"
pool_size = 20

[logging]
level = "debug"
"#;
        let config: Result<{{ConfigName}}, _> = toml::from_str(toml_str);
        assert!(config.is_ok());
        let config = config.unwrap();
        assert_eq!(config.server.host, "0.0.0.0");
        assert_eq!(config.server.port, 3000);
    }
}
