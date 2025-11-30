// Copyright (c) 2025 Workspace Tools Contributors
// SPDX-License-Identifier: MIT
//
// This file is part of Workspace Tools, a comprehensive automation and code generation
// framework for managing enterprise workspaces, boilerplates, and development workflows.
//
// Licensed under the MIT License. See LICENSE file in the project root for full license text.

#![allow(
    clippy::should_implement_trait,
    clippy::wrong_self_convention,
    clippy::too_many_arguments,
    clippy::vec_init_then_push,
    dead_code,
    unused_imports
)]
#![deny(unsafe_code)]

//! # Workspace Tools Library
//!
//! A comprehensive automation and code generation framework for managing enterprise workspaces,
//! boilerplates, and development workflows.
//!
//! ## Layered Architecture
//!
//! This library implements a four-layer architecture with strict compile-time dependency enforcement:
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────┐
//! │ Presentation Layer (Interface)                          │
//! │ - CLI command parsing and execution                     │
//! │ - Response formatting and output                        │
//! │ - User interaction orchestration                        │
//! └─────────────────────────────────────────────────────────┘
//!                           ↓ depends on
//! ┌─────────────────────────────────────────────────────────┐
//! │ Application Layer                                       │
//! │ - Use case orchestration                                │
//! │ - Command/Query handling                                │
//! │ - Transaction boundaries                                │
//! └─────────────────────────────────────────────────────────┘
//!                           ↓ depends on
//! ┌─────────────────────────────────────────────────────────┐
//! │ Infrastructure Layer                                    │
//! │ - Repository implementations                            │
//! │ - External service adapters                             │
//! │ - Data persistence                                      │
//! └─────────────────────────────────────────────────────────┘
//!                           ↓ depends on
//! ┌─────────────────────────────────────────────────────────┐
//! │ Domain Layer                                            │
//! │ - Core business logic and rules                         │
//! │ - Domain entities and aggregates                        │
//! │ - Value objects and domain events                       │
//! └─────────────────────────────────────────────────────────┘
//! ```
//!
//! ### Dependency Rules
//!
//! **Rule 1: Unidirectional Dependencies**
//! - Dependencies MUST flow only downward
//! - No layer may depend on layers above it
//! - Enforced at compile-time by Rust's module visibility system
//!
//! **Rule 2: Single Layer Classification**
//! - Each module belongs to exactly one architectural layer
//! - No module contains logic from multiple layers
//!
//! **Rule 3: Module Visibility**
//! - Domain layer: All types are `pub` (no external dependencies to hide)
//! - Infrastructure layer: Public APIs are `pub`, internal details are `pub(crate)`
//! - Application layer: Handlers and services are `pub`, internal state is `pub(crate)`
//! - Interface layer: CLI commands are `pub`, internal parsing is `pub(crate)`
//!
//! ### Verification
//!
//! Compile-time verification is automatic:
//! - `cargo build` will fail if any layer violates dependency rules
//! - `cargo check` provides fast feedback on violations
//! - Rust compiler reports specific modules and layers involved in violations
//!
//! For detailed architecture documentation, see [ARCHITECTURE.md](./ARCHITECTURE.md).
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

/// Domain layer - Core business logic and domain models
///
/// This module contains the core business logic and domain knowledge of the automation system.
/// It includes entities, value objects, aggregates, domain events, services, and repository
/// trait definitions. The domain layer has no external dependencies and represents pure
/// business logic.
///
/// # Architecture
///
/// The domain layer is organized into the following submodules:
/// - `entities`: Domain entities with identity and lifecycle
/// - `value_objects`: Immutable objects representing domain concepts
/// - `aggregates`: Clusters of entities and value objects
/// - `events`: Domain events representing significant business occurrences
/// - `services`: Stateless services encapsulating business logic
/// - `repositories`: Trait definitions for data access (implementations in infrastructure layer)
///
/// # Example
///
/// ```ignore
/// use workspace_tools::domain::prelude::*;
///
/// let workspace = Workspace::new("ws-1".to_string(), "My Workspace".to_string())?;
/// ```
pub mod domain;

/// Documentation generation module
///
/// Provides automated documentation generation for Rust projects including:
/// - README files with project overview and examples
/// - CLI command references
/// - Architecture documentation
/// - API documentation
///
/// # Example
///
/// ```ignore
/// use workspace_tools::documentation::prelude::*;
///
/// let config = DocumentationConfig::new(
///     "my-project".to_string(),
///     "Project description".to_string(),
///     "./docs".into(),
/// );
/// ```
pub mod documentation;

/// Website generation module
///
/// Provides automated website generation for Rust projects including:
/// - Directory structure management
/// - Project metadata extraction
/// - Content generation (overview, installation guides, CLI reference)
/// - Generated content verification
///
/// # Example
///
/// ```ignore
/// use workspace_tools::website_generator::prelude::*;
///
/// let generator = DefaultWebsiteGenerator::new();
/// generator.generate(std::path::Path::new("."))?;
/// ```
pub mod website_generator;

/// Application layer - Use case orchestration and command/query handling
///
/// This module contains the application services, command handlers, query handlers,
/// and the command/event buses that orchestrate domain logic to fulfill user requests.
/// The application layer depends on the domain and infrastructure layers but is
/// independent of the presentation layer.
///
/// # Architecture
///
/// The application layer is organized into the following submodules:
/// - `commands`: Command types representing requests to perform actions
/// - `queries`: Query types representing requests to retrieve data
/// - `handlers`: Command and query handlers that process requests
/// - `dtos`: Data transfer objects for request/response models
/// - `services`: Application services that coordinate operations
/// - `command_bus`: Central dispatcher for commands
/// - `event_bus`: Central dispatcher for domain events
///
/// # Example
///
/// ```ignore
/// use workspace_tools::application::CommandBus;
///
/// let bus = CommandBus::new();
/// ```
pub mod application;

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

/// Interface layer - User-facing interfaces and external communication
///
/// This module contains the presentation layer components including CLI commands,
/// response formatting, error handling, and event listeners. The interface layer
/// is responsible for handling user interaction and delegating to the application layer.
///
/// # Architecture
///
/// The interface layer is organized into three main components:
/// - `cli`: Command-line interface with command definitions, parsers, and formatters
/// - `error_handler`: Conversion of domain/application errors to user-friendly messages
/// - `event_listeners`: Listeners for domain events that trigger side effects
///
/// # Dependency Rules
///
/// The interface layer depends on:
/// - Application layer (for use case orchestration)
/// - Domain layer (for domain types and events)
///
/// The interface layer SHALL NOT depend on:
/// - Infrastructure layer (access only through application layer)
/// - Other interface components (except through public APIs)
pub mod interface;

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
    boilerplate_management, build, dependency_updates, document_management, generation, governance,
    learning, llm_integration, mcp, metadata, migration, protocol, standards, storage, telemetry,
    testing, workflow,
};

// Re-export domain modules for easier access
pub use domain::prelude as domain_prelude;

// Re-export CLI types
pub use cli::CliParser;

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
    // Utils types
    pub use crate::utils::*;
}
