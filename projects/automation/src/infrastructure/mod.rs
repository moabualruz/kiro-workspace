//! # Infrastructure Layer
//!
//! This module contains all infrastructure-level implementations providing services,
//! utilities, and integrations for the workspace-tools system.
//!
//! ## Service Categories
//!
//! ### Code Generation
//!
//! Provides code generation capabilities:
//! - Template-based code generation
//! - Code generation engine
//! - Template management
//! - Code formatting and validation
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::generation::CodeGenerator;
//!
//! let generator = CodeGenerator::new();
//! let code = generator.generate("template", context).await?;
//! ```
//!
//! ### Boilerplate Management
//!
//! Manages boilerplate templates and application:
//! - Boilerplate discovery and listing
//! - Boilerplate application to projects
//! - Boilerplate customization
//! - Boilerplate versioning
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::boilerplate_management::BoilerplateManager;
//!
//! let manager = BoilerplateManager::new();
//! manager.apply_boilerplate("rust-cli", project).await?;
//! ```
//!
//! ### Governance
//!
//! Enforces governance and compliance rules:
//! - Policy definition and enforcement
//! - Compliance checking
//! - Audit logging
//! - Exception management
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::governance::GovernanceEngine;
//!
//! let engine = GovernanceEngine::new();
//! engine.check_compliance(project).await?;
//! ```
//!
//! ### Standards Enforcement
//!
//! Enforces coding and architectural standards:
//! - Standard definition and validation
//! - Violation detection
//! - Automatic fixing
//! - Reporting and metrics
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::standards::StandardsValidator;
//!
//! let validator = StandardsValidator::new();
//! let violations = validator.validate(project).await?;
//! ```
//!
//! ### Workflow Orchestration
//!
//! Orchestrates complex workflows:
//! - Workflow definition and execution
//! - Step sequencing and coordination
//! - Error handling and recovery
//! - Workflow state management
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::workflow::WorkflowEngine;
//!
//! let engine = WorkflowEngine::new();
//! engine.execute_workflow(workflow).await?;
//! ```
//!
//! ### Learning System
//!
//! Provides machine learning and pattern learning:
//! - Pattern extraction and analysis
//! - Learning data collection
//! - Model training and inference
//! - Recommendation generation
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::learning::LearningEngine;
//!
//! let engine = LearningEngine::new();
//! let patterns = engine.extract_patterns(data).await?;
//! ```
//!
//! ### LLM Integration
//!
//! Integrates with Large Language Models:
//! - LLM API integration
//! - Prompt management
//! - Response processing
//! - Context management
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::llm_integration::LlmClient;
//!
//! let client = LlmClient::new();
//! let response = client.query("prompt").await?;
//! ```
//!
//! ### Protocol Handling
//!
//! Handles protocol-level operations:
//! - Protocol definition and validation
//! - Message serialization/deserialization
//! - Protocol versioning
//! - Protocol negotiation
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::protocol::ProtocolHandler;
//!
//! let handler = ProtocolHandler::new();
//! let message = handler.parse_message(data)?;
//! ```
//!
//! ### Build System
//!
//! Provides build system capabilities:
//! - Build execution and management
//! - Build metrics and reporting
//! - Build caching
//! - Build optimization
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::build::BuildEngine;
//!
//! let engine = BuildEngine::new();
//! engine.build(project).await?;
//! ```
//!
//! ### Testing Utilities
//!
//! Provides testing infrastructure:
//! - Test execution and management
//! - Test reporting
//! - Coverage analysis
//! - Test utilities and helpers
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::testing::TestRunner;
//!
//! let runner = TestRunner::new();
//! runner.run_tests(project).await?;
//! ```
//!
//! ### Metadata Management
//!
//! Manages metadata for components:
//! - Metadata storage and retrieval
//! - Metadata validation
//! - Metadata versioning
//! - Metadata indexing
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::metadata::MetadataStore;
//!
//! let store = MetadataStore::new();
//! let metadata = store.get_metadata("entity").await?;
//! ```
//!
//! ### Storage Layer
//!
//! Provides data storage abstraction:
//! - Data persistence
//! - Query interface
//! - Transaction support
//! - Storage optimization
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::storage::StorageEngine;
//!
//! let engine = StorageEngine::new();
//! engine.store(key, value).await?;
//! ```
//!
//! ### Telemetry & Monitoring
//!
//! Provides observability and monitoring:
//! - Metrics collection
//! - Logging
//! - Tracing
//! - Performance monitoring
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::telemetry::Telemetry;
//!
//! let telemetry = Telemetry::new();
//! telemetry.record_metric("operation_duration", duration).await?;
//! ```
//!
//! ### Document Management
//!
//! Manages document operations:
//! - Document storage and retrieval
//! - Document versioning
//! - Document validation
//! - Document transformation
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::document_management::DocumentManager;
//!
//! let manager = DocumentManager::new();
//! manager.store_document(doc).await?;
//! ```
//!
//! ### Migration Utilities
//!
//! Provides migration capabilities:
//! - Data migration
//! - Schema migration
//! - Version migration
//! - Migration validation
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::migration::MigrationEngine;
//!
//! let engine = MigrationEngine::new();
//! engine.migrate(source, target).await?;
//! ```
//!
//! ### MCP Server
//!
//! Implements Model Context Protocol server:
//! - MCP protocol implementation
//! - Tool registration and execution
//! - Resource management
//! - Protocol communication
//!
//! Example:
//! ```ignore
//! use workspace_tools::infrastructure::mcp::McpServer;
//!
//! let server = McpServer::new();
//! server.start().await?;
//! ```
//!
//! ## Architecture
//!
//! The infrastructure layer provides services that support the core domain:
//!
//! ```text
//! Infrastructure Layer
//! ├── Code Generation
//! ├── Boilerplate Management
//! ├── Governance & Compliance
//! ├── Standards Enforcement
//! ├── Workflow Orchestration
//! ├── Learning System
//! ├── LLM Integration
//! ├── Protocol Handling
//! ├── Build System
//! ├── Testing Utilities
//! ├── Metadata Management
//! ├── Storage Layer
//! ├── Telemetry & Monitoring
//! ├── Document Management
//! ├── Migration Utilities
//! └── MCP Server
//! ```
//!
//! ## Layered Architecture Components
//!
//! The infrastructure layer implements the layered architecture pattern with these core components:
//!
//! ### Repositories
//!
//! Concrete implementations of domain repository interfaces:
//!
//! ```ignore
//! use workspace_tools::infrastructure::repositories::WorkspaceRepositoryImpl;
//! use workspace_tools::domain::repositories::WorkspaceRepository;
//! use workspace_tools::domain::entities::Workspace;
//!
//! let repo = WorkspaceRepositoryImpl::new();
//! let workspace = Workspace::new("ws-1".to_string(), "My Workspace".to_string())?;
//! repo.save(&workspace)?;
//! let found = repo.find_by_id(&"ws-1".to_string())?;
//! ```
//!
//! ### Persistence
//!
//! Database connections and migration management:
//!
//! ```ignore
//! use workspace_tools::infrastructure::persistence::{
//!     InMemoryConnectionPool, ConnectionPool,
//! };
//!
//! let pool = InMemoryConnectionPool::new(5);
//! let conn = pool.get_connection()?;
//! // Use connection for database operations
//! ```
//!
//! ### Adapters
//!
//! External service integrations:
//!
//! ```ignore
//! use workspace_tools::infrastructure::adapters::{
//!     ExternalServiceAdapter, InMemoryAdapter,
//! };
//!
//! let adapter = InMemoryAdapter::new("api".to_string(), true);
//! let response = adapter.call("endpoint", "payload")?;
//! ```
//!
//! ### Cache
//!
//! Performance optimization through caching:
//!
//! ```ignore
//! use workspace_tools::infrastructure::cache::{Cache, InMemoryCache};
//!
//! let cache = InMemoryCache::new();
//! cache.set("key", "value".to_string())?;
//! let value = cache.get("key")?;
//! ```
//!
//! ### Configuration
//!
//! Application configuration management:
//!
//! ```ignore
//! use workspace_tools::infrastructure::config::{
//!     Configuration, InMemoryConfiguration,
//! };
//!
//! let config = InMemoryConfiguration::new();
//! config.set("database_url", "sqlite://data.db".to_string())?;
//! let db_url = config.get("database_url")?;
//! ```
//!
//! ## Submodules
//!
//! ### Layered Architecture
//!
//! - `repositories` - Domain repository implementations
//! - `persistence` - Database connections and migrations
//! - `adapters` - External service integrations
//! - `cache` - Caching layer
//! - `config` - Configuration management
//! - `di` - Dependency injection container
//!
//! ### Domain-Specific Services
//!
//! - `boilerplate_management` - Boilerplate template management
//! - `build` - Build system and metrics
//! - `document_management` - Document handling
//! - `generation` - Code generation engine
//! - `governance` - Governance and compliance
//! - `learning` - Learning system
//! - `llm_integration` - LLM integration
//! - `mcp` - Model Context Protocol server
//! - `metadata` - Metadata management
//! - `migration` - Migration utilities
//! - `protocol` - Protocol handling
//! - `standards` - Standards enforcement
//! - `storage` - Storage layer
//! - `telemetry` - Telemetry and monitoring
//! - `testing` - Testing utilities
//! - `workflow` - Workflow orchestration

