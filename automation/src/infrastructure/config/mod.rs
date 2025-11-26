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

pub use configuration::{
    Configuration, ConfigError, ConfigResult,
    InMemoryConfiguration,
};

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::configuration::{
        Configuration, ConfigError, ConfigResult,
        InMemoryConfiguration,
    };
}
