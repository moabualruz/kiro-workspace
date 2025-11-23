#![allow(
    clippy::should_implement_trait,
    clippy::wrong_self_convention,
    clippy::too_many_arguments,
    clippy::vec_init_then_push,
    dead_code
)]

//! # Workspace Tools Library
//!
//! A comprehensive automation and code generation framework for managing enterprise workspaces,
//! boilerplates, and development workflows.
//!
//! ## Module Hierarchy
//!
//! The library is organized into six primary modules:
//!
//! ```text
//! workspace-tools
//! ├── core              - Core abstractions and domain models
//! ├── cli               - Command-line interface framework
//! ├── commands          - Command implementations
//! ├── infrastructure    - Service implementations and infrastructure
//! ├── utils             - Shared utility functions
//! └── deprecated        - Deprecated code scheduled for removal
//! ```
//!
//! ## Core Modules
//!
//! ### Core Abstractions
//!
//! Defines fundamental traits and types that form the foundation of the system:
//! - **Workspace**: Represents a development workspace
//! - **Project**: Represents a project within a workspace
//! - **Entity**: Represents domain entities
//! - **Identity**: Identity and namespace management
//! - **Versioning**: Version management and tracking
//!
//! Example:
//! ```ignore
//! use workspace_tools::core::workspace::Workspace;
//! use workspace_tools::core::project::Project;
//!
//! let workspace = Workspace::new("my-workspace")?;
//! let project = workspace.create_project("my-project")?;
//! ```
//!
//! ### CLI Framework
//!
//! Provides a comprehensive command-line interface framework:
//! - **Parser**: Command-line argument parsing using Clap
//! - **Router**: Command routing and dispatch
//! - **Registry**: Command metadata and discovery
//! - **Help**: Comprehensive help system
//! - **Error Handling**: Standardized error codes and messages
//! - **Completion**: Shell completion generation
//!
//! Example:
//! ```ignore
//! use workspace_tools::cli::parser::CliParser;
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let cli = CliParser::parse();
//!     Ok(())
//! }
//! ```
//!
//! ### Command Implementations
//!
//! Implements all CLI commands organized by category:
//! - **Project Management**: `project` - Create, list, and manage projects
//! - **Entity Management**: `entity` - Create and manage domain entities
//! - **Code Generation**: `generate` - Generate code from templates
//! - **Boilerplate**: `boilerplate` - Manage boilerplate templates
//! - **Build & Test**: `build`, `test` - Build and test commands
//! - **Standards**: `standards` - Standards enforcement and validation
//! - **Validation**: `validate_schemas` - Schema validation
//! - **Specification**: `spec` - Specification management
//! - **Learning**: `learning` - Learning system commands
//! - **Linting**: `lint` - Code linting
//! - **Scaffolding**: `scaffold` - Project scaffolding
//! - **Snapshots**: `snapshot` - Snapshot testing
//! - **Documents**: `document` - Document management
//! - **Migration**: `migrate` - Data migration
//! - **Dataset**: `dataset_builder` - Dataset building
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::project;
//!
//! let result = project::create_project("my-project").await?;
//! ```
//!
//! ### Infrastructure Layer
//!
//! Contains all service implementations and infrastructure components:
//! - **Generation**: Code generation engine
//! - **Governance**: Governance and compliance
//! - **Standards**: Standards enforcement
//! - **Workflow**: Workflow orchestration
//! - **Learning**: Learning system
//! - **LLM Integration**: Large language model integration
//! - **Protocol**: Protocol handling
//! - **Build**: Build system and metrics
//! - **Testing**: Testing utilities
//! - **Metadata**: Metadata management
//! - **Storage**: Storage layer
//! - **Telemetry**: Monitoring and observability
//! - **MCP**: Model Context Protocol server
//! - **Boilerplate Management**: Boilerplate template management
//! - **Document Management**: Document handling
//! - **Migration**: Migration utilities
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::generation::CodeGenerator;
//!
//! let generator = CodeGenerator::new();
//! let code = generator.generate("template", context).await?;
//! ```
//!
//! ### Shared Utilities
//!
//! Provides common utility functions used across the application:
//! - **Colors**: Terminal color utilities for formatted output
//! - **Execution**: Command execution utilities
//! - **Filesystem**: File system operations
//! - **Project**: Project-related utilities
//!
//! Example:
//! ```ignore
//! use workspace_tools::utils::colors::*;
//! use workspace_tools::utils::exec::*;
//!
//! println!("{}", "Success".green());
//! let output = run_command("cargo", &["build"])?;
//! ```
//!
//! ### Deprecated Code
//!
//! Contains code that has been deprecated and is scheduled for removal.
//! Users should migrate to the recommended alternatives as documented in
//! the deprecation notices.
//!
//! **Migration Timeline**:
//! - Current Status: Deprecated items are isolated in this module
//! - Migration Period: 6 months from deprecation announcement
//! - Removal: Items will be removed in the next major version
//!
//! See `src/deprecated/DEPRECATION.md` for detailed migration guidance.
//!
//! ## Public API
//!
//! The library re-exports commonly used infrastructure modules for convenient access:

