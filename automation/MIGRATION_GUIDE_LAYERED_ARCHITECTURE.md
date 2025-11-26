# Migration Guide: Layered Architecture

## Overview

This guide helps developers migrate existing code to the new layered architecture. Whether you're moving code from the old structure or adding new features, this guide provides step-by-step instructions.

## Quick Reference

### Layer Classification

| Question | Answer | Layer |
|----------|--------|-------|
| Is it core business logic? | Yes | Domain |
| Is it orchestrating use cases? | Yes | Application |
| Is it handling persistence/external services? | Yes | Infrastructure |
| Is it handling user interaction? | Yes | Interface |

### File Locations

| Code Type | Location | Example |
|-----------|----------|---------|
| Domain entities | `src/domain/entities/` | `workspace.rs` |
| Value objects | `src/domain/value_objects/` | `identity.rs` |
| Domain events | `src/domain/events/` | `workspace_events.rs` |
| Repository interfaces | `src/domain/repositories/` | `workspace_repository.rs` |
| Repository implementations | `src/infrastructure/repositories/` | `workspace_repository_impl.rs` |
| Commands | `src/application/commands/` | `create_workspace_command.rs` |
| Command handlers | `src/application/handlers/command_handlers/` | `create_workspace_handler.rs` |
| CLI commands | `src/interface/cli/commands/` | `create_workspace_command.rs` |

## Step-by-Step Migration

### Step 1: Identify the Code to Migrate

Start by identifying what code needs to be migrated:

1. List all files in your current codebase
2. For each file, determine its primary responsibility
3. Classify it into one of the four layers
4. Note any dependencies it has

**Example**:
```
Current: src/core/workspace.rs
Contains:
  - Workspace struct (entity) → Domain Layer
  - create_workspace() function (business logic) → Domain Layer
  - save_workspace() function (persistence) → Infrastructure Layer
  - WorkspaceRepository trait (interface) → Domain Layer
  - WorkspaceRepositoryImpl (implementation) → Infrastructure Layer
```

### Step 2: Create Domain Layer Code

Start with the domain layer since other layers depend on it.

#### 2.1 Create Domain Entities

**File**: `src/domain/entities/workspace.rs`

```rust
//! Workspace domain entity.
//!
//! This module contains the Workspace entity representing a workspace
//! in the system. Workspaces are the top-level organizational unit.

use crate::domain::value_objects::Identity;
use chrono::{DateTime, Utc};

/// A workspace in the system.
///
/// Workspaces are the top-level organizational unit. They contain
/// projects and templates.
#[derive(Clone, Debug)]
pub struct Workspace {
    id: Identity,
    name: String,
    created_at: DateTime<Utc>,
}

impl Workspace {
    /// Create a new workspace.
    ///
    /// # Arguments
    ///
    /// * `id` - Unique identifier for the workspace
    /// * `name` - Display name for the workspace
    ///
    /// # Errors
    ///
    /// Returns an error if the name is empty.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use crate::domain::entities::Workspace;
    /// use crate::domain::value_objects::Identity;
    ///
    /// let workspace = Workspace::create(
    ///     Identity::new("ws-1".to_string())?,
    ///     "My Workspace".to_string(),
    /// )?;
    /// ```
    pub fn create(id: Identity, name: String) -> Result<Self, WorkspaceError> {
        if name.is_empty() {
            return Err(WorkspaceError::InvalidName);
        }
        
        Ok(Self {
            id,
            name,
            created_at: Utc::now(),
        })
    }
    
    /// Get the workspace ID.
    pub fn id(&self) -> &Identity {
        &self.id
    }
    
    /// Get the workspace name.
    pub fn name(&self) -> &str {
        &self.name
    }
    
    /// Get the creation timestamp.
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

/// Workspace domain errors.
#[derive(Debug, Clone)]
pub enum WorkspaceError {
    InvalidName,
}
```

#### 2.2 Create Value Objects

**File**: `src/domain/value_objects/identity.rs`

```rust
//! Type-safe identifier value object.

use std::fmt;

/// A type-safe identifier.
///
/// Identity is a value object that represents a unique identifier.
/// It ensures type safety and prevents mixing different ID types.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Identity(String);

