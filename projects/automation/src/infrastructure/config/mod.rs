//! Configuration management for application settings.
//!
//! This module handles loading and managing application configuration from environment
//! variables and configuration files.
//!
//! # Examples
//!
//! ```ignore
//! use workspace_tools::infrastructure::config::{Configuration, InMemoryConfiguration};
//!
//! let config = InMemoryConfiguration::new();
//! config.set("database_url", "sqlite://data.db".to_string())?;
//! let db_url = config.get("database_url")?;
//! ```

pub mod configuration;
pub mod configuration_manager;

pub use configuration::{ConfigError, ConfigResult, Configuration, InMemoryConfiguration};
pub use configuration_manager::{CachedConfig, ConfigurationManager};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::configuration::{
        ConfigError, ConfigResult, Configuration, InMemoryConfiguration,
    };
    pub use super::configuration_manager::{CachedConfig, ConfigurationManager};
}