/// Core abstractions and traits
///
/// Defines fundamental types and traits for the workspace system:
/// - Workspace management
/// - Project management
/// - Entity definitions
/// - Identity and namespace management
/// - Versioning and initialization
/// - Error types and handling
pub mod core;

/// Deprecated code module
///
/// This module contains code that has been deprecated and is scheduled for removal.
/// Users should migrate to the recommended alternatives as documented in the
/// deprecation notices.
///
/// # Deprecation Timeline
///
/// - **Current Status**: Deprecated items are isolated in this module
/// - **Migration Period**: 6 months from deprecation announcement
/// - **Removal**: Items will be removed in the next major version
///
/// # Migration Guide
///
/// For detailed migration instructions, see `src/deprecated/DEPRECATION.md`.
pub mod deprecated;

/// CLI framework
///
/// Provides a comprehensive command-line interface framework including:
/// - Command-line argument parsing using Clap
/// - Hierarchical command routing and dispatch
/// - Command metadata and discovery
/// - Comprehensive help system
/// - Standardized error codes and messages
/// - Shell completion generation
///
/// # Example
///
/// ```ignore
/// use workspace_tools::cli::parser::CliParser;
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     let cli = CliParser::parse();
///     Ok(())
/// }
/// ```
pub mod cli;

/// Command implementations
///
/// Implements all CLI commands organized by category:
/// - Project management
/// - Entity management
/// - Code generation
/// - Boilerplate management
/// - Build and testing
/// - Standards enforcement
/// - Validation
/// - Specification management
/// - Learning system
/// - Linting
/// - Scaffolding
/// - Snapshot testing
/// - Document management
/// - Migration
/// - Dataset building
pub mod commands;

/// Infrastructure layer containing all service implementations
///
/// Contains all infrastructure-level implementations including:
/// - Code generation engine
/// - Governance and compliance
/// - Standards enforcement
/// - Workflow orchestration
/// - Learning system
/// - LLM integration
/// - Protocol handling
/// - Build system and metrics
/// - Testing utilities
/// - Metadata management
/// - Storage layer
/// - Telemetry and monitoring
/// - MCP server
/// - Boilerplate management
/// - Document management
/// - Migration utilities
pub mod infrastructure;

/// Shared utilities
///
/// Provides common utility functions used across the application:
/// - Terminal color utilities
/// - Command execution utilities
/// - File system operations
/// - Project-related utilities
pub mod utils;

// Re-export infrastructure modules for easier access
pub use infrastructure::{
    boilerplate_management, build, document_management, generation, governance, learning,
    llm_integration, mcp, metadata, migration, protocol, standards, storage, telemetry, testing,
    workflow,
};

// Re-export key infrastructure types
pub use infrastructure::{
    Boilerplate, BuildConfig, BuildExecutor, DocumentManagementService, GenerationConfig,
    GenerationOutput, GenerationOrchestrator, GovernanceError, LLMClient, MetadataResult,
    ProtocolCoordinator, StandardsValidator, StorageError, Template, TemplateRenderer,
    WorkflowEngine, WorkflowError,
};

// Re-export core types
pub use core::{CoreError, CoreResult, Entity, Project, Workspace, WorkspaceType};

// Re-export CLI types
pub use cli::{CliError, CliParser};

/// Commonly used types and traits
///
/// This prelude module re-exports frequently used types from the library
/// for convenient access in applications using this library.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::prelude::*;
/// ```
#[allow(ambiguous_glob_reexports)]
pub mod prelude {
    // Core types
    pub use crate::core::prelude::*;

    // CLI types
    pub use crate::cli::prelude::*;

    // Infrastructure types
    pub use crate::infrastructure::prelude::*;

    // Utils types
    pub use crate::utils::*;
}
