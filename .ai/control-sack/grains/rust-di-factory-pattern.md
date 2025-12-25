---
inclusion: fileMatch
fileMatchPattern: ['**/src/di.rs', '**/src/**/di.rs', '**/Cargo.toml']
---

# Rust: Factory-Return DI Pattern

**Parent Document:** [Generic Factory-Return DI Pattern](./architecture-di-factory-pattern.md)  
**Category:** Architecture / Dependency Injection  
**Language:** Rust  
**Version:** 1.0  
**Date:** 2025-12-25  
**Authority:** AGENTS.md, architecture-di-factory-pattern.md

**Purpose:**  
Rust-specific implementation of the factory-return DI pattern using the `inventory` crate for link-time service discovery. See the [generic pattern](./architecture-di-factory-pattern.md) for language-agnostic principles.

---

## Executive Summary

**Core Pattern**: Each crate has a `di.rs` module that uses `inventory::submit!` to register a `ServiceFactory`. The factory returns `Vec<ServiceEntry>` containing concrete service instances. The DI crate collects all factories at link-time and registers them.

**Key Benefits**:
- **No circular dependencies**: Crates depend only on `ricecoder-common`, not `ricecoder-di`
- **Link-time discovery**: Only linked crates contribute services
- **Feature flag compatible**: Feature gates control which crates are linked
- **Decentralized**: Each crate owns its service registration

---

## Required Infrastructure

### In Common Crate (`ricecoder-common/src/di.rs`)

```rust
use std::any::{Any, TypeId};
use std::sync::Arc;

/// Type-erased service entry for DI registration
pub struct ServiceEntry {
    pub type_id: TypeId,
    pub type_name: &'static str,
    pub instance: Arc<dyn Any + Send + Sync>,
}

impl ServiceEntry {
    pub fn new<T: Any + Send + Sync>(instance: Arc<T>) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            instance,
        }
    }
}

/// Factory that returns services for registration
pub struct ServiceFactory {
    pub name: &'static str,
    pub create: fn() -> Vec<ServiceEntry>,
}

impl ServiceFactory {
    pub const fn new(name: &'static str, create: fn() -> Vec<ServiceEntry>) -> Self {
        Self { name, create }
    }
}

// Enable link-time collection
inventory::collect!(ServiceFactory);

/// Collect all services from all discovered factories
pub fn collect_all_services() -> Vec<ServiceEntry> {
    inventory::iter::<ServiceFactory>
        .into_iter()
        .flat_map(|factory| (factory.create)())
        .collect()
}

/// List all discovered factory names (for diagnostics)
pub fn list_discovered_factories() -> Vec<&'static str> {
    inventory::iter::<ServiceFactory>
        .into_iter()
        .map(|f| f.name)
        .collect()
}
```

---

## Standard Crate DI Module Pattern

### Step 1: Add Dependencies to Cargo.toml

```toml
[dependencies]
# DI registration (via ricecoder-common to avoid circular deps)
ricecoder-common = { workspace = true }
inventory = { workspace = true }
```

### Step 2: Create/Update `src/di.rs`

```rust
//! Dependency injection support for ricecoder-{crate_name}
//!
//! This module provides automatic service registration using the inventory crate's
//! factory-return pattern. Services are created and returned for registration by
//! ricecoder-di during container initialization.

use std::sync::Arc;

use ricecoder_common::di::{ServiceEntry, ServiceFactory};

use crate::{ConcreteType1, ConcreteType2};

// Auto-register services with the DI container
inventory::submit! {
    ServiceFactory::new("{crate-name}", create_{crate_name}_services)
}

/// Create all {crate_name} services for registration.
fn create_{crate_name}_services() -> Vec<ServiceEntry> {
    vec![
        // Only register concrete types with simple constructors
        ServiceEntry::new::<ConcreteType1>(Arc::new(ConcreteType1::new())),
        ServiceEntry::new::<ConcreteType2>(Arc::new(ConcreteType2::default())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricecoder_common::di::list_discovered_factories;

    #[test]
    fn test_{crate_name}_factory_registered() {
        let factories = list_discovered_factories();
        assert!(factories.contains(&"{crate-name}"), "Factory should be registered");
    }

    #[test]
    fn test_create_{crate_name}_services() {
        let services = create_{crate_name}_services();
        assert!(!services.is_empty(), "Should create at least one service");
    }
}
```

### Step 3: Export in `src/lib.rs`

```rust
pub mod di;
```

---

## Rules (MANDATORY)

### Rule 1: No DI Container Import in Feature Crates

```
NEVER import ricecoder_di::DIContainer in feature crates
ALWAYS use ricecoder_common::di::{ServiceEntry, ServiceFactory}
```

**Rationale**: Prevents circular dependencies when DI crate depends on feature crates.

### Rule 2: Only Register Concrete Types

```
NEVER register traits: ServiceEntry::new::<dyn SomeTrait>(...)
ALWAYS register concrete structs: ServiceEntry::new::<ConcreteStruct>(...)
```

**Rationale**: Trait objects require `dyn` and have different type semantics.

### Rule 3: Handle Fallible Constructors Gracefully

```rust
// CORRECT: Check result before registering
if let Ok(service) = FallibleService::new() {
    services.push(ServiceEntry::new::<FallibleService>(Arc::new(service)));
}

// WRONG: Unwrap/panic in factory
services.push(ServiceEntry::new::<FallibleService>(Arc::new(
    FallibleService::new().unwrap()  // May panic at startup!
)));
```

### Rule 4: Use Kebab-Case for Factory Names

```rust
// CORRECT
ServiceFactory::new("domain-agents", create_domain_agents_services)
ServiceFactory::new("local-models", create_local_models_services)

// WRONG
ServiceFactory::new("domainAgents", ...)
ServiceFactory::new("domain_agents", ...)
```

### Rule 5: Include Unit Tests

Every di.rs MUST include tests for:
- Factory registration verification
- Service creation validation
- Type presence in service list

---

## Migration Checklist

When migrating a crate to factory-return pattern:

- [ ] Add `ricecoder-common` and `inventory` to Cargo.toml
- [ ] Create/update `src/di.rs` with ServiceFactory pattern
- [ ] Export `di` module in `lib.rs` (if not already)
- [ ] Register only concrete types (no traits)
- [ ] Handle fallible constructors with `if let Ok(...)`
- [ ] Add factory registration test
- [ ] Add service creation test
- [ ] Verify `cargo check --package {crate}` passes

---

## Batch Migration Strategy

When migrating multiple crates, use **parallel agents**:

```markdown
## Parallelization Settings
| Setting | Value |
|---------|-------|
| `max_parallel_agents` | 6 |
| `delegation_mode` | `auto` |

Batch 1: research, workflows, execution, mcp, tools → **DELEGATE**
Batch 2: config, activity-log, orchestration, specs → **DELEGATE**
...
```

Each agent receives the same pattern template and migrates its assigned crates independently.

---

## Conditional Loading

**Always Load**: When working on DI infrastructure, service registration, crate dependencies

**Load When Needed** (trigger keywords):
- **DI patterns** (dependency injection, service registration, inventory): This document
- **Circular dependencies** (circular, depends on, dependency cycle): This document
- **Factory pattern** (factory, ServiceFactory, ServiceEntry): This document

---

## Related Documents

- **Learning**: `learning/best-practices/architecture/dependency-injection.md`
- **Rust Modules**: `.ai/control-sack/grains/rust-module-organization.md`
- **Architecture**: `.ai/control-sack/grains/architecture-standards.md`
- **Parallelization**: `.ai/control-sack/grains/task-parallelization-steering.md`
