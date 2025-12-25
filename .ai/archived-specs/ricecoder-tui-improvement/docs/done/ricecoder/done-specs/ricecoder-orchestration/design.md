# Ricecoder Multi-Project Orchestration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder/wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder/wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Orchestration module provides workspace-level operations across multiple projects, enabling coordinated changes and cross-project analysis. All path resolution uses `ricecoder_storage::PathResolver` for consistent workspace navigation. The module coordinates workspace configuration, dependency management, batch operations, and impact analysis across the entire project ecosystem.

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                    Orchestration Manager                          │
│  (Coordinates all workspace operations via PathResolver)          │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │  Workspace   │  │   Config     │  │   Rules              │   │
│  │  Scanner     │  │   Manager    │  │   Validator          │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │  Dependency  │  │   Batch      │  │   Impact             │   │
│  │  Analyzer    │  │   Executor   │  │   Analyzer           │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │  Sync        │  │   Version    │  │   Status             │   │
│  │  Manager     │  │   Coordinator│  │   Reporter           │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

**Key Design Decision**: All components use `ricecoder_storage::PathResolver` for path operations, ensuring consistent workspace navigation and enabling workspace portability.

## Components

### OrchestrationManager

Central coordinator that orchestrates all workspace operations. Manages the lifecycle of other components and coordinates cross-project workflows.

### WorkspaceScanner

Scans the workspace to discover all projects, their metadata, and initial relationships. Provides the foundation for all workspace operations.

### CrossProjectAnalyzer

Analyzes cross-project dependencies and relationships. Builds and maintains the dependency graph.

### DependencyAnalyzer

Analyzes project dependencies in detail. Validates compatibility and identifies transitive dependencies.

### BatchExecutor

Executes operations across multiple projects in dependency order. Handles parallel execution where safe and sequential execution where required.

### ImpactAnalyzer

Analyzes the impact of changes on dependent projects. Identifies which projects are affected by proposed changes.

### ConfigManager

Loads and applies workspace-level configuration. Manages configuration hierarchy (workspace → project → user → defaults) and validates configuration against schema.

### RulesValidator

Validates workspace rules and compliance across all projects. Enforces policies such as dependency constraints, naming conventions, and architectural boundaries.

### VersionCoordinator

Manages version updates across dependent projects. Ensures version compatibility and coordinates version propagation through the dependency graph.

### StatusReporter

Collects and reports workspace metrics and health indicators. Generates aggregated status reports showing project health, dependency status, and compliance metrics.

### SyncManager

Synchronizes changes across projects. Handles configuration propagation, version updates, and rollback operations. Maintains transaction state for coordinated updates.

## Data Models

```rust
pub struct Workspace {
    pub root: PathBuf,
    pub projects: Vec<Project>,
    pub dependencies: Vec<ProjectDependency>,
    pub config: WorkspaceConfig,
    pub metrics: WorkspaceMetrics,
}

pub struct Project {
    pub path: PathBuf,
    pub name: String,
    pub project_type: ProjectType,
    pub version: String,
    pub status: ProjectStatus,
}

pub struct ProjectDependency {
    pub from: String,
    pub to: String,
    pub dependency_type: DependencyType,
    pub version_constraint: String,
}

pub enum DependencyType { Direct, Transitive, Dev }

pub struct WorkspaceConfig {
    pub rules: Vec<WorkspaceRule>,
    pub settings: serde_json::Value,
}

pub struct WorkspaceRule {
    pub name: String,
    pub rule_type: RuleType,
    pub enabled: bool,
}

pub enum RuleType {
    DependencyConstraint,
    NamingConvention,
    ArchitecturalBoundary,
}

pub struct WorkspaceMetrics {
    pub total_projects: usize,
    pub total_dependencies: usize,
    pub compliance_score: f64,
    pub health_status: HealthStatus,
}

pub enum HealthStatus { Healthy, Warning, Critical }

pub struct ImpactReport {
    pub change_id: String,
    pub affected_projects: Vec<String>,
    pub impact_level: ImpactLevel,
    pub details: Vec<ImpactDetail>,
}

pub enum ImpactLevel { Low, Medium, High, Critical }

pub struct ImpactDetail {
    pub project: String,
    pub reason: String,
    pub required_actions: Vec<String>,
}

pub struct Transaction {
    pub id: String,
    pub operations: Vec<Operation>,
    pub state: TransactionState,
}

pub enum TransactionState { Pending, Committed, RolledBack }
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Workspace Discovery Completeness

*For any* workspace with projects in standard locations, the WorkspaceScanner SHALL discover all projects and their metadata without missing any.

**Validates: Requirements 1.1**

### Property 2: Configuration Application Consistency

*For any* workspace configuration, the ConfigManager SHALL apply workspace-level settings consistently to all projects without conflicts or partial application.

**Validates: Requirements 1.3**

### Property 3: Rules Validation Correctness

*For any* workspace rule, the RulesValidator SHALL correctly identify compliance violations and reject non-compliant configurations.

**Validates: Requirements 1.4**

### Property 4: Dependency Graph Consistency

*For any* set of projects with declared dependencies, the dependency graph SHALL accurately reflect all direct and transitive relationships without cycles (unless explicitly allowed).

**Validates: Requirements 3.1**

### Property 5: Batch Execution Order

*For any* batch operation on projects with dependencies, the BatchExecutor SHALL execute projects in dependency order such that all dependencies are processed before dependent projects.

**Validates: Requirements 2.1**

### Property 6: Impact Analysis Completeness

*For any* change to a project, the ImpactAnalyzer SHALL identify all downstream projects that are affected by that change without false negatives.

**Validates: Requirements 3.3**

### Property 7: Dependency Validation Correctness

*For any* dependency update, the system SHALL validate compatibility and reject updates that would break dependent projects.

**Validates: Requirements 3.2**

### Property 8: Transaction Atomicity

*For any* multi-project operation, the SyncManager SHALL either commit all changes or roll back all changes atomically, never leaving the workspace in a partially-updated state.

**Validates: Requirements 2.5**

### Property 9: Version Coordination Consistency

*For any* version update to a project, the VersionCoordinator SHALL propagate compatible version updates to all dependent projects without breaking version constraints.

**Validates: Requirements 3.4**

## Error Handling

The orchestration module uses explicit error types for all failure scenarios:

```rust
#[derive(Debug, thiserror::Error)]
pub enum OrchestrationError {
    #[error("Project not found: {0}")]
    ProjectNotFound(String),
    