impl Identity {
    /// Create a new identity.
    ///
    /// # Arguments
    ///
    /// * `value` - The identifier string
    ///
    /// # Errors
    ///
    /// Returns an error if the value is empty.
    pub fn new(value: String) -> Result<Self, IdentityError> {
        if value.is_empty() {
            return Err(IdentityError::Empty);
        }
        Ok(Identity(value))
    }
    
    /// Get the identity as a string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Identity errors.
#[derive(Debug, Clone)]
pub enum IdentityError {
    Empty,
}
```

#### 2.3 Create Domain Events

**File**: `src/domain/events/workspace_events.rs`

```rust
//! Workspace domain events.

use crate::domain::value_objects::Identity;
use crate::domain::events::DomainEvent;
use chrono::{DateTime, Utc};

/// Event published when a workspace is created.
#[derive(Clone, Debug)]
pub struct WorkspaceCreatedEvent {
    pub workspace_id: Identity,
    pub name: String,
    pub timestamp: DateTime<Utc>,
}

impl DomainEvent for WorkspaceCreatedEvent {
    fn event_type(&self) -> &'static str {
        "WorkspaceCreated"
    }
    
    fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }
    
    fn aggregate_id(&self) -> &str {
        self.workspace_id.as_str()
    }
}
```

#### 2.4 Create Repository Interface

**File**: `src/domain/repositories/workspace_repository.rs`

```rust
//! Workspace repository interface.

use crate::domain::entities::Workspace;
use crate::domain::value_objects::Identity;

/// Repository interface for workspace persistence.
///
/// This trait defines the contract for persisting workspaces.
/// Implementations are provided by the infrastructure layer.
pub trait WorkspaceRepository: Send + Sync {
    /// Find a workspace by ID.
    ///
    /// # Arguments
    ///
    /// * `id` - The workspace ID
    ///
    /// # Errors
    ///
    /// Returns an error if the workspace is not found or if
    /// there's a persistence error.
    fn find_by_id(&self, id: &Identity) -> Result<Workspace, RepositoryError>;
    
    /// Save a workspace.
    ///
    /// # Arguments
    ///
    /// * `workspace` - The workspace to save
    ///
    /// # Errors
    ///
    /// Returns an error if there's a persistence error.
    fn save(&mut self, workspace: &Workspace) -> Result<(), RepositoryError>;
    
    /// Delete a workspace.
    ///
    /// # Arguments
    ///
    /// * `id` - The workspace ID
    ///
    /// # Errors
    ///
    /// Returns an error if the workspace is not found or if
    /// there's a persistence error.
    fn delete(&mut self, id: &Identity) -> Result<(), RepositoryError>;
    
    /// List all workspaces.
    ///
    /// # Errors
    ///
    /// Returns an error if there's a persistence error.
    fn list(&self) -> Result<Vec<Workspace>, RepositoryError>;
}

/// Repository errors.
#[derive(Debug, Clone)]
pub enum RepositoryError {
    NotFound,
    PersistenceError(String),
}
```

#### 2.5 Update Domain Layer mod.rs

**File**: `src/domain/mod.rs`

```rust
//! Domain layer - core business logic.
//!
//! This module contains the domain layer of the layered architecture.
//! It defines core business logic, entities, value objects, and events.
//! The domain layer has no external dependencies.

pub mod entities;
pub mod value_objects;
pub mod events;
pub mod repositories;
pub mod services;

// Re-export commonly used types
pub use entities::Workspace;
pub use value_objects::Identity;
pub use events::DomainEvent;
pub use repositories::WorkspaceRepository;

/// Prelude for convenient imports.
pub mod prelude {
    pub use super::{
        entities::*, value_objects::*, events::*, repositories::*, services::*,
    };
}
```

### Step 3: Create Infrastructure Layer Code

#### 3.1 Create Repository Implementation

**File**: `src/infrastructure/repositories/workspace_repository_impl.rs`

```rust
//! Workspace repository implementation.

use crate::domain::entities::Workspace;
use crate::domain::repositories::{WorkspaceRepository, RepositoryError};
use crate::domain::value_objects::Identity;
use std::sync::Arc;