// Layered Architecture Subdirectories
pub mod adapters;
pub mod cache;
pub mod config;
pub mod persistence;
pub mod repositories;

// Dependency Injection
pub mod di;

// Domain-Specific Modules
pub mod benchmarking;
pub mod boilerplate_management;
pub mod build;
pub mod dependency_updates;
pub mod distribution;
pub mod document_management;
pub mod generation;
pub mod governance;
pub mod io_optimization;
pub mod learning;
pub mod legal;
pub mod llm_integration;
pub mod mcp;
pub mod metadata;
pub mod migration;
pub mod packaging;
pub mod profiling;
pub mod protocol;
pub mod providers;
pub mod quality_checks;
pub mod release;
pub mod security;
pub mod standards;
pub mod storage;
pub mod structure_validation;
pub mod telemetry;
pub mod testing;
pub mod workflow;

// Re-export key dependency security types and orchestrator for convenient access
#[allow(unused_imports)]
pub use dependency_updates::{
    CargoAuditExecutor, CertificateGenerator, ComplianceChecker, ComplianceReport,
    ComplianceStatus, CrateAssessment, DependencySecurityOrchestrator, SecurityAssessor,
    SecurityOrchestratorConfig, SecurityReport, Vulnerability, VulnerabilityParser,
};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::prelude::*;
/// ```
#[allow(unused_imports)]
pub mod prelude {
    // Re-export from layered architecture subdirectories
    pub use super::adapters::prelude::*;
    pub use super::cache::prelude::*;
    pub use super::config::prelude::*;
    pub use super::persistence::prelude::*;
    pub use super::repositories::prelude::*;

    // Re-export from domain-specific modules
    pub use super::profiling::prelude::*;
    pub use super::security::prelude::*;

    // Selective re-exports from dependency_updates to avoid ambiguous glob re-exports
    pub use super::dependency_updates::{
        CargoAuditExecutor, CertificateGenerator, ComplianceChecker, ComplianceReport,
        ComplianceStatus, CrateAssessment, DependencySecurityOrchestrator,
        DependencyUpdateOrchestrator, OrchestratorConfig, SecurityAssessor,
        SecurityOrchestratorConfig, SecurityReport, Vulnerability, VulnerabilityParser,
    };
}