    #[error("Circular dependency detected: {0}")]
    CircularDependency(String),
    
    #[error("Dependency validation failed: {0}")]
    DependencyValidationFailed(String),
    
    #[error("Batch execution failed: {0}")]
    BatchExecutionFailed(String),
    
    #[error("Configuration error: {0}")]
    ConfigurationError(#[from] ConfigError),
    
    #[error("Rules validation failed: {0}")]
    RulesValidationFailed(String),
    
    #[error("Version constraint violation: {0}")]
    VersionConstraintViolation(String),
    
    #[error("Transaction failed: {0}")]
    TransactionFailed(String),
    
    #[error("Rollback failed: {0}")]
    RollbackFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Path resolution error: {0}")]
    PathResolutionError(String),
}
```

All operations return `Result<T, OrchestrationError>` with explicit error propagation. Path resolution errors are caught and converted to `OrchestrationError` to maintain consistent error handling.

## Testing Strategy

### Unit Testing

- Test WorkspaceScanner with various project layouts and metadata extraction
- Test ConfigManager with different configuration hierarchies and conflicts
- Test RulesValidator with compliant and non-compliant configurations
- Test DependencyAnalyzer with complex dependency graphs and version constraints
- Test BatchExecutor with different execution orders and failure scenarios
- Test ImpactAnalyzer with various change scenarios and impact levels
- Test VersionCoordinator with version updates and constraint validation
- Test StatusReporter with metric collection and report generation
- Test SyncManager with transaction management and rollback scenarios
- Test error handling for all failure cases

### Property-Based Testing

- **Property 1**: Workspace discovery completeness across random project layouts
- **Property 2**: Configuration application consistency with random settings
- **Property 3**: Rules validation correctness with random rule configurations
- **Property 4**: Dependency graph consistency with random dependency configurations
- **Property 5**: Batch execution order correctness with random project counts
- **Property 6**: Impact analysis completeness with random change scenarios
- **Property 7**: Dependency validation correctness with random version updates
- **Property 8**: Transaction atomicity with random operation sequences
- **Property 9**: Version coordination consistency with random version updates

Each property-based test runs minimum 100 iterations with randomly generated inputs.

---

## Integration Points

### Path Resolution

All path operations use `ricecoder_storage::PathResolver` for consistent workspace navigation. This ensures:
- Workspace portability across different environments
- Consistent path handling across all components
- Centralized path resolution logic

### Configuration Management

Configuration is loaded through `ricecoder_storage` with hierarchy:
1. Workspace-level configuration (`.ricecoder/workspace.yaml`)
2. Project-level configuration (`.ricecoder/project.yaml`)
3. User-level configuration (`~/.ricecoder/config.yaml`)
4. Built-in defaults

### Dependency Resolution

Dependencies are resolved from project manifests (e.g., `Cargo.toml` for Rust projects) and cross-project dependency declarations.

## Dependencies

- `ricecoder-storage` - Workspace configuration, path resolution, and configuration management
- `ricecoder-research` - Project analysis capabilities
- `ricecoder-files` - File operations and I/O
- `thiserror` - Error type derivation
- `serde` / `serde_json` - Configuration serialization
- `tokio` - Async runtime for concurrent operations
