# Rust Inventory-Based Dependency Injection Pattern

**Category:** best-practices  
**Domain:** architecture/dependency-injection  
**Created:** 2025-12-25  
**References:** 
- Steering: `.ai/control-sack/grains/rust-di-factory-pattern.md`
- Architecture: `learning/best-practices/architecture/dependency-injection.md`

---

## WHY (Problem Statement)

In multi-crate Rust workspaces, traditional DI patterns create circular dependencies:

```
Problem:
  ricecoder-di depends on ricecoder-storage (to register StorageManager)
  ricecoder-storage depends on ricecoder-di (to access DIContainer type)
  → Circular dependency! Build fails.
```

The **factory-return pattern** with `inventory` crate solves this by inverting the registration flow:
- Feature crates return services to register (not import DI container)
- DI crate collects services at link-time (no compile-time dependency)
- Feature flags control which crates are linked (selective inclusion)

---

## WHEN (Applicability)

**Use This Pattern When:**
- Multi-crate Rust workspace (5+ crates)
- Central DI container needed
- Feature flags control which modules are included
- Avoiding circular dependencies is critical
- Services need runtime discovery

**Don't Use When:**
- Single-crate applications
- Simple manual DI suffices
- No circular dependency risk
- Compile-time DI resolution preferred

---

## HOW (Implementation)

### Step 1: Add Infrastructure to Common Crate

```rust
// In a crate that all feature crates can depend on (e.g., common)
use std::any::{Any, TypeId};
use std::sync::Arc;

/// Type-erased service entry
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
    
    /// Downcast to concrete type
    pub fn downcast<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        self.instance.clone().downcast::<T>().ok()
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

// Enable link-time collection via inventory crate
inventory::collect!(ServiceFactory);

/// Collect all services from all discovered factories
pub fn collect_all_services() -> Vec<ServiceEntry> {
    inventory::iter::<ServiceFactory>
        .into_iter()
        .flat_map(|factory| (factory.create)())
        .collect()
}

/// List discovered factories (for diagnostics)
pub fn list_discovered_factories() -> Vec<&'static str> {
    inventory::iter::<ServiceFactory>
        .into_iter()
        .map(|f| f.name)
        .collect()
}
```

### Step 2: Feature Crate DI Module

Each feature crate creates a `di.rs`:

```rust
// feature-crate/src/di.rs
use std::sync::Arc;
use common::di::{ServiceEntry, ServiceFactory};
use crate::MyService;

// Register factory at link-time
inventory::submit! {
    ServiceFactory::new("feature-crate", create_services)
}

fn create_services() -> Vec<ServiceEntry> {
    vec![
        ServiceEntry::new::<MyService>(Arc::new(MyService::new())),
    ]
}
```

### Step 3: DI Crate Collects Services

```rust
// di-crate/src/container.rs
use common::di::collect_all_services;

pub struct DIContainer {
    services: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
}

impl DIContainer {
    pub fn new() -> Self {
        let mut services = HashMap::new();
        
        // Collect all services from all linked crates
        for entry in collect_all_services() {
            services.insert(entry.type_id, entry.instance);
        }
        
        Self { services }
    }
    
    pub fn resolve<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        self.services
            .get(&TypeId::of::<T>())
            .and_then(|s| s.clone().downcast::<T>().ok())
    }
}
```

### Step 4: Feature Flags Control Inclusion

```toml
# Cargo.toml of DI crate
[features]
default = []
storage = ["dep:feature-storage"]
networking = ["dep:feature-networking"]
full = ["storage", "networking"]

[dependencies]
feature-storage = { workspace = true, optional = true }
feature-networking = { workspace = true, optional = true }
```

Only linked crates contribute services via `inventory`.

---

## ANTI-PATTERNS (What to Avoid)

### 1. Registering Traits Instead of Concrete Types

```rust
// WRONG: Trait as type parameter
ServiceEntry::new::<dyn StorageManager>(...)

// CORRECT: Concrete struct
ServiceEntry::new::<FileStorageManager>(...)
```

### 2. Panicking in Factory Functions

```rust
// WRONG: Panics on startup
fn create_services() -> Vec<ServiceEntry> {
    vec![
        ServiceEntry::new(Arc::new(Service::new().unwrap())), // May panic!
    ]
}

// CORRECT: Handle errors gracefully
fn create_services() -> Vec<ServiceEntry> {
    let mut services = Vec::new();
    if let Ok(service) = Service::new() {
        services.push(ServiceEntry::new(Arc::new(service)));
    }
    services
}
```

### 3. Importing DI Container in Feature Crates

```rust
// WRONG: Creates circular dependency
use di_crate::DIContainer;

// CORRECT: Only import from common
use common::di::{ServiceEntry, ServiceFactory};
```

### 4. Inconsistent Factory Names

```rust
// WRONG: Mixed naming conventions
ServiceFactory::new("featureCrate", ...)
ServiceFactory::new("feature_crate", ...)

// CORRECT: Consistent kebab-case
ServiceFactory::new("feature-crate", ...)
```

---

## PROJECT EXAMPLES

### RiceCoder Implementation

```
projects/ricecoder/crates/
├── ricecoder-common/src/di.rs       # ServiceEntry, ServiceFactory
├── ricecoder-storage/src/di.rs      # Registers CacheManager, SessionManager
├── ricecoder-research/src/di.rs     # Registers ResearchManager
├── ricecoder-workflows/src/di.rs    # Registers WorkflowEngine
├── ricecoder-mcp/src/di.rs          # Registers MCPClient, ToolRegistry
└── ricecoder-di/src/services.rs     # Collects via collect_all_services()
```

**Pattern Applied:**
- 35+ crates migrated
- ~78 services registered
- Zero circular dependencies
- Feature flags control inclusion

---

## REFERENCES

- [inventory crate](https://docs.rs/inventory) - Link-time plugin registration
- [typemap pattern](https://docs.rs/typemap) - Type-keyed storage
- Dependency Injection Principles, Practices, and Patterns (van Deursen)

---

## TRACEABILITY

**Source Requirements:**
- Avoid circular dependencies in multi-crate workspace
- Enable feature-flag controlled service registration
- Maintain decentralized service ownership

**Related Steering:**
- `.ai/control-sack/grains/rust-di-factory-pattern.md`
- `.ai/control-sack/grains/rust-module-organization.md`