/// In-memory workspace repository implementation.
///
/// This is a simple in-memory implementation for demonstration.
/// In production, this would use a database.
pub struct WorkspaceRepositoryImpl {
    // In-memory storage
    workspaces: std::sync::Mutex<std::collections::HashMap<String, Workspace>>,
}

impl WorkspaceRepositoryImpl {
    /// Create a new workspace repository.
    pub fn new() -> Self {
        Self {
            workspaces: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }
}

impl WorkspaceRepository for WorkspaceRepositoryImpl {
    fn find_by_id(&self, id: &Identity) -> Result<Workspace, RepositoryError> {
        let workspaces = self.workspaces.lock().unwrap();
        workspaces
            .get(id.as_str())
            .cloned()
            .ok_or(RepositoryError::NotFound)
    }
    
    fn save(&mut self, workspace: &Workspace) -> Result<(), RepositoryError> {
        let mut workspaces = self.workspaces.lock().unwrap();
        workspaces.insert(workspace.id().as_str().to_string(), workspace.clone());
        Ok(())
    }
    
    fn delete(&mut self, id: &Identity) -> Result<(), RepositoryError> {
        let mut workspaces = self.workspaces.lock().unwrap();
        workspaces.remove(id.as_str()).ok_or(RepositoryError::NotFound)?;
        Ok(())
    }
    
    fn list(&self) -> Result<Vec<Workspace>, RepositoryError> {
        let workspaces = self.workspaces.lock().unwrap();
        Ok(workspaces.values().cloned().collect())
    }
}
```

#### 3.2 Update Infrastructure Layer mod.rs

**File**: `src/infrastructure/mod.rs`

```rust
//! Infrastructure layer - technical implementations.
//!
//! This module contains the infrastructure layer of the layered architecture.
//! It implements repository interfaces, manages persistence, and handles
//! external service integrations.

pub mod repositories;
pub mod persistence;
pub mod adapters;
pub mod cache;
pub mod config;

// Re-export commonly used types
pub use repositories::*;
pub use persistence::*;

/// Prelude for convenient imports.
pub mod prelude {
    pub use super::{repositories::*, persistence::*, adapters::*, cache::*, config::*};
}
```

### Step 4: Create Application Layer Code

#### 4.1 Create Command

**File**: `src/application/commands/create_workspace_command.rs`

```rust
//! Create workspace command.

use crate::domain::value_objects::Identity;

/// Command to create a new workspace.
#[derive(Clone, Debug)]
pub struct CreateWorkspaceCommand {
    pub id: Identity,
    pub name: String,
}

impl CreateWorkspaceCommand {
    /// Create a new create workspace command.
    pub fn new(id: Identity, name: String) -> Self {
        Self { id, name }
    }
}
```

#### 4.2 Create Command Handler

**File**: `src/application/handlers/command_handlers/create_workspace_handler.rs`

```rust
//! Create workspace command handler.

use crate::application::commands::CreateWorkspaceCommand;
use crate::domain::entities::Workspace;
use crate::domain::repositories::WorkspaceRepository;
use crate::application::event_bus::EventBus;
use std::sync::Arc;

/// Handler for creating workspaces.
pub struct CreateWorkspaceHandler {
    repository: Arc<dyn WorkspaceRepository>,
    event_bus: Arc<EventBus>,
}

impl CreateWorkspaceHandler {
    /// Create a new create workspace handler.
    pub fn new(
        repository: Arc<dyn WorkspaceRepository>,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            repository,
            event_bus,
        }
    }
    
    /// Handle the create workspace command.
    pub fn handle(&self, command: CreateWorkspaceCommand) -> Result<Workspace, HandlerError> {
        // Create the workspace using domain logic
        let workspace = Workspace::create(command.id, command.name)
            .map_err(|e| HandlerError::DomainError(format!("{:?}", e)))?;
        
        // Save to repository
        // Note: In real code, repository would be mutable
        // This is simplified for demonstration
        
        // Publish domain events
        // event_bus.publish(&event)?;
        
        Ok(workspace)
    }
}

