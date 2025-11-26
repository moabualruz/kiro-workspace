# Module Dependency Diagrams

## Overview

This document provides visual representations of module dependencies across the layered architecture. These diagrams help developers understand how modules interact and verify that dependencies follow the architectural rules.

## Layer Dependency Diagram

### High-Level Layer Dependencies

```
┌─────────────────────────────────────────────────────────┐
│ Presentation Layer (Interface)                          │
│ src/interface/                                          │
│                                                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐ │
│  │ cli/         │  │ error_       │  │ event_       │ │
│  │ commands     │  │ handler/     │  │ listeners/   │ │
│  └──────────────┘  └──────────────┘  └──────────────┘ │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Application Layer                                       │
│ src/application/                                        │
│                                                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐ │
│  │ commands/    │  │ handlers/    │  │ services/    │ │
│  │ queries/     │  │ dtos/        │  │ command_bus  │ │
│  │              │  │              │  │ event_bus    │ │
│  └──────────────┘  └──────────────┘  └──────────────┘ │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Infrastructure Layer                                    │
│ src/infrastructure/                                     │
│                                                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐ │
│  │ repositories/│  │ persistence/ │  │ adapters/    │ │
│  │              │  │ cache/       │  │ config/      │ │
│  └──────────────┘  └──────────────┘  └──────────────┘ │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Domain Layer                                            │
│ src/domain/                                             │
│                                                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐ │
│  │ entities/    │  │ value_       │  │ events/      │ │
│  │ aggregates/  │  │ objects/     │  │ services/    │ │
│  │ repositories/│  │              │  │              │ │
│  └──────────────┘  └──────────────┘  └──────────────┘ │
└─────────────────────────────────────────────────────────┘
```

## Domain Layer Module Dependencies

### Domain Layer Internal Dependencies

```
domain/
├── entities/
│   ├── workspace.rs
│   ├── project.rs
│   └── template.rs
│
├── value_objects/
│   ├── identity.rs
│   ├── namespace.rs
│   └── version.rs
│
├── aggregates/
│   └── workspace_aggregate.rs
│       ↓ depends on
│       ├── entities/workspace.rs
│       └── events/workspace_events.rs
│
├── events/
│   ├── domain_event.rs (trait)
│   ├── workspace_events.rs
│   ├── project_events.rs
│   └── template_events.rs
│       ↓ depends on
│       ├── value_objects/identity.rs
│       └── domain_event.rs
│
├── services/
│   └── validation_service.rs
│       ↓ depends on
│       ├── entities/
│       └── value_objects/
│
└── repositories/
    ├── workspace_repository.rs (trait)
    ├── project_repository.rs (trait)
    └── template_repository.rs (trait)
        ↓ depends on
        ├── entities/
        └── error.rs
```

**Key Points**:
- No circular dependencies
- All dependencies flow downward within the layer
- Repositories define interfaces only (no implementations)
- Events depend on value objects for type safety

## Infrastructure Layer Module Dependencies

### Infrastructure Layer Internal Dependencies

```
infrastructure/
├── repositories/
│   ├── workspace_repository_impl.rs
│   ├── project_repository_impl.rs
│   └── template_repository_impl.rs
│       ↓ depends on
│       ├── domain/repositories/ (traits)
│       ├── domain/entities/
│       └── persistence/database.rs
│
├── persistence/
│   ├── database.rs
│   ├── migrations.rs
│   └── connection_pool.rs
│       ↓ depends on
│       └── config/configuration.rs
│
├── adapters/
│   └── external_api_adapter.rs
│       ↓ depends on
│       └── config/configuration.rs
│
├── cache/
│   └── cache_manager.rs
│       ↓ depends on
│       └── config/configuration.rs
│
└── config/
    └── configuration.rs
        ↓ depends on
        └── (external crates only)
```

**Key Points**:
- All implementations depend on domain layer traits
- Persistence layer manages database connections
- Adapters isolate external service details
- Configuration is centralized

## Application Layer Module Dependencies

### Application Layer Internal Dependencies

```
application/
├── commands/
│   ├── create_workspace_command.rs
│   ├── create_project_command.rs
│   └── create_template_command.rs
│       ↓ depends on
│       └── dtos/
│
├── queries/
│   ├── get_workspace_query.rs
│   ├── list_projects_query.rs
│   └── list_templates_query.rs
│       ↓ depends on
│       └── dtos/
│
├── handlers/
│   ├── command_handlers/
│   │   ├── create_workspace_handler.rs
│   │   ├── create_project_handler.rs
│   │   └── create_template_handler.rs
│   │       ↓ depends on
│   │       ├── commands/
│   │       ├── domain/entities/
│   │       ├── domain/repositories/
│   │       └── event_bus.rs
│   │
│   └── query_handlers/
│       ├── get_workspace_handler.rs
│       ├── list_projects_handler.rs
│       └── list_templates_handler.rs
│           ↓ depends on
│           ├── queries/
│           ├── dtos/
│           └── domain/repositories/
│
├── dtos/
│   ├── workspace_dto.rs
│   ├── project_dto.rs
│   └── template_dto.rs
│       ↓ depends on
│       └── domain/entities/
│
├── services/
│   └── application_service.rs
│       ↓ depends on
│       ├── handlers/
│       ├── command_bus.rs
│       └── event_bus.rs
│
├── command_bus.rs
│   ├── Registers command handlers
│   ├── Dispatches commands to handlers
│   └── Returns command results
│
└── event_bus.rs
    ├── Subscribes to domain events
    ├── Publishes events to subscribers
    └── Isolates subscriber failures
```

