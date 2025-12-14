//! # Command Implementations
//!
//! This module contains all CLI command implementations organized by category.
//! Each command category is implemented as a submodule with handlers for specific operations.
//!
//! ## Command Categories
//!
//! ### Project Management
//!
//! Commands for managing projects within workspaces:
//! - Create new projects
//! - List existing projects
//! - Configure project settings
//! - Manage project metadata
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::project;
//!
//! let result = project::create_project("my-project").await?;
//! ```
//!
//! ### Entity Management
//!
//! Commands for creating and managing domain entities:
//! - Create new entities
//! - Define entity properties
//! - Generate entity code
//! - Manage entity relationships
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::entity;
//!
//! let result = entity::create_entity("User").await?;
//! ```
//!
//! ### Code Generation
//!
//! Commands for generating code from templates:
//! - Generate from boilerplates
//! - Generate from templates
//! - Generate API endpoints
//! - Generate database models
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::generate;
//!
//! let result = generate::generate_code("template", context).await?;
//! ```
//!
//! ### Boilerplate Management
//!
//! Commands for managing boilerplate templates:
//! - List available boilerplates
//! - Apply boilerplates to projects
//! - Create custom boilerplates
//! - Update boilerplate templates
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::boilerplate;
//!
//! let result = boilerplate::apply_boilerplate("rust-cli").await?;
//! ```
//!
//! ### Build & Test
//!
//! Commands for building and testing projects:
//! - Build projects
//! - Run tests
//! - Generate coverage reports
//! - Validate builds
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::build;
//!
//! let result = build::build_project().await?;
//! ```
//!
//! ### Standards Enforcement
//!
//! Commands for enforcing coding standards:
//! - Check standards compliance
//! - Apply standards fixes
//! - Generate standards reports
//! - Manage standards exceptions
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::standards;
//!
//! let result = standards::check_standards().await?;
//! ```
//!
//! ### Validation
//!
//! Commands for validating schemas and configurations:
//! - Validate JSON schemas
//! - Validate YAML configurations
//! - Validate API specifications
//! - Generate validation reports
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::validate_schemas;
//!
//! let result = validate_schemas::validate("schema.json").await?;
//! ```
//!
//! ### Specification Management
//!
//! Commands for managing specifications:
//! - Create specifications
//! - Update specifications
//! - Generate specification documentation
//! - Validate specifications
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::spec;
//!
//! let result = spec::create_spec("my-feature").await?;
//! ```
//!
//! ### Learning System
//!
//! Commands for the learning system:
//! - Record learning data
//! - Generate learning reports
//! - Analyze patterns
//! - Provide recommendations
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::learning;
//!
//! let result = learning::record_learning(data).await?;
//! ```
//!
//! ### Linting
//!
//! Commands for code linting:
//! - Run linters
//! - Fix linting issues
//! - Generate linting reports
//! - Configure linting rules
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::lint;
//!
//! let result = lint::run_linters().await?;
//! ```
//!
//! ### Scaffolding
//!
//! Commands for project scaffolding:
//! - Generate project structure
//! - Create directory layouts
//! - Initialize configuration files
//! - Set up development environment
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::scaffold;
//!
//! let result = scaffold::scaffold_project("my-project").await?;
//! ```
//!
//! ### Snapshot Testing
//!
//! Commands for snapshot testing:
//! - Create snapshots
//! - Update snapshots
//! - Compare snapshots
//! - Generate snapshot reports
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::snapshot;
//!
//! let result = snapshot::create_snapshot("test").await?;
//! ```
//!
//! ### Document Management
//!
//! Commands for managing documentation:
//! - Generate documentation
//! - Update documentation
//! - Validate documentation
//! - Generate documentation reports
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::document;
//!
//! let result = document::generate_docs().await?;
//! ```
//!
//! ### Migration
//!
//! Commands for data and code migration:
//! - Migrate data between systems
//! - Migrate code to new versions
//! - Generate migration reports
//! - Validate migrations
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::migrate;
//!
//! let result = migrate::run_migration().await?;
//! ```
//!
//! ### Dataset Building
//!
//! Commands for building datasets:
//! - Create datasets
//! - Populate datasets
//! - Validate datasets
//! - Export datasets
//!
//! Example:
//! ```ignore
//! use workspace_tools::commands::dataset_builder;
//!
//! let result = dataset_builder::build_dataset().await?;
//! ```
//!
//! ## Command Implementation Patterns
//!
//! Each command module follows a consistent pattern:
//!
//! 1. **Command Handler**: Main function that implements the command logic
//! 2. **Input Validation**: Validates command arguments and options
//! 3. **Execution**: Performs the actual command operation
//! 4. **Output Formatting**: Formats and displays results
//! 5. **Error Handling**: Handles and reports errors appropriately
//!
//! ## Submodules
//!
//! - `boilerplate` - Boilerplate management
//! - `build` - Build commands
//! - `dataset_builder` - Dataset building
//! - `document` - Document management
//! - `entity` - Entity management
//! - `generate` - Code generation
//! - `generation` - Generation utilities
//! - `learning` - Learning system
//! - `lint` - Linting
//! - `project` - Project management
//! - `scaffold` - Project scaffolding
//! - `snapshot` - Snapshot testing
//! - `spec` - Specification management
//! - `standards` - Standards enforcement
//! - `standards_cli` - Standards CLI
//! - `standards_validation_cli` - Standards validation CLI
//! - `test` - Testing
//! - `validate_schemas` - Schema validation
//! - `migrate` - Migration utilities

pub mod boilerplate;
pub mod build;
pub mod compliance_m9;
pub mod dataset_builder;
pub mod document;
pub mod documentation_m9;
// pub mod documentation;  // Temporarily disabled for website_generator development
pub mod entity;
pub mod generate;
pub mod generation;
pub mod learning;
pub mod lint;
pub mod m9_release;
pub mod profiling;
pub mod project;
pub mod release;
pub mod release_m9;
pub mod scaffold;
pub mod snapshot;
pub mod spec;
pub mod standards;
pub mod standards_cli;
pub mod standards_validation_cli;
pub mod structure_validation;
pub mod test;
pub mod validate_schemas;
pub mod website_generator;
pub mod website_m9;
// pub mod archival;  // Disabled: requires metadata modules not yet implemented
// pub mod portability;  // Disabled: requires storage modules not yet implemented
pub mod migrate;
