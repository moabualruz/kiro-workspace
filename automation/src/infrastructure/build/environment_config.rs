//! Build environment configuration for cross-platform compilation.
//!
//! This module provides utilities for configuring platform-specific compiler flags,
//! linker settings, and environment variables needed for cross-compilation.

use crate::infrastructure::build::cross_platform::{Architecture, BuildTarget, OperatingSystem};
use std::collections::HashMap;
use thiserror::Error;

/// Errors that can occur during environment configuration.
#[derive(Debug, Error)]
pub enum EnvironmentConfigError {
    /// Invalid configuration provided
    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),

    /// Failed to validate configuration
    #[error("Configuration validation failed: {0}")]
    ValidationFailed(String),

    /// Unsupported platform combination
    #[error("Unsupported platform: {0}")]
    UnsupportedPlatform(String),
}

/// Build environment configuration for a specific target.
#[derive(Debug, Clone)]
pub struct BuildEnvironment {
    /// Target platform
    pub target: BuildTarget,

    /// Environment variables to set during build
    pub env_vars: HashMap<String, String>,

    /// Compiler flags (RUSTFLAGS)
    pub compiler_flags: Vec<String>,

    /// Linker settings
    pub linker_settings: LinkerSettings,
}

/// Linker configuration for a specific target.
#[derive(Debug, Clone)]
pub struct LinkerSettings {
    /// Linker executable name or path
    pub linker: Option<String>,

    /// Linker flags
    pub linker_flags: Vec<String>,

    /// Library search paths
    pub lib_paths: Vec<String>,
}

impl LinkerSettings {
    /// Creates new linker settings.
    pub fn new() -> Self {
        Self {
            linker: None,
            linker_flags: vec![],
            lib_paths: vec![],
        }
    }

    /// Sets the linker executable.
    pub fn with_linker(mut self, linker: String) -> Self {
        self.linker = Some(linker);
        self
    }

    /// Adds a linker flag.
    pub fn add_linker_flag(mut self, flag: String) -> Self {
        self.linker_flags.push(flag);
        self
    }

    /// Adds a library search path.
    pub fn add_lib_path(mut self, path: String) -> Self {
        self.lib_paths.push(path);
        self
    }
}

impl Default for LinkerSettings {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for configuring build environments.
pub trait BuildEnvironmentConfigurator {
    /// Configures the build environment for a specific target.
    ///
    /// # Arguments
    ///
    /// * `target` - The build target to configure
    ///
    /// # Returns
    ///
    /// A configured `BuildEnvironment` or an error if configuration fails.
    fn configure(&self, target: &BuildTarget) -> Result<BuildEnvironment, EnvironmentConfigError>;

    /// Validates a build environment configuration.
    ///
    /// # Arguments
    ///
    /// * `env` - The environment to validate
    ///
    /// # Returns
    ///
    /// `Ok(())` if valid, or an error describing the validation failure.
    fn validate(&self, env: &BuildEnvironment) -> Result<(), EnvironmentConfigError>;

    /// Configures multiple targets and returns all environments.
    ///
    /// # Arguments
    ///
    /// * `targets` - The build targets to configure
    ///
    /// # Returns
    ///
    /// A vector of configured environments or an error if any configuration fails.
    fn configure_all(
        &self,
        targets: &[BuildTarget],
    ) -> Result<Vec<BuildEnvironment>, EnvironmentConfigError> {
        targets.iter().map(|t| self.configure(t)).collect()
    }
}

/// Default implementation of BuildEnvironmentConfigurator.
pub struct DefaultBuildEnvironmentConfigurator;

impl DefaultBuildEnvironmentConfigurator {
    /// Creates a new default build environment configurator.
    pub fn new() -> Self {
        Self
    }

