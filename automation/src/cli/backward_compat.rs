/// Backward compatibility module for wst → AutoHelper migration
///
/// This module provides command aliasing and deprecation warnings to support
/// the transition from the legacy `wst` command to the new `autohelper` command.

use std::env;

/// Represents the command name used to invoke the tool
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandName {
    /// Legacy command name
    Wst,
    /// New command name
    AutoHelper,
}

impl CommandName {
    /// Detect which command name was used to invoke the tool
    pub fn detect() -> Self {
        let program = env::args().next().unwrap_or_default();
        if program.contains("wst") {
            CommandName::Wst
        } else {
            CommandName::AutoHelper
        }
    }

    /// Check if using legacy command
    pub fn is_legacy(&self) -> bool {
        matches!(self, CommandName::Wst)
    }

    /// Get the canonical command name
    pub fn canonical(&self) -> &'static str {
        match self {
            CommandName::Wst => "autohelper",
            CommandName::AutoHelper => "autohelper",
        }
    }
}

/// Deprecation warning configuration
#[derive(Debug, Clone)]
pub struct DeprecationConfig {
    /// Whether to show deprecation warnings
    pub show_warnings: bool,
    /// Whether to require explicit flag for legacy commands
    pub require_flag: bool,
    /// Migration guide URL
    pub migration_url: String,
}

impl Default for DeprecationConfig {
    fn default() -> Self {
        Self {
            show_warnings: true,
            require_flag: false,
            migration_url: "https://docs.workspace.dev/migration".to_string(),
        }
    }
}

/// Show deprecation warning for legacy command
pub fn show_deprecation_warning(config: &DeprecationConfig) {
    if !config.show_warnings {
        return;
    }

    eprintln!();
    eprintln!("⚠️  DEPRECATION WARNING");
    eprintln!("  The 'wst' command is deprecated and will be removed in a future version.");
    eprintln!("  Please migrate to 'autohelper' for continued support.");
    eprintln!();
    eprintln!("  Migration guide: {}", config.migration_url);
    eprintln!();
}

/// Check if legacy command requires explicit flag
pub fn check_legacy_flag_requirement(config: &DeprecationConfig) -> Result<(), String> {
    if config.require_flag {
        // Check if --allow-deprecated flag is present
        if !env::args().any(|arg| arg == "--allow-deprecated") {
            return Err(
                "The 'wst' command requires the --allow-deprecated flag.\n\
                 Please migrate to 'autohelper' or use --allow-deprecated to continue.\n\
                 Migration guide: https://docs.workspace.dev/migration"
                    .to_string(),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_name_detection() {
        let wst = CommandName::Wst;
        assert!(wst.is_legacy());
        assert_eq!(wst.canonical(), "autohelper");

        let autohelper = CommandName::AutoHelper;
        assert!(!autohelper.is_legacy());
        assert_eq!(autohelper.canonical(), "autohelper");
    }

    #[test]
    fn test_deprecation_config_default() {
        let config = DeprecationConfig::default();
        assert!(config.show_warnings);
        assert!(!config.require_flag);
        assert_eq!(config.migration_url, "https://docs.workspace.dev/migration");
    }
}