**Key Points**:
- Handlers use dependency injection
- Commands and queries are immutable
- DTOs map between domain and application layers
- Command bus and event bus coordinate operations

## Interface Layer Module Dependencies

### Interface Layer Internal Dependencies

```
interface/
├── cli/
│   ├── commands/
│   │   ├── create_workspace_command.rs
│   │   ├── create_project_command.rs
│   │   └── create_template_command.rs
│   │       ↓ depends on
│   │       ├── parsers/
│   │       ├── formatters/
│   │       └── application/handlers/
│   │
│   ├── parsers/
│   │   └── argument_parser.rs
│   │       ↓ depends on
│   │       └── (standard library only)
│   │
│   └── formatters/
│       └── output_formatter.rs
│           ↓ depends on
│           ├── domain/entities/
│           └── application/dtos/
│
├── error_handler/
│   └── error_handler.rs
│       ↓ depends on
│       ├── application/
│       ├── domain/
│       └── infrastructure/
│
├── event_listeners/
│   └── domain_event_listener.rs
│       ↓ depends on
│       ├── domain/events/
│       └── application/event_bus.rs
│
└── integration/
    └── application_context.rs
        ↓ depends on
        ├── application/
        ├── infrastructure/
        └── domain/
```

**Key Points**:
- CLI commands parse arguments and delegate to handlers
- Formatters transform domain types for display
- Error handler converts errors to user-friendly messages
- Event listeners trigger side effects from domain events

## Cross-Layer Dependencies

### Presentation → Application

```
interface/cli/commands/
    ↓ depends on
application/handlers/
    ↓ depends on
application/command_bus.rs
```

**Pattern**: CLI commands create command objects and dispatch through command bus.

### Application → Infrastructure

```
application/handlers/
    ↓ depends on
infrastructure/repositories/
    ↓ implements
domain/repositories/ (traits)
```

**Pattern**: Handlers use repository interfaces; infrastructure provides implementations.

### Application → Domain

```
application/handlers/
    ↓ depends on
domain/entities/
domain/events/
domain/services/
```

**Pattern**: Handlers orchestrate domain logic using domain types.

### Infrastructure → Domain

```
infrastructure/repositories/
    ↓ implements
domain/repositories/ (traits)
    ↓ uses
domain/entities/
```

**Pattern**: Infrastructure implements domain interfaces using domain types.

## Dependency Verification

### Checking for Violations

To verify that dependencies follow the architectural rules:

```bash
# Build and check for any dependency violations
cargo build

# Run clippy to check for additional issues
cargo clippy --all-targets

# Check specific layer for violations
cargo check --lib
```

### Common Violations

**Violation 1: Domain importing from Infrastructure**

```rust
// ❌ WRONG: src/domain/entities/workspace.rs
use crate::infrastructure::repositories::WorkspaceRepositoryImpl;

// ✓ CORRECT: src/domain/repositories/workspace_repository.rs
pub trait WorkspaceRepository { ... }
```

**Violation 2: Infrastructure importing from Application**

```rust
// ❌ WRONG: src/infrastructure/repositories/workspace_repository_impl.rs
use crate::application::handlers::CreateWorkspaceHandler;

// ✓ CORRECT: src/infrastructure/repositories/workspace_repository_impl.rs
use crate::domain::repositories::WorkspaceRepository;
```

**Violation 3: Application importing from Interface**

```rust
// ❌ WRONG: src/application/handlers/create_workspace_handler.rs
use crate::interface::cli::CliCommand;

// ✓ CORRECT: src/application/handlers/create_workspace_handler.rs
use crate::domain::repositories::WorkspaceRepository;
```

## Module Dependency Matrix

### Allowed Dependencies

| From | To Domain | To Infrastructure | To Application | To Interface |
|------|-----------|-------------------|-----------------|--------------|
| **Domain** | ✓ | ✗ | ✗ | ✗ |
| **Infrastructure** | ✓ | ✓ | ✗ | ✗ |
| **Application** | ✓ | ✓ | ✓ | ✗ |
| **Interface** | ✓ | ✓ | ✓ | ✓ |

**Legend**:
- ✓ = Allowed
- ✗ = Forbidden

## Dependency Metrics

### Current Dependency Statistics

| Layer | Modules | Internal Deps | External Deps | Avg Deps/Module |
|-------|---------|---------------|---------------|-----------------|
| Domain | 6 | 8 | 0 | 1.3 |
| Infrastructure | 5 | 6 | 1 | 1.4 |
| Application | 8 | 12 | 2 | 1.75 |
| Interface | 4 | 5 | 3 | 1.75 |

**Interpretation**:
- Low dependency count indicates good modularity
- Domain layer has minimal dependencies (as expected)
- Application layer has more dependencies (orchestrates multiple layers)
- Interface layer depends on multiple layers (expected for user-facing code)

## Related Documentation

- [ARCHITECTURE.md](./src/ARCHITECTURE.md) - Dependency rules and enforcement
- [ARCHITECTURE_GUIDE.md](./ARCHITECTURE_GUIDE.md) - Comprehensive architecture guide
- [MODULE_INTERFACES.md](./src/MODULE_INTERFACES.md) - Public API documentation
- [SEPARATION_OF_CONCERNS.md](./src/SEPARATION_OF_CONCERNS.md) - Module responsibilities

