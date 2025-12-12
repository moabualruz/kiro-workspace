# Architecture Documentation

## Overview

This boilerplate implements a complete offline-first desktop application using Rust, GPUI, and hexagonal architecture principles.

## Architectural Patterns

### Hexagonal Architecture (Ports and Adapters)

The application is organized into four distinct layers:

```
┌─────────────────────────────────────────────────────────┐
│                  Presentation Layer                      │
│              (GPUI Views & Components)                   │
└────────────────────┬────────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────────┐
│                  Application Layer                       │
│              (Use Cases & Orchestration)                 │
└────────────────────┬────────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────────┐
│                    Domain Layer                          │
│         (Entities, Value Objects, Repositories)          │
└────────────────────┬────────────────────────────────────┘
                     │ (Ports/Interfaces)
┌────────────────────▼────────────────────────────────────┐
│                Infrastructure Layer                      │
│        (SQLite, Sync Engine, Network Detection)          │
└─────────────────────────────────────────────────────────┘
```

### Layer Responsibilities

#### 1. Domain Layer (`src/domain/`)

**Purpose**: Contains core business logic and rules, completely independent of frameworks and external concerns.

**Components**:

- **Entities**: Rich domain objects with behavior (e.g., `Task`)
- **Value Objects**: Immutable objects defined by their values
- **Repository Interfaces**: Ports defining data access contracts

**Rules**:

- No dependencies on other layers
- No framework dependencies
- Pure business logic only
- Highly testable

**Example**:

```rust
// src/domain/entities/task.rs
pub struct Task {
    id: Uuid,
    title: String,
    completed: bool,
    // Business logic methods
}

impl Task {
    pub fn toggle_completion(&mut self) {
        self.completed = !self.completed;
        self.updated_at = Utc::now();
    }
}
```

#### 2. Application Layer (`src/application/`)

**Purpose**: Orchestrates use cases and coordinates between domain and infrastructure.

**Components**:

- **Use Cases**: Application-specific business rules
- **Command Handlers**: Process commands
- **Query Handlers**: Retrieve data

**Rules**:

- Depends on domain layer
- No direct infrastructure dependencies (uses interfaces)
- Coordinates workflows
- Transaction boundaries

**Example**:

```rust
// src/application/use_cases/create_task.rs
pub struct CreateTask {
    repository: Arc<dyn TaskRepository>,
}

impl CreateTask {
    pub fn execute(&self, title: String, description: Option<String>) -> Result<Task> {
        let task = Task::new(title, description);
        self.repository.save(&task)?;
        Ok(task)
    }
}
```

#### 3. Infrastructure Layer (`src/infrastructure/`)

**Purpose**: Implements technical concerns and adapters for external systems.

**Components**:

- **Repository Implementations**: Concrete data access (SQLite)
- **Sync Engine**: Offline-first synchronization
- **Network Detection**: Connectivity monitoring
- **Conflict Resolution**: Data conflict handling

**Rules**:

- Implements domain interfaces (adapters)
- Handles external systems (database, network)
- No business logic
- Technology-specific code

**Example**:

```rust
// src/infrastructure/storage/sqlite_task_repository.rs
pub struct SqliteTaskRepository {
    connection: Arc<Mutex<Connection>>,
}

impl TaskRepository for SqliteTaskRepository {
    fn save(&self, task: &Task) -> Result<()> {
        // SQLite-specific implementation
    }
}
```

#### 4. Presentation Layer (`src/presentation/`)

**Purpose**: User interface and interaction using GPUI.

**Components**:

- **Views**: GPUI view components
- **Components**: Reusable UI elements
- **State Management**: Application state
- **Event Handlers**: User interaction

**Rules**:

- Depends on application layer
- GPU-accelerated rendering
- Handles user input
- Updates UI based on state

**Example**:

```rust
// src/presentation/task_item.rs
pub struct TaskItem {
    task: Task,
}

impl Render for TaskItem {
    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        // GPUI rendering code
    }
}
```

## Offline-First Architecture

### Core Principles

1. **Local-First**: All data operations work offline
2. **Sync When Possible**: Synchronize with server when online
3. **Conflict Resolution**: Handle data conflicts gracefully
4. **Queue Operations**: Store failed sync operations for retry

### Data Flow

```
User Action
    ↓
Application Use Case
    ↓
Domain Entity (Business Logic)
    ↓
Repository (Save to SQLite)
    ↓
Sync Queue (Queue for sync)
    ↓
[When Online]
    ↓
Sync Engine (Process queue)
    ↓
Remote Server
```

### Sync Engine Components

#### 1. Sync Queue

Manages pending operations that need synchronization:

```rust
pub struct SyncQueue {
    connection: Arc<Mutex<Connection>>,
}

// Operations: enqueue, dequeue, get_pending, count
```

**Features**:

- Persistent queue in SQLite
- FIFO ordering
- Retry tracking
- Operation metadata

#### 2. Network State Manager

Monitors network connectivity:

```rust
pub struct NetworkStateManager {
    state: Arc<RwLock<NetworkState>>,
}

pub enum NetworkState {
    Online,
    Offline,
    Unknown,
}
```

**Features**:

- Real-time state tracking
- Connectivity checks
- State change notifications

#### 3. Conflict Resolver

