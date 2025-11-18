# Rust GPUI Offline-First Application Boilerplate

A production-ready boilerplate for building GPU-accelerated desktop applications with Rust and GPUI, featuring offline-first architecture with local SQLite storage.

## Overview

This boilerplate demonstrates a complete hexagonal architecture implementation with:

- **GPUI Framework**: GPU-accelerated UI framework from the creators of Zed
- **Offline-First**: Local SQLite storage with sync capabilities
- **Hexagonal Architecture**: Clean separation of concerns with ports and adapters
- **Domain-Driven Design**: Rich domain models with business logic
- **Type Safety**: Leveraging Rust's type system for correctness

## Architecture

```
src/
├── domain/                  # Core business logic (framework-independent)
│   ├── entities/           # Domain entities (Task)
│   └── repositories/       # Repository interfaces (ports)
├── application/            # Use cases and orchestration
│   └── use_cases/         # Application use cases
├── infrastructure/         # External concerns (adapters)
│   └── storage/           # SQLite repository implementation
└── presentation/          # UI layer (GPUI views and components)
```

### Hexagonal Architecture Layers

1. **Domain Layer** (`src/domain/`)
   - Contains core business entities and rules
   - Defines repository interfaces (ports)
   - Framework-independent and highly testable
   - Example: `Task` entity with business logic

2. **Application Layer** (`src/application/`)
   - Orchestrates use cases
   - Coordinates between domain and infrastructure
   - Examples: `CreateTask`, `ListTasks`, `ToggleTask`

3. **Infrastructure Layer** (`src/infrastructure/`)
   - Implements repository interfaces (adapters)
   - Handles external concerns (database, file system)
   - Example: `SqliteTaskRepository` implementing `TaskRepository`

4. **Presentation Layer** (`src/presentation/`)
   - GPUI views and components
   - User interface and interaction
   - GPU-accelerated rendering

## Features

### Offline-First Capabilities

- ✅ Local SQLite storage for offline data persistence
- ✅ Repository pattern for data access abstraction
- ✅ Sync engine with queue management
- ✅ Conflict resolution strategies (Last Write Wins, Local Wins, Remote Wins)
- ✅ Network state detection and management
- ✅ Automatic retry logic for failed sync operations

### Current Implementation

- Task entity with full CRUD operations
- SQLite-based repository with offline storage
- Use cases for task management
- Complete sync engine with queue management
- Network state monitoring
- Conflict resolution system
- GPUI component structure (placeholders)
- Comprehensive test coverage
- Type-safe domain models

## Prerequisites

### System Requirements