    /// Configures environment for Linux targets.
    fn configure_linux(
        &self,
        target: &BuildTarget,
    ) -> Result<BuildEnvironment, EnvironmentConfigError> {
        let mut env_vars = HashMap::new();
        let mut compiler_flags = vec![];

        match target.arch {
            Architecture::X86_64 => {
                // x86_64 Linux typically doesn't need special flags
                env_vars.insert("CARGO_CFG_TARGET_ARCH".to_string(), "x86_64".to_string());
                env_vars.insert("CARGO_CFG_TARGET_OS".to_string(), "linux".to_string());
            },
            Architecture::ARM64 => {
                compiler_flags.push("-C".to_string());
                compiler_flags.push("target-feature=+crt-static".to_string());
                env_vars.insert("CARGO_CFG_TARGET_ARCH".to_string(), "aarch64".to_string());
                env_vars.insert("CARGO_CFG_TARGET_OS".to_string(), "linux".to_string());
            },
        }

        let linker_settings = LinkerSettings::new();

        Ok(BuildEnvironment {
            target: target.clone(),
            env_vars,
            compiler_flags,
            linker_settings,
        })
    }

    /// Configures environment for macOS targets.
    fn configure_macos(
        &self,
        target: &BuildTarget,
    ) -> Result<BuildEnvironment, EnvironmentConfigError> {
        let mut env_vars = HashMap::new();
        let mut compiler_flags = vec![];

        match target.arch {
            Architecture::X86_64 => {
                compiler_flags.push("-C".to_string());
                compiler_flags.push("link-arg=-mmacosx-version-min=10.13".to_string());
                env_vars.insert("CARGO_CFG_TARGET_ARCH".to_string(), "x86_64".to_string());
                env_vars.insert("CARGO_CFG_TARGET_OS".to_string(), "macos".to_string());
            },
            Architecture::ARM64 => {
                compiler_flags.push("-C".to_string());
                compiler_flags.push("link-arg=-mmacosx-version-min=11.0".to_string());
                env_vars.insert("CARGO_CFG_TARGET_ARCH".to_string(), "aarch64".to_string());
                env_vars.insert("CARGO_CFG_TARGET_OS".to_string(), "macos".to_string());
            },
        }

        let linker_settings = LinkerSettings::new();

        Ok(BuildEnvironment {
            target: target.clone(),
            env_vars,
            compiler_flags,
            linker_settings,
        })
    }

    /// Configures environment for Windows targets.
    fn configure_windows(
        &self,
        target: &BuildTarget,
    ) -> Result<BuildEnvironment, EnvironmentConfigError> {
        let mut env_vars = HashMap::new();
        let compiler_flags = vec![];

        match target.arch {
            Architecture::X86_64 => {
                env_vars.insert("CARGO_CFG_TARGET_ARCH".to_string(), "x86_64".to_string());
                env_vars.insert("CARGO_CFG_TARGET_OS".to_string(), "windows".to_string());
                env_vars.insert("CARGO_CFG_TARGET_ENV".to_string(), "msvc".to_string());
            },
            Architecture::ARM64 => {
                return Err(EnvironmentConfigError::UnsupportedPlatform(
                    "Windows ARM64 is not currently supported".to_string(),
                ));
            },
        }

        let linker_settings = LinkerSettings::new();

        Ok(BuildEnvironment {
            target: target.clone(),
            env_vars,
            compiler_flags,
            linker_settings,
        })
    }
}

impl Default for DefaultBuildEnvironmentConfigurator {
    fn default() -> Self {
        Self::new()
    }
}

impl BuildEnvironmentConfigurator for DefaultBuildEnvironmentConfigurator {
    fn configure(&self, target: &BuildTarget) -> Result<BuildEnvironment, EnvironmentConfigError> {
        // Validate target first
        target
            .validate()
            .map_err(EnvironmentConfigError::InvalidConfiguration)?;

        let env = match target.os {
            OperatingSystem::Linux => self.configure_linux(target)?,
            OperatingSystem::MacOS => self.configure_macos(target)?,
            OperatingSystem::Windows => self.configure_windows(target)?,
        };

        self.validate(&env)?;
        Ok(env)
    }