/// Handler errors.
#[derive(Debug, Clone)]
pub enum HandlerError {
    DomainError(String),
    RepositoryError(String),
}
```

#### 4.3 Update Application Layer mod.rs

**File**: `src/application/mod.rs`

```rust
//! Application layer - use case orchestration.
//!
//! This module contains the application layer of the layered architecture.
//! It orchestrates use cases, coordinates between domain and infrastructure,
//! and manages transactions.

pub mod commands;
pub mod queries;
pub mod handlers;
pub mod dtos;
pub mod services;
pub mod command_bus;
pub mod event_bus;

// Re-export commonly used types
pub use command_bus::CommandBus;
pub use event_bus::EventBus;

/// Prelude for convenient imports.
pub mod prelude {
    pub use super::{
        commands::*, queries::*, handlers::*, dtos::*, services::*,
        CommandBus, EventBus,
    };
}
```

### Step 5: Create Interface Layer Code

#### 5.1 Create CLI Command

**File**: `src/interface/cli/commands/create_workspace_command.rs`

```rust
//! Create workspace CLI command.

use crate::application::handlers::command_handlers::CreateWorkspaceHandler;
use crate::application::commands::CreateWorkspaceCommand;
use crate::domain::value_objects::Identity;
use std::sync::Arc;

/// CLI command for creating workspaces.
pub struct CreateWorkspaceCliCommand {
    handler: Arc<CreateWorkspaceHandler>,
}

impl CreateWorkspaceCliCommand {
    /// Create a new create workspace CLI command.
    pub fn new(handler: Arc<CreateWorkspaceHandler>) -> Self {
        Self { handler }
    }
    
    /// Execute the CLI command.
    ///
    /// # Arguments
    ///
    /// * `args` - Command-line arguments: [id, name]
    pub fn execute(&self, args: &[String]) -> Result<(), CliError> {
        if args.len() < 2 {
            return Err(CliError::MissingArguments);
        }
        
        let id = Identity::new(args[0].clone())
            .map_err(|_| CliError::InvalidId)?;
        let name = args[1].clone();
        
        let command = CreateWorkspaceCommand::new(id, name);
        let workspace = self.handler.handle(command)
            .map_err(|e| CliError::HandlerError(format!("{:?}", e)))?;
        
        println!("Created workspace: {}", workspace.name());
        Ok(())
    }
}

/// CLI errors.
#[derive(Debug, Clone)]
pub enum CliError {
    MissingArguments,
    InvalidId,
    HandlerError(String),
}
```

#### 5.2 Update Interface Layer mod.rs

**File**: `src/interface/mod.rs`

```rust
//! Interface layer - user interaction.
//!
//! This module contains the interface layer of the layered architecture.
//! It handles user interaction through CLI, formats responses, and
//! converts errors to user-friendly messages.

pub mod cli;
pub mod error_handler;
pub mod event_listeners;
pub mod integration;

/// Prelude for convenient imports.
pub mod prelude {
    pub use super::{cli::*, error_handler::*, event_listeners::*, integration::*};
}
```

### Step 6: Update Imports

After moving code, update all imports throughout the codebase:

**Before**:
```rust
use crate::core::workspace::{Workspace, create_workspace};
use crate::core::repository::WorkspaceRepository;
```

**After**:
```rust
use crate::domain::entities::Workspace;
use crate::domain::repositories::WorkspaceRepository;
use crate::infrastructure::repositories::WorkspaceRepositoryImpl;
use crate::application::handlers::CreateWorkspaceHandler;
```

Or using re-exports:
```rust
use crate::domain::{Workspace, WorkspaceRepository};
use crate::infrastructure::repositories::WorkspaceRepositoryImpl;
use crate::application::handlers::CreateWorkspaceHandler;
```

### Step 7: Verify the Migration

After moving code, verify that the migration is correct:

```bash
# Check for compilation errors
cargo build

# Run tests
cargo test --all

# Check for warnings
cargo clippy --all-targets