- **Rust**: 1.70 or later (install via [rustup](https://rustup.rs/))
- **Operating System**:
  - macOS (primary support)
  - Linux (supported)
  - Windows (experimental)

### Platform-Specific Dependencies

#### macOS

No additional dependencies required.

#### Linux

Install required system libraries:

```bash
# Ubuntu/Debian
sudo apt-get install libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev

# Fedora
sudo dnf install libxcb-devel libxkbcommon-devel
```

#### Windows

GPUI support on Windows is experimental. Ensure you have:

- Visual Studio Build Tools
- Windows SDK

## Getting Started

### 1. Clone or Copy the Boilerplate

```bash
# Copy this boilerplate to your project location
cp -r boilerplates/rust-gpui my-gpui-app
cd my-gpui-app
```

### 2. Install Dependencies

```bash
cargo build
```

This will download and compile all dependencies, including GPUI from the Zed repository.

### 3. Run the Application

```bash
cargo run
```

This runs the example application demonstrating the architecture with SQLite storage.

### 4. Run Tests

```bash
cargo test
```

Tests cover domain logic and repository operations.

## Project Structure

```
rust-gpui-app/
├── Cargo.toml              # Project dependencies and configuration
├── src/
│   ├── main.rs            # Application entry point
│   ├── lib.rs             # Library exports
│   ├── domain/            # Domain layer
│   │   ├── entities/
│   │   │   ├── task.rs    # Task entity with business logic
│   │   │   └── mod.rs
│   │   ├── repositories/
│   │   │   ├── task_repository.rs  # Repository interface (port)
│   │   │   └── mod.rs
│   │   └── mod.rs
│   ├── application/       # Application layer
│   │   ├── use_cases/
│   │   │   ├── create_task.rs     # Create task use case
│   │   │   ├── list_tasks.rs      # List tasks use case
│   │   │   ├── toggle_task.rs     # Toggle completion use case
│   │   │   ├── delete_task.rs     # Delete task use case
│   │   │   └── mod.rs
│   │   └── mod.rs
│   ├── infrastructure/    # Infrastructure layer
│   │   ├── storage/
│   │   │   ├── sqlite_task_repository.rs  # SQLite adapter
│   │   │   └── mod.rs
│   │   └── mod.rs
│   └── presentation/      # Presentation layer (GPUI UI)
│       └── mod.rs         # To be implemented
├── tests/                 # Integration tests
└── README.md
```

## Sync Engine

The boilerplate includes a complete offline-first sync engine with the following components:

### Sync Queue

Manages pending operations that need to be synchronized:

```rust
use rust_gpui_app::{SyncQueue, SyncOperation, SyncOperationType};

let queue = SyncQueue::new(connection)?;

// Queue an operation
let operation = SyncOperation::new(
    SyncOperationType::Create,
    "Task".to_string(),
    task_id,
    serde_json::to_string(&task)?,
);

queue.enqueue(&operation)?;
```

### Network State Management

Monitors network connectivity:

```rust
use rust_gpui_app::NetworkStateManager;

let network_manager = NetworkStateManager::new();

// Check connectivity
let state = network_manager.check_connectivity().await;

if network_manager.is_online() {
    // Perform sync
}
```

### Conflict Resolution

Handles conflicts between local and remote data:

```rust
use rust_gpui_app::{ConflictResolver, ConflictStrategy, Conflict};

let resolver = ConflictResolver::new(ConflictStrategy::LastWriteWins);

let conflict = Conflict {
    local: local_task,
    remote: remote_task,
    local_timestamp: local_time,
    remote_timestamp: remote_time,
};

let resolved = resolver.resolve(conflict);
```

### Sync Engine

Coordinates the entire sync process:

```rust
use rust_gpui_app::{SyncEngine, SyncConfig};

let config = SyncConfig {
    max_retries: 3,
    conflict_strategy: ConflictStrategy::LastWriteWins,
};

let sync_engine = SyncEngine::new(queue, network_manager, config);

// Queue operations
sync_engine.queue_operation(operation)?;

// Perform sync
let result = sync_engine.sync().await?;
println!("Synced: {} succeeded, {} failed", result.succeeded, result.failed);
```

## Usage Examples

### Creating a Task

```rust
use rust_gpui_app::{CreateTask, SqliteTaskRepository};
use std::sync::Arc;

let repository = Arc::new(SqliteTaskRepository::new("tasks.db")?);
let create_task = CreateTask::new(repository);

let task = create_task.execute(
    "Learn Rust".to_string(),
    Some("Study the Rust programming language".to_string()),
)?;
```

### Listing Tasks

```rust
use rust_gpui_app::{ListTasks, SqliteTaskRepository};
use std::sync::Arc;

let repository = Arc::new(SqliteTaskRepository::new("tasks.db")?);
let list_tasks = ListTasks::new(repository);

// Get all tasks
let all_tasks = list_tasks.execute()?;

// Get only incomplete tasks
let incomplete = list_tasks.execute_incomplete()?;

// Get only completed tasks
let completed = list_tasks.execute_completed()?;
```

### Toggling Task Completion

```rust
use rust_gpui_app::{ToggleTask, SqliteTaskRepository};
use std::sync::Arc;
use uuid::Uuid;

let repository = Arc::new(SqliteTaskRepository::new("tasks.db")?);
let toggle_task = ToggleTask::new(repository);

let task_id = Uuid::parse_str("...")?;
toggle_task.execute(task_id)?;
```

## GPUI Components

The boilerplate includes placeholder GPUI components demonstrating the structure:

### Component Structure

```rust
// src/presentation/task_item.rs
use gpui::*;

pub struct TaskItem {
    task: Task,
}

impl Render for TaskItem {
    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        // GPU-accelerated rendering
        div()
            .flex()
            .items_center()
            .child(/* task content */)
    }
}
```

### State Management

```rust
// src/presentation/app_state.rs
use crate::domain::Task;

pub struct AppState {
    tasks: Arc<RwLock<Vec<Task>>>,
    sync_status: Arc<RwLock<Option<SyncStatus>>>,
}

impl AppState {
    pub fn get_tasks(&self) -> Vec<Task> {
        self.tasks.read().unwrap().clone()
    }
}
```

### GPU-Accelerated Rendering

GPUI provides GPU-accelerated rendering for smooth, high-performance UIs:

- **Immediate Mode**: Rebuild UI on every frame for simplicity
- **Retained Mode**: Cache UI elements for performance
- **Hybrid Approach**: Combine both for optimal results

**Note**: The GPUI API is actively evolving. The component placeholders demonstrate the architectural structure. For actual implementation, refer to:

- [Zed Repository Examples](https://github.com/zed-industries/zed/tree/main/crates)
- [GPUI Tutorial](https://github.com/hedge-ops/gpui-tutorial)
- Latest GPUI documentation

## Development

### Adding New Features

1. **Domain Entity**: Add new entities in `src/domain/entities/`
2. **Repository Interface**: Define interface in `src/domain/repositories/`
3. **Repository Implementation**: Implement in `src/infrastructure/storage/`
4. **Use Cases**: Add use cases in `src/application/use_cases/`
5. **UI Components**: Add GPUI views in `src/presentation/`

### Testing Strategy

- **Unit Tests**: Test domain entities and business logic
- **Integration Tests**: Test repository implementations
- **Component Tests**: Test GPUI components (to be added)

Run tests with:

```bash
cargo test
```

Run tests with output:

```bash
cargo test -- --nocapture
```

### Code Quality

Format code:

```bash
cargo fmt
```

Run linter:

```bash
cargo clippy
```

## Dependencies

### Core Dependencies

- **gpui**: GPU-accelerated UI framework (from Zed repository)
- **rusqlite**: SQLite database interface with bundled SQLite
- **tokio**: Async runtime for future sync operations
- **serde**: Serialization framework
- **chrono**: Date and time handling
- **uuid**: UUID generation and parsing
- **anyhow**: Error handling
- **thiserror**: Custom error types

### Development Dependencies

- **tokio-test**: Testing utilities for async code

## Roadmap

### Phase 1: Core Architecture ✅

- [x] Domain entities and repositories
- [x] SQLite storage implementation
- [x] Use cases for task management
- [x] Comprehensive tests

### Phase 2: Sync Engine and GPUI Structure ✅

- [x] Sync engine with queue management
- [x] Network state detection
- [x] Conflict resolution strategies
- [x] GPUI component structure (placeholders)
- [x] Integration tests for sync

### Phase 3: Full GPUI Implementation (Next)

- [ ] Complete GPUI views with actual rendering
- [ ] GPU-accelerated rendering patterns
- [ ] Interactive components with event handling
- [ ] Keyboard shortcuts and actions
- [ ] Animations and transitions

### Phase 3: Advanced Features

- [ ] Background sync
- [ ] Push notifications
- [ ] Multi-window support
- [ ] Keyboard shortcuts
- [ ] Themes and customization

## Troubleshooting

### Build Errors

**Issue**: GPUI compilation fails

```
Solution: Ensure you have the latest Rust toolchain and platform-specific dependencies installed.
```

**Issue**: SQLite bundled feature fails

```
Solution: Install SQLite development libraries or use the bundled feature (already enabled).
```

### Runtime Errors

**Issue**: Database locked

```
Solution: Ensure only one connection is accessing the database at a time. The repository uses Arc<Mutex<Connection>> for thread safety.
```

## Contributing

When contributing to this boilerplate:

1. Follow Rust naming conventions
2. Add tests for new features
3. Update documentation
4. Run `cargo fmt` and `cargo clippy`
5. Ensure all tests pass

## Resources

- [GPUI Documentation](https://github.com/zed-industries/zed)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Offline-First Patterns](https://offlinefirst.org/)

## License

This boilerplate is provided as-is for use in your projects. Modify as needed.

## Next Steps

1. **Implement GPUI UI**: Add views and components in `src/presentation/`
2. **Add Sync Engine**: Implement background sync with conflict resolution
3. **Network Detection**: Add network state monitoring
4. **Enhance Domain**: Add more entities and business logic as needed
5. **Customize**: Adapt the boilerplate to your specific use case

For questions or issues, refer to the GPUI repository or Rust community resources.