    fn validate(&self, env: &BuildEnvironment) -> Result<(), EnvironmentConfigError> {
        // Validate that required environment variables are set
        if !env.env_vars.contains_key("CARGO_CFG_TARGET_OS") {
            return Err(EnvironmentConfigError::ValidationFailed(
                "Missing CARGO_CFG_TARGET_OS environment variable".to_string(),
            ));
        }

        if !env.env_vars.contains_key("CARGO_CFG_TARGET_ARCH") {
            return Err(EnvironmentConfigError::ValidationFailed(
                "Missing CARGO_CFG_TARGET_ARCH environment variable".to_string(),
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linker_settings_builder() {
        let settings = LinkerSettings::new()
            .with_linker("gcc".to_string())
            .add_linker_flag("-fPIC".to_string())
            .add_lib_path("/usr/lib".to_string());

        assert_eq!(settings.linker, Some("gcc".to_string()));
        assert_eq!(settings.linker_flags, vec!["-fPIC".to_string()]);
        assert_eq!(settings.lib_paths, vec!["/usr/lib".to_string()]);
    }

    #[test]
    fn test_configure_linux_x86_64() {
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::linux_x86_64();

        let env = configurator
            .configure(&target)
            .expect("Configuration failed");

        assert_eq!(env.target.name, "linux-x86_64");
        assert!(env.env_vars.contains_key("CARGO_CFG_TARGET_OS"));
        assert!(env.env_vars.contains_key("CARGO_CFG_TARGET_ARCH"));
        assert_eq!(
            env.env_vars.get("CARGO_CFG_TARGET_OS"),
            Some(&"linux".to_string())
        );
        assert_eq!(
            env.env_vars.get("CARGO_CFG_TARGET_ARCH"),
            Some(&"x86_64".to_string())
        );
    }

    #[test]
    fn test_configure_macos_x86_64() {
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::macos_x86_64();

        let env = configurator
            .configure(&target)
            .expect("Configuration failed");

        assert_eq!(env.target.name, "macos-x86_64");
        assert!(env.env_vars.contains_key("CARGO_CFG_TARGET_OS"));
        assert_eq!(
            env.env_vars.get("CARGO_CFG_TARGET_OS"),
            Some(&"macos".to_string())
        );
        assert!(!env.compiler_flags.is_empty());
    }

    #[test]
    fn test_configure_macos_arm64() {
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::macos_arm64();

        let env = configurator
            .configure(&target)
            .expect("Configuration failed");

        assert_eq!(env.target.name, "macos-arm64");
        assert_eq!(
            env.env_vars.get("CARGO_CFG_TARGET_ARCH"),
            Some(&"aarch64".to_string())
        );
    }

    #[test]
    fn test_configure_windows_x86_64() {
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::windows_x86_64();

        let env = configurator
            .configure(&target)
            .expect("Configuration failed");

        assert_eq!(env.target.name, "windows-x86_64");
        assert_eq!(
            env.env_vars.get("CARGO_CFG_TARGET_OS"),
            Some(&"windows".to_string())
        );
        assert_eq!(
            env.env_vars.get("CARGO_CFG_TARGET_ENV"),
            Some(&"msvc".to_string())
        );
    }

    #[test]
    fn test_validate_valid_environment() {
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::linux_x86_64();
        let env = configurator
            .configure(&target)
            .expect("Configuration failed");

        assert!(configurator.validate(&env).is_ok());
    }

    #[test]
    fn test_validate_missing_os_variable() {
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::linux_x86_64();
        let mut env = configurator
            .configure(&target)
            .expect("Configuration failed");

        env.env_vars.remove("CARGO_CFG_TARGET_OS");

        assert!(configurator.validate(&env).is_err());
    }

    #[test]
    fn test_configure_all_targets() {
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let targets = vec![BuildTarget::linux_x86_64(), BuildTarget::macos_x86_64()];

        let envs = configurator
            .configure_all(&targets)
            .expect("Configuration failed");

        assert_eq!(envs.len(), 2);
        assert_eq!(envs[0].target.name, "linux-x86_64");
        assert_eq!(envs[1].target.name, "macos-x86_64");
    }

    #[test]
    fn test_configure_invalid_target() {
        let configurator = DefaultBuildEnvironmentConfigurator::new();
        let target = BuildTarget::new(
            "invalid".to_string(),
            "invalid-target".to_string(),
            OperatingSystem::Linux,
            Architecture::X86_64,
            String::new(),
            vec![],
        );

        assert!(configurator.configure(&target).is_err());
    }
}