# Verify no upward dependencies
cargo check --lib
```

## Common Migration Patterns

### Pattern 1: Splitting Mixed Code

**Before** (mixed concerns):
```rust
// src/core/workspace.rs
pub struct Workspace { ... }
pub fn create_workspace(name: String) -> Result<Workspace> { ... }
pub fn save_workspace(workspace: &Workspace) -> Result<()> { ... }
pub trait WorkspaceRepository { ... }
pub struct WorkspaceRepositoryImpl { ... }
```

**After** (separated concerns):

Domain layer:
```rust
// src/domain/entities/workspace.rs
pub struct Workspace { ... }
impl Workspace {
    pub fn create(name: String) -> Result<Self> { ... }
}

// src/domain/repositories/workspace_repository.rs
pub trait WorkspaceRepository { ... }
```

Infrastructure layer:
```rust
// src/infrastructure/repositories/workspace_repository_impl.rs
pub struct WorkspaceRepositoryImpl { ... }
impl WorkspaceRepository for WorkspaceRepositoryImpl { ... }
```

### Pattern 2: Adding Dependency Injection

**Before** (direct instantiation):
```rust
let repository = WorkspaceRepositoryImpl::new();
let workspace = create_workspace(&repository, "My Workspace")?;
```

**After** (dependency injection):
```rust
let repository = Arc::new(WorkspaceRepositoryImpl::new());
let handler = CreateWorkspaceHandler::new(repository);
let command = CreateWorkspaceCommand::new(id, "My Workspace".to_string());
let workspace = handler.handle(command)?;
```

### Pattern 3: Adding Events

**Before** (no events):
```rust
impl Workspace {
    pub fn create(name: String) -> Result<Self> {
        Ok(Self { name, ... })
    }
}
```

**After** (with events):
```rust
impl Workspace {
    pub fn create(name: String) -> Result<Self> {
        let mut workspace = Self { name, ... };
        workspace.events.push(Box::new(WorkspaceCreatedEvent { ... }));
        Ok(workspace)
    }
    
    pub fn take_events(&mut self) -> Vec<Box<dyn DomainEvent>> {
        std::mem::take(&mut self.events)
    }
}
```

## Troubleshooting

### Issue: "Cannot find module" error

**Cause**: Trying to import from a layer that doesn't exist or using wrong path.

**Solution**: Check the module path and verify the file exists in the correct layer.

```rust
// ❌ WRONG
use crate::infrastructure::repositories::WorkspaceRepositoryImpl;

// ✓ CORRECT
use crate::infrastructure::repositories::workspace_repository_impl::WorkspaceRepositoryImpl;
```

### Issue: Upward dependency error

**Cause**: A lower layer is trying to import from a higher layer.

**Solution**: Move the code to the correct layer or use dependency injection.

```rust
// ❌ WRONG: Domain importing from Application
use crate::application::handlers::CreateWorkspaceHandler;

// ✓ CORRECT: Application importing from Domain
use crate::domain::entities::Workspace;
```

### Issue: Circular dependency

**Cause**: Two modules depend on each other.

**Solution**: Extract common code to a separate module or use trait-based design.

```rust
// ❌ WRONG: Circular dependency
// A depends on B, B depends on A

// ✓ CORRECT: Extract common code
// A depends on Common
// B depends on Common
```

## Verification Checklist

Before considering the migration complete:

- [ ] All code is classified into exactly one layer
- [ ] No upward dependencies exist (verified by `cargo build`)
- [ ] All public modules have re-exports in `mod.rs`
- [ ] All public types are documented with examples
- [ ] `cargo build` succeeds with no warnings
- [ ] `cargo test --all` passes
- [ ] All existing tests pass without modification
- [ ] No cross-layer dependencies exist in codebase
- [ ] Module cohesion is 80%+ for all modules

## Related Documentation

- [ARCHITECTURE_GUIDE.md](./ARCHITECTURE_GUIDE.md) - Comprehensive architecture guide
- [MODULE_DEPENDENCY_DIAGRAMS.md](./MODULE_DEPENDENCY_DIAGRAMS.md) - Visual dependency diagrams
- [src/ARCHITECTURE.md](./src/ARCHITECTURE.md) - Dependency rules and enforcement
- [src/MODULE_INTERFACES.md](./src/MODULE_INTERFACES.md) - Public API documentation

