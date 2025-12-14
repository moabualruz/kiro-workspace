//! # Shared Utilities
//!
//! This module contains shared utility functions and types used across the application.
//! These utilities provide common functionality for terminal output, command execution,
//! file operations, and project management.
//!
//! ## Utility Categories
//!
//! ### Terminal Colors ([`colors`])
//!
//! Provides utilities for colored terminal output:
//! - Color formatting for text
//! - Style utilities (bold, italic, underline)
//! - Color constants and presets
//! - Terminal capability detection
//!
//! Example:
//! ```ignore
//! use workspace_tools::utils::colors::*;
//!
//! println!("{}", "Success".green());
//! println!("{}", "Error".red().bold());
//! println!("{}", "Warning".yellow());
//! ```
//!
//! ### Command Execution ([`exec`])
//!
//! Provides utilities for executing external commands:
//! - Command execution with output capture
//! - Error handling and exit codes
//! - Environment variable management
//! - Process management
//!
//! Example:
//! ```ignore
//! use workspace_tools::utils::exec::*;
//!
//! let output = run_command("cargo", &["build"])?;
//! println!("Build output: {}", output);
//! ```
//!
//! ### Filesystem Operations ([`fs`])
//!
//! Provides utilities for file system operations:
//! - File reading and writing
//! - Directory creation and traversal
//! - Path manipulation and validation
//! - File watching and monitoring
//!
//! Example:
//! ```ignore
//! use workspace_tools::utils::fs::*;
//!
//! let content = read_file("config.toml")?;
//! write_file("output.txt", &content)?;
//! create_directory("src/modules")?;
//! ```
//!
//! ### Project Utilities ([`project`])
//!
//! Provides utilities for project management:
//! - Project discovery and listing
//! - Project configuration loading
//! - Project path resolution
//! - Project metadata access
//!
//! Example:
//! ```ignore
//! use workspace_tools::utils::project::*;
//!
//! let projects = find_projects(".")?;
//! let config = load_project_config("my-project")?;
//! ```
//!
//! ## Common Patterns
//!
//! ### Using Colors
//!
//! ```ignore
//! use workspace_tools::utils::colors::*;
//!
//! // Simple color
//! println!("{}", "Info".blue());
//!
//! // Multiple styles
//! println!("{}", "Important".red().bold().underline());
//!
//! // Conditional coloring
//! let status = if success { "OK".green() } else { "FAIL".red() };
//! println!("Status: {}", status);
//! ```
//!
//! ### Executing Commands
//!
//! ```ignore
//! use workspace_tools::utils::exec::*;
//!
//! // Simple command
//! let output = run_command("ls", &["-la"])?;
//!
//! // With environment variables
//! let mut env = std::collections::HashMap::new();
//! env.insert("RUST_LOG", "debug");
//! let output = run_command_with_env("cargo", &["test"], env)?;
//! ```
//!
//! ### File Operations
//!
//! ```ignore
//! use workspace_tools::utils::fs::*;
//!
//! // Read file
//! let content = read_file("src/main.rs")?;
//!
//! // Write file
//! write_file("output.txt", "Hello, World!")?;
//!
//! // Create directory structure
//! create_directory("src/modules/core")?;
//!
//! // List files
//! let files = list_files("src")?;
//! ```
//!
//! ### Project Operations
//!
//! ```ignore
//! use workspace_tools::utils::project::*;
//!
//! // Find all projects
//! let projects = find_projects(".")?;
//!
//! // Get project root
//! let root = get_project_root("my-project")?;
//!
//! // Load configuration
//! let config = load_project_config("my-project")?;
//! ```
//!
//! ## Submodules
//!
//! - [`colors`] - Terminal color utilities
//! - [`exec`] - Command execution utilities
//! - [`fs`] - Filesystem operation utilities
//! - [`project`] - Project management utilities
//!
//! ## Re-exports
//!
//! All utilities are re-exported at the module level for convenient access:
//!
//! ```ignore
//! use workspace_tools::utils::*;
//!
//! // All utilities are available directly
//! println!("{}", "Success".green());
//! let output = run_command("cargo", &["build"])?;
//! let content = read_file("config.toml")?;
//! let projects = find_projects(".")?;
//! ```

pub mod colors;
pub mod exec;
pub mod fs;
pub mod project;
pub mod stack_buffers;

pub use colors::*;
pub use exec::*;
pub use fs::*;
pub use project::*;
pub use stack_buffers::*;