Handles conflicts between local and remote data:

```rust
pub enum ConflictStrategy {
    LastWriteWins,
    LocalWins,
    RemoteWins,
}

pub struct ConflictResolver {
    strategy: ConflictStrategy,
}
```

**Strategies**:

- **Last Write Wins**: Use timestamp to determine winner
- **Local Wins**: Always prefer local changes
- **Remote Wins**: Always prefer remote changes

#### 4. Sync Engine

Coordinates the entire sync process:

```rust
pub struct SyncEngine {
    queue: Arc<SyncQueue>,
    network_manager: Arc<NetworkStateManager>,
    conflict_resolver: ConflictResolver,
    config: SyncConfig,
}
```

**Features**:

- Automatic retry logic
- Configurable max retries
- Batch processing
- Status reporting

### Sync Workflow

1. **User performs action** (create, update, delete)
2. **Save to local SQLite** (immediate persistence)
3. **Queue sync operation** (for later synchronization)
4. **Check network state** (online/offline)
5. **If online**: Process sync queue
6. **Send to server** (with retry logic)
7. **Handle conflicts** (using configured strategy)
8. **Update local state** (if needed)
9. **Remove from queue** (on success)

## GPUI Integration

### GPU-Accelerated Rendering

GPUI provides high-performance UI rendering using the GPU:

- **Immediate Mode**: Rebuild UI on every frame
- **Retained Mode**: Cache UI elements
- **Hybrid**: Combine both approaches

### Component Structure

```rust
pub struct MyComponent {
    // Component state
}

impl Render for MyComponent {
    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        div()
            .flex()
            .child(/* content */)
    }
}
```

### State Management

```rust
pub struct AppState {
    tasks: Arc<RwLock<Vec<Task>>>,
    sync_status: Arc<RwLock<Option<SyncStatus>>>,
}
```

**Features**:

- Thread-safe state with `Arc<RwLock<T>>`
- Reactive updates
- Shared across components

## Testing Strategy

### Unit Tests

Test individual components in isolation:

```rust
#[test]
fn test_task_toggle_completion() {
    let mut task = Task::new("Test".to_string(), None);
    task.toggle_completion();
    assert!(task.is_completed());
}
```

### Integration Tests

Test interactions between layers:

```rust
#[test]
fn test_full_task_workflow() {
    let repository = Arc::new(SqliteTaskRepository::in_memory().unwrap());
    let create_task = CreateTask::new(repository.clone());
    // Test complete workflow
}
```

### Async Tests

Test async operations (sync engine):

```rust
#[tokio::test]
async fn test_sync_engine() {
    let sync_engine = SyncEngine::new(/* ... */);
    let result = sync_engine.sync().await.unwrap();
    assert_eq!(result.succeeded, 2);
}
```

## Dependency Flow

```
Presentation → Application → Domain ← Infrastructure
                                ↑
                                └─ (implements interfaces)
```

**Rules**:

- Outer layers depend on inner layers
- Inner layers never depend on outer layers
- Infrastructure implements domain interfaces
- Domain has no dependencies

## Error Handling

### Error Types

```rust
use anyhow::Result;  // For application errors
use thiserror::Error; // For custom error types
```

### Error Propagation

```rust
pub fn save(&self, task: &Task) -> Result<()> {
    self.repository.save(task)
        .context("Failed to save task")?;
    Ok(())
}
```

## Performance Considerations

### SQLite Optimization

- Use transactions for batch operations
- Index frequently queried columns
- Use prepared statements
- Connection pooling with `Arc<Mutex<Connection>>`

### GPUI Optimization

- Minimize re-renders
- Use retained mode for static content
- Batch updates
- GPU-accelerated animations

### Sync Optimization

- Batch sync operations
- Compress payloads
- Delta sync (only changes)
- Background sync

## Security Considerations

### Data Protection

- Encrypt SQLite database (optional)
- Secure token storage
- HTTPS for sync
- Input validation

### Authentication

- JWT tokens
- Refresh token rotation
- Secure storage
- Session management

## Extensibility

### Adding New Entities

1. Create entity in `src/domain/entities/`
2. Define repository interface in `src/domain/repositories/`
3. Implement repository in `src/infrastructure/storage/`
4. Create use cases in `src/application/use_cases/`
5. Add UI components in `src/presentation/`

### Adding New Sync Strategies

1. Extend `ConflictStrategy` enum
2. Implement resolution logic in `ConflictResolver`
3. Add tests for new strategy

### Adding New Views

1. Create view in `src/presentation/`
2. Implement `Render` trait
3. Connect to `AppState`
4. Handle user events

## Best Practices

### Domain Layer

- Keep entities rich with behavior
- Use value objects for immutability
- Define clear interfaces (ports)
- No framework dependencies

### Application Layer

- One use case per file
- Clear input/output types
- Transaction boundaries
- Error handling

### Infrastructure Layer

- Implement domain interfaces
- Handle technical concerns
- Proper error handling
- Resource cleanup

### Presentation Layer

- Separate concerns (view/logic)
- Reusable components
- Efficient rendering
- Accessibility

## Resources

- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [GPUI Documentation](https://github.com/zed-industries/zed)
- [Offline-First Patterns](https://offlinefirst.org/)
- [Rust Book](https://doc.rust-lang.org/book/)
